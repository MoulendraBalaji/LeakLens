package com.leaklens.app

import android.Manifest
import android.app.Activity
import android.app.AlertDialog
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Color
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.text.InputType
import android.util.Base64
import android.view.HapticFeedbackConstants
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.WindowInsetsController
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import org.json.JSONObject
import java.io.ByteArrayInputStream
import java.security.MessageDigest
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.TimeZone

/**
 * Production-structured thin Android host shell for the pure-Rust LeakLens engine
 * and SQUINT renderer.
 *
 * Air-gap guarantees:
 * - Zero INTERNET / ACCESS_NETWORK_STATE permission (asserted by aapt2 in CI).
 * - Serves HTML/CSS/OFL fonts exclusively from an in-memory virtual origin
 *   (`https://leaklens.local/`) inside shouldInterceptRequest; all other hosts
 *   return HTTP 403 Offline. Never uses data: URLs or allowFileAccess.
 * - Zero JavaScript inside WebView; all controls use semantic `app://` links
 *   intercepted natively with haptics and re-rendered directly from Rust.
 */
class MainActivity : Activity() {
    companion object {
        private const val VIRTUAL_HOST = "leaklens.local"
        private const val REQ_PICK_FILE = 4101
        private const val REQ_PICK_PHOTO = 4102
        private const val REQ_SAVE_PNG = 4103
        private const val REQ_SAVE_REPORT = 4104
        private const val REQ_LIVE_CAMERA = 4105
        private const val REQ_CAMERA_PERM = 4106
        private const val MAX_SCAN_BYTES = 512 * 1024
        private const val MAX_IMAGE_SIDE = 1024
        private const val PREFS_NAME = "leaklens_prefs"
        private var nativeLoadError: String? = null

        init {
            try {
                // Single statically linked JNI library (bundles libleaklens_ffi.a).
                System.loadLibrary("leaklens_jni")
            } catch (t: Throwable) {
                nativeLoadError = "${t.javaClass.simpleName}: ${t.message ?: "unknown error"}"
            }
        }
    }

    private data class FindingItem(
        val kind: String,
        val severity: String,
        val start: Int,
        val end: Int,
        val preview: String,
        var status: String = "pending", // pending | sealed | allowed | skipped
    )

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
    @Volatile
    private var currentHtml: ByteArray = ByteArray(0)
    private var renderTick = 0

    private var currentRoute = "measure"
    private var currentTheme = "daylight"
    private var reducedMotion = true
    private var localSound = false
    private var piiPack = false
    private var maskedHistory = false
    private var secondOpinionOcr = false

    private var activeInput: String = ""
    private var lastRedacted: String = ""
    private var activeRgb: ByteArray? = null
    private var activeRgbW = 0
    private var activeRgbH = 0
    private var activeRectsCsv = ""
    private var lastSealedPng: ByteArray? = null
    private var lastDeviceCheckReport: String = ""
    private var lastScore = 0
    private var lastBand = "clear"
    private var detectorVersion = "core-0.1.0"
    private val findings = mutableListOf<FindingItem>()
    private var triageIndex = 0
    private var lastUndoIndex = -1
    private var lastUndoPrevStatus = "pending"
    private var buildHash = "beta-android"

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val loadErr = nativeLoadError
        if (loadErr != null) {
            showOfflineError("Native engine failed to load.\n\n$loadErr")
            return
        }

        val prefs = getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        currentTheme = prefs.getString("theme", "daylight") ?: "daylight"
        reducedMotion = prefs.getBoolean("reduced_motion", true)
        localSound = prefs.getBoolean("local_sound", false)
        piiPack = prefs.getBoolean("pii_pack", false)
        maskedHistory = prefs.getBoolean("masked_history", false)
        secondOpinionOcr = prefs.getBoolean("second_opinion_ocr", false)

        try {
            val view = WebView(this).apply {
                setBackgroundColor(Color.parseColor("#0E0E0D"))
                overScrollMode = View.OVER_SCROLL_NEVER
                settings.apply {
                    javaScriptEnabled = false
                    domStorageEnabled = false
                    databaseEnabled = false
                    allowFileAccess = false
                    allowContentAccess = false
                    cacheMode = WebSettings.LOAD_NO_CACHE
                    setSupportZoom(false)
                }
                webViewClient = object : WebViewClient() {
                    override fun shouldInterceptRequest(
                        view: WebView?,
                        request: WebResourceRequest?,
                    ): WebResourceResponse {
                        return serveLocalAsset(request)
                    }

                    override fun shouldOverrideUrlLoading(
                        view: WebView?,
                        request: WebResourceRequest?,
                    ): Boolean {
                        val uri = request?.url ?: return true
                        if (uri.scheme == "app") {
                            val host = uri.host ?: ""
                            val path = uri.path?.trim('/') ?: ""
                            runOnUiThread { handleAppLink(host, path) }
                            return true
                        }
                        if (uri.host == VIRTUAL_HOST) {
                            return false
                        }
                        return true
                    }
                }
            }
            webView = view

            val root = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                fitsSystemWindows = true
                setBackgroundColor(Color.parseColor("#FF4B1F"))
                addView(view, LinearLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
            }
            setContentView(root)

            handleShareIntent(intent)
            renderCurrentRoute()
        } catch (t: Throwable) {
            showOfflineError(
                "LeakLens startup error.\n\n${t.javaClass.simpleName}: ${t.message ?: "unknown error"}",
            )
        }
    }

    override fun onNewIntent(intent: Intent?) {
        super.onNewIntent(intent)
        if (nativeLoadError != null) return
        handleShareIntent(intent)
        renderCurrentRoute()
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (resultCode != RESULT_OK) return
        when (requestCode) {
            REQ_PICK_FILE -> {
                val uri = data?.data ?: return
                try {
                    val bytes = contentResolver.openInputStream(uri)?.use { stream ->
                        val buffer = ByteArray(MAX_SCAN_BYTES)
                        var total = 0
                        while (total < MAX_SCAN_BYTES) {
                            val read = stream.read(buffer, total, MAX_SCAN_BYTES - total)
                            if (read <= 0) break
                            total += read
                        }
                        buffer.copyOf(total)
                    } ?: ByteArray(0)
                    runScan(bytes.decodeToString(), "FILE")
                } catch (t: Throwable) {
                    showPanel(
                        pillar = "measure",
                        nav = "FILE",
                        badge = "ERROR",
                        headline = "Could not read file.",
                        body = "${t.javaClass.simpleName}: ${t.message ?: "unreadable"}",
                        actions = "Back to Measure|app://route/measure;Paste text instead|app://action/paste",
                    )
                }
            }
            REQ_PICK_PHOTO -> {
                val uri = data?.data ?: return
                Thread {
                    try {
                        val rgbTriple = decodeImageToRgbInMemory(uri)
                        runOnUiThread {
                            if (rgbTriple == null) {
                                showPanel("measure", "PHOTO", "ERROR", "Could not decode image.", "Choose a PNG, JPEG, or WebP image.", "Try again|app://action/photo;Measure|app://route/measure")
                            } else {
                                runImageOcr(rgbTriple.first, rgbTriple.second, rgbTriple.third, "PHOTO OCR")
                            }
                        }
                    } catch (t: Throwable) {
                        runOnUiThread {
                            showPanel("measure", "PHOTO", "ERROR", "Image OCR failed.", "${t.javaClass.simpleName}: ${t.message ?: "decode error"}", "Measure|app://route/measure")
                        }
                    }
                }.start()
            }
            REQ_LIVE_CAMERA -> {
                val rgb = LiveCameraActivity.capturedRgb
                val w = LiveCameraActivity.capturedWidth
                val h = LiveCameraActivity.capturedHeight
                LiveCameraActivity.capturedRgb = null
                if (rgb != null && w > 0 && h > 0) {
                    runImageOcr(w, h, rgb, "LIVE CAPTURE")
                }
            }
            REQ_SAVE_PNG -> {
                val uri = data?.data ?: return
                val png = lastSealedPng ?: return
                try {
                    contentResolver.openOutputStream(uri)?.use { it.write(png) }
                    showPanel("seal", "SEAL", "SAVED", "Metadata-free PNG saved.", "Chunks: IHDR, IDAT, IEND only (zero EXIF/XMP/ICC/GPS).\n\nProof label: best-effort.", "Receipt|app://route/receipt;Burn memory|app://action/burn-memory")
                } catch (t: Throwable) {
                    showPanel("seal", "SEAL", "ERROR", "Save failed.", "${t.javaClass.simpleName}: ${t.message ?: "write error"}", "Retry|app://action/save-png;Seal|app://route/seal")
                }
            }
            REQ_SAVE_REPORT -> {
                val uri = data?.data ?: return
                try {
                    contentResolver.openOutputStream(uri)?.use { it.write(lastDeviceCheckReport.encodeToByteArray()) }
                    showPanel("prove", "DEVICE CHECK", "SAVED", "Report saved.", "Counts-only Device Check text file saved (no images, no secrets).\n\nGate G1 stays DEFERRED until reviewed.", "Share report|app://action/share-device-check;Prove|app://route/prove")
                } catch (t: Throwable) {
                    showPanel("prove", "DEVICE CHECK", "ERROR", "Save failed.", "${t.javaClass.simpleName}: ${t.message ?: "write error"}", "Prove|app://route/prove")
                }
            }
        }
    }

    override fun onRequestPermissionsResult(
        requestCode: Int,
        permissions: Array<out String>,
        grantResults: IntArray,
    ) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode == REQ_CAMERA_PERM) {
            if (grantResults.firstOrNull() == PackageManager.PERMISSION_GRANTED) {
                startActivityForResult(Intent(this, LiveCameraActivity::class.java), REQ_LIVE_CAMERA)
            } else {
                showPanel(
                    pillar = "measure",
                    nav = "CAMERA",
                    badge = "DENIED",
                    headline = "No camera, no eyes. Your call.",
                    body = "Camera permission was denied. You can still import photos or scan pasted text completely offline.",
                    actions = "Import photo|app://action/photo;Scan text|app://action/paste;Back|app://route/measure",
                )
            }
        }
    }

    override fun onDestroy() {
        // Clear ephemeral raw text and RGB pixel buffers held in memory on teardown.
        activeInput = ""
        lastRedacted = ""
        activeRgb = null
        lastSealedPng = null
        super.onDestroy()
    }

    private fun serveLocalAsset(request: WebResourceRequest?): WebResourceResponse {
        val uri = request?.url ?: return blockedResponse()
        if (uri.scheme != "https" || uri.host != VIRTUAL_HOST) {
            return blockedResponse()
        }
        val path = uri.path ?: "/"
        if (path == "/" || path == "/index.html") {
            return WebResourceResponse(
                "text/html",
                "utf-8",
                200,
                "OK",
                mapOf("Cache-Control" to "no-store"),
                ByteArrayInputStream(currentHtml),
            )
        }
        if (path == "/styles/squint.css") {
            return assetResponse("styles/squint.css", "text/css")
        }
        if (path.startsWith("/fonts/squint/") && path.endsWith(".ttf") && !path.contains("..")) {
            return assetResponse(path.removePrefix("/"), "font/ttf")
        }
        if (path == "/favicon.ico") {
            return WebResourceResponse("image/x-icon", null, 204, "No Content", emptyMap(), ByteArrayInputStream(ByteArray(0)))
        }
        return blockedResponse()
    }

    private fun assetResponse(assetPath: String, mime: String): WebResourceResponse {
        return try {
            val stream = assets.open(assetPath)
            WebResourceResponse(mime, "utf-8", 200, "OK", emptyMap(), stream)
        } catch (_: Throwable) {
            blockedResponse()
        }
    }

    private fun blockedResponse(): WebResourceResponse =
        WebResourceResponse(
            "text/plain",
            "utf-8",
            403,
            "Offline",
            emptyMap(),
            ByteArrayInputStream(ByteArray(0)),
        )

    private fun handleAppLink(host: String, path: String) {
        webView?.performHapticFeedback(HapticFeedbackConstants.CLOCK_TICK)
        when (host) {
            "route" -> {
                currentRoute = path.ifBlank { "measure" }
                renderCurrentRoute()
            }
            "action" -> handleAction(path)
        }
    }

    private fun handleAction(action: String) {
        when (action) {
            "toggle-theme" -> {
                currentTheme = if (currentTheme == "daylight") "night" else "daylight"
                savePrefs()
                renderCurrentRoute()
            }
            "toggle-motion" -> {
                reducedMotion = !reducedMotion
                savePrefs()
                renderSettings()
            }
            "toggle-sound" -> {
                localSound = !localSound
                savePrefs()
                renderSettings()
            }
            "toggle-pii" -> {
                piiPack = !piiPack
                savePrefs()
                renderSettings()
            }
            "toggle-history" -> {
                maskedHistory = !maskedHistory
                savePrefs()
                renderSettings()
            }
            "toggle-second-opinion" -> {
                secondOpinionOcr = !secondOpinionOcr
                savePrefs()
                renderSettings()
            }
            "look", "paste" -> openScanDialog("Paste text to scan", readClipboardText())
            "diff" -> openScanDialog("Paste git diff to scan", readClipboardText())
            "file" -> launchFilePicker()
            "photo" -> launchPhotoPicker()
            "open-camera" -> launchLiveCamera()
            "seal-image" -> runSealImage()
            "save-png" -> launchSavePng()
            "share-device-check" -> shareDeviceCheckReport()
            "save-device-check" -> launchSaveReport()
            "triage-seal" -> markCurrentTriage("sealed")
            "triage-allow" -> markCurrentTriage("allowed")
            "triage-skip" -> markCurrentTriage("skipped")
            "triage-why" -> showWhyFlagged()
            "triage-undo" -> undoLastTriage()
            "seal-it" -> runSealRedaction()
            "redact-copy" -> copySealedText()
            "share-receipt" -> shareReceipt()
            "device-check" -> showDeviceCheck()
            "airplane-test" -> showAirplaneCheck()
            "runbooks" -> showRunbooks()
            "vault-register" -> openVaultDialog()
            "burn-memory" -> {
                activeInput = ""
                lastRedacted = ""
                activeRgb = null
                activeRectsCsv = ""
                lastSealedPng = null
                findings.clear()
                lastScore = 0
                lastBand = "clear"
                triageIndex = 0
                currentRoute = "measure"
                renderCurrentRoute()
            }
            else -> renderCurrentRoute()
        }
    }

    private fun savePrefs() {
        getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putString("theme", currentTheme)
            .putBoolean("reduced_motion", reducedMotion)
            .putBoolean("local_sound", localSound)
            .putBoolean("pii_pack", piiPack)
            .putBoolean("masked_history", maskedHistory)
            .putBoolean("second_opinion_ocr", secondOpinionOcr)
            .apply()
    }

    private fun readClipboardText(): String {
        val cm = getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager ?: return ""
        val clip = cm.primaryClip ?: return ""
        if (clip.itemCount == 0) return ""
        return clip.getItemAt(0).coerceToText(this)?.toString().orEmpty()
    }

    private fun openScanDialog(title: String, prefill: String) {
        val input = EditText(this).apply {
            setText(prefill)
            hint = "Paste logs, env vars, JSON, or git diff"
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE
            minLines = 4
            maxLines = 10
        }
        AlertDialog.Builder(this)
            .setTitle(title)
            .setView(input)
            .setPositiveButton("Scan offline") { _, _ ->
                val text = input.text?.toString().orEmpty()
                if (text.isBlank()) {
                    showPanel(
                        pillar = "measure",
                        nav = "MEASURE",
                        badge = "EMPTY",
                        headline = "Nothing to look at.",
                        body = "Paste text, a config snippet, or pick a file to run the local 42-rule scanner.",
                        actions = "Paste text|app://action/paste;Pick file|app://action/file;Back|app://route/measure",
                    )
                } else {
                    runScan(text, "PASTE")
                }
            }
            .setNegativeButton("Cancel", null)
            .show()
    }

    private fun launchFilePicker() {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
            putExtra(Intent.EXTRA_MIME_TYPES, arrayOf("text/*", "application/json", "application/xml"))
        }
        startActivityForResult(intent, REQ_PICK_FILE)
    }

    private fun launchPhotoPicker() {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "image/*"
        }
        startActivityForResult(intent, REQ_PICK_PHOTO)
    }

    private fun launchLiveCamera() {
        if (checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) {
            startActivityForResult(Intent(this, LiveCameraActivity::class.java), REQ_LIVE_CAMERA)
        } else {
            requestPermissions(arrayOf(Manifest.permission.CAMERA), REQ_CAMERA_PERM)
        }
    }

    private fun decodeImageToRgbInMemory(uri: android.net.Uri): Triple<Int, Int, ByteArray>? {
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
        val bitmap = contentResolver.openInputStream(uri)?.use {
            BitmapFactory.decodeStream(it, null, opts)
        } ?: return null
        val w = bitmap.width
        val h = bitmap.height
        val pixels = IntArray(w * h)
        bitmap.getPixels(pixels, 0, w, 0, 0, w, h)
        bitmap.recycle()
        val rgb = ByteArray(w * h * 3)
        var pos = 0
        for (px in pixels) {
            rgb[pos++] = ((px shr 16) and 0xFF).toByte()
            rgb[pos++] = ((px shr 8) and 0xFF).toByte()
            rgb[pos++] = (px and 0xFF).toByte()
        }
        return Triple(w, h, rgb)
    }

    private fun runImageOcr(width: Int, height: Int, rgb: ByteArray, source: String) {
        activeRgb = rgb
        activeRgbW = width
        activeRgbH = height
        showPanel("measure", source, "SCANNING", "Squinting at pixels...", "Running embedded paddle-rten OCR (ppocrv6-tiny, Apache-2.0) strictly in memory.", "Cancel|app://route/measure")
        Thread {
            val json = nativeScanRgb(width, height, rgb).decodeToString()
            runOnUiThread {
                findings.clear()
                var latencyMs = 0L
                var lineCount = 0
                val rectCsv = StringBuilder()
                try {
                    val obj = JSONObject(json)
                    lastScore = obj.optInt("score", 0)
                    lastBand = obj.optString("band", "clear")
                    latencyMs = obj.optLong("ocr_latency_ms", 0)
                    lineCount = obj.optInt("line_count", 0)
                    val rects = obj.optJSONArray("rects")
                    if (rects != null) {
                        for (i in 0 until rects.length()) {
                            val r = rects.getJSONObject(i)
                            if (rectCsv.isNotEmpty()) rectCsv.append(';')
                            rectCsv.append("${r.optDouble("x")},${r.optDouble("y")},${r.optDouble("width")},${r.optDouble("height")}")
                        }
                    }
                    val arr = obj.optJSONArray("findings")
                    if (arr != null) {
                        for (i in 0 until arr.length()) {
                            val f = arr.getJSONObject(i)
                            findings.add(
                                FindingItem(
                                    kind = f.optString("kind", "unknown"),
                                    severity = f.optString("severity", "low"),
                                    start = f.optInt("start", 0),
                                    end = f.optInt("end", 0),
                                    preview = f.optString("preview", "****"),
                                ),
                            )
                        }
                    }
                } catch (_: Throwable) {}
                activeRectsCsv = rectCsv.toString()
                val secondNote = if (secondOpinionOcr) {
                    "Second-opinion OCR: ON (proprietary ML Kit AAR not bundled in pure-Rust APK; falls back to pixel residual + primary OCR)."
                } else {
                    "Second-opinion OCR: OFF (default)."
                }
                showPanel(
                    pillar = if (findings.isEmpty()) "measure" else "seal",
                    nav = source,
                    badge = "SCORE ${lastScore.toString().padStart(2, '0')}",
                    headline = if (findings.isEmpty()) "Nothing. Suspiciously clean." else "A few things. Fixable.",
                    body = "IMAGE: ${width}x${height} px (in-memory only)\nOCR: paddle-rten · ${latencyMs}ms · $lineCount line(s)\nFINDINGS: ${findings.size} (${lastBand.uppercase()})\n$secondNote\n\nGate G1: DEFERRED - unmeasured on device.",
                    actions = "Seal & Export PNG|app://action/seal-image;Live Camera|app://action/open-camera;Measure|app://route/measure",
                )
            }
        }.start()
    }

    private fun runSealImage() {
        val rgb = activeRgb
        if (rgb == null || activeRgbW <= 0 || activeRgbH <= 0) {
            showPanel("seal", "SEAL IMAGE", "NO IMAGE", "No image loaded yet.", "Import a photo or capture from Live Camera first.", "Import Photo|app://action/photo;Live Camera|app://action/open-camera;Back|app://route/seal")
            return
        }
        val ts = SimpleDateFormat("yyyy-MM-dd'T'HH:mm:ss'Z'", Locale.US).apply {
            timeZone = TimeZone.getTimeZone("UTC")
        }.format(Date())
        Thread {
            val prov = if (secondOpinionOcr) "mlkit-unavailable-pure-rust" else ""
            val json = nativeSealRgb(
                activeRgbW,
                activeRgbH,
                rgb,
                activeRectsCsv.encodeToByteArray(),
                -1,
                prov.encodeToByteArray(),
                buildHash.encodeToByteArray(),
                ts.encodeToByteArray(),
            ).decodeToString()
            runOnUiThread {
                try {
                    val obj = JSONObject(json)
                    val passed = obj.optBoolean("proof_passed", false)
                    val b64 = obj.optString("metadata_free_png_b64", "")
                    lastSealedPng = if (b64.isNotEmpty()) Base64.decode(b64, Base64.DEFAULT) else null
                    val body = buildString {
                        appendLine("PROOF: ${if (passed) "PASS" else "FAIL"} (${obj.optString("proof_label", "best-effort")})")
                        appendLine("BARS BURNED: ${obj.optInt("bar_count", 0)} (opaque #111110)")
                        appendLine("SURVIVING OCR: ${obj.optInt("surviving_ocr_findings", 0)}")
                        appendLine("RESIDUAL PIXEL BOXES: ${obj.optInt("residual_pixel_boxes", 0)}")
                        appendLine("INPUT SHA-256: ${obj.optString("input_sha256").take(16)}...")
                        appendLine("OUTPUT SHA-256: ${obj.optString("output_sha256").take(16)}...")
                        appendLine("EXPORT: fresh metadata-free PNG (IHDR/IDAT/IEND only)")
                        appendLine()
                        append(obj.optString("disclosure", "Best-effort check: cannot prove absence of text the OCR cannot read."))
                    }
                    showPanel("seal", "SEAL IMAGE", "BEST-EFFORT", if (passed) "Sealed. I checked twice." else "Check flagged residue.", body, "Save Sealed PNG|app://action/save-png;Receipt|app://route/receipt;Burn memory|app://action/burn-memory")
                } catch (t: Throwable) {
                    showPanel("seal", "SEAL IMAGE", "ERROR", "Seal failed.", "${t.javaClass.simpleName}: ${t.message}", "Back|app://route/seal")
                }
            }
        }.start()
    }

    private fun launchSavePng() {
        if (lastSealedPng == null) {
            runSealImage()
            return
        }
        val intent = Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "image/png"
            putExtra(Intent.EXTRA_TITLE, "leaklens-sealed.png")
        }
        startActivityForResult(intent, REQ_SAVE_PNG)
    }

    private fun shareDeviceCheckReport() {
        if (lastDeviceCheckReport.isEmpty()) return
        val send = Intent(Intent.ACTION_SEND).apply {
            type = "text/plain"
            putExtra(Intent.EXTRA_SUBJECT, "LeakLens Device Check Report (counts only)")
            putExtra(Intent.EXTRA_TEXT, lastDeviceCheckReport)
        }
        startActivity(Intent.createChooser(send, "Share counts-only Device Check"))
    }

    private fun launchSaveReport() {
        if (lastDeviceCheckReport.isEmpty()) return
        val intent = Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "text/plain"
            putExtra(Intent.EXTRA_TITLE, "leaklens-device-check.txt")
        }
        startActivityForResult(intent, REQ_SAVE_REPORT)
    }

    private fun handleShareIntent(intent: Intent?) {
        if (intent?.action != Intent.ACTION_SEND) return
        if (intent.type?.startsWith("text/") != true) return
        val shared = intent.getStringExtra(Intent.EXTRA_TEXT) ?: return
        runScan(shared, "AIRLOCK")
    }

    private fun runScan(raw: String, source: String) {
        activeInput = raw
        val jsonText = nativeScanText(raw.encodeToByteArray()).decodeToString()
        findings.clear()
        triageIndex = 0
        lastUndoIndex = -1
        try {
            val obj = JSONObject(jsonText)
            lastScore = obj.optInt("score", 0)
            lastBand = obj.optString("band", "clear")
            detectorVersion = obj.optString("detector_version", detectorVersion)
            val arr = obj.optJSONArray("findings")
            if (arr != null) {
                for (i in 0 until arr.length()) {
                    val f = arr.getJSONObject(i)
                    findings.add(
                        FindingItem(
                            kind = f.optString("kind", "unknown"),
                            severity = f.optString("severity", "low"),
                            start = f.optInt("start", 0),
                            end = f.optInt("end", 0),
                            preview = f.optString("preview", "****"),
                        ),
                    )
                }
            }
        } catch (_: Throwable) {
            lastScore = 0
            lastBand = "error"
        }

        if (findings.isEmpty()) {
            lastRedacted = raw
            currentRoute = "measure"
            showPanel(
                pillar = "measure",
                nav = source,
                badge = "SCORE 00",
                headline = "Nothing. Suspiciously clean.",
                body = "Scanned ${raw.length} characters locally using $detectorVersion.\nNo vendor prefixes or high-entropy secrets matched.\nRaw input stays in memory only.",
                actions = "Back to Measure|app://route/measure;Scan again|app://action/paste;Prove offline|app://route/prove",
            )
        } else {
            currentRoute = "triage"
            renderTriageCard()
        }
    }

    private fun renderTriageCard() {
        if (findings.isEmpty()) {
            showPanel(
                pillar = "measure",
                nav = "TRIAGE",
                badge = "EMPTY",
                headline = "Nothing to triage.",
                body = "Scan pasted text or a file first to inspect masked findings one by one.",
                actions = "Scan text|app://action/paste;Pick file|app://action/file;Measure|app://route/measure",
            )
            return
        }
        val idx = triageIndex.coerceIn(0, findings.lastIndex)
        val item = findings[idx]
        val sealedCount = findings.count { it.status == "sealed" }
        val pendingCount = findings.count { it.status == "pending" }
        val body = buildString {
            appendLine("FINDING ${idx + 1} OF ${findings.size}  |  EXPOSURE SCORE: ${lastScore.toString().padStart(2, '0')} (${lastBand.uppercase()})")
            appendLine("TYPE: ${item.kind}")
            appendLine("SEVERITY: ${item.severity.uppercase()}")
            appendLine("PREVIEW: ${item.preview}  (bytes ${item.start}..${item.end})")
            appendLine("STATUS: ${item.status.uppercase()}  |  SEALED: $sealedCount  |  PENDING: $pendingCount")
            appendLine()
            append("Raw characters are masked in memory. Review before sealing.")
        }
        val actions = buildString {
            append("Seal it|app://action/triage-seal;")
            append("It's fine|app://action/triage-allow;")
            append("Why flagged|app://action/triage-why;")
            append("Skip|app://action/triage-skip;")
            if (lastUndoIndex >= 0) append("Undo|app://action/triage-undo;")
            append("Redact & Receipt|app://action/seal-it")
        }
        showPanel(
            pillar = "measure",
            nav = "TRIAGE",
            badge = "SCORE ${lastScore.toString().padStart(2, '0')}",
            headline = "One by one.",
            body = body,
            actions = actions,
        )
    }

    private fun markCurrentTriage(newStatus: String) {
        if (findings.isEmpty()) {
            renderTriageCard()
            return
        }
        val idx = triageIndex.coerceIn(0, findings.lastIndex)
        lastUndoIndex = idx
        lastUndoPrevStatus = findings[idx].status
        findings[idx].status = newStatus
        if (idx < findings.lastIndex) {
            triageIndex = idx + 1
            renderTriageCard()
        } else {
            runSealRedaction()
        }
    }

    private fun undoLastTriage() {
        if (lastUndoIndex in findings.indices) {
            findings[lastUndoIndex].status = lastUndoPrevStatus
            triageIndex = lastUndoIndex
            lastUndoIndex = -1
        }
        renderTriageCard()
    }

    private fun showWhyFlagged() {
        if (findings.isEmpty()) {
            renderTriageCard()
            return
        }
        val item = findings[triageIndex.coerceIn(0, findings.lastIndex)]
        showPanel(
            pillar = "measure",
            nav = "EVIDENCE",
            badge = item.severity.uppercase(),
            headline = "Why flagged.",
            body = "Rule family: ${item.kind}\nSpan: bytes ${item.start}..${item.end}\nMask: ${item.preview}\n\nMatched locally by LeakLens $detectorVersion using deterministic prefix, structural, checksum, or entropy rules.\n\nNo raw secret text is stored or logged.",
            actions = "Back to Triage|app://route/triage;Seal now|app://action/triage-seal",
        )
    }

    private fun runSealRedaction() {
        if (activeInput.isEmpty()) {
            showPanel(
                pillar = "seal",
                nav = "SEAL",
                badge = "BEST-EFFORT",
                headline = "Nothing to seal yet.",
                body = "Paste text, a diff, or pick a file to redact detected secrets strictly in memory.",
                actions = "Scan text|app://action/paste;Pick file|app://action/file;Measure|app://route/measure",
            )
            return
        }
        lastRedacted = nativeRedactText(activeInput.encodeToByteArray()).decodeToString()
        val sample = if (lastRedacted.length > 600) {
            lastRedacted.take(600) + "\n... [truncated preview]"
        } else {
            lastRedacted
        }
        showPanel(
            pillar = "seal",
            nav = "SEAL",
            badge = "BEST-EFFORT",
            headline = "Sealed. I checked twice.",
            body = "Redacted ${findings.size} finding(s) in memory.\n\n$sample\n\nProof label: best-effort (cannot prove absence of text OCR cannot read).",
            actions = "Copy sealed|app://action/redact-copy;Receipt|app://route/receipt;Burn memory|app://action/burn-memory",
        )
    }

    private fun copySealedText() {
        if (lastRedacted.isEmpty()) {
            runSealRedaction()
            return
        }
        val cm = getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
        cm?.setPrimaryClip(ClipData.newPlainText("LeakLens redacted", lastRedacted))
        showPanel(
            pillar = "seal",
            nav = "SEAL",
            badge = "COPIED",
            headline = "Sealed text copied.",
            body = "Only the redacted output was placed on your clipboard.\nScore: ${lastScore.toString().padStart(2, '0')} | Findings: ${findings.size}\n\nNext: view or share the content-free Redaction Receipt.",
            actions = "View Receipt|app://route/receipt;Share Receipt|app://action/share-receipt;Burn memory|app://action/burn-memory",
        )
    }

    private fun shareReceipt() {
        val summary = buildString {
            appendLine("LeakLens Redaction Receipt (best-effort)")
            appendLine("Build: $buildHash (v0.1.0-beta.5)")
            appendLine("Exposure Score: ${lastScore.toString().padStart(2, '0')} (${lastBand.uppercase()})")
            appendLine("Findings detected: ${findings.size}")
            appendLine("Detector: $detectorVersion")
            appendLine("Gate G1: DEFERRED - unmeasured on device")
            append("Note: best-effort check; contains counts and metadata only.")
        }
        val send = Intent(Intent.ACTION_SEND).apply {
            type = "text/plain"
            putExtra(Intent.EXTRA_TEXT, summary)
        }
        startActivity(Intent.createChooser(send, "Share content-free receipt"))
    }

    private fun showDeviceCheck() {
        showPanel("prove", "DEVICE CHECK", "MEASURING", "Running local check...", "Timing embedded paddle-rten OCR on an in-memory blank probe frame (zero images saved).", "Cancel|app://route/prove")
        Thread {
            // Run 3 real in-memory synthetic probe frames (no network, no stored images).
            val probe = ByteArray(160 * 64 * 3) { 240.toByte() }
            val timings = mutableListOf<Float>()
            repeat(3) {
                val startNs = System.nanoTime()
                nativeScanRgb(160, 64, probe)
                timings.add((System.nanoTime() - startNs) / 1_000_000f)
            }
            timings.sort()
            val ocrP50 = if (LiveCameraActivity.lastOcrP50Ms > 0f) LiveCameraActivity.lastOcrP50Ms else timings[timings.size / 2]
            val ocrP95 = if (LiveCameraActivity.lastOcrP95Ms > 0f) LiveCameraActivity.lastOcrP95Ms else timings.last()
            val fpsP50 = LiveCameraActivity.lastPreviewFpsP50
            val fpsP95 = LiveCameraActivity.lastPreviewFpsP95
            val jankPct = LiveCameraActivity.lastJankPct
            val thermal = LiveCameraActivity.lastThermalCollapse
            val report = nativeExportDeviceCheckText(
                fpsP50,
                fpsP95,
                jankPct,
                ocrP50,
                ocrP95,
                thermal,
                "${Build.MANUFACTURER} ${Build.MODEL}".encodeToByteArray(),
                "Android ${Build.VERSION.RELEASE} (SDK ${Build.VERSION.SDK_INT})".encodeToByteArray(),
                Build.SUPPORTED_ABIS.joinToString(", ").encodeToByteArray(),
                "v0.1.0-beta.6".encodeToByteArray(),
            ).decodeToString()
            lastDeviceCheckReport = report
            runOnUiThread {
                showPanel(
                    pillar = "prove",
                    nav = "DEVICE CHECK",
                    badge = "G1 DEFERRED",
                    headline = "Local check ready.",
                    body = report,
                    actions = "Share Report (.txt)|app://action/share-device-check;Save Report (.txt)|app://action/save-device-check;Live Camera|app://action/open-camera;Back|app://route/prove",
                )
            }
        }.start()
    }

    private fun showAirplaneCheck() {
        val airplaneOn = try {
            Settings.Global.getInt(contentResolver, Settings.Global.AIRPLANE_MODE_ON, 0) != 0
        } catch (_: Throwable) {
            false
        }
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
        } catch (_: Throwable) {
            emptyList()
        }
        val permText = if (perms.isEmpty()) "NONE (zero permissions declared)" else perms.joinToString("\n")
        showPanel(
            pillar = "prove",
            nav = "AIRPLANE",
            badge = if (airplaneOn) "OFFLINE" else "ONLINE",
            headline = if (airplaneOn) "Airplane mode on." else "Flip airplane mode.",
            body = "AIRPLANE_MODE_ON: $airplaneOn\n\nDECLARED OS PERMISSIONS:\n$permText\n\nLeakLens has zero INTERNET permission and blocks all non-local WebView requests.",
            actions = "Refresh check|app://action/airplane-test;Scan text offline|app://action/paste;Back|app://route/prove",
        )
    }

    private fun showRunbooks() {
        showPanel(
            pillar = "prove",
            nav = "RUNBOOKS",
            badge = "OFFLINE",
            headline = "Leaked a key? Do this.",
            body = "1. AWS Access Key (AKIA/ASIA):\n   IAM -> Users -> Security credentials -> Deactivate & Delete. Check CloudTrail.\n\n2. GitHub Token (ghp_/github_pat_):\n   Settings -> Developer settings -> Tokens -> Revoke immediately.\n\n3. Slack / API Token:\n   Regenerate in workspace app settings and invalidate old sessions.\n\n4. Committed to Git:\n   Rotate FIRST, then rewrite history with git-filter-repo.",
            actions = "Back to Prove|app://route/prove;Scan a diff|app://action/diff",
        )
    }

    private fun openVaultDialog() {
        val prefs = getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        val labelInput = EditText(this).apply { hint = "Label (e.g. prod-aws)" }
        val secretInput = EditText(this).apply {
            hint = "Secret to fingerprint (wiped immediately)"
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD
        }
        val container = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(48, 24, 48, 8)
            addView(labelInput)
            addView(secretInput)
        }
        AlertDialog.Builder(this)
            .setTitle("Register SHA-256 fingerprint")
            .setView(container)
            .setPositiveButton("Hash & wipe") { _, _ ->
                val label = labelInput.text?.toString()?.trim().orEmpty().ifBlank { "entry" }
                val raw = secretInput.text?.toString().orEmpty()
                secretInput.setText("")
                if (raw.length < 8) {
                    showPanel(
                        pillar = "measure",
                        nav = "VAULT",
                        badge = "TOO SHORT",
                        headline = "Use at least 8 chars.",
                        body = "Short inputs are weak fingerprints and rejected to prevent brute-force guessing.",
                        actions = "Try again|app://action/vault-register;Back|app://route/vault",
                    )
                    return@setPositiveButton
                }
                val digest = MessageDigest.getInstance("SHA-256")
                    .digest(raw.encodeToByteArray())
                    .take(8)
                    .joinToString("") { "%02x".format(it) }
                val existing = prefs.getString("vault_entries", "").orEmpty()
                val updated = (listOf("$label:$digest") + existing.lines().filter { it.isNotBlank() })
                    .take(12)
                    .joinToString("\n")
                prefs.edit().putString("vault_entries", updated).apply()
                showPanel(
                    pillar = "measure",
                    nav = "VAULT",
                    badge = "STORED HASH",
                    headline = "Fingerprint saved.",
                    body = "Raw input discarded.\n\nSAVED FINGERPRINTS (label:sha256-prefix):\n$updated",
                    actions = "Register another|app://action/vault-register;Measure|app://route/measure",
                )
            }
            .setNegativeButton("Cancel", null)
            .show()
    }

    private fun renderSettings() {
        val body = buildString {
            appendLine("Theme: ${currentTheme.uppercase()}")
            appendLine("Reduced motion: ${if (reducedMotion) "ON" else "OFF"}")
            appendLine("Local sound: ${if (localSound) "ON" else "OFF"}")
            appendLine("PII pack: ${if (piiPack) "ON" else "OFF"}")
            appendLine("Masked history: ${if (maskedHistory) "ON" else "OFF"}")
            appendLine("Second-opinion OCR: ${if (secondOpinionOcr) "ON (ML Kit AAR not bundled)" else "OFF (default)"}")
            appendLine()
            append("Gate G1: DEFERRED - unmeasured on device")
        }
        val actions = buildString {
            append("Theme (${currentTheme.uppercase()})|app://action/toggle-theme;")
            append("Motion (${if (reducedMotion) "ON" else "OFF"})|app://action/toggle-motion;")
            append("Sound (${if (localSound) "ON" else "OFF"})|app://action/toggle-sound;")
            append("PII (${if (piiPack) "ON" else "OFF"})|app://action/toggle-pii;")
            append("2nd OCR (${if (secondOpinionOcr) "ON" else "OFF"})|app://action/toggle-second-opinion;")
            append("Vault|app://route/vault;")
            append("Gallery|app://route/gallery;")
            append("Back|app://route/measure")
        }
        showPanel(
            pillar = "measure",
            nav = "SETTINGS",
            badge = "OFFLINE",
            headline = "Service panel.",
            body = body,
            actions = actions,
        )
    }

    private fun renderCurrentRoute() {
        when (currentRoute) {
            "triage" -> renderTriageCard()
            "settings" -> renderSettings()
            else -> {
                val pillar = when (currentRoute) {
                    "seal", "receipt" -> "seal"
                    "prove" -> "prove"
                    else -> "measure"
                }
                applySystemBarColors(pillar)
                currentHtml = nativeRenderRoute(
                    routeId = currentRoute.encodeToByteArray(),
                    theme = currentTheme.encodeToByteArray(),
                    score = lastScore,
                    findingCount = findings.size,
                    buildHash = buildHash.encodeToByteArray(),
                    sbomCount = 177,
                    irisActive = false,
                    cssHref = "styles/squint.css".encodeToByteArray(),
                )
                reloadVirtualPage()
            }
        }
    }

    private fun showPanel(
        pillar: String,
        nav: String,
        badge: String,
        headline: String,
        body: String,
        actions: String,
    ) {
        applySystemBarColors(pillar)
        currentHtml = nativeRenderPanel(
            pillar = pillar.encodeToByteArray(),
            theme = currentTheme.encodeToByteArray(),
            navLabel = nav.encodeToByteArray(),
            badge = badge.encodeToByteArray(),
            headline = headline.encodeToByteArray(),
            bodyText = body.encodeToByteArray(),
            actionsPipe = actions.encodeToByteArray(),
            cssHref = "styles/squint.css".encodeToByteArray(),
        )
        reloadVirtualPage()
    }

    private fun reloadVirtualPage() {
        renderTick += 1
        webView?.loadUrl("https://$VIRTUAL_HOST/?r=$renderTick")
    }

    private fun applySystemBarColors(pillar: String) {
        val (bgHex, darkIcons) = if (currentTheme == "night") {
            "#0E0E0D" to false
        } else {
            when (pillar) {
                "seal" -> "#1F3BFF" to false
                "prove" -> "#BFF3D2" to true
                else -> "#FF4B1F" to true
            }
        }
        val color = Color.parseColor(bgHex)
        @Suppress("DEPRECATION")
        window.statusBarColor = color
        @Suppress("DEPRECATION")
        window.navigationBarColor = color
        window.decorView.setBackgroundColor(color)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or
                WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
            window.insetsController?.setSystemBarsAppearance(if (darkIcons) mask else 0, mask)
        }
    }

    private fun showOfflineError(message: String) {
        val textView = TextView(this).apply {
            text = message
            setTextColor(Color.parseColor("#F2EEE6"))
            setBackgroundColor(Color.parseColor("#0E0E0D"))
            textSize = 14f
            setPadding(48, 96, 48, 96)
        }
        val scroll = ScrollView(this).apply {
            fitsSystemWindows = true
            setBackgroundColor(Color.parseColor("#0E0E0D"))
            addView(textView)
        }
        setContentView(scroll)
    }
}
