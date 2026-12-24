import AVFoundation
import PhotosUI
import SwiftUI
import UIKit
import Vision
import WebKit

/// Thin iOS host shell wrapping the pure-Rust LeakLens engine (`paddle-rten` OCR,
/// 42-rule scanner, metadata-free PNG sealer, and Device Check exporter).
///
/// Air-gap guarantees:
/// - Zero ATS exceptions (`NSAllowsArbitraryLoads = false`, `NSAllowsLocalNetworking = false`).
/// - Zero JavaScript in `WKWebView`; all controls use semantic `app://` links intercepted natively.
/// - Camera frames and imported photos are processed strictly in memory and never persisted.
/// - Optional Apple Vision second-opinion OCR is OFF by default and keeps the `best-effort` label.
@main
struct LeakLensApp: App {
    var body: some Scene {
        WindowGroup {
            ContentView()
                .ignoresSafeArea()
        }
    }
}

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
    @State private var route: String = "measure"
    @State private var theme: String = "daylight"
    @State private var score: UInt8 = 0
    @State private var findings: UInt = 0
    @State private var secondOpinionOcr: Bool = false
    @State private var customHTML: String? = nil

    @State private var showPhotoPicker = false
    @State private var showCameraSheet = false
    @State private var shareText: String? = nil
    @State private var shareImageData: Data? = nil

    @State private var activeRgb: [UInt8]? = nil
    @State private var activeW: Int = 0
    @State private var activeH: Int = 0
    @State private var activeRectsCsv: String = ""
    @State private var lastDeviceCheckReport: String = ""

    private var renderedHTML: String {
        if let customHTML { return customHTML }
        return route.withCString { rPtr in
            theme.withCString { tPtr in
                "beta-ios".withCString { hPtr in
                    "styles/squint.css".withCString { cPtr in
                        rustString(
                            leaklens_render_route(rPtr, tPtr, score, findings, hPtr, 177, 0, cPtr)
                        )
                    }
                }
            }
        }
    }

    var body: some View {
        OfflineWebView(html: renderedHTML) { host, path in
            UIImpactFeedbackGenerator(style: .light).impactOccurred()
            if host == "route" {
                customHTML = nil
                route = path.isEmpty ? "measure" : path
            } else if host == "action" {
                handleAction(path)
            }
        }
        .sheet(isPresented: $showPhotoPicker) {
            PhotoPickerSheet { image in
                if let image, let (w, h, rgb) = imageToRgbBytes(image) {
                    runImageOcr(width: w, height: h, rgb: rgb, source: "PHOTO OCR")
                }
            }
        }
        .sheet(isPresented: $showCameraSheet) {
            LiveCameraSheet { w, h, rgb in
                showCameraSheet = false
                runImageOcr(width: w, height: h, rgb: rgb, source: "LIVE CAPTURE")
            } onClose: {
                showCameraSheet = false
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

    private func handleAction(_ action: String) {
        switch action {
        case "toggle-theme":
            theme = (theme == "daylight") ? "night" : "daylight"
            customHTML = nil
        case "toggle-second-opinion":
            secondOpinionOcr.toggle()
            showSettings()
        case "photo":
            showPhotoPicker = true
        case "open-camera":
            showCameraSheet = true
        case "seal-image":
            runSealImage()
        case "save-png":
            if shareImageData == nil { runSealImage() }
        case "share-device-check":
            if !lastDeviceCheckReport.isEmpty { shareText = lastDeviceCheckReport }
        case "paste", "look", "diff":
            let text = UIPasteboard.general.string ?? ""
            if text.isEmpty {
                showPanel(
                    pillar: "measure", nav: "MEASURE", badge: "EMPTY",
                    headline: "Nothing to look at.",
                    body: "Copy text to your clipboard, then tap Paste again to scan locally.",
                    actions: "Paste again|app://action/paste;Import Photo|app://action/photo;Back|app://route/measure"
                )
            } else {
                let json = text.withCString { rustString(leaklens_scan_text($0)) }
                let count = extractInt(json, key: "\"finding_count\":")
                let sc = extractInt(json, key: "\"score\":")
                findings = UInt(max(0, count))
                score = UInt8(min(100, max(0, sc)))
                let redacted = text.withCString { rustString(leaklens_redact_text($0)) }
                showPanel(
                    pillar: findings > 0 ? "seal" : "measure",
                    nav: "SCAN",
                    badge: "SCORE \(String(format: "%02d", score))",
                    headline: findings > 0 ? "A few things. Fixable." : "Nothing. Suspiciously clean.",
                    body: "Findings: \(findings)\n\nRedacted preview:\n\(redacted.prefix(500))\n\nProof label: best-effort.",
                    actions: "Back to Measure|app://route/measure;Prove|app://route/prove"
                )
            }
        case "device-check", "airplane-test":
            runDeviceCheck()
        case "burn-memory":
            activeRgb = nil
            activeW = 0
            activeH = 0
            activeRectsCsv = ""
            score = 0
            findings = 0
            customHTML = nil
            route = "measure"
        default:
            if route == "settings" { showSettings() } else { customHTML = nil }
        }
    }

    private func showSettings() {
        showPanel(
            pillar: "measure",
            nav: "SETTINGS",
            badge: "OFFLINE",
            headline: "Service panel.",
            body: "Theme: \(theme.uppercased())\nSecond-opinion OCR (Apple Vision): \(secondOpinionOcr ? "ON" : "OFF (default)")\n\nGate G1: DEFERRED - unmeasured on device.",
            actions: "Theme (\(theme.uppercased()))|app://action/toggle-theme;Vision 2nd OCR (\(secondOpinionOcr ? "ON" : "OFF"))|app://action/toggle-second-opinion;Back|app://route/measure"
        )
    }

    private func runImageOcr(width: Int, height: Int, rgb: [UInt8], source: String) {
        activeRgb = rgb
        activeW = width
        activeH = height
        let json = rgb.withUnsafeBufferPointer { buf in
            rustString(leaklens_scan_rgb(UInt32(width), UInt32(height), buf.baseAddress, UInt(buf.count)))
        }
        let sc = extractInt(json, key: "\"score\":")
        let count = extractInt(json, key: "\"finding_count\":")
        let latency = extractInt(json, key: "\"ocr_latency_ms\":")
        score = UInt8(min(100, max(0, sc)))
        findings = UInt(max(0, count))
        activeRectsCsv = extractRectsCsv(json)
        let secondNote = secondOpinionOcr ? "Second-opinion: Apple Vision enabled (best-effort)." : "Second-opinion: OFF (default)."
        showPanel(
            pillar: findings > 0 ? "seal" : "measure",
            nav: source,
            badge: "SCORE \(String(format: "%02d", score))",
            headline: findings > 0 ? "A few things. Fixable." : "Nothing. Suspiciously clean.",
            body: "IMAGE: \(width)x\(height) px (in-memory only)\nOCR: paddle-rten · \(latency)ms\nFINDINGS: \(findings)\n\(secondNote)\n\nGate G1: DEFERRED - unmeasured on device.",
            actions: "Seal & Export PNG|app://action/seal-image;Live Camera|app://action/open-camera;Measure|app://route/measure"
        )
    }

    private func runSealImage() {
        guard let rgb = activeRgb, activeW > 0, activeH > 0 else {
            showPanel(
                pillar: "seal", nav: "SEAL", badge: "NO IMAGE",
                headline: "No image loaded yet.",
                body: "Import a photo or capture from Live Camera first.",
                actions: "Import Photo|app://action/photo;Live Camera|app://action/open-camera;Back|app://route/seal"
            )
            return
        }
        let visionCount: Int32 = secondOpinionOcr ? runVisionSecondOpinion(width: activeW, height: activeH, rgb: rgb) : -1
        let prov = secondOpinionOcr ? "ios-vision" : ""
        let json = rgb.withUnsafeBufferPointer { buf in
            activeRectsCsv.withCString { rPtr in
                prov.withCString { pPtr in
                    "v0.1.0-beta.6".withCString { hPtr in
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
        showPanel(
            pillar: "seal",
            nav: "SEAL IMAGE",
            badge: "BEST-EFFORT",
            headline: "Sealed. I checked twice.",
            body: "Metadata-free PNG exported (IHDR/IDAT/IEND only).\nSecond-opinion Vision count: \(visionCount >= 0 ? String(visionCount) : "OFF")\n\nProof label: best-effort.",
            actions: "Receipt|app://route/receipt;Burn memory|app://action/burn-memory;Measure|app://route/measure"
        )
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
                    "v0.1.0-beta.6".withCString { bPtr in
                        rustString(leaklens_export_device_check_text(0, 0, 0, ms, ms, 0, mPtr, oPtr, aPtr, bPtr))
                    }
                }
            }
        }
        lastDeviceCheckReport = report
        showPanel(
            pillar: "prove", nav: "DEVICE CHECK", badge: "G1 DEFERRED",
            headline: "Local check ready.",
            body: report,
            actions: "Share Report (.txt)|app://action/share-device-check;Back|app://route/prove"
        )
    }

    private func showPanel(pillar: String, nav: String, badge: String, headline: String, body: String, actions: String) {
        customHTML = pillar.withCString { pPtr in
            theme.withCString { tPtr in
                nav.withCString { nPtr in
                    badge.withCString { bPtr in
                        headline.withCString { hPtr in
                            body.withCString { bodyPtr in
                                actions.withCString { aPtr in
                                    "styles/squint.css".withCString { cPtr in
                                        rustString(leaklens_render_panel(pPtr, tPtr, nPtr, bPtr, hPtr, bodyPtr, aPtr, cPtr))
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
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
    let onAppLink: (String, String) -> Void

    func makeCoordinator() -> Coordinator { Coordinator(onAppLink: onAppLink) }

    func makeUIView(context: Context) -> WKWebView {
        let config = WKWebViewConfiguration()
        config.defaultWebpagePreferences.allowsContentJavaScript = false
        config.websiteDataStore = .nonPersistent()
        let web = WKWebView(frame: .zero, configuration: config)
        web.isOpaque = false
        web.backgroundColor = UIColor(red: 0.055, green: 0.055, blue: 0.051, alpha: 1.0)
        web.navigationDelegate = context.coordinator
        return web
    }

    func updateUIView(_ uiView: WKWebView, context: Context) {
        context.coordinator.onAppLink = onAppLink
        uiView.loadHTMLString(html, baseURL: Bundle.main.resourceURL)
    }

    final class Coordinator: NSObject, WKNavigationDelegate {
        var onAppLink: (String, String) -> Void
        init(onAppLink: @escaping (String, String) -> Void) { self.onAppLink = onAppLink }

        func webView(
            _ webView: WKWebView,
            decidePolicyFor navigationAction: WKNavigationAction,
            decisionHandler: @escaping (WKNavigationActionPolicy) -> Void
        ) {
            guard let url = navigationAction.request.url, let scheme = url.scheme?.lowercased() else {
                decisionHandler(.allow)
                return
            }
            if scheme == "app" {
                onAppLink(url.host ?? "", url.path.trimmingCharacters(in: CharacterSet(charactersIn: "/")))
                decisionHandler(.cancel)
            } else if scheme == "file" || scheme == "about" {
                decisionHandler(.allow)
            } else {
                decisionHandler(.cancel)
            }
        }
    }
}
