import SwiftUI
import UIKit
import WebKit

/// Minimal iOS host shell wrapping the pure-Rust LeakLens engine and SQUINT renderer.
/// Zero ATS exceptions, zero JavaScript in WKWebView, all external navigation blocked.
@main
struct LeakLensApp: App {
    var body: some Scene {
        WindowGroup {
            ContentView()
                .background(Color(red: 0.055, green: 0.055, blue: 0.051))
                .ignoresSafeArea(edges: .bottom)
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

    private var renderedHTML: String {
        route.withCString { rPtr in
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
        VStack(spacing: 0) {
            OfflineWebView(html: renderedHTML)
            HStack(spacing: 8) {
                navButton("MEASURE", target: "measure")
                navButton("SEAL", target: "seal")
                navButton("PROVE", target: "prove")
                Button("THEME") {
                    UIImpactFeedbackGenerator(style: .light).impactOccurred()
                    theme = (theme == "daylight") ? "night" : "daylight"
                }
                .frame(maxWidth: .infinity, minHeight: 48)
                .background(Color(red: 0.165, green: 0.161, blue: 0.153))
                .foregroundColor(Color(red: 0.949, green: 0.933, blue: 0.902))
                .font(.system(size: 12, weight: .bold, design: .monospaced))
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 8)
            .background(Color(red: 0.055, green: 0.055, blue: 0.051))
        }
    }

    private func navButton(_ label: String, target: String) -> some View {
        Button(label) {
            UIImpactFeedbackGenerator(style: .light).impactOccurred()
            route = target
        }
        .frame(maxWidth: .infinity, minHeight: 48)
        .background(Color(red: 0.165, green: 0.161, blue: 0.153))
        .foregroundColor(Color(red: 0.949, green: 0.933, blue: 0.902))
        .font(.system(size: 12, weight: .bold, design: .monospaced))
    }
}

struct OfflineWebView: UIViewRepresentable {
    let html: String

    func makeCoordinator() -> Coordinator { Coordinator() }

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
        uiView.loadHTMLString(html, baseURL: Bundle.main.resourceURL)
    }

    final class Coordinator: NSObject, WKNavigationDelegate {
        func webView(
            _ webView: WKWebView,
            decidePolicyFor navigationAction: WKNavigationAction,
            decisionHandler: @escaping (WKNavigationActionPolicy) -> Void
        ) {
            guard let scheme = navigationAction.request.url?.scheme?.lowercased() else {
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
