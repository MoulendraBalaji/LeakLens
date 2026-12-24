package com.leaklens.app

import android.annotation.SuppressLint
import android.app.Activity
import android.content.Context
import android.graphics.Color
import android.graphics.ImageFormat
import android.graphics.SurfaceTexture
import android.graphics.Typeface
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
import android.view.Gravity
import android.view.Surface
import android.view.TextureView
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.Button
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import org.json.JSONObject
import java.util.concurrent.atomic.AtomicBoolean

/**
 * In-memory Camera2 + ImageReader live capture running frames straight through
 * Rust `paddle-rten` OCR (`nativeScanRgb`). Zero third-party camera dependencies,
 * zero frames written to disk, zero network permissions.
 */
class LiveCameraActivity : Activity() {
    companion object {
        init {
            System.loadLibrary("leaklens_jni")
        }

        // Ephemeral in-memory telemetry shared back to MainActivity for Device Check export.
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
    private lateinit var statusView: TextView
    private lateinit var scoreView: TextView
    private var bgThread: HandlerThread? = null
    private var bgHandler: Handler? = null
    private var cameraDevice: CameraDevice? = null
    private var session: CameraCaptureSession? = null
    private var imageReader: ImageReader? = null

    private val ocrBusy = AtomicBoolean(false)
    private val frameIntervalsMs = ArrayList<Float>(128)
    private val ocrLatenciesMs = ArrayList<Float>(64)
    private var lastFrameNs = 0L
    @Volatile private var latestRgb: ByteArray? = null
    @Volatile private var latestW = 0
    @Volatile private var latestH = 0

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.statusBarColor = Color.parseColor("#0E0E0D")
        window.navigationBarColor = Color.parseColor("#0E0E0D")

        textureView = TextureView(this)
        scoreView = TextView(this).apply {
            text = "00"
            setTextColor(Color.parseColor("#FF4B1F"))
            typeface = Typeface.MONOSPACE
            textSize = 44f
        }
        statusView = TextView(this).apply {
            text = "SQUINT LIVE · IN-MEMORY OCR · BEST-EFFORT"
            setTextColor(Color.parseColor("#F2EEE6"))
            typeface = Typeface.MONOSPACE
            textSize = 11f
        }

        val topBar = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setBackgroundColor(Color.parseColor("#CC0E0E0D"))
            setPadding(32, 64, 32, 24)
            gravity = Gravity.CENTER_VERTICAL
            addView(scoreView)
            addView(
                statusView,
                LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { leftMargin = 24 },
            )
        }

        val captureBtn = Button(this).apply {
            text = "CAPTURE & SEAL"
            setTextColor(Color.parseColor("#111110"))
            setBackgroundColor(Color.parseColor("#FF4B1F"))
            setOnClickListener {
                capturedRgb = latestRgb
                capturedWidth = latestW
                capturedHeight = latestH
                persistTelemetry()
                setResult(if (capturedRgb != null) RESULT_OK else RESULT_CANCELED)
                finish()
            }
        }
        val closeBtn = Button(this).apply {
            text = "CLOSE"
            setTextColor(Color.parseColor("#F2EEE6"))
            setBackgroundColor(Color.parseColor("#2A2927"))
            setOnClickListener {
                persistTelemetry()
                setResult(RESULT_CANCELED)
                finish()
            }
        }
        val bottomBar = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setBackgroundColor(Color.parseColor("#CC0E0D"))
            setPadding(24, 24, 24, 64)
            addView(captureBtn, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { rightMargin = 12 })
            addView(closeBtn, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { leftMargin = 12 })
        }

        val root = FrameLayout(this).apply {
            setBackgroundColor(Color.parseColor("#0E0E0D"))
            addView(textureView, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
            addView(topBar, FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, Gravity.TOP))
            addView(bottomBar, FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, Gravity.BOTTOM))
        }
        setContentView(root)
    }

    override fun onResume() {
        super.onResume()
        startBgThread()
        if (textureView.isAvailable) {
            openCamera(textureView.surfaceTexture ?: return)
        } else {
            textureView.surfaceTextureListener = object : TextureView.SurfaceTextureListener {
                override fun onSurfaceTextureAvailable(surface: SurfaceTexture, w: Int, h: Int) {
                    openCamera(surface)
                }
                override fun onSurfaceTextureSizeChanged(surface: SurfaceTexture, w: Int, h: Int) {}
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

        surfaceTexture.setDefaultBufferSize(640, 480)
        val previewSurface = Surface(surfaceTexture)
        val reader = ImageReader.newInstance(640, 480, ImageFormat.YUV_420_888, 2).apply {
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
            runOnUiThread {
                statusView.text = "Camera error: ${t.javaClass.simpleName}"
            }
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
            val rgb = yuv420ToRgb(image, strideStep = 2) // 320x240 in-memory for real-time speed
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
                statusView.text = "FINDINGS $findings · LINES $lines · ${elapsedMs.toInt()}ms · $thermal"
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
            else -> "CRITICAL"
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
            lastPreviewFpsP95 = percentile(fpsSamples, 0.05f) // low tail FPS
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
