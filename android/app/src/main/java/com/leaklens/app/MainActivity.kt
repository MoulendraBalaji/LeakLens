package com.leaklens.app

import android.app.Activity
import android.app.AlertDialog
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.text.InputType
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
        private const val MAX_SCAN_BYTES = 512 * 1024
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

    private var activeInput: String = ""
    private var lastRedacted: String = ""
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
        if (requestCode == REQ_PICK_FILE && resultCode == RESULT_OK) {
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
    }

    override fun onDestroy() {
        // Clear ephemeral raw text held in memory on teardown.
        activeInput = ""
        lastRedacted = ""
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
            "look", "paste" -> openScanDialog("Paste text to scan", readClipboardText())
            "diff" -> openScanDialog("Paste git diff to scan", readClipboardText())
            "file" -> launchFilePicker()
            "photo" -> showPanel(
                pillar = "measure",
                nav = "PHOTO OCR",
                badge = "G1 DEFERRED",
                headline = "Camera OCR not wired yet.",
                body = "This Beta APK runs the full pure-Rust text scanner (42 rules), redaction engine, receipt generator, and offline Prove checks.\n\nCameraX + embedded ppocrv6-tiny OCR binding is not yet linked into this native shell.\n\nGate G1: DEFERRED - unmeasured on device.",
                actions = "Scan pasted text|app://action/paste;Pick text file|app://action/file;Back to Measure|app://route/measure",
            )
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
        val meta = nativeVersion().decodeToString()
        val body = buildString {
            appendLine("DEVICE: ${Build.MANUFACTURER} ${Build.MODEL}")
            appendLine("ANDROID: ${Build.VERSION.RELEASE} (SDK ${Build.VERSION.SDK_INT})")
            appendLine("ABI: ${Build.SUPPORTED_ABIS.joinToString(", ")}")
            appendLine("ENGINE: $meta")
            appendLine()
            appendLine("GATE G1: DEFERRED - unmeasured on device")
            append("Full camera/OCR latency p50/p95 + thermal benchmark runs once CameraX + ppocrv6-tiny are linked into the native shell.")
        }
        showPanel(
            pillar = "prove",
            nav = "DEVICE CHECK",
            badge = "G1 DEFERRED",
            headline = "Local check.",
            body = body,
            actions = "Airplane Test|app://action/airplane-test;Runbooks|app://action/runbooks;Back|app://route/prove",
        )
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
            appendLine()
            append("Gate G1: DEFERRED - unmeasured on device")
        }
        val actions = buildString {
            append("Theme (${currentTheme.uppercase()})|app://action/toggle-theme;")
            append("Motion (${if (reducedMotion) "ON" else "OFF"})|app://action/toggle-motion;")
            append("Sound (${if (localSound) "ON" else "OFF"})|app://action/toggle-sound;")
            append("PII (${if (piiPack) "ON" else "OFF"})|app://action/toggle-pii;")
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
