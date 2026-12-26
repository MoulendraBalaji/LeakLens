package com.leaklens.app

import android.Manifest
import android.animation.ArgbEvaluator
import android.animation.ValueAnimator
import android.content.ClipData
import android.content.ClipDescription
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.PersistableBundle
import android.provider.MediaStore
import android.provider.Settings
import android.util.Base64
import android.view.HapticFeedbackConstants
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.webkit.JavascriptInterface
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.ScrollView
import android.widget.TextView
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import org.json.JSONObject
import java.io.ByteArrayInputStream
import java.security.MessageDigest
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.TimeZone

/**
 * Thin Android host shell for Stage 13 (ADR-0015, Path B).
 *
 * - Loads `https://leaklens.local/` ONCE on cold start; all state transitions
 *   patch the DOM in place via the audited local `assets/js/app.js` runtime.
 * - Zero INTERNET / ACCESS_NETWORK_STATE permission; blocks all non-local URLs.
 * - Uses Activity Result APIs (no startActivityForResult), deliberate edge-to-edge
 *   WindowInsets forwarding to CSS custom properties, disabled WebView force-dark,
 *   System theme + System animation preference defaults, and explicit-tap clipboard
 *   reads only (sensitive copy + 60s auto-clear).
 */
class MainActivity : ComponentActivity() {
    companion object {
        private const val VIRTUAL_HOST = "leaklens.local"
        private const val MAX_SCAN_BYTES = 1024 * 1024 // 1 MB paste/file cap
        private const val MAX_IMAGE_SIDE = 1024
        private const val PREFS_NAME = "leaklens_prefs"
        private const val CLIP_CLEAR_MS = 60_000L
        private var nativeLoadError: String? = null

        init {
            try {
                System.loadLibrary("leaklens_jni")
            } catch (t: Throwable) {
                nativeLoadError = "${t.javaClass.simpleName}: ${t.message ?: "unknown error"}"
            }
        }
    }

    private external fun nativeVersion(): ByteArray
    private external fun nativeRenderRoute(
        routeId: ByteArray,
        theme: ByteArray,
        score: Int,
        findingCount: Int,
        buildHash: ByteArray,
        sbomCount: Int,
        irisActive: Boolean,
        cssHref: ByteArray,
    ): ByteArray
    private external fun nativeRenderPanel(
        pillar: ByteArray,
        theme: ByteArray,
        navLabel: ByteArray,
        badge: ByteArray,
        headline: ByteArray,
        bodyText: ByteArray,
        actionsPipe: ByteArray,
        cssHref: ByteArray,
    ): ByteArray
    private external fun nativeScanText(input: ByteArray): ByteArray
    private external fun nativeRedactText(input: ByteArray): ByteArray
    private external fun nativeScanRgb(width: Int, height: Int, rgbBytes: ByteArray): ByteArray
    private external fun nativeSealRgb(
        width: Int,
        height: Int,
        rgbBytes: ByteArray,
        rectsCsv: ByteArray,
        secondOpinionFindings: Int,
        secondOpinionProvider: ByteArray,
        buildHash: ByteArray,
        timestampUtc: ByteArray,
    ): ByteArray
    private external fun nativeExportDeviceCheckText(
        previewFpsP50: Float,
        previewFpsP95: Float,
        jankPct: Float,
        ocrP50Ms: Float,
        ocrP95Ms: Float,
        thermalCollapse: Boolean,
        deviceModel: ByteArray,
        osVersion: ByteArray,
        abi: ByteArray,
        buildHash: ByteArray,
    ): ByteArray

    private var webView: WebView? = null
    private var rootContainer: android.widget.FrameLayout? = null
    private val mainHandler = Handler(Looper.getMainLooper())
    private var clipClearRunnable: Runnable? = null

    private var themePreference = "system" // system | daylight | night
    private var reducedMotionOverride: Boolean? = null
    private var localSound = false
    private var piiPack = false
    private var maskedHistory = false
    private var secondOpinionOcr = false
    private var actionsAsList = false
    private var dialEdge = "right"

    private var activeRgb: ByteArray? = null
    private var activeRgbW = 0
    private var activeRgbH = 0
    private var activeRectsCsv = ""
    private var lastSealedPng: ByteArray? = null
    private var lastDeviceCheckReport = ""
    private var lastScore = 0
    private var lastFindingsCount = 0
    private var currentPillar = "measure"
    private var currentBarColor = Color.parseColor("#FF4B1F")
    private var colorAnimator: ValueAnimator? = null

    // --- Activity Result APIs (zero startActivityForResult) ---

    private val cameraPermLauncher = registerForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { granted ->
        if (granted) {
            launchLiveCameraOrSystemFallback()
        } else {
            val permanent = !shouldShowRequestPermissionRationale(Manifest.permission.CAMERA)
            emitEvent(
                "permissionResult",
                JSONObject()
                    .put("permission", "camera")
                    .put("status", if (permanent) "PermanentlyDenied" else "PermissionDenied")
                    .put("message", "No camera, no eyes. Your call."),
            )
        }
    }

    private val liveCameraLauncher = registerForActivityResult(
        ActivityResultContracts.StartActivityForResult(),
    ) { res ->
        val rgb = LiveCameraActivity.capturedRgb
        val w = LiveCameraActivity.capturedWidth
        val h = LiveCameraActivity.capturedHeight
        LiveCameraActivity.capturedRgb = null
        if (res.resultCode == RESULT_OK && rgb != null && w > 0 && h > 0) {
            runImageOcrAsync(w, h, rgb, "LIVE CAPTURE")
        } else {
            emitEvent("nativeResult", JSONObject().put("kind", "camera").put("status", "Cancelled"))
        }
    }

    private val systemCameraLauncher = registerForActivityResult(
        ActivityResultContracts.StartActivityForResult(),
    ) { res ->
        if (res.resultCode != RESULT_OK) {
            emitEvent("nativeResult", JSONObject().put("kind", "camera").put("status", "Cancelled"))
            return@registerForActivityResult
        }
        @Suppress("DEPRECATION")
        val bmp = res.data?.extras?.get("data") as? Bitmap
        if (bmp == null) {
            emitEvent("nativeResult", JSONObject().put("kind", "camera").put("status", "Failed").put("reason", "No frame returned"))
            return@registerForActivityResult
        }
        val triple = bitmapToRgb(bmp)
        bmp.recycle()
        runImageOcrAsync(triple.first, triple.second, triple.third, "CAMERA PHOTO")
    }

    private val galleryLauncher = registerForActivityResult(
        ActivityResultContracts.StartActivityForResult(),
    ) { res ->
        val uri = res.data?.data
        if (res.resultCode != RESULT_OK || uri == null) {
            emitEvent("nativeResult", JSONObject().put("kind", "gallery").put("status", "Cancelled"))
            return@registerForActivityResult
        }
        Thread {
            try {
                val rgb = decodeImageToRgbInMemory(uri)
                if (rgb == null) {
                    emitEvent("nativeResult", JSONObject().put("kind", "gallery").put("status", "Failed").put("reason", "Unreadable image"))
                } else {
                    runImageOcrAsync(rgb.first, rgb.second, rgb.third, "GALLERY OCR")
                }
            } catch (t: Throwable) {
                emitEvent("nativeResult", JSONObject().put("kind", "gallery").put("status", "Failed").put("reason", t.javaClass.simpleName))
            }
        }.start()
    }

    private val fileLauncher = registerForActivityResult(
        ActivityResultContracts.StartActivityForResult(),
    ) { res ->
        val uri = res.data?.data
        if (res.resultCode != RESULT_OK || uri == null) {
            emitEvent("nativeResult", JSONObject().put("kind", "file").put("status", "Cancelled"))
            return@registerForActivityResult
        }
        Thread {
            try {
                val bytes = contentResolver.openInputStream(uri)?.use { stream ->
                    val buf = ByteArray(MAX_SCAN_BYTES)
                    var total = 0
                    while (total < MAX_SCAN_BYTES) {
                        val read = stream.read(buf, total, MAX_SCAN_BYTES - total)
                        if (read <= 0) break
                        total += read
                    }
                    buf.copyOf(total)
                } ?: ByteArray(0)
                val text = bytes.decodeToString()
                val scanJson = nativeScanText(text.encodeToByteArray()).decodeToString()
                val payload = JSONObject()
                    .put("kind", "file")
                    .put("status", "Picked")
                    .put("text", text)
                    .put("scan", JSONObject(scanJson))
                emitEvent("nativeResult", payload)
            } catch (t: Throwable) {
                emitEvent("nativeResult", JSONObject().put("kind", "file").put("status", "Failed").put("reason", t.javaClass.simpleName))
            }
        }.start()
    }

    private val savePngLauncher = registerForActivityResult(
        ActivityResultContracts.StartActivityForResult(),
    ) { res ->
        val uri = res.data?.data
        val png = lastSealedPng
        if (res.resultCode != RESULT_OK || uri == null || png == null) {
            emitEvent("nativeResult", JSONObject().put("kind", "savePng").put("status", "Cancelled"))
            return@registerForActivityResult
        }
        try {
            contentResolver.openOutputStream(uri)?.use { it.write(png) }
            emitEvent("nativeResult", JSONObject().put("kind", "savePng").put("status", "Saved"))
        } catch (t: Throwable) {
            emitEvent("nativeResult", JSONObject().put("kind", "savePng").put("status", "Failed").put("reason", t.javaClass.simpleName))
        }
    }

    private val saveReportLauncher = registerForActivityResult(
        ActivityResultContracts.StartActivityForResult(),
    ) { res ->
        val uri = res.data?.data
        if (res.resultCode != RESULT_OK || uri == null) {
            emitEvent("nativeResult", JSONObject().put("kind", "saveReport").put("status", "Cancelled"))
            return@registerForActivityResult
        }
        try {
            contentResolver.openOutputStream(uri)?.use { it.write(lastDeviceCheckReport.encodeToByteArray()) }
            emitEvent("nativeResult", JSONObject().put("kind", "saveReport").put("status", "Saved"))
        } catch (t: Throwable) {
            emitEvent("nativeResult", JSONObject().put("kind", "saveReport").put("status", "Failed").put("reason", t.javaClass.simpleName))
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val loadErr = nativeLoadError
        if (loadErr != null) {
            showOfflineError("Native engine failed to load.\n\n$loadErr")
            return
        }

        val prefs = getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        themePreference = prefs.getString("theme_pref", "system") ?: "system"
        reducedMotionOverride = if (prefs.contains("reduced_motion_override")) {
            prefs.getBoolean("reduced_motion_override", false)
        } else {
            null
        }
        localSound = prefs.getBoolean("local_sound", false)
        piiPack = prefs.getBoolean("pii_pack", false)
        maskedHistory = prefs.getBoolean("masked_history", false)
        secondOpinionOcr = prefs.getBoolean("second_opinion_ocr", false)
        actionsAsList = prefs.getBoolean("actions_as_list", false)
        dialEdge = prefs.getString("dial_edge", "right") ?: "right"

        // Immersive system bars merged with the active app theme color (transparent bars +
        // native FrameLayout padding matching real OS insets so content never clips under
        // the status bar, notch, punch-hole, gesture bar, or keyboard).
        val initialBg = resolveFieldColor(currentPillar)
        currentBarColor = initialBg
        WindowCompat.setDecorFitsSystemWindows(window, false)
        @Suppress("DEPRECATION")
        window.statusBarColor = Color.TRANSPARENT
        @Suppress("DEPRECATION")
        window.navigationBarColor = Color.TRANSPARENT
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            window.isNavigationBarContrastEnforced = false
            window.isStatusBarContrastEnforced = false
        }
        window.decorView.setBackgroundColor(initialBg)

        val container = android.widget.FrameLayout(this).apply {
            setBackgroundColor(initialBg)
            layoutParams = android.view.ViewGroup.LayoutParams(MATCH_PARENT, MATCH_PARENT)
            fitsSystemWindows = false
            // Immediate pre-inset status-bar fallback so frame 0 is never clipped under the notch.
            val fallbackTop = getResourceDimenPx("status_bar_height")
            val fallbackBottom = getResourceDimenPx("navigation_bar_height")
            setPadding(0, fallbackTop, 0, fallbackBottom)
        }
        rootContainer = container

        val view = WebView(this).apply {
            setBackgroundColor(initialBg)
            overScrollMode = View.OVER_SCROLL_NEVER
            settings.apply {
                javaScriptEnabled = true // Strictly local audited assets/js/app.js only (ADR-0015).
                domStorageEnabled = false
                databaseEnabled = false
                allowFileAccess = false
                allowContentAccess = false
                cacheMode = WebSettings.LOAD_NO_CACHE
                setSupportZoom(false)
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                    isAlgorithmicDarkeningAllowed = false
                } else if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                    @Suppress("DEPRECATION")
                    forceDark = WebSettings.FORCE_DARK_OFF
                }
            }
            addJavascriptInterface(NativeBridge(), "LeakLensNative")
            webViewClient = object : WebViewClient() {
                override fun shouldInterceptRequest(
                    view: WebView?,
                    request: WebResourceRequest?,
                ): WebResourceResponse = serveLocalAsset(request)

                override fun shouldOverrideUrlLoading(
                    view: WebView?,
                    request: WebResourceRequest?,
                ): Boolean = request?.url?.host != VIRTUAL_HOST

                override fun onPageFinished(view: WebView?, url: String?) {
                    super.onPageFinished(view, url)
                    pushZeroCssInsets()
                    rootContainer?.let { ViewCompat.requestApplyInsets(it) }
                }
            }
        }
        webView = view
        container.addView(view, android.widget.FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        setContentView(container)

        ViewCompat.setOnApplyWindowInsetsListener(container) { v, insets ->
            val bars = insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout(),
            )
            val ime = insets.getInsets(WindowInsetsCompat.Type.ime())
            val topPx = if (bars.top > 0) bars.top else getResourceDimenPx("status_bar_height")
            val bottomPx = maxOf(bars.bottom, ime.bottom)
            v.setPadding(bars.left, topPx, bars.right, bottomPx)
            pushZeroCssInsets()
            insets
        }
        ViewCompat.requestApplyInsets(container)

        onBackPressedDispatcher.addCallback(
            this,
            object : OnBackPressedCallback(true) {
                override fun handleOnBackPressed() {
                    val wv = webView ?: run { finish(); return }
                    wv.evaluateJavascript("window.LeakLens ? window.LeakLens.handleBack() : false") { result ->
                        if (result != "true") {
                            isEnabled = false
                            onBackPressedDispatcher.onBackPressed()
                            isEnabled = true
                        }
                    }
                }
            },
        )

        applySystemBarAppearance(currentPillar)
        // Load ONCE on cold start — never reload for route/state changes!
        view.loadUrl("https://$VIRTUAL_HOST/")
        handleShareIntent(intent)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        handleShareIntent(intent)
    }

    override fun onDestroy() {
        colorAnimator?.cancel()
        clipClearRunnable?.let { mainHandler.removeCallbacks(it) }
        activeRgb = null
        lastSealedPng = null
        super.onDestroy()
    }

    private fun handleShareIntent(intent: Intent?) {
        if (intent?.action != Intent.ACTION_SEND) return
        if (intent.type?.startsWith("text/") != true) return
        val shared = intent.getStringExtra(Intent.EXTRA_TEXT) ?: return
        val scanJson = nativeScanText(shared.encodeToByteArray()).decodeToString()
        val rawScan = try {
            JSONObject(scanJson)
        } catch (_: Throwable) {
            JSONObject()
        }
        emitEvent(
            "nativeResult",
            JSONObject()
                .put("kind", "share")
                .put("status", "Picked")
                .put("text", shared.take(MAX_SCAN_BYTES))
                .put("scan", rawScan),
        )
    }

    private fun resolvedTheme(): String = when (themePreference) {
        "daylight" -> "daylight"
        "night" -> "night"
        else -> {
            val mask = resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK
            if (mask == Configuration.UI_MODE_NIGHT_YES) "night" else "daylight"
        }
    }

    private fun systemReducedMotion(): Boolean {
        val scale = try {
            Settings.Global.getFloat(contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        } catch (_: Throwable) {
            1f
        }
        return scale == 0f
    }

    private fun effectiveReducedMotion(): Boolean = reducedMotionOverride ?: systemReducedMotion()

    private fun resolveFieldColor(pillar: String): Int {
        val hex = if (resolvedTheme() == "night") {
            "#0E0E0D"
        } else {
            when (pillar) {
                "seal" -> "#1F3BFF"
                "prove" -> "#BFF3D2"
                else -> "#FF4B1F"
            }
        }
        return Color.parseColor(hex)
    }

    private fun getResourceDimenPx(name: String): Int {
        val id = resources.getIdentifier(name, "dimen", "android")
        return if (id > 0) resources.getDimensionPixelSize(id) else 0
    }

    private fun applySystemBarAppearance(pillar: String) {
        currentPillar = pillar
        val targetColor = resolveFieldColor(pillar)
        val lightBars = resolvedTheme() != "night" && pillar != "seal"
        colorAnimator?.cancel()
        if (targetColor != currentBarColor && !effectiveReducedMotion()) {
            val from = currentBarColor
            colorAnimator = ValueAnimator.ofObject(ArgbEvaluator(), from, targetColor).apply {
                duration = 220L
                addUpdateListener { anim ->
                    val c = anim.animatedValue as Int
                    currentBarColor = c
                    window.decorView.setBackgroundColor(c)
                    rootContainer?.setBackgroundColor(c)
                }
                start()
            }
        } else {
            currentBarColor = targetColor
            window.decorView.setBackgroundColor(targetColor)
            rootContainer?.setBackgroundColor(targetColor)
        }
        webView?.setBackgroundColor(targetColor)
        WindowInsetsControllerCompat(window, window.decorView).apply {
            isAppearanceLightStatusBars = lightBars
            isAppearanceLightNavigationBars = lightBars
        }
    }

    private fun serveLocalAsset(request: WebResourceRequest?): WebResourceResponse {
        val uri = request?.url ?: return blockedResponse()
        if (uri.scheme != "https" || uri.host != VIRTUAL_HOST) {
            return blockedResponse()
        }
        val path = uri.path ?: "/"
        return when {
            path == "/" || path == "/index.html" -> {
                val html = buildBootstrapHtml()
                WebResourceResponse(
                    "text/html",
                    "utf-8",
                    200,
                    "OK",
                    mapOf("Cache-Control" to "no-store"),
                    ByteArrayInputStream(html.encodeToByteArray()),
                )
            }
            path == "/styles/squint.css" -> assetResponse("styles/squint.css", "text/css")
            path == "/js/app.js" -> assetResponse("js/app.js", "application/javascript")
            path.startsWith("/fonts/squint/") && path.endsWith(".ttf") && !path.contains("..") ->
                assetResponse(path.removePrefix("/"), "font/ttf")
            path == "/favicon.ico" ->
                WebResourceResponse("image/x-icon", null, 204, "No Content", emptyMap(), ByteArrayInputStream(ByteArray(0)))
            else -> blockedResponse()
        }
    }

    private fun pushZeroCssInsets() {
        // Insets are enforced natively on rootContainer so CSS never double-pads.
        val js = "window.__LL_INSETS=[0,0,0,0,0];" +
            "window.LeakLens && window.LeakLens.applyInsets(0,0,0,0,0);"
        mainHandler.post { webView?.evaluateJavascript(js, null) }
    }

    private fun buildBootstrapHtml(): String {
        val theme = resolvedTheme()
        val rm = effectiveReducedMotion()
        val bg = if (theme == "night") "#0E0E0D" else "#FF4B1F"
        return """<!doctype html>
<html lang="en" style="color-scheme:${if (theme == "night") "dark" else "light"};background:$bg;--safe-top:0px;--safe-right:0px;--safe-bottom:0px;--safe-left:0px;--ime:0px">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src 'self' data:;">
<title>LeakLens</title>
<link rel="stylesheet" href="styles/squint.css">
</head>
<body data-theme="$theme" data-pillar="measure" data-route="measure" data-reduced-motion="$rm">
<div id="iris-layer" class="iris-wipe" aria-hidden="true"></div>
<main id="app-root" class="app-shell" aria-live="polite"></main>
<div id="dial-root"></div>
<div id="sheet-root"></div>
<div id="boot-root"></div>
<div id="toast-root" aria-live="polite"></div>
<script src="js/app.js" defer></script>
</body>
</html>"""
    }

    private fun assetResponse(assetPath: String, mime: String): WebResourceResponse = try {
        WebResourceResponse(mime, "utf-8", 200, "OK", emptyMap(), assets.open(assetPath))
    } catch (_: Throwable) {
        blockedResponse()
    }

    private fun blockedResponse(): WebResourceResponse =
        WebResourceResponse("text/plain", "utf-8", 403, "Offline", emptyMap(), ByteArrayInputStream(ByteArray(0)))

    private fun emitEvent(name: String, payload: JSONObject) {
        val escaped = JSONObject.quote(payload.toString())
        mainHandler.post {
            webView?.evaluateJavascript("window.LeakLens && window.LeakLens.onNativeEvent('$name', JSON.parse($escaped));", null)
        }
    }

    private fun launchLiveCameraOrSystemFallback() {
        try {
            liveCameraLauncher.launch(Intent(this, LiveCameraActivity::class.java))
        } catch (_: Throwable) {
            try {
                systemCameraLauncher.launch(Intent(MediaStore.ACTION_IMAGE_CAPTURE))
            } catch (t: Throwable) {
                emitEvent("nativeResult", JSONObject().put("kind", "camera").put("status", "Failed").put("reason", t.javaClass.simpleName))
            }
        }
    }

    private fun bitmapToRgb(bmp: Bitmap): Triple<Int, Int, ByteArray> {
        val w = bmp.width
        val h = bmp.height
        val pixels = IntArray(w * h)
        bmp.getPixels(pixels, 0, w, 0, 0, w, h)
        val rgb = ByteArray(w * h * 3)
        var pos = 0
        for (px in pixels) {
            rgb[pos++] = ((px shr 16) and 0xFF).toByte()
            rgb[pos++] = ((px shr 8) and 0xFF).toByte()
            rgb[pos++] = (px and 0xFF).toByte()
        }
        return Triple(w, h, rgb)
    }

    private fun decodeImageToRgbInMemory(uri: Uri): Triple<Int, Int, ByteArray>? {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        contentResolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, bounds) }
        if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null
        var sample = 1
        while (bounds.outWidth / sample > MAX_IMAGE_SIDE || bounds.outHeight / sample > MAX_IMAGE_SIDE) {
            sample *= 2
        }
        val opts = BitmapFactory.Options().apply {
            inSampleSize = sample
            inPreferredConfig = Bitmap.Config.ARGB_8888
        }
        val bmp = contentResolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, opts) } ?: return null
        val out = bitmapToRgb(bmp)
        bmp.recycle()
        return out
    }

    private fun runImageOcrAsync(width: Int, height: Int, rgb: ByteArray, source: String) {
        activeRgb = rgb
        activeRgbW = width
        activeRgbH = height
        Thread {
            val raw = nativeScanRgb(width, height, rgb).decodeToString()
            val obj = try { JSONObject(raw) } catch (_: Throwable) { JSONObject() }
            lastScore = obj.optInt("score", 0)
            lastFindingsCount = obj.optInt("finding_count", 0)
            val rectCsv = StringBuilder()
            val rects = obj.optJSONArray("rects")
            if (rects != null) {
                for (i in 0 until rects.length()) {
                    val r = rects.getJSONObject(i)
                    if (rectCsv.isNotEmpty()) rectCsv.append(';')
                    rectCsv.append("${r.optDouble("x")},${r.optDouble("y")},${r.optDouble("width")},${r.optDouble("height")}")
                }
            }
            activeRectsCsv = rectCsv.toString()
            emitEvent(
                "nativeResult",
                JSONObject()
                    .put("kind", "imageOcr")
                    .put("status", "Picked")
                    .put("source", source)
                    .put("width", width)
                    .put("height", height)
                    .put("scan", obj),
            )
        }.start()
    }

    private fun showOfflineError(message: String) {
        val tv = TextView(this).apply {
            text = message
            setTextColor(Color.parseColor("#F2EEE6"))
            setBackgroundColor(Color.parseColor("#0E0E0D"))
            textSize = 14f
            setPadding(48, 96, 48, 96)
        }
        setContentView(ScrollView(this).apply { addView(tv) })
    }

    inner class NativeBridge {
        @JavascriptInterface
        fun getState(): String {
            val prefs = getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            return JSONObject()
                .put("themePref", themePreference)
                .put("theme", resolvedTheme())
                .put("reducedMotion", effectiveReducedMotion())
                .put("reducedMotionFollowsSystem", reducedMotionOverride == null)
                .put("localSound", localSound)
                .put("piiPack", piiPack)
                .put("maskedHistory", maskedHistory)
                .put("secondOpinionOcr", secondOpinionOcr)
                .put("actionsAsList", actionsAsList)
                .put("dialEdge", dialEdge)
                .put("hasCamera", packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY))
                .put("vaultEntries", prefs.getString("vault_entries", "") ?: "")
                .put("version", try { JSONObject(nativeVersion().decodeToString()) } catch (_: Throwable) { JSONObject() })
                .toString()
        }

        @JavascriptInterface
        fun setPillar(pillar: String) {
            mainHandler.post { applySystemBarAppearance(pillar) }
        }

        @JavascriptInterface
        fun haptic(kind: String) {
            mainHandler.post {
                val flag = when (kind) {
                    "thud" -> HapticFeedbackConstants.LONG_PRESS
                    "rattle" -> HapticFeedbackConstants.KEYBOARD_TAP
                    else -> HapticFeedbackConstants.CLOCK_TICK
                }
                webView?.performHapticFeedback(flag)
            }
        }

        @JavascriptInterface
        fun scanText(text: String): String {
            val res = nativeScanText(text.take(MAX_SCAN_BYTES).encodeToByteArray()).decodeToString()
            val obj = try { JSONObject(res) } catch (_: Throwable) { JSONObject() }
            lastScore = obj.optInt("score", 0)
            lastFindingsCount = obj.optInt("finding_count", 0)
            return res
        }

        @JavascriptInterface
        fun redactText(text: String): String =
            nativeRedactText(text.take(MAX_SCAN_BYTES).encodeToByteArray()).decodeToString()

        @JavascriptInterface
        fun readClipboardExplicit(): String {
            // ONLY called on explicit user "Paste" tap — never auto-read.
            val cm = getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager ?: return ""
            val clip = cm.primaryClip ?: return ""
            if (clip.itemCount == 0) return ""
            return clip.getItemAt(0).coerceToText(this@MainActivity)?.toString().orEmpty()
        }

        @JavascriptInterface
        fun copySensitive(text: String) {
            val cm = getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager ?: return
            val clip = ClipData.newPlainText("LeakLens sealed", text)
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                clip.description.extras = PersistableBundle().apply {
                    putBoolean(ClipDescription.EXTRA_IS_SENSITIVE, true)
                }
            }
            cm.setPrimaryClip(clip)
            clipClearRunnable?.let { mainHandler.removeCallbacks(it) }
            clipClearRunnable = Runnable {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                    cm.clearPrimaryClip()
                } else {
                    cm.setPrimaryClip(ClipData.newPlainText("", ""))
                }
            }.also { mainHandler.postDelayed(it, CLIP_CLEAR_MS) }
        }

        @JavascriptInterface
        fun openCamera() {
            mainHandler.post {
                if (!packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY)) {
                    emitEvent("nativeResult", JSONObject().put("kind", "camera").put("status", "Failed").put("reason", "No camera hardware detected"))
                    return@post
                }
                if (checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) {
                    launchLiveCameraOrSystemFallback()
                } else {
                    cameraPermLauncher.launch(Manifest.permission.CAMERA)
                }
            }
        }

        @JavascriptInterface
        fun openAppSettings() {
            mainHandler.post {
                startActivity(
                    Intent(
                        Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                        Uri.fromParts("package", packageName, null),
                    ),
                )
            }
        }

        @JavascriptInterface
        fun openGallery() {
            mainHandler.post {
                val intent = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                    Intent(MediaStore.ACTION_PICK_IMAGES).apply { type = "image/*" }
                } else {
                    Intent(Intent.ACTION_PICK, MediaStore.Images.Media.EXTERNAL_CONTENT_URI)
                }
                try {
                    galleryLauncher.launch(intent)
                } catch (t: Throwable) {
                    emitEvent("nativeResult", JSONObject().put("kind", "gallery").put("status", "Failed").put("reason", t.javaClass.simpleName))
                }
            }
        }

        @JavascriptInterface
        fun openFilePicker() {
            mainHandler.post {
                val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                    addCategory(Intent.CATEGORY_OPENABLE)
                    type = "*/*"
                    putExtra(
                        Intent.EXTRA_MIME_TYPES,
                        arrayOf("text/*", "application/json", "application/x-yaml", "text/yaml", "application/x-pem-file"),
                    )
                }
                try {
                    fileLauncher.launch(intent)
                } catch (t: Throwable) {
                    emitEvent("nativeResult", JSONObject().put("kind", "file").put("status", "Failed").put("reason", t.javaClass.simpleName))
                }
            }
        }

        @JavascriptInterface
        fun sealActiveImage(): String {
            val rgb = activeRgb ?: return JSONObject().put("error", "no_image").toString()
            val ts = SimpleDateFormat("yyyy-MM-dd'T'HH:mm:ss'Z'", Locale.US).apply {
                timeZone = TimeZone.getTimeZone("UTC")
            }.format(Date())
            val prov = if (secondOpinionOcr) "mlkit-unavailable-pure-rust" else ""
            val raw = nativeSealRgb(
                activeRgbW,
                activeRgbH,
                rgb,
                activeRectsCsv.encodeToByteArray(),
                -1,
                prov.encodeToByteArray(),
                "v0.1.0-beta.7".encodeToByteArray(),
                ts.encodeToByteArray(),
            ).decodeToString()
            val obj = try { JSONObject(raw) } catch (_: Throwable) { return raw }
            val b64 = obj.optString("metadata_free_png_b64", "")
            lastSealedPng = if (b64.isNotEmpty()) Base64.decode(b64, Base64.DEFAULT) else null
            return raw
        }

        @JavascriptInterface
        fun saveSealedPng() {
            if (lastSealedPng == null) return
            mainHandler.post {
                savePngLauncher.launch(
                    Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
                        addCategory(Intent.CATEGORY_OPENABLE)
                        type = "image/png"
                        putExtra(Intent.EXTRA_TITLE, "leaklens-sealed.png")
                    },
                )
            }
        }

        @JavascriptInterface
        fun runDeviceCheck(): String {
            val probe = ByteArray(160 * 64 * 3) { 240.toByte() }
            val times = mutableListOf<Float>()
            repeat(3) {
                val t0 = System.nanoTime()
                nativeScanRgb(160, 64, probe)
                times.add((System.nanoTime() - t0) / 1_000_000f)
            }
            times.sort()
            val p50 = if (LiveCameraActivity.lastOcrP50Ms > 0f) LiveCameraActivity.lastOcrP50Ms else times[1]
            val p95 = if (LiveCameraActivity.lastOcrP95Ms > 0f) LiveCameraActivity.lastOcrP95Ms else times.last()
            lastDeviceCheckReport = nativeExportDeviceCheckText(
                LiveCameraActivity.lastPreviewFpsP50,
                LiveCameraActivity.lastPreviewFpsP95,
                LiveCameraActivity.lastJankPct,
                p50,
                p95,
                LiveCameraActivity.lastThermalCollapse,
                "${Build.MANUFACTURER} ${Build.MODEL}".encodeToByteArray(),
                "Android ${Build.VERSION.RELEASE} (SDK ${Build.VERSION.SDK_INT})".encodeToByteArray(),
                Build.SUPPORTED_ABIS.joinToString(", ").encodeToByteArray(),
                "v0.1.0-beta.7".encodeToByteArray(),
            ).decodeToString()
            return lastDeviceCheckReport
        }

        @JavascriptInterface
        fun shareText(title: String, body: String) {
            mainHandler.post {
                val intent = Intent(Intent.ACTION_SEND).apply {
                    type = "text/plain"
                    putExtra(Intent.EXTRA_SUBJECT, title)
                    putExtra(Intent.EXTRA_TEXT, body)
                }
                try {
                    startActivity(Intent.createChooser(intent, title))
                } catch (t: Throwable) {
                    emitEvent("nativeResult", JSONObject().put("kind", "share").put("status", "Failed").put("reason", t.javaClass.simpleName))
                }
            }
        }

        @JavascriptInterface
        fun saveDeviceCheckReport() {
            if (lastDeviceCheckReport.isEmpty()) return
            mainHandler.post {
                saveReportLauncher.launch(
                    Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
                        addCategory(Intent.CATEGORY_OPENABLE)
                        type = "text/plain"
                        putExtra(Intent.EXTRA_TITLE, "leaklens-device-check.txt")
                    },
                )
            }
        }

        @JavascriptInterface
        fun getProveInfo(): String {
            val airplane = try {
                Settings.Global.getInt(contentResolver, Settings.Global.AIRPLANE_MODE_ON, 0) != 0
            } catch (_: Throwable) { false }
            val perms = try {
                val info = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                    packageManager.getPackageInfo(
                        packageName,
                        PackageManager.PackageInfoFlags.of(PackageManager.GET_PERMISSIONS.toLong()),
                    )
                } else {
                    @Suppress("DEPRECATION")
                    packageManager.getPackageInfo(packageName, PackageManager.GET_PERMISSIONS)
                }
                info.requestedPermissions?.toList().orEmpty()
            } catch (_: Throwable) { emptyList() }
            return JSONObject()
                .put("airplaneOn", airplane)
                .put("permissions", org.json.JSONArray(perms))
                .put("sbomCount", 177)
                .put("gateG1", "DEFERRED - unmeasured on device")
                .toString()
        }

        @JavascriptInterface
        fun registerVault(label: String, secret: String): String {
            if (secret.length < 8) return JSONObject().put("error", "Minimum 8 characters").toString()
            val hash = MessageDigest.getInstance("SHA-256")
                .digest(secret.encodeToByteArray())
                .take(8)
                .joinToString("") { "%02x".format(it) }
            val cleanLabel = label.trim().ifBlank { "entry" }.take(32)
            val prefs = getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            val prev = prefs.getString("vault_entries", "").orEmpty()
            val next = (listOf("$cleanLabel:$hash") + prev.lines().filter { it.isNotBlank() }).take(16).joinToString("\n")
            prefs.edit().putString("vault_entries", next).apply()
            return JSONObject().put("entries", next).toString()
        }

        @JavascriptInterface
        fun updatePref(key: String, value: String): String {
            val editor = getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit()
            when (key) {
                "themePref" -> { themePreference = value; editor.putString("theme_pref", value) }
                "reducedMotion" -> {
                    val v = value == "true"
                    reducedMotionOverride = v
                    editor.putBoolean("reduced_motion_override", v)
                }
                "localSound" -> { localSound = value == "true"; editor.putBoolean("local_sound", localSound) }
                "piiPack" -> { piiPack = value == "true"; editor.putBoolean("pii_pack", piiPack) }
                "maskedHistory" -> { maskedHistory = value == "true"; editor.putBoolean("masked_history", maskedHistory) }
                "secondOpinionOcr" -> { secondOpinionOcr = value == "true"; editor.putBoolean("second_opinion_ocr", secondOpinionOcr) }
                "actionsAsList" -> { actionsAsList = value == "true"; editor.putBoolean("actions_as_list", actionsAsList) }
                "dialEdge" -> { dialEdge = if (value == "left") "left" else "right"; editor.putString("dial_edge", dialEdge) }
            }
            editor.apply()
            mainHandler.post { applySystemBarAppearance(currentPillar) }
            return getState()
        }

        @JavascriptInterface
        fun burnMemory() {
            activeRgb = null
            activeRectsCsv = ""
            lastSealedPng = null
            lastScore = 0
            lastFindingsCount = 0
        }
    }
}
