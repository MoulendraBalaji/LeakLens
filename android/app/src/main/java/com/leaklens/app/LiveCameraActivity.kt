package com.leaklens.app

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.ImageFormat
import android.graphics.Matrix
import android.graphics.Outline
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.graphics.SurfaceTexture
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.hardware.camera2.CameraCaptureSession
import android.hardware.camera2.CameraCharacteristics
import android.hardware.camera2.CameraDevice
import android.hardware.camera2.CameraManager
import android.hardware.camera2.CaptureRequest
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
import android.view.ViewOutlineProvider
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
 * Authentic, semi-rounded SQUINT Live Lens viewfinder (`Camera2` + `ImageReader`, in-memory only).
 *
 * - Floating `28dp` rounded live viewport card inside a dark bezel (no harsh boxy edges).
 * - Smooth rounded corner guide brackets (`Cap.ROUND` arcs).
 * - Bottom floating rounded pill dock with working Torch toggle, circular Squint shutter
 *   (with white flash feedback + haptic thud), and Front/Back lens flip.
 * - Bounds-checked YUV->RGB conversion (prevents crashes across MediaTek/Qualcomm/Tecno strides).
 * - Zero frames written to disk, zero third-party camera deps, zero network permissions.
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
    private lateinit var statusPill: TextView
    private lateinit var torchBtn: TextView
    private lateinit var flipBtn: TextView
    private lateinit var flashOverlay: View
    private lateinit var errorCard: LinearLayout
    private lateinit var errorText: TextView

    private var bgThread: HandlerThread? = null
    private var bgHandler: Handler? = null
    private var cameraDevice: CameraDevice? = null
    private var session: CameraCaptureSession? = null
    private var previewBuilder: CaptureRequest.Builder? = null
    private var imageReader: ImageReader? = null

    private val ocrBusy = AtomicBoolean(false)
    private val frameIntervalsMs = ArrayList<Float>(128)
    private val ocrLatenciesMs = ArrayList<Float>(64)
    private var lastFrameNs = 0L
    private var previewWidth = 640
    private var previewHeight = 480
    private var lensFacing = CameraCharacteristics.LENS_FACING_BACK
    private var torchOn = false
    private var hasFlash = false
    private var sensorOrientation = 90
    @Volatile private var latestRgb: ByteArray? = null
    @Volatile private var latestW = 0
    @Volatile private var latestH = 0

    private fun dp(v: Float): Int =
        TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, v, resources.displayMetrics).toInt()

    private fun roundedBg(fillHex: String, strokeHex: String, radiusDp: Float, strokeDp: Float = 1.5f): GradientDrawable =
        GradientDrawable().apply {
            shape = GradientDrawable.RECTANGLE
            cornerRadius = dp(radiusDp).toFloat()
            setColor(Color.parseColor(fillHex))
            setStroke(dp(strokeDp), Color.parseColor(strokeHex))
        }

    private fun circleBg(fillHex: String, strokeHex: String, strokeDp: Float = 2f): GradientDrawable =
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

        val viewportRadius = dp(28f).toFloat()
        textureView = TextureView(this)
        val brackets = RoundedBracketsView(this)
        flashOverlay = View(this).apply {
            setBackgroundColor(Color.parseColor("#F2EEE6"))
            alpha = 0f
            isClickable = false
        }

        scoreView = TextView(this).apply {
            text = "00"
            setTextColor(Color.parseColor("#F2EEE6"))
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            textSize = 18f
            background = roundedBg("#CC141413", "#55F2EEE6", 999f, 1.5f)
            setPadding(dp(14f), dp(8f), dp(14f), dp(8f))
            gravity = Gravity.CENTER
        }

        metaView = TextView(this).apply {
            text = "LIVE · IN-MEMORY"
            setTextColor(Color.parseColor("#F2EEE6"))
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            textSize = 11f
            letterSpacing = 0.04f
            background = roundedBg("#CC141413", "#44F2EEE6", 999f, 1.5f)
            setPadding(dp(14f), dp(8f), dp(14f), dp(8f))
        }

        val closeBtn = TextView(this).apply {
            text = "✕"
            setTextColor(Color.parseColor("#F2EEE6"))
            textSize = 17f
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
            gravity = Gravity.CENTER
            background = circleBg("#CC141413", "#55F2EEE6", 1.5f)
            contentDescription = "Close camera"
            setOnClickListener {
                persistTelemetry()
                setResult(RESULT_CANCELED)
                finish()
            }
        }

        val topHud = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            addView(scoreView)
            addView(metaView, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { leftMargin = dp(8f) })
            addView(View(this@LiveCameraActivity), LinearLayout.LayoutParams(0, 1, 1f))
            addView(closeBtn, LinearLayout.LayoutParams(dp(44f), dp(44f)))
        }

        statusPill = TextView(this).apply {
            text = "BEST-EFFORT OCR · ALIGN TEXT"
            setTextColor(Color.parseColor("#F2EEE6"))
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            textSize = 10f
            letterSpacing = 0.05f
            background = roundedBg("#CC141413", "#33F2EEE6", 999f, 1f)
            setPadding(dp(14f), dp(6f), dp(14f), dp(6f))
        }

        errorText = TextView(this).apply {
            text = "Camera unavailable."
            setTextColor(Color.parseColor("#F2EEE6"))
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            textSize = 12f
            gravity = Gravity.CENTER
        }
        errorCard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            background = roundedBg("#E61C1B1A", "#55F2EEE6", 24f, 1.5f)
            setPadding(dp(24f), dp(20f), dp(24f), dp(20f))
            visibility = View.GONE
            addView(errorText)
        }

        val viewportCard = FrameLayout(this).apply {
            background = roundedBg("#161615", "#2A2927", 28f, 1f)
            outlineProvider = object : ViewOutlineProvider() {
                override fun getOutline(view: View, outline: Outline) {
                    outline.setRoundRect(0, 0, view.width, view.height, viewportRadius)
                }
            }
            clipToOutline = true
            addView(textureView, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
            addView(brackets, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
            addView(flashOverlay, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
            addView(topHud, FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, Gravity.TOP).apply {
                setMargins(dp(14f), dp(14f), dp(14f), 0)
            })
            addView(statusPill, FrameLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT, Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL).apply {
                bottomMargin = dp(16f)
            })
            addView(errorCard, FrameLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT, Gravity.CENTER).apply {
                setMargins(dp(24f), 0, dp(24f), 0)
            })
        }

        torchBtn = TextView(this).apply {
            text = "FLASH"
            setTextColor(Color.parseColor("#F2EEE6"))
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            textSize = 10f
            gravity = Gravity.CENTER
            background = roundedBg("#242321", "#44F2EEE6", 999f, 1.5f)
            contentDescription = "Toggle camera flash"
            setOnClickListener { toggleTorch() }
        }

        val shutterCore = View(this).apply {
            background = GradientDrawable().apply {
                shape = GradientDrawable.RECTANGLE
                cornerRadius = dp(4f).toFloat()
                setColor(Color.parseColor("#111110"))
            }
        }
        val shutterBtn = FrameLayout(this).apply {
            background = circleBg("#FF4B1F", "#F2EEE6", 3.5f)
            contentDescription = "Capture and seal frame"
            addView(shutterCore, FrameLayout.LayoutParams(dp(26f), dp(9f), Gravity.CENTER))
            setOnTouchListener { v, ev ->
                when (ev.action) {
                    MotionEvent.ACTION_DOWN -> v.animate().scaleX(0.90f).scaleY(0.90f).setDuration(75).start()
                    MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> v.animate().scaleX(1f).scaleY(1f).setDuration(130).start()
                }
                false
            }
            setOnClickListener { captureAndFinish() }
        }

        flipBtn = TextView(this).apply {
            text = "FLIP"
            setTextColor(Color.parseColor("#F2EEE6"))
            typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
            textSize = 10f
            gravity = Gravity.CENTER
            background = roundedBg("#242321", "#44F2EEE6", 999f, 1.5f)
            contentDescription = "Switch front or rear camera"
            setOnClickListener { flipCamera() }
        }

        val dock = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            background = roundedBg("#E61A1918", "#33F2EEE6", 36f, 1.5f)
            setPadding(dp(18f), dp(10f), dp(18f), dp(10f))
            addView(torchBtn, LinearLayout.LayoutParams(dp(64f), dp(46f)))
            addView(shutterBtn, LinearLayout.LayoutParams(dp(72f), dp(72f)).apply {
                leftMargin = dp(22f)
                rightMargin = dp(22f)
            })
            addView(flipBtn, LinearLayout.LayoutParams(dp(64f), dp(46f)))
        }

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setBackgroundColor(Color.parseColor("#0E0E0D"))
            addView(viewportCard, LinearLayout.LayoutParams(MATCH_PARENT, 0, 1f).apply {
                setMargins(dp(10f), dp(8f), dp(10f), dp(12f))
            })
            addView(dock, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply {
                bottomMargin = dp(12f)
            })
        }

        ViewCompat.setOnApplyWindowInsetsListener(root) { v, insets ->
            val bars = insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout(),
            )
            val topPx = if (bars.top > 0) bars.top else getDimenPx("status_bar_height")
            v.setPadding(bars.left, topPx, bars.right, bars.bottom)
            insets
        }
        setContentView(root)
        ViewCompat.requestApplyInsets(root)
    }

    private fun getDimenPx(name: String): Int {
        val id = resources.getIdentifier(name, "dimen", "android")
        return if (id > 0) resources.getDimensionPixelSize(id) else 0
    }

    private fun captureAndFinish() {
        window.decorView.performHapticFeedback(HapticFeedbackConstants.LONG_PRESS)
        val snap = latestRgb
        if (snap == null) {
            statusPill.text = "WAITING FOR FRAME..."
            return
        }
        flashOverlay.alpha = 0.85f
        flashOverlay.animate().alpha(0f).setDuration(110).withEndAction {
            capturedRgb = snap
            capturedWidth = latestW
            capturedHeight = latestH
            persistTelemetry()
            setResult(RESULT_OK)
            finish()
        }.start()
    }

    private fun toggleTorch() {
        if (!hasFlash || lensFacing != CameraCharacteristics.LENS_FACING_BACK) {
            statusPill.text = "FLASH UNAVAILABLE ON THIS LENS"
            return
        }
        val b = previewBuilder ?: return
        val s = session ?: return
        torchOn = !torchOn
        try {
            b.set(CaptureRequest.FLASH_MODE, if (torchOn) CaptureRequest.FLASH_MODE_TORCH else CaptureRequest.FLASH_MODE_OFF)
            s.setRepeatingRequest(b.build(), null, bgHandler)
            torchBtn.background = if (torchOn) {
                roundedBg("#FF4B1F", "#111110", 999f, 1.5f)
            } else {
                roundedBg("#242321", "#44F2EEE6", 999f, 1.5f)
            }
            torchBtn.setTextColor(Color.parseColor(if (torchOn) "#111110" else "#F2EEE6"))
        } catch (_: Throwable) {
            torchOn = false
        }
    }

    private fun flipCamera() {
        window.decorView.performHapticFeedback(HapticFeedbackConstants.CLOCK_TICK)
        torchOn = false
        torchBtn.background = roundedBg("#242321", "#44F2EEE6", 999f, 1.5f)
        torchBtn.setTextColor(Color.parseColor("#F2EEE6"))
        lensFacing = if (lensFacing == CameraCharacteristics.LENS_FACING_BACK) {
            CameraCharacteristics.LENS_FACING_FRONT
        } else {
            CameraCharacteristics.LENS_FACING_BACK
        }
        closeCamera()
        val st = textureView.surfaceTexture
        if (st != null && textureView.isAvailable) {
            openCamera(st)
        }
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

    private fun configurePreviewTransform(viewW: Int, viewH: Int) {
        if (viewW <= 0 || viewH <= 0 || previewWidth <= 0 || previewHeight <= 0) return
        val swapped = sensorOrientation == 90 || sensorOrientation == 270
        val bufW = (if (swapped) previewHeight else previewWidth).toFloat()
        val bufH = (if (swapped) previewWidth else previewHeight).toFloat()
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
        val manager = getSystemService(Context.CAMERA_SERVICE) as? CameraManager ?: run {
            showCameraError("No camera service on this device.")
            return
        }
        val cameraId = try {
            manager.cameraIdList.firstOrNull { id ->
                manager.getCameraCharacteristics(id).get(CameraCharacteristics.LENS_FACING) == lensFacing
            } ?: manager.cameraIdList.firstOrNull()
        } catch (t: Throwable) {
            showCameraError("Camera error: ${t.javaClass.simpleName}")
            return
        } ?: run {
            showCameraError("No camera hardware found.")
            return
        }

        try {
            val chars = manager.getCameraCharacteristics(cameraId)
            hasFlash = chars.get(CameraCharacteristics.FLASH_INFO_AVAILABLE) == true
            sensorOrientation = chars.get(CameraCharacteristics.SENSOR_ORIENTATION) ?: 90
            runOnUiThread {
                torchBtn.alpha = if (hasFlash && lensFacing == CameraCharacteristics.LENS_FACING_BACK) 1f else 0.45f
                configurePreviewTransform(textureView.width, textureView.height)
            }
        } catch (_: Throwable) {}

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
                        runOnUiThread { errorCard.visibility = View.GONE }
                        try {
                            val req = device.createCaptureRequest(CameraDevice.TEMPLATE_PREVIEW).apply {
                                addTarget(previewSurface)
                                addTarget(reader.surface)
                                set(CaptureRequest.CONTROL_AF_MODE, CaptureRequest.CONTROL_AF_MODE_CONTINUOUS_PICTURE)
                            }
                            previewBuilder = req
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
                                    override fun onConfigureFailed(cap: CameraCaptureSession) {
                                        showCameraError("Camera session failed to configure.")
                                    }
                                },
                                bgHandler,
                            )
                        } catch (t: Throwable) {
                            showCameraError("Preview failed: ${t.javaClass.simpleName}")
                        }
                    }
                    override fun onDisconnected(device: CameraDevice) {
                        device.close()
                        cameraDevice = null
                    }
                    override fun onError(device: CameraDevice, error: Int) {
                        device.close()
                        cameraDevice = null
                        showCameraError("Camera error code $error.")
                    }
                },
                bgHandler,
            )
        } catch (t: Throwable) {
            showCameraError("Camera open failed: ${t.javaClass.simpleName}")
        }
    }

    private fun showCameraError(msg: String) {
        runOnUiThread {
            errorText.text = msg
            errorCard.visibility = View.VISIBLE
        }
    }

    private fun closeCamera() {
        previewBuilder = null
        try { session?.close() } catch (_: Throwable) {}
        session = null
        try { cameraDevice?.close() } catch (_: Throwable) {}
        cameraDevice = null
        try { imageReader?.close() } catch (_: Throwable) {}
        imageReader = null
    }

    private fun processFrame(image: Image) {
        try {
            val rgb = yuv420ToRgbSafe(image, strideStep = 2) ?: return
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
            val thermal = thermalStatusLabel()
            runOnUiThread {
                scoreView.text = score.toString().padStart(2, '0')
                scoreView.background = if (findings > 0) {
                    roundedBg("#FF4B1F", "#111110", 999f, 1.5f)
                } else {
                    roundedBg("#CC141413", "#55F2EEE6", 999f, 1.5f)
                }
                scoreView.setTextColor(Color.parseColor(if (findings > 0) "#111110" else "#F2EEE6"))
                metaView.text = "$findings HIT · ${elapsedMs.toInt()}ms"
                statusPill.text = if (findings > 0) "SECRET SHAPED · $thermal" else "BEST-EFFORT OCR · $thermal"
            }
        } catch (_: Throwable) {
            // Never crash live camera loop on a single malformed frame.
        } finally {
            image.close()
            ocrBusy.set(false)
        }
    }

    private fun yuv420ToRgbSafe(image: Image, strideStep: Int): ByteArray? {
        if (image.planes.size < 3 || strideStep <= 0) return null
        val w = image.width / strideStep
        val h = image.height / strideStep
        if (w <= 0 || h <= 0) return null
        val out = ByteArray(w * h * 3)
        val yPlane = image.planes[0]
        val uPlane = image.planes[1]
        val vPlane = image.planes[2]
        val yBuf = yPlane.buffer
        val uBuf = uPlane.buffer
        val vBuf = vPlane.buffer
        val yCap = yBuf.limit()
        val uCap = uBuf.limit()
        val vCap = vBuf.limit()
        var pos = 0
        for (y in 0 until h) {
            val sy = y * strideStep
            for (x in 0 until w) {
                val sx = x * strideStep
                val yi = sy * yPlane.rowStride + sx * yPlane.pixelStride
                val uvIdx = (sy / 2) * uPlane.rowStride + (sx / 2) * uPlane.pixelStride
                val vvIdx = (sy / 2) * vPlane.rowStride + (sx / 2) * vPlane.pixelStride
                if (yi >= yCap || uvIdx >= uCap || vvIdx >= vCap) return null
                val yv = (yBuf.get(yi).toInt() and 0xFF)
                val uv = (uBuf.get(uvIdx).toInt() and 0xFF) - 128
                val vv = (vBuf.get(vvIdx).toInt() and 0xFF) - 128
                out[pos++] = (yv + 1.402f * vv).toInt().coerceIn(0, 255).toByte()
                out[pos++] = (yv - 0.34414f * uv - 0.71414f * vv).toInt().coerceIn(0, 255).toByte()
                out[pos++] = (yv + 1.772f * uv).toInt().coerceIn(0, 255).toByte()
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

/** Smooth rounded corner viewfinder guide brackets (zero sharp boxy corners). */
private class RoundedBracketsView(context: Context) : View(context) {
    private val d = context.resources.displayMetrics.density
    private val arm = 28f * d
    private val r = 18f * d
    private val inset = 22f * d
    private val topInset = 76f * d
    private val bottomInset = 64f * d
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.parseColor("#CCFF4B1F")
        style = Paint.Style.STROKE
        strokeWidth = 3f * d
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }
    private val path = Path()
    private val arc = RectF()

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val l = inset
        val t = topInset
        val right = width - inset
        val b = height - bottomInset
        if (right - l < arm * 2 || b - t < arm * 2) return
        val dia = r * 2f

        // Top-left
        path.reset()
        path.moveTo(l, t + arm)
        path.lineTo(l, t + r)
        arc.set(l, t, l + dia, t + dia)
        path.arcTo(arc, 180f, 90f)
        path.lineTo(l + arm, t)
        canvas.drawPath(path, paint)

        // Top-right
        path.reset()
        path.moveTo(right - arm, t)
        path.lineTo(right - r, t)
        arc.set(right - dia, t, right, t + dia)
        path.arcTo(arc, 270f, 90f)
        path.lineTo(right, t + arm)
        canvas.drawPath(path, paint)

        // Bottom-left
        path.reset()
        path.moveTo(l, b - arm)
        path.lineTo(l, b - r)
        arc.set(l, b - dia, l + dia, b)
        path.arcTo(arc, 180f, -90f)
        path.lineTo(l + arm, b)
        canvas.drawPath(path, paint)

        // Bottom-right
        path.reset()
        path.moveTo(right - arm, b)
        path.lineTo(right - r, b)
        arc.set(right - dia, b - dia, right, b)
        path.arcTo(arc, 90f, -90f)
        path.lineTo(right, b - arm)
        canvas.drawPath(path, paint)
    }
}
