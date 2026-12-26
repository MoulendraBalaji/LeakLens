import AVFoundation
import PhotosUI
import SwiftUI
import UIKit
import UniformTypeIdentifiers
import Vision
import WebKit

/// Best-effort iOS host shell for Stage 13 (ADR-0015, Path B).
///
/// - Loads `js/app.js` + `styles/squint.css` + OFL fonts ONCE from the app bundle
///   with zero full-page reloads and strict CSP (`default-src 'none'; script-src 'self'`).
/// - Compile-checked on `macos-15-intel`; unverified on physical iOS hardware.
/// - Zero ATS exceptions (`NSAllowsArbitraryLoads = false`, `NSAllowsLocalNetworking = false`).
/// - Camera frames and imported photos are processed strictly in memory and never persisted.
/// - Optional Apple Vision second-opinion OCR is OFF by default and keeps the `best-effort` label.
/// - Splits CAMERA (`AVFoundation`), GALLERY (`PHPickerViewController`), and
///   FILE (`UIDocumentPickerViewController`).
@main
struct LeakLensApp: App {
    var body: some Scene {
        WindowGroup {
            ContentView()
                .ignoresSafeArea()
        }
    }
}

private let kMaxScanBytes = 1024 * 1024
private let kBuildVersion = "v0.1.0-beta.7"

private func rustString(_ ptr: UnsafeMutablePointer<CChar>?) -> String {
    guard let ptr else { return "" }
    defer { leaklens_free_string(ptr) }
    return String(cString: ptr)
}

private func imageToRgbBytes(_ image: UIImage, maxSide: CGFloat = 1024) -> (Int, Int, [UInt8])? {
    guard let cgImage = image.cgImage else { return nil }
    let srcW = CGFloat(cgImage.width)
    let srcH = CGFloat(cgImage.height)
    let scale = min(1.0, maxSide / max(srcW, srcH))
    let w = max(1, Int((srcW * scale).rounded()))
    let h = max(1, Int((srcH * scale).rounded()))
    var rgba = [UInt8](repeating: 0, count: w * h * 4)
    let colorSpace = CGColorSpaceCreateDeviceRGB()
    guard let ctx = CGContext(
        data: &rgba,
        width: w,
        height: h,
        bitsPerComponent: 8,
        bytesPerRow: w * 4,
        space: colorSpace,
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
    ) else { return nil }
    ctx.draw(cgImage, in: CGRect(x: 0, y: 0, width: w, height: h))
    var rgb = [UInt8](repeating: 0, count: w * h * 3)
    var out = 0
    for i in stride(from: 0, to: rgba.count, by: 4) {
        rgb[out] = rgba[i]
        rgb[out + 1] = rgba[i + 1]
        rgb[out + 2] = rgba[i + 2]
        out += 3
    }
    return (w, h, rgb)
}

struct ContentView: View {
    @Environment(\.colorScheme) private var colorScheme
    @StateObject private var bridge = WebBridgeState()

    @State private var showPhotoPicker = false
    @State private var showFilePicker = false
    @State private var showCameraSheet = false
    @State private var shareText: String? = nil
    @State private var shareImageData: Data? = nil

    @State private var activeRgb: [UInt8]? = nil
    @State private var activeW: Int = 0
    @State private var activeH: Int = 0
    @State private var activeRectsCsv: String = ""
    @State private var lastDeviceCheckReport: String = ""
    @State private var secondOpinionOcr: Bool = UserDefaults.standard.bool(forKey: "secondOpinionOcr")

    private var initialTheme: String {
        switch UserDefaults.standard.string(forKey: "themePref") ?? "system" {
        case "daylight": return "daylight"
        case "night": return "night"
        default: return colorScheme == .dark ? "night" : "daylight"
        }
    }

    private var initialReducedMotion: Bool {
        if UserDefaults.standard.object(forKey: "reducedMotion") != nil {
            return UserDefaults.standard.bool(forKey: "reducedMotion")
        }
        return UIAccessibility.isReduceMotionEnabled
    }

    private var bootstrapHTML: String {
        let theme = initialTheme
        let rm = initialReducedMotion ? "true" : "false"
        let bg = theme == "night" ? "#0E0E0D" : "#FF4B1F"
        let scheme = theme == "night" ? "dark" : "light"
        return """
        <!doctype html>
        <html lang="en" style="color-scheme:\(scheme);background:\(bg)">
        <head>
        <meta charset="utf-8">
        <meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
        <meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src 'self' data:;">
        <title>LeakLens</title>
        <link rel="stylesheet" href="styles/squint.css">
        </head>
        <body data-theme="\(theme)" data-pillar="measure" data-route="measure" data-reduced-motion="\(rm)">
        <div id="iris-layer" class="iris-wipe" aria-hidden="true"></div>
        <main id="app-root" class="app-shell" aria-live="polite"></main>
        <div id="dial-root"></div>
        <div id="sheet-root"></div>
        <div id="boot-root"></div>
        <div id="toast-root" aria-live="polite"></div>
        <script src="js/app.js" defer></script>
        </body>
        </html>
        """
    }

    var body: some View {
        OfflineWebView(
            html: bootstrapHTML,
            bridge: bridge,
            onCommand: handleCommand
        )
        .sheet(isPresented: $showPhotoPicker) {
            PhotoPickerSheet { image in
                if let image, let (w, h, rgb) = imageToRgbBytes(image) {
                    runImageOcr(width: w, height: h, rgb: rgb, source: "GALLERY OCR")
                } else {
                    bridge.emitNativeEvent(name: "nativeResult", json: ["kind": "gallery", "status": "Cancelled"])
                }
            }
        }
        .sheet(isPresented: $showFilePicker) {
            DocumentPickerSheet { url in
                guard let url else {
                    bridge.emitNativeEvent(name: "nativeResult", json: ["kind": "file", "status": "Cancelled"])
                    return
                }
                readPickedFile(url: url)
            }
        }
        .sheet(isPresented: $showCameraSheet) {
            LiveCameraSheet { w, h, rgb in
                showCameraSheet = false
                runImageOcr(width: w, height: h, rgb: rgb, source: "LIVE CAPTURE")
            } onClose: {
                showCameraSheet = false
                bridge.emitNativeEvent(name: "nativeResult", json: ["kind": "camera", "status": "Cancelled"])
            }
        }
        .sheet(isPresented: Binding(
            get: { shareText != nil || shareImageData != nil },
            set: { if !$0 { shareText = nil; shareImageData = nil } }
        )) {
            if let shareImageData {
                ActivitySheet(items: [shareImageData])
            } else if let shareText {
                ActivitySheet(items: [shareText])
            }
        }
    }

    private func handleCommand(_ cmd: String, _ payload: [String: Any]) {
        switch cmd {
        case "haptic":
            let kind = payload["kind"] as? String ?? "tick"
            let style: UIImpactFeedbackGenerator.FeedbackStyle = kind == "thud" ? .heavy : (kind == "rattle" ? .medium : .light)
            UIImpactFeedbackGenerator(style: style).impactOccurred()
        case "openCamera":
            let status = AVCaptureDevice.authorizationStatus(for: .video)
            if status == .denied || status == .restricted {
                bridge.emitNativeEvent(name: "permissionResult", json: [
                    "permission": "camera",
                    "status": "PermanentlyDenied",
                    "message": "No camera, no eyes. Your call.",
                ])
            } else {
                showCameraSheet = true
            }
        case "openAppSettings":
            if let url = URL(string: UIApplication.openSettingsURLString) {
                UIApplication.shared.open(url)
            }
        case "openGallery":
            showPhotoPicker = true
        case "openFilePicker":
            showFilePicker = true
        case "copySensitive":
            if let text = payload["text"] as? String {
                UIPasteboard.general.setItems(
                    [[UIPasteboard.typeAutomatic: text]],
                    options: [.localOnly: true, .expirationDate: Date().addingTimeInterval(60)]
                )
            }
        case "shareText":
            if let body = payload["body"] as? String {
                shareText = body
            }
        case "sealActiveImage":
            runSealImage()
        case "saveSealedPng":
            if shareImageData == nil { runSealImage() }
        case "updatePref":
            if let key = payload["key"] as? String, let val = payload["value"] as? String {
                if key == "themePref" || key == "dialEdge" {
                    UserDefaults.standard.set(val, forKey: key)
                } else {
                    let b = val == "true"
                    UserDefaults.standard.set(b, forKey: key)
                    if key == "secondOpinionOcr" { secondOpinionOcr = b }
                }
            }
        case "burnMemory":
            activeRgb = nil
            activeW = 0
            activeH = 0
            activeRectsCsv = ""
            shareImageData = nil
            lastDeviceCheckReport = ""
        case "deviceCheck":
            runDeviceCheck()
        default:
            break
        }
    }

    private func readPickedFile(url: URL) {
        let accessed = url.startAccessingSecurityScopedResource()
        defer { if accessed { url.stopAccessingSecurityScopedResource() } }
        guard let data = try? Data(contentsOf: url) else {
            bridge.emitNativeEvent(name: "nativeResult", json: ["kind": "file", "status": "Failed", "reason": "Unreadable file"])
            return
        }
        let slice = data.prefix(kMaxScanBytes)
        let text = String(decoding: slice, as: UTF8.self)
        let scanJson = text.withCString { rustString(leaklens_scan_text($0)) }
        let scanObj = (try? JSONSerialization.jsonObject(with: Data(scanJson.utf8))) ?? [:]
        bridge.emitNativeEvent(name: "nativeResult", json: [
            "kind": "file",
            "status": "Picked",
            "text": text,
            "scan": scanObj,
        ])
    }

    private func runImageOcr(width: Int, height: Int, rgb: [UInt8], source: String) {
        activeRgb = rgb
        activeW = width
        activeH = height
        DispatchQueue.global(qos: .userInitiated).async {
            let json = rgb.withUnsafeBufferPointer { buf in
                rustString(leaklens_scan_rgb(UInt32(width), UInt32(height), buf.baseAddress, UInt(buf.count)))
            }
            let obj = (try? JSONSerialization.jsonObject(with: Data(json.utf8))) as? [String: Any] ?? [:]
            let rects = extractRectsCsv(json)
            DispatchQueue.main.async {
                activeRectsCsv = rects
                bridge.emitNativeEvent(name: "nativeResult", json: [
                    "kind": "imageOcr",
                    "status": "Picked",
                    "source": source,
                    "width": width,
                    "height": height,
                    "scan": obj,
                ])
            }
        }
    }

    private func runSealImage() {
        guard let rgb = activeRgb, activeW > 0, activeH > 0 else { return }
        let visionCount: Int32 = secondOpinionOcr ? runVisionSecondOpinion(width: activeW, height: activeH, rgb: rgb) : -1
        let prov = secondOpinionOcr ? "ios-vision" : ""
        let json = rgb.withUnsafeBufferPointer { buf in
            activeRectsCsv.withCString { rPtr in
                prov.withCString { pPtr in
                    kBuildVersion.withCString { hPtr in
                        "ios-local".withCString { tPtr in
                            rustString(leaklens_seal_rgb(UInt32(activeW), UInt32(activeH), buf.baseAddress, UInt(buf.count), rPtr, visionCount, pPtr, hPtr, tPtr))
                        }
                    }
                }
            }
        }
        if let b64 = extractString(json, key: "\"metadata_free_png_b64\":\""),
           let data = Data(base64Encoded: b64) {
            shareImageData = data
        }
    }

    private func runVisionSecondOpinion(width: Int, height: Int, rgb: [UInt8]) -> Int32 {
        var rgba = [UInt8](repeating: 255, count: width * height * 4)
        for i in 0..<(width * height) {
            rgba[i * 4] = rgb[i * 3]
            rgba[i * 4 + 1] = rgb[i * 3 + 1]
            rgba[i * 4 + 2] = rgb[i * 3 + 2]
        }
        let colorSpace = CGColorSpaceCreateDeviceRGB()
        guard let provider = CGDataProvider(data: Data(rgba) as CFData),
              let cg = CGImage(
                  width: width, height: height, bitsPerComponent: 8, bitsPerPixel: 32,
                  bytesPerRow: width * 4, space: colorSpace,
                  bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.last.rawValue),
                  provider: provider, decode: nil, shouldInterpolate: false, intent: .defaultIntent
              ) else { return 0 }
        var foundCount: Int32 = 0
        let request = VNRecognizeTextRequest { req, _ in
            let observations = req.results as? [VNRecognizedTextObservation] ?? []
            let joined = observations.compactMap { $0.topCandidates(1).first?.string }.joined(separator: "\n")
            if !joined.isEmpty {
                let res = joined.withCString { rustString(leaklens_scan_text($0)) }
                foundCount = Int32(max(0, extractInt(res, key: "\"finding_count\":")))
            }
        }
        request.recognitionLevel = .accurate
        try? VNImageRequestHandler(cgImage: cg, options: [:]).perform([request])
        return foundCount
    }

    private func runDeviceCheck() {
        let probe = [UInt8](repeating: 240, count: 160 * 64 * 3)
        let start = CFAbsoluteTimeGetCurrent()
        _ = probe.withUnsafeBufferPointer { buf in
            rustString(leaklens_scan_rgb(160, 64, buf.baseAddress, UInt(buf.count)))
        }
        let ms = Float((CFAbsoluteTimeGetCurrent() - start) * 1000.0)
        let report = UIDevice.current.model.withCString { mPtr in
            "iOS \(UIDevice.current.systemVersion)".withCString { oPtr in
                "arm64".withCString { aPtr in
                    kBuildVersion.withCString { bPtr in
                        rustString(leaklens_export_device_check_text(0, 0, 0, ms, ms, 0, mPtr, oPtr, aPtr, bPtr))
                    }
                }
            }
        }
        lastDeviceCheckReport = report
        shareText = report
    }

    private func extractInt(_ json: String, key: String) -> Int {
        guard let range = json.range(of: key) else { return 0 }
        let digits = json[range.upperBound...].prefix { $0.isNumber }
        return Int(digits) ?? 0
    }

    private func extractString(_ json: String, key: String) -> String? {
        guard let start = json.range(of: key)?.upperBound else { return nil }
        guard let end = json[start...].firstIndex(of: "\"") else { return nil }
        return String(json[start..<end])
    }

    private func extractRectsCsv(_ json: String) -> String {
        guard let data = json.data(using: .utf8),
              let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let rects = obj["rects"] as? [[String: Any]] else { return "" }
        return rects.compactMap { r in
            guard let x = r["x"] as? Double, let y = r["y"] as? Double,
                  let w = r["width"] as? Double, let h = r["height"] as? Double else { return nil }
            return "\(x),\(y),\(w),\(h)"
        }.joined(separator: ";")
    }
}

final class WebBridgeState: ObservableObject {
    weak var webView: WKWebView?

    func emitNativeEvent(name: String, json: [String: Any]) {
        guard let data = try? JSONSerialization.data(withJSONObject: json),
              let raw = String(data: data, encoding: .utf8),
              let quotedData = try? JSONSerialization.data(withJSONObject: [raw]),
              let quotedArr = String(data: quotedData, encoding: .utf8),
              quotedArr.count >= 2 else { return }
        let escaped = String(quotedArr.dropFirst().dropLast())
        DispatchQueue.main.async {
            self.webView?.evaluateJavaScript("window.LeakLens && window.LeakLens.onNativeEvent('\(name)', JSON.parse(\(escaped)));", completionHandler: nil)
        }
    }
}

struct DocumentPickerSheet: UIViewControllerRepresentable {
    let onPick: (URL?) -> Void
    func makeCoordinator() -> Coordinator { Coordinator(onPick: onPick) }
    func makeUIViewController(context: Context) -> UIDocumentPickerViewController {
        let picker = UIDocumentPickerViewController(forOpeningContentTypes: [.plainText, .json, .data])
        picker.allowsMultipleSelection = false
        picker.delegate = context.coordinator
        return picker
    }
    func updateUIViewController(_ uiViewController: UIDocumentPickerViewController, context: Context) {}
    final class Coordinator: NSObject, UIDocumentPickerDelegate {
        let onPick: (URL?) -> Void
        init(onPick: @escaping (URL?) -> Void) { self.onPick = onPick }
        func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
            onPick(urls.first)
        }
        func documentPickerWasCancelled(_ controller: UIDocumentPickerViewController) {
            onPick(nil)
        }
    }
}

struct PhotoPickerSheet: UIViewControllerRepresentable {
    let onPick: (UIImage?) -> Void
    func makeCoordinator() -> Coordinator { Coordinator(onPick: onPick) }
    func makeUIViewController(context: Context) -> PHPickerViewController {
        var config = PHPickerConfiguration()
        config.filter = .images
        config.selectionLimit = 1
        let picker = PHPickerViewController(configuration: config)
        picker.delegate = context.coordinator
        return picker
    }
    func updateUIViewController(_ uiViewController: PHPickerViewController, context: Context) {}
    final class Coordinator: NSObject, PHPickerViewControllerDelegate {
        let onPick: (UIImage?) -> Void
        init(onPick: @escaping (UIImage?) -> Void) { self.onPick = onPick }
        func picker(_ picker: PHPickerViewController, didFinishPicking results: [PHPickerResult]) {
            picker.dismiss(animated: true)
            guard let provider = results.first?.itemProvider,
                  provider.canLoadObject(ofClass: UIImage.self) else {
                onPick(nil); return
            }
            provider.loadObject(ofClass: UIImage.self) { obj, _ in
                DispatchQueue.main.async { self.onPick(obj as? UIImage) }
            }
        }
    }
}

struct LiveCameraSheet: View {
    let onCapture: (Int, Int, [UInt8]) -> Void
    let onClose: () -> Void
    @StateObject private var camera = InMemoryCameraController()

    var body: some View {
        ZStack {
            CameraPreviewView(session: camera.session).ignoresSafeArea()
            VStack {
                HStack {
                    Text(String(format: "%02d", camera.liveScore))
                        .font(.system(size: 40, weight: .bold, design: .monospaced))
                        .foregroundColor(Color(red: 1.0, green: 0.29, blue: 0.12))
                    Text("IN-MEMORY AVFOUNDATION · BEST-EFFORT")
                        .font(.system(size: 11, weight: .bold, design: .monospaced))
                        .foregroundColor(.white)
                    Spacer()
                }.padding()
                Spacer()
                HStack(spacing: 12) {
                    Button("CAPTURE & SEAL") {
                        if let frame = camera.latestFrame {
                            onCapture(frame.0, frame.1, frame.2)
                        }
                    }
                    .frame(maxWidth: .infinity, minHeight: 48)
                    .background(Color(red: 1.0, green: 0.29, blue: 0.12))
                    .foregroundColor(.black)
                    Button("CLOSE") { onClose() }
                        .frame(maxWidth: .infinity, minHeight: 48)
                        .background(Color.black.opacity(0.8))
                        .foregroundColor(.white)
                }.padding()
            }
        }
        .onAppear { camera.start() }
        .onDisappear { camera.stop() }
    }
}

final class InMemoryCameraController: NSObject, ObservableObject, AVCaptureVideoDataOutputSampleBufferDelegate {
    let session = AVCaptureSession()
    @Published var liveScore: Int = 0
    var latestFrame: (Int, Int, [UInt8])?
    private let queue = DispatchQueue(label: "com.leaklens.ocr")
    private var busy = false

    func start() {
        queue.async {
            if self.session.inputs.isEmpty,
               let device = AVCaptureDevice.default(for: .video),
               let input = try? AVCaptureDeviceInput(device: device),
               self.session.canAddInput(input) {
                self.session.sessionPreset = .vga640x480
                self.session.addInput(input)
                let output = AVCaptureVideoDataOutput()
                output.videoSettings = [kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA]
                output.alwaysDiscardsLateVideoFrames = true
                output.setSampleBufferDelegate(self, queue: self.queue)
                if self.session.canAddOutput(output) { self.session.addOutput(output) }
            }
            if !self.session.isRunning { self.session.startRunning() }
        }
    }

    func stop() {
        queue.async {
            if self.session.isRunning { self.session.stopRunning() }
            self.latestFrame = nil
        }
    }

    func captureOutput(_ output: AVCaptureOutput, didOutput sampleBuffer: CMSampleBuffer, from connection: AVCaptureConnection) {
        guard !busy, let pb = CMSampleBufferGetImageBuffer(sampleBuffer) else { return }
        busy = true
        defer { busy = false }
        CVPixelBufferLockBaseAddress(pb, .readOnly)
        defer { CVPixelBufferUnlockBaseAddress(pb, .readOnly) }
        guard let base = CVPixelBufferGetBaseAddress(pb) else { return }
        let w = CVPixelBufferGetWidth(pb) / 2
        let h = CVPixelBufferGetHeight(pb) / 2
        let strideBytes = CVPixelBufferGetBytesPerRow(pb)
        let ptr = base.assumingMemoryBound(to: UInt8.self)
        var rgb = [UInt8](repeating: 0, count: w * h * 3)
        var out = 0
        for y in 0..<h {
            let row = ptr + (y * 2) * strideBytes
            for x in 0..<w {
                let p = row + (x * 2) * 4
                rgb[out] = p[2]
                rgb[out + 1] = p[1]
                rgb[out + 2] = p[0]
                out += 3
            }
        }
        latestFrame = (w, h, rgb)
        let json = rgb.withUnsafeBufferPointer { buf in
            rustString(leaklens_scan_rgb(UInt32(w), UInt32(h), buf.baseAddress, UInt(buf.count)))
        }
        if let range = json.range(of: "\"score\":") {
            let digits = json[range.upperBound...].prefix { $0.isNumber }
            let sc = Int(digits) ?? 0
            DispatchQueue.main.async { self.liveScore = sc }
        }
    }
}

struct CameraPreviewView: UIViewRepresentable {
    let session: AVCaptureSession
    func makeUIView(context: Context) -> UIView {
        let view = UIView()
        let layer = AVCaptureVideoPreviewLayer(session: session)
        layer.videoGravity = .resizeAspectFill
        view.layer.addSublayer(layer)
        return view
    }
    func updateUIView(_ uiView: UIView, context: Context) {
        uiView.layer.sublayers?.first?.frame = uiView.bounds
    }
}

struct ActivitySheet: UIViewControllerRepresentable {
    let items: [Any]
    func makeUIViewController(context: Context) -> UIActivityViewController {
        UIActivityViewController(activityItems: items, applicationActivities: nil)
    }
    func updateUIViewController(_ uiViewController: UIActivityViewController, context: Context) {}
}

struct OfflineWebView: UIViewRepresentable {
    let html: String
    let bridge: WebBridgeState
    let onCommand: (String, [String: Any]) -> Void

    func makeCoordinator() -> Coordinator { Coordinator(onCommand: onCommand) }

    func makeUIView(context: Context) -> WKWebView {
        let config = WKWebViewConfiguration()
        config.defaultWebpagePreferences.allowsContentJavaScript = true
        config.websiteDataStore = .nonPersistent()
        config.userContentController.add(context.coordinator, name: "leaklens")
        let web = WKWebView(frame: .zero, configuration: config)
        web.isOpaque = true
        web.backgroundColor = UIColor(red: 0.055, green: 0.055, blue: 0.051, alpha: 1.0)
        web.navigationDelegate = context.coordinator
        bridge.webView = web
        // Load ONCE on creation — never reload for route or state changes.
        web.loadHTMLString(html, baseURL: Bundle.main.resourceURL)
        return web
    }

    func updateUIView(_ uiView: WKWebView, context: Context) {
        context.coordinator.onCommand = onCommand
        let insets = uiView.safeAreaInsets
        uiView.evaluateJavaScript(
            "window.LeakLens && window.LeakLens.applyInsets(\(insets.top),\(insets.right),\(insets.bottom),\(insets.left),0);",
            completionHandler: nil
        )
    }

    final class Coordinator: NSObject, WKNavigationDelegate, WKScriptMessageHandler {
        var onCommand: (String, [String: Any]) -> Void
        init(onCommand: @escaping (String, [String: Any]) -> Void) { self.onCommand = onCommand }

        func userContentController(_ userContentController: WKUserContentController, didReceive message: WKScriptMessage) {
            guard let dict = message.body as? [String: Any],
                  let cmd = dict["cmd"] as? String else { return }
            let payload = dict["payload"] as? [String: Any] ?? [:]
            DispatchQueue.main.async { self.onCommand(cmd, payload) }
        }

        func webView(
            _ webView: WKWebView,
            decidePolicyFor navigationAction: WKNavigationAction,
            decisionHandler: @escaping (WKNavigationActionPolicy) -> Void
        ) {
            guard let url = navigationAction.request.url, let scheme = url.scheme?.lowercased() else {
                decisionHandler(.allow)
                return
            }
            if scheme == "file" || scheme == "about" {
                decisionHandler(.allow)
            } else {
                decisionHandler(.cancel)
            }
        }
    }
}
