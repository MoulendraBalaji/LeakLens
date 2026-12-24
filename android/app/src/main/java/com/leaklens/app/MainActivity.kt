package com.leaklens.app

import android.app.Activity
import android.content.Intent
import android.graphics.Color
import android.os.Bundle
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Button
import android.widget.LinearLayout
import java.io.ByteArrayInputStream

/**
 * Thin Android host shell for the pure-Rust LeakLens engine and SQUINT renderer.
 * Zero INTERNET permission, zero JavaScript in WebView, zero secret storage.
 */
class MainActivity : Activity() {
    companion object {
        init {
            System.loadLibrary("leaklens_ffi")
            System.loadLibrary("leaklens_jni")
        }
    }

    private external fun nativeVersion(): String
    private external fun nativeRenderRoute(
        routeId: String,
        theme: String,
        score: Int,
        findingCount: Int,
        buildHash: String,
        sbomCount: Int,
        irisActive: Boolean,
        cssHref: String,
    ): String
    private external fun nativeScanText(input: String): String
    private external fun nativeRedactText(input: String): String

    private lateinit var webView: WebView
    private var currentRoute = "measure"
    private var currentTheme = "daylight"
    private var lastScore = 0
    private var lastFindings = 0

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        webView = WebView(this).apply {
            setBackgroundColor(Color.parseColor("#0E0E0D"))
            settings.apply {
                javaScriptEnabled = false
                domStorageEnabled = false
                databaseEnabled = false
                allowFileAccess = true
                allowContentAccess = false
                allowFileAccessFromFileURLs = false
                allowUniversalAccessFromFileURLs = false
            }
            webViewClient = object : WebViewClient() {
                override fun shouldInterceptRequest(
                    view: WebView?,
                    request: WebResourceRequest?,
                ): WebResourceResponse? {
                    val uri = request?.url ?: return blockedResponse()
                    val text = uri.toString()
                    if (text.startsWith("file:///android_asset/") || text.startsWith("about:")) {
                        return super.shouldInterceptRequest(view, request)
                    }
                    return blockedResponse()
                }

                override fun shouldOverrideUrlLoading(
                    view: WebView?,
                    request: WebResourceRequest?,
                ): Boolean {
                    return true
                }
            }
        }

        val navBar = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setBackgroundColor(Color.parseColor("#0E0E0D"))
            gravity = Gravity.CENTER
            setPadding(16, 12, 16, 12)
        }

        listOf(
            "MEASURE" to "measure",
            "SEAL" to "seal",
            "PROVE" to "prove",
            "THEME" to "toggle-theme",
        ).forEach { (label, target) ->
            val btn = Button(this).apply {
                text = label
                setTextColor(Color.parseColor("#F2EEE6"))
                setBackgroundColor(Color.parseColor("#2A2927"))
                setOnClickListener {
                    it.performHapticFeedback(HapticFeedbackConstants.CLOCK_TICK)
                    if (target == "toggle-theme") {
                        currentTheme = if (currentTheme == "daylight") "night" else "daylight"
                    } else {
                        currentRoute = target
                    }
                    render()
                }
            }
            val lp = LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply {
                setMargins(6, 0, 6, 0)
            }
            navBar.addView(btn, lp)
        }

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(Color.parseColor("#0E0E0D"))
            addView(webView, LinearLayout.LayoutParams(MATCH_PARENT, 0, 1f))
            addView(navBar, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        }
        setContentView(root)

        handleShareIntent(intent)
        render()
    }

    override fun onNewIntent(intent: Intent?) {
        super.onNewIntent(intent)
        handleShareIntent(intent)
        render()
    }

    private fun handleShareIntent(intent: Intent?) {
        if (intent?.action != Intent.ACTION_SEND) return
        if (intent.type?.startsWith("text/") != true) return
        val shared = intent.getStringExtra(Intent.EXTRA_TEXT) ?: return
        val summary = nativeScanText(shared)
        lastScore = extractInt(summary, "\"score\":")
        lastFindings = extractInt(summary, "\"finding_count\":")
        currentRoute = if (lastFindings > 0) "triage" else "measure"
    }

    private fun extractInt(json: String, key: String): Int {
        val start = json.indexOf(key)
        if (start < 0) return 0
        val after = json.substring(start + key.length)
        val digits = after.takeWhile { it.isDigit() }
        return digits.toIntOrNull() ?: 0
    }

    private fun render() {
        val html = nativeRenderRoute(
            routeId = currentRoute,
            theme = currentTheme,
            score = lastScore,
            findingCount = lastFindings,
            buildHash = "beta-android",
            sbomCount = 177,
            irisActive = false,
            cssHref = "styles/squint.css",
        )
        webView.loadDataWithBaseURL(
            "file:///android_asset/",
            html,
            "text/html",
            "utf-8",
            null,
        )
    }

    private fun blockedResponse(): WebResourceResponse =
        WebResourceResponse("text/plain", "utf-8", 403, "Offline", emptyMap(), ByteArrayInputStream(ByteArray(0)))
}
