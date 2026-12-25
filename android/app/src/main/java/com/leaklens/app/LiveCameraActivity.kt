package com.leaklens.app

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.ImageFormat
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.SurfaceTexture
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.hardware.camera2.CameraCaptureSession
import android.hardware.camera2.CameraCharacteristics
import android.hardware.camera2.CameraDevice
import android.hardware.camera2.CameraManager
import android.media.Image
import android.media.ImageReader
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.HandlerThread
import android.os.PowerManager
import android.util.TypedValue
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import android.view.Surface
import android.view.TextureView
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import androidx.activity.ComponentActivity
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import org.json.JSONObject
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.math.max

/**
 * Full-bleed SQUINT Live Lens viewfinder (`Camera2` + `ImageReader` in-memory only).
 *
 * - Aspect-fill transform keeps preview undistorted on tall displays.
 * - Zero heavy dark boxes or stock grey buttons: minimal floating pills,
 *   Flare-orange corner brackets, circular Squint shutter, and real WindowInsets.
 * - Zero frames persisted to disk; zero third-party camera deps; zero network.
 */
class LiveCameraActivity : ComponentActivity() {
    companion object {
        init {
            System.loadLibrary("leaklens_jni")
        }

        @Volatile var lastPreviewFpsP50: Float = 0f
        @Volatile var lastPreviewFpsP95: Float = 0f
        @Volatile var lastJankPct: Float = 0f
        @Volatile var lastOcrP50Ms: Float = 0f
        @Volatile var lastOcrP95Ms: Float = 0f
        @Volatile var lastThermalCollapse: Boolean = false
        @Volatile var capturedRgb: ByteArray? = null
        @Volatile var capturedWidth: Int = 0
        @Volatile var capturedHeight: Int = 0
    }

    private external fun nativeScanRgb(width: Int, height: Int, rgbBytes: ByteArray): ByteArray

    private lateinit var textureView: TextureView
    private lateinit var scoreView: TextView
    private lateinit var metaView: TextView
    private lateinit var densityBadge: TextView
    private var bgThread: HandlerThread? = null
    private var bgHandler: Handler? = null
    private var cameraDevice: CameraDevice? = null
    private var session: CameraCaptureSession? = null
    private var imageReader: ImageReader? = null

    private val ocrBusy = AtomicBoolean(false)
    private val frameIntervalsMs = ArrayList<Float>(128)
    private val ocrLatenciesMs = ArrayList<Float>(64)
    private var lastFrameNs = 0L
    private var previewWidth = 640
    private var previewHeight = 480
    @Volatile private var latestRgb: ByteArray? = null
    @Volatile private var latestW = 0
    @Volatile private var latestH = 0

    private fun dp(v: Float): Int =
        TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, v, resources.displayMetrics).toInt()

    private fun pillBg(fillHex: String, strokeHex: String, strokeDp: Float = 2f): GradientDrawable =
        GradientDrawable().apply {
            shape = GradientDrawable.RECTANGLE
            cornerRadius = dp(999f).toFloat()
            setColor(Color.parseColor(fillHex))
            setStroke(dp(strokeDp), Color.parseColor(strokeHex))
        }

    private fun circleBg(fillHex: String, strokeHex: String, strokeDp: Float = 3f): GradientDrawable =
        GradientDrawable().apply {
            shape = GradientDrawable.OVAL
            setColor(Color.parseColor(fillHex))
            setStroke(dp(strokeDp), Color.parseColor(strokeHex))
        }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        WindowCompat.setDecorFitsSystemWindows(window, false)
        window.decorView.setBackgroundColor(Color.parseColor("#0E0E0D"))
        WindowInsetsControllerCompat(window, window.decorView).apply {
            isAppearanceLightStatusBars = false
            isAppearanceLightNavigationBars = false
        }

        textureView = TextureView(this)
        val brackets = ViewfinderBracketsView(this)

        scoreView = TextView(this).apply {
            text = "00"
            setTextColor(Color.parseColor("#111110"))
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            textSize = 20f
            background = pillBg("#FF4B1F", "#111110", 2f)
            setPadding(dp(16f), dp(8f), dp(16f), dp(8f))
            gravity = Gravity.CENTER
        }

        metaView = TextView(this).apply {
            text = "LIVE · IN-MEMORY ONLY"
            setTextColor(Color.parseColor("#F2EEE6"))
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            textSize = 11f
            letterSpacing = 0.04f
            background = pillBg("#B30E0E0D", "#F2EEE6", 1.5f)
            setPadding(dp(14f), dp(8f), dp(14f), dp(8f))
        }

        densityBadge = TextView(this).apply {
            text = "BEST-EFFORT OCR"
            setTextColor(Color.parseColor("#F2EEE6"))
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            textSize = 10f
            letterSpacing = 0.05f
            background = pillBg("#B30E0E0D", "#55F2EEE6", 1f)
            setPadding(dp(12f), dp(5f), dp(12f), dp(5f))
        }

        val closeBtn = TextView(this).apply {
            text = "✕"
            setTextColor(Color.parseColor("#F2EEE6"))
            textSize = 18f
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
            gravity = Gravity.CENTER
            background = circleBg("#B30E0E0D", "#F2EEE6", 2f)
            contentDescription = "Close camera"
            setOnClickListener {
                persistTelemetry()
                setResult(RESULT_CANCELED)
                finish()
            }
        }

        val topRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            addView(scoreView)
            addView(
                metaView,
                LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { leftMargin = dp(10f) },
            )
            addView(View(this@LiveCameraActivity), LinearLayout.LayoutParams(0, 1, 1f))
            addView(closeBtn, LinearLayout.LayoutParams(dp(44f), dp(44f)))
        }

        // Floating circular shutter button with Squint horizontal bar core.
        val shutterCore = View(this).apply {
            background = GradientDrawable().apply {
                shape = GradientDrawable.RECTANGLE
                setColor(Color.parseColor("#111110"))
            }
        }
        val shutterBtn = FrameLayout(this).apply {
            background = circleBg("#FF4B1F", "#F2EEE6", 4f)
            contentDescription = "Capture and seal frame"
            addView(shutterCore, FrameLayout.LayoutParams(dp(28f), dp(10f), Gravity.CENTER))
            setOnTouchListener { v, ev ->
                when (ev.action) {
                    MotionEvent.ACTION_DOWN -> v.animate().scaleX(0.92f).scaleY(0.92f).setDuration(80).start()
                    MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> v.animate().scaleX(1f).scaleY(1f).setDuration(120).start()
                }
                false
            }
            setOnClickListener {
                performHapticFeedback(HapticFeedbackConstants.LONG_PRESS)
                capturedRgb = latestRgb
                capturedWidth = latestW
                capturedHeight = latestH
                persistTelemetry()
                setResult(if (capturedRgb != null) RESULT_OK else RESULT_CANCELED)
                finish()
            }
        }

        val shutterLabel = TextView(this).apply {
            text = "CAPTURE & SEAL"
            setTextColor(Color.parseColor("#F2EEE6"))
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            textSize = 11f
            letterSpacing = 0.08f
            gravity = Gravity.CENTER
            background = pillBg("#B30E0E0D", "#55F2EEE6", 1f)
            setPadding(dp(14f), dp(6f), dp(14f), dp(6f))
        }

        val bottomCol = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            addView(densityBadge, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { bottomMargin = dp(14f) })
            addView(shutterBtn, LinearLayout.LayoutParams(dp(76f), dp(76f)))
            addView(shutterLabel, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { topMargin = dp(12f) })
        }

        val root = FrameLayout(this).apply {
            setBackgroundColor(Color.parseColor("#0E0E0D"))
            addView(textureView, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
            addView(brackets, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
            addView(topRow, FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, Gravity.TOP))
            addView(bottomCol, FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, Gravity.BOTTOM))
        }

        ViewCompat.setOnApplyWindowInsetsListener(root) { _, insets ->
            val bars = insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout(),
            )
            topRow.setPadding(bars.left + dp(16f), bars.top + dp(14f), bars.right + dp(16f), dp(8f))
            bottomCol.setPadding(bars.left + dp(16f), dp(8f), bars.right + dp(16f), bars.bottom + dp(24f))
            brackets.setSafeInsets(bars.left, bars.top + dp(72f), bars.right, bars.bottom + dp(156f))
            insets
        }
        setContentView(root)
        ViewCompat.requestApplyInsets(root)
    }

    override fun onResume() {
        super.onResume()
        startBgThread()
        if (textureView.isAvailable) {
            configurePreviewTransform(textureView.width, textureView.height)
            openCamera(textureView.surfaceTexture ?: return)
        } else {
            textureView.surfaceTextureListener = object : TextureView.SurfaceTextureListener {
                override fun onSurfaceTextureAvailable(surface: SurfaceTexture, w: Int, h: Int) {
                    configurePreviewTransform(w, h)
                    openCamera(surface)
                }
                override fun onSurfaceTextureSizeChanged(surface: SurfaceTexture, w: Int, h: Int) {
                    configurePreviewTransform(w, h)
                }
                override fun onSurfaceTextureDestroyed(surface: SurfaceTexture): Boolean = true
                override fun onSurfaceTextureUpdated(surface: SurfaceTexture) {
                    recordPreviewTick()
                }
            }
        }
    }

    override fun onPause() {
        persistTelemetry()
        closeCamera()
        stopBgThread()
        super.onPause()
    }

    override fun onDestroy() {
        latestRgb = null
        super.onDestroy()
    }

    /** Center-crop aspect-fill matrix so the 4:3 sensor never stretches on tall phones. */
    private fun configurePreviewTransform(viewW: Int, viewH: Int) {
        if (viewW <= 0 || viewH <= 0 || previewWidth <= 0 || previewHeight <= 0) return
        val bufW = previewHeight.toFloat() // Portrait orientation swaps sensor dims.
        val bufH = previewWidth.toFloat()
        val scale = max(viewW / bufW, viewH / bufH)
        val scaledW = bufW * scale
        val scaledH = bufH * scale
        val dx = (viewW - scaledW) / 2f
        val dy = (viewH - scaledH) / 2f
        val matrix = Matrix().apply {
            setScale(scaledW / viewW, scaledH / viewH)
            postTranslate(dx, dy)
        }
        textureView.setTransform(matrix)
    }

    private fun startBgThread() {
        bgThread = HandlerThread("LeakLensOcr").also {
            it.start()
            bgHandler = Handler(it.looper)
        }
    }

    private fun stopBgThread() {
        bgThread?.quitSafely()
        try {
            bgThread?.join(500)
        } catch (_: InterruptedException) {}
        bgThread = null
        bgHandler = null
    }

    @SuppressLint("MissingPermission")
    private fun openCamera(surfaceTexture: SurfaceTexture) {
        val manager = getSystemService(Context.CAMERA_SERVICE) as? CameraManager ?: return
        val cameraId = manager.cameraIdList.firstOrNull { id ->
            manager.getCameraCharacteristics(id)
                .get(CameraCharacteristics.LENS_FACING) == CameraCharacteristics.LENS_FACING_BACK
        } ?: manager.cameraIdList.firstOrNull() ?: return

        surfaceTexture.setDefaultBufferSize(previewWidth, previewHeight)
        val previewSurface = Surface(surfaceTexture)
        val reader = ImageReader.newInstance(previewWidth, previewHeight, ImageFormat.YUV_420_888, 2).apply {
            setOnImageAvailableListener({ r ->
                val img = r.acquireLatestImage() ?: return@setOnImageAvailableListener
                processFrame(img)
            }, bgHandler)
        }
        imageReader = reader

        try {
            manager.openCamera(
                cameraId,
                object : CameraDevice.StateCallback() {
                    override fun onOpened(device: CameraDevice) {
                        cameraDevice = device
                        try {
                            val req = device.createCaptureRequest(CameraDevice.TEMPLATE_PREVIEW).apply {
                                addTarget(previewSurface)
                                addTarget(reader.surface)
                            }
                            @Suppress("DEPRECATION")
                            device.createCaptureSession(
                                listOf(previewSurface, reader.surface),
                                object : CameraCaptureSession.StateCallback() {
                                    override fun onConfigured(cap: CameraCaptureSession) {
                                        session = cap
                                        try {
                                            cap.setRepeatingRequest(req.build(), null, bgHandler)
                                        } catch (_: Throwable) {}
                                    }
                                    override fun onConfigureFailed(cap: CameraCaptureSession) {}
                                },
                                bgHandler,
                            )
                        } catch (_: Throwable) {}
                    }
                    override fun onDisconnected(device: CameraDevice) {
                        device.close()
                        cameraDevice = null
                    }
                    override fun onError(device: CameraDevice, error: Int) {
                        device.close()
                        cameraDevice = null
                    }
                },
                bgHandler,
            )
        } catch (t: Throwable) {
            runOnUiThread { metaView.text = "CAM ERR: ${t.javaClass.simpleName}" }
        }
    }

    private fun closeCamera() {
        try { session?.close() } catch (_: Throwable) {}
        session = null
        try { cameraDevice?.close() } catch (_: Throwable) {}
        cameraDevice = null
        try { imageReader?.close() } catch (_: Throwable) {}
        imageReader = null
    }

    private fun processFrame(image: Image) {
        try {
            val rgb = yuv420ToRgb(image, strideStep = 2)
            val w = image.width / 2
            val h = image.height / 2
            latestRgb = rgb
            latestW = w
            latestH = h
            if (!ocrBusy.compareAndSet(false, true)) return
            val startedNs = System.nanoTime()
            val json = nativeScanRgb(w, h, rgb).decodeToString()
            val elapsedMs = (System.nanoTime() - startedNs) / 1_000_000f
            synchronized(ocrLatenciesMs) {
                if (ocrLatenciesMs.size >= 64) ocrLatenciesMs.removeAt(0)
                ocrLatenciesMs.add(elapsedMs)
            }
            val obj = try { JSONObject(json) } catch (_: Throwable) { JSONObject() }
            val score = obj.optInt("score", 0)
            val findings = obj.optInt("finding_count", 0)
            val lines = obj.optInt("line_count", 0)
            val thermal = thermalStatusLabel()
            runOnUiThread {
                scoreView.text = score.toString().padStart(2, '0')
                metaView.text = "$findings HIT · ${lines}L · ${elapsedMs.toInt()}ms"
                densityBadge.text = if (findings > 0) "SECRET SHAPED DETECTED · $thermal" else "BEST-EFFORT OCR · $thermal"
            }
        } finally {
            image.close()
            ocrBusy.set(false)
        }
    }

    private fun yuv420ToRgb(image: Image, strideStep: Int): ByteArray {
        val w = image.width / strideStep
        val h = image.height / strideStep
        val out = ByteArray(w * h * 3)
        val yPlane = image.planes[0]
        val uPlane = image.planes[1]
        val vPlane = image.planes[2]
        val yBuf = yPlane.buffer
        val uBuf = uPlane.buffer
        val vBuf = vPlane.buffer
        var pos = 0
        for (y in 0 until h) {
            val sy = y * strideStep
            for (x in 0 until w) {
                val sx = x * strideStep
                val yi = sy * yPlane.rowStride + sx * yPlane.pixelStride
                val uvIdx = (sy / 2) * uPlane.rowStride + (sx / 2) * uPlane.pixelStride
                val vvIdx = (sy / 2) * vPlane.rowStride + (sx / 2) * vPlane.pixelStride
                val yv = (yBuf.get(yi).toInt() and 0xFF)
                val uv = (uBuf.get(uvIdx).toInt() and 0xFF) - 128
                val vv = (vBuf.get(vvIdx).toInt() and 0xFF) - 128
                val r = (yv + 1.402f * vv).toInt().coerceIn(0, 255)
                val g = (yv - 0.34414f * uv - 0.71414f * vv).toInt().coerceIn(0, 255)
                val b = (yv + 1.772f * uv).toInt().coerceIn(0, 255)
                out[pos++] = r.toByte()
                out[pos++] = g.toByte()
                out[pos++] = b.toByte()
            }
        }
        return out
    }

    private fun recordPreviewTick() {
        val now = System.nanoTime()
        if (lastFrameNs > 0) {
            val dtMs = (now - lastFrameNs) / 1_000_000f
            if (dtMs in 1f..500f) {
                synchronized(frameIntervalsMs) {
                    if (frameIntervalsMs.size >= 128) frameIntervalsMs.removeAt(0)
                    frameIntervalsMs.add(dtMs)
                }
            }
        }
        lastFrameNs = now
    }

    private fun thermalStatusLabel(): String {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) return "THERMAL N/A"
        val pm = getSystemService(Context.POWER_SERVICE) as? PowerManager ?: return "THERMAL N/A"
        return when (pm.currentThermalStatus) {
            PowerManager.THERMAL_STATUS_NONE -> "COOL"
            PowerManager.THERMAL_STATUS_LIGHT -> "WARM"
            PowerManager.THERMAL_STATUS_MODERATE -> "MOD"
            PowerManager.THERMAL_STATUS_SEVERE -> "HOT"
            else -> "CRIT"
        }
    }

    private fun persistTelemetry() {
        val fpsSamples = synchronized(frameIntervalsMs) { frameIntervalsMs.map { 1000f / it }.sorted() }
        val jankPct = synchronized(frameIntervalsMs) {
            if (frameIntervalsMs.isEmpty()) 0f
            else frameIntervalsMs.count { it > 20f } * 100f / frameIntervalsMs.size
        }
        val ocrSamples = synchronized(ocrLatenciesMs) { ocrLatenciesMs.sorted() }
        if (fpsSamples.isNotEmpty()) {
            lastPreviewFpsP50 = percentile(fpsSamples, 0.50f)
            lastPreviewFpsP95 = percentile(fpsSamples, 0.05f)
            lastJankPct = jankPct
            lastThermalCollapse = lastPreviewFpsP95 < 20f
        }
        if (ocrSamples.isNotEmpty()) {
            lastOcrP50Ms = percentile(ocrSamples, 0.50f)
            lastOcrP95Ms = percentile(ocrSamples, 0.95f)
        }
    }

    private fun percentile(sorted: List<Float>, p: Float): Float {
        if (sorted.isEmpty()) return 0f
        val idx = ((sorted.size - 1) * p).toInt().coerceIn(0, sorted.lastIndex)
        return sorted[idx]
    }
}

/** Draws clean 4-corner SQUINT Flare-orange viewfinder brackets (zero heavy box chrome). */
private class ViewfinderBracketsView(context: Context) : View(context) {
    private val density = context.resources.displayMetrics.density
    private val strokePx = 4f * density
    private val armPx = 30f * density
    private val marginPx = 24f * density
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.parseColor("#FF4B1F")
        style = Paint.Style.STROKE
        strokeWidth = strokePx
        strokeCap = Paint.Cap.SQUARE
    }
    private var insL = 0f
    private var insT = 0f
    private var insR = 0f
    private var insB = 0f

    fun setSafeInsets(left: Int, top: Int, right: Int, bottom: Int) {
        insL = left.toFloat()
        insT = top.toFloat()
        insR = right.toFloat()
        insB = bottom.toFloat()
        invalidate()
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val l = insL + marginPx
        val t = insT + marginPx
        val r = width - insR - marginPx
        val b = height - insB - marginPx
        if (r - l < armPx * 2 || b - t < armPx * 2) return
        // Top-left
        canvas.drawLine(l, t, l + armPx, t, paint)
        canvas.drawLine(l, t, l, t + armPx, paint)
        // Top-right
        canvas.drawLine(r - armPx, t, r, t, paint)
        canvas.drawLine(r, t, r, t + armPx, paint)
        // Bottom-left
        canvas.drawLine(l, b, l + armPx, b, paint)
        canvas.drawLine(l, b - armPx, l, b, paint)
        // Bottom-right
        canvas.drawLine(r - armPx, b, r, b, paint)
        canvas.drawLine(r, b - armPx, r, b, paint)
    }
}
