import SwiftUI
import UIKit
import WebKit

/// Thin iOS host shell wrapping the pure-Rust LeakLens engine and SQUINT renderer.
/// Zero ATS exceptions, zero JavaScript in WKWebView, all external navigation blocked.
/// All interactive controls use semantic `app://` links intercepted natively.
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

struct ContentView: View {
    @State private var route: String = "measure"
    @State private var theme: String = "daylight"
    @State private var score: UInt8 = 0
    @State private var findings: UInt = 0
    @State private var customHTML: String? = nil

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
    }

    private func handleAction(_ action: String) {
        switch action {
        case "toggle-theme":
            theme = (theme == "daylight") ? "night" : "daylight"
            customHTML = nil
        case "paste", "look", "diff":
            let text = UIPasteboard.general.string ?? ""
            if text.isEmpty {
                showPanel(
                    pillar: "measure", nav: "MEASURE", badge: "EMPTY",
                    headline: "Nothing to look at.",
                    body: "Copy text to your clipboard, then tap Paste again to scan locally.",
                    actions: "Paste again|app://action/paste;Back|app://route/measure"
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
            let info = rustString(leaklens_version())
            showPanel(
                pillar: "prove", nav: "PROVE", badge: "G1 DEFERRED",
                headline: "Offline check.",
                body: "Engine: \(info)\nATS exceptions: NONE\nGate G1: DEFERRED - unmeasured on device.",
                actions: "Back to Prove|app://route/prove;Measure|app://route/measure"
            )
        default:
            customHTML = nil
        }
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
