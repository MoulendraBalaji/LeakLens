import 'dart:async';
import 'dart:io';

import 'package:camera/camera.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:image_picker/image_picker.dart';
import 'package:permission_handler/permission_handler.dart';

import '../l10n/gen/app_localizations.dart';
import '../models/finding.dart';
import '../providers/scan_providers.dart';
import '../services/barcode_service.dart';
import '../services/image_preprocessor.dart';
import '../services/ocr_service.dart';
import '../services/ocr_text_cleaner.dart';
import '../services/report_exporter.dart';
import '../services/secure_clipboard.dart';
import '../theme/neo_theme.dart';
import '../widgets/finding_card.dart';
import '../widgets/severity_filter_bar.dart';
import '../widgets/status_banner.dart';

/// Camera capture and OCR scanning screen.
///
/// Captured images and preprocessed temp files are deleted as soon as OCR
/// finishes. The raw OCR text is scanned immediately and never displayed,
/// logged, or persisted: the results view shows only the engine's redacted
/// document and masks.
class CameraScanScreen extends ConsumerStatefulWidget {
  final void Function(String redactedText)? onSendToPasteEditor;

  /// Whether this page is the visible tab. When false the camera is released so
  /// it never streams while the user is on another screen.
  final bool isActive;

  const CameraScanScreen({
    super.key,
    this.onSendToPasteEditor,
    this.isActive = true,
  });

  @override
  ConsumerState<CameraScanScreen> createState() => _CameraScanScreenState();
}

enum _CameraIssue {
  permissionDenied,
  noCamera,
  initFailed,
  captureFailed,
  ocrFailed,
  codeNotFound,
  codeFailed,
}

/// What the next capture is interpreted as.
enum _CaptureMode { text, code }

class _CameraScanScreenState extends ConsumerState<CameraScanScreen>
    with WidgetsBindingObserver {
  CameraController? _cameraController;
  List<CameraDescription> _availableCameras = const <CameraDescription>[];
  int _selectedCameraIndex = 0;
  bool _isCameraInitialized = false;
  bool _isCameraPermissionGranted = false;
  bool _isInitializingCamera = false;
  bool _isFlashOn = false;
  bool _isProcessing = false;
  _CaptureMode _captureMode = _CaptureMode.text;
  Severity? _severityFilter;
  _CameraIssue? _issue;

  final ImagePicker _imagePicker = ImagePicker();

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    if (widget.isActive) {
      unawaited(_initializeCamera());
    }
  }

  @override
  void didUpdateWidget(CameraScanScreen oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.isActive == widget.isActive) {
      return;
    }
    if (widget.isActive) {
      unawaited(_initializeCamera());
      return;
    }
    _releaseCamera();
  }

  void _releaseCamera() {
    final controller = _cameraController;
    _cameraController = null;
    _isCameraInitialized = false;
    _isFlashOn = false;
    if (controller != null) {
      unawaited(controller.dispose());
    }
    if (mounted) {
      setState(() {});
    }
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    final controller = _cameraController;
    _cameraController = null;
    if (controller != null) {
      unawaited(controller.dispose());
    }
    OcrService.instance.dispose();
    BarcodeService.instance.dispose();
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.inactive ||
        state == AppLifecycleState.paused) {
      _releaseCamera();
      return;
    }
    if (state == AppLifecycleState.resumed && !_isProcessing) {
      unawaited(_initializeCamera());
    }
  }

  Future<void> _initializeCamera() async {
    if (!widget.isActive || _isInitializingCamera || _isProcessing) {
      return;
    }
    _isInitializingCamera = true;
    try {
      final status = await Permission.camera.request();
      if (!mounted || !widget.isActive) {
        return;
      }
      if (!status.isGranted) {
        setState(() {
          _isCameraPermissionGranted = false;
          _issue = _CameraIssue.permissionDenied;
        });
        return;
      }
      _isCameraPermissionGranted = true;

      final cameras = await availableCameras();
      if (!mounted || !widget.isActive) {
        return;
      }
      _availableCameras = cameras;
      if (cameras.isEmpty) {
        setState(() {
          _isCameraInitialized = false;
          _issue = _CameraIssue.noCamera;
        });
        return;
      }

      if (_selectedCameraIndex >= cameras.length) {
        _selectedCameraIndex = 0;
      }

      final previous = _cameraController;
      _cameraController = null;
      if (previous != null) {
        await previous.dispose();
      }

      final controller = CameraController(
        cameras[_selectedCameraIndex],
        ResolutionPreset.veryHigh,
        enableAudio: false,
        imageFormatGroup: Platform.isAndroid
            ? ImageFormatGroup.nv21
            : ImageFormatGroup.bgra8888,
      );
      _cameraController = controller;
      await controller.initialize();
      if (!mounted || !widget.isActive || _cameraController != controller) {
        await controller.dispose();
        if (_cameraController == controller) {
          _cameraController = null;
        }
        return;
      }
      setState(() {
        _isCameraInitialized = true;
        _issue = null;
      });
    } catch (_) {
      // Never surface exception text: it can contain file paths or plugin
      // details that are not useful to the user.
      if (!mounted) {
        return;
      }
      setState(() {
        _isCameraInitialized = false;
        _issue = _CameraIssue.initFailed;
      });
    } finally {
      _isInitializingCamera = false;
    }
  }

  Future<void> _toggleFlash() async {
    final controller = _cameraController;
    if (controller == null || !controller.value.isInitialized) {
      return;
    }
    try {
      unawaited(HapticFeedback.selectionClick());
      final next = !_isFlashOn;
      await controller.setFlashMode(next ? FlashMode.torch : FlashMode.off);
      if (!mounted) {
        return;
      }
      setState(() => _isFlashOn = next);
    } catch (_) {
      // Flash is optional; a failure must not interrupt scanning.
    }
  }

  Future<void> _switchCamera() async {
    if (_availableCameras.length <= 1 || _isProcessing) {
      return;
    }
    unawaited(HapticFeedback.selectionClick());
    _selectedCameraIndex =
        (_selectedCameraIndex + 1) % _availableCameras.length;
    _isCameraInitialized = false;
    final controller = _cameraController;
    _cameraController = null;
    if (controller != null) {
      await controller.dispose();
    }
    if (!mounted) {
      return;
    }
    setState(() {});
    await _initializeCamera();
  }

  Future<void> _captureAndScan() async {
    final controller = _cameraController;
    if (controller == null ||
        !controller.value.isInitialized ||
        _isProcessing) {
      return;
    }
    try {
      unawaited(HapticFeedback.mediumImpact());
      final photo = await controller.takePicture();
      await _processImage(photo.path, deleteSource: true);
    } catch (_) {
      if (!mounted) {
        return;
      }
      setState(() {
        _isProcessing = false;
        _issue = _CameraIssue.captureFailed;
      });
    }
  }

  Future<void> _pickImageFromGallery() async {
    if (_isProcessing) {
      return;
    }
    try {
      unawaited(HapticFeedback.selectionClick());
      final picked = await _imagePicker.pickImage(source: ImageSource.gallery);
      if (picked == null) {
        return;
      }
      // image_picker returns an app-cache copy of the picked image, not the
      // user's gallery original. Delete that copy as soon as OCR finishes so
      // the sensitive screenshot does not linger in cache storage.
      await _processImage(picked.path, deleteSource: true);
    } catch (_) {
      if (!mounted) {
        return;
      }
      setState(() => _issue = _CameraIssue.captureFailed);
    }
  }

  Future<void> _processImage(
    String imagePath, {
    required bool deleteSource,
  }) async {
    if (!mounted || _isProcessing) {
      return;
    }
    final mode = _captureMode;
    setState(() {
      _isProcessing = true;
      _issue = null;
      _severityFilter = null;
    });
    ref.read(ocrScanControllerProvider.notifier).clear();

    String? processedPath;
    try {
      if (mode == _CaptureMode.code) {
        final payloads = await BarcodeService.instance.decodeFromImagePath(
          imagePath,
        );
        if (payloads.isEmpty) {
          throw const _EmptyBarcodePayload();
        }
        // Payloads are scanned immediately and never rendered. Joining with
        // newlines lets the engine treat each decoded code as its own line.
        await ref
            .read(ocrScanControllerProvider.notifier)
            .scan(payloads.join('\n'), source: ScanSource.qr);
      } else {
        try {
          processedPath = await ImagePreprocessor.enhanceForOcr(imagePath);
        } catch (_) {
          // Preprocessing is an accuracy boost, not a requirement.
          processedPath = imagePath;
        }

        final rawText = await OcrService.instance.extractTextFromImagePath(
          processedPath,
        );
        final cleaned = OcrTextCleaner.clean(rawText);
        if (cleaned.trim().isEmpty) {
          throw const _EmptyOcrText();
        }

        await ref
            .read(ocrScanControllerProvider.notifier)
            .scan(cleaned, source: ScanSource.ocr);
      }
      if (!mounted) {
        return;
      }
      final state = ref.read(ocrScanControllerProvider);
      if (state.errorCode != null) {
        setState(() {
          _issue = mode == _CaptureMode.code
              ? _CameraIssue.codeFailed
              : _CameraIssue.ocrFailed;
        });
      }
    } on _EmptyBarcodePayload {
      if (mounted) {
        setState(() => _issue = _CameraIssue.codeNotFound);
      }
    } on _EmptyOcrText {
      if (mounted) {
        setState(() => _issue = _CameraIssue.ocrFailed);
      }
    } catch (_) {
      if (mounted) {
        setState(() {
          _issue = mode == _CaptureMode.code
              ? _CameraIssue.codeFailed
              : _CameraIssue.ocrFailed;
        });
      }
    } finally {
      if (deleteSource) {
        _deleteQuietly(imagePath);
      }
      if (processedPath != null && processedPath != imagePath) {
        _deleteQuietly(processedPath);
      }
      if (mounted) {
        setState(() => _isProcessing = false);
      }
    }
  }

  void _setCaptureMode(_CaptureMode mode) {
    if (_captureMode == mode || _isProcessing) {
      return;
    }
    unawaited(HapticFeedback.selectionClick());
    setState(() {
      _captureMode = mode;
      _issue = null;
      _severityFilter = null;
    });
    ref.read(ocrScanControllerProvider.notifier).clear();
  }

  void _resetScan() {
    unawaited(HapticFeedback.lightImpact());
    ref.read(ocrScanControllerProvider.notifier).clear();
    setState(() {
      _issue = null;
      _isProcessing = false;
      _severityFilter = null;
    });
  }

  Future<void> _copyRedactedDocument() async {
    final redacted = ref
        .read(ocrScanControllerProvider)
        .result
        ?.redactedDocument;
    if (redacted == null || redacted.isEmpty) {
      return;
    }
    unawaited(HapticFeedback.lightImpact());
    await SecureClipboard.copyRedacted(redacted);
    if (!mounted) {
      return;
    }
    _showCopySnackBar(AppLocalizations.of(context).copyRedactedSuccess);
  }

  Future<void> _copySarif() async {
    final result = ref.read(ocrScanControllerProvider).result;
    if (result == null || result.findings.isEmpty) {
      return;
    }
    final source = _captureMode == _CaptureMode.code ? 'qr' : 'ocr';
    unawaited(HapticFeedback.lightImpact());
    await SecureClipboard.copyReport(
      ReportExporter.toSarif(result, source: source),
    );
    if (!mounted) {
      return;
    }
    _showCopySnackBar(AppLocalizations.of(context).copySarifSuccess);
  }

  void _showCopySnackBar(String message) {
    final c = NeoColors.of(context);
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        backgroundColor: c.surfaceAlt,
        behavior: SnackBarBehavior.floating,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(14),
          side: BorderSide(color: c.green.withValues(alpha: 0.5), width: 1),
        ),
        content: Row(
          children: [
            Icon(Icons.check_circle_rounded, color: c.green, size: 20),
            const SizedBox(width: 10),
            Expanded(
              child: Text(
                message,
                style: NeoTheme.fontSans(fontSize: 12.5, color: c.textBright),
              ),
            ),
          ],
        ),
      ),
    );
  }

  static void _deleteQuietly(String path) {
    try {
      final file = File(path);
      if (file.existsSync()) {
        file.deleteSync();
      }
    } catch (_) {
      // Best-effort cleanup; never log the path or its contents.
    }
  }

  @override
  Widget build(BuildContext context) {
    final state = ref.watch(ocrScanControllerProvider);
    final result = state.result;
    final showResults =
        !_isProcessing && (result != null || state.errorCode != null);
    if (showResults) {
      return _buildResultsView(state);
    }
    return _buildCameraView();
  }

  Widget _buildCameraView() {
    final c = NeoColors.of(context);
    final l10n = AppLocalizations.of(context);
    final issueMessage = _issueMessage(l10n);

    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
          child: Row(
            children: [
              Expanded(
                child: _modeTab(
                  c: c,
                  label: l10n.cameraModeText,
                  icon: Icons.text_fields_rounded,
                  mode: _CaptureMode.text,
                ),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: _modeTab(
                  c: c,
                  label: l10n.cameraModeQr,
                  icon: Icons.qr_code_scanner_rounded,
                  mode: _CaptureMode.code,
                ),
              ),
            ],
          ),
        ),
        Expanded(
          child: Container(
            margin: const EdgeInsets.fromLTRB(16, 10, 16, 12),
            decoration: BoxDecoration(
              color: Colors.black,
              borderRadius: BorderRadius.circular(20),
              border: Border.all(color: c.border, width: 1.2),
              boxShadow: [
                BoxShadow(
                  color: c.shadow,
                  blurRadius: 18,
                  offset: const Offset(0, 6),
                ),
              ],
            ),
            clipBehavior: Clip.hardEdge,
            child: Stack(
              fit: StackFit.expand,
              children: [
                if (_isCameraInitialized && _cameraController != null)
                  CameraPreview(_cameraController!)
                else
                  Center(
                    child: Padding(
                      padding: const EdgeInsets.all(24),
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Icon(
                            _isCameraPermissionGranted
                                ? Icons.videocam_off_rounded
                                : Icons.no_photography_rounded,
                            size: 48,
                            color: c.textSecondary,
                          ),
                          const SizedBox(height: 14),
                          Text(
                            issueMessage ?? l10n.cameraInitializing,
                            textAlign: TextAlign.center,
                            style: NeoTheme.fontSans(
                              fontSize: 13,
                              color: c.textSecondary,
                            ),
                          ),
                          if (!_isCameraPermissionGranted &&
                              _issue == _CameraIssue.permissionDenied) ...[
                            const SizedBox(height: 14),
                            GestureDetector(
                              onTap: openAppSettings,
                              child: NeoTheme.sticker(
                                context,
                                text: l10n.cameraGrantPermission,
                                color: c.cyan,
                                fontSize: 10,
                              ),
                            ),
                          ],
                        ],
                      ),
                    ),
                  ),
                _buildHudOverlay(l10n),
                if (_isProcessing)
                  Container(
                    color: Colors.black.withValues(alpha: 0.85),
                    child: Center(
                      child: Container(
                        padding: const EdgeInsets.symmetric(
                          horizontal: 28,
                          vertical: 22,
                        ),
                        decoration: BoxDecoration(
                          color: c.surface,
                          borderRadius: BorderRadius.circular(18),
                          border: Border.all(
                            color: c.cyan.withValues(alpha: 0.5),
                            width: 1.2,
                          ),
                          boxShadow: [
                            BoxShadow(
                              color: c.cyan.withValues(alpha: 0.15),
                              blurRadius: 20,
                            ),
                          ],
                        ),
                        child: Column(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            SizedBox(
                              width: 32,
                              height: 32,
                              child: CircularProgressIndicator(
                                strokeWidth: 3,
                                color: c.cyan,
                              ),
                            ),
                            const SizedBox(height: 16),
                            Text(
                              _captureMode == _CaptureMode.code
                                  ? l10n.cameraDecoding
                                  : l10n.cameraExtracting,
                              style: NeoTheme.fontDisplay(
                                fontSize: 17,
                                color: c.textBright,
                                letterSpacing: 0.3,
                              ),
                            ),
                            const SizedBox(height: 4),
                            Text(
                              _captureMode == _CaptureMode.code
                                  ? l10n.cameraDecodingSubtitle
                                  : l10n.cameraExtractingSubtitle,
                              style: NeoTheme.fontMono(
                                fontSize: 10.5,
                                color: c.textSecondary,
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
                  ),
              ],
            ),
          ),
        ),
        Padding(
          padding: const EdgeInsets.fromLTRB(24, 4, 24, 96),
          child: Row(
            mainAxisAlignment: MainAxisAlignment.spaceEvenly,
            children: [
              _roundControl(
                c: c,
                tooltip: l10n.cameraToggleFlash,
                onTap: _isCameraInitialized ? _toggleFlash : null,
                active: _isFlashOn,
                child: Icon(
                  _isFlashOn ? Icons.flash_on_rounded : Icons.flash_off_rounded,
                  color: _isFlashOn ? c.yellow : c.textSecondary,
                  size: 22,
                ),
              ),
              Semantics(
                button: true,
                label: l10n.cameraCapture,
                child: GestureDetector(
                  onTap: _isCameraInitialized && !_isProcessing
                      ? _captureAndScan
                      : null,
                  child: Container(
                    width: 72,
                    height: 72,
                    decoration: BoxDecoration(
                      shape: BoxShape.circle,
                      gradient: LinearGradient(
                        colors: [c.cyan, c.green],
                        begin: Alignment.topLeft,
                        end: Alignment.bottomRight,
                      ),
                      boxShadow: [
                        BoxShadow(
                          color: c.cyan.withValues(alpha: 0.35),
                          blurRadius: 18,
                          offset: const Offset(0, 4),
                        ),
                      ],
                    ),
                    padding: const EdgeInsets.all(4),
                    child: Container(
                      decoration: BoxDecoration(
                        shape: BoxShape.circle,
                        color: c.surface,
                      ),
                      child: Center(
                        child: Container(
                          width: 50,
                          height: 50,
                          decoration: BoxDecoration(
                            shape: BoxShape.circle,
                            color: c.cyan,
                          ),
                          child: const Icon(
                            Icons.camera_alt_rounded,
                            color: Colors.black,
                            size: 26,
                          ),
                        ),
                      ),
                    ),
                  ),
                ),
              ),
              PopupMenuButton<String>(
                tooltip: l10n.cameraImportOrSwitch,
                color: c.surface,
                icon: Container(
                  width: 48,
                  height: 48,
                  decoration: BoxDecoration(
                    color: c.surface,
                    borderRadius: BorderRadius.circular(14),
                    border: Border.all(color: c.border, width: 1.2),
                    boxShadow: [
                      BoxShadow(
                        color: c.shadow,
                        blurRadius: 8,
                        offset: const Offset(0, 2),
                      ),
                    ],
                  ),
                  child: Icon(
                    Icons.more_horiz_rounded,
                    color: c.textBright,
                    size: 22,
                  ),
                ),
                onSelected: (value) {
                  if (value == 'gallery') {
                    unawaited(_pickImageFromGallery());
                  } else if (value == 'switch') {
                    unawaited(_switchCamera());
                  }
                },
                itemBuilder: (ctx) => [
                  PopupMenuItem(
                    value: 'gallery',
                    child: Row(
                      children: [
                        Icon(
                          Icons.photo_library_rounded,
                          size: 16,
                          color: c.cyan,
                        ),
                        const SizedBox(width: 8),
                        Text(
                          _captureMode == _CaptureMode.code
                              ? l10n.cameraImportImage
                              : l10n.cameraImportScreenshot,
                          style: NeoTheme.fontSans(
                            fontSize: 13,
                            color: c.textBright,
                          ),
                        ),
                      ],
                    ),
                  ),
                  if (_availableCameras.length > 1)
                    PopupMenuItem(
                      value: 'switch',
                      child: Row(
                        children: [
                          Icon(
                            Icons.flip_camera_android_rounded,
                            size: 16,
                            color: c.textSecondary,
                          ),
                          const SizedBox(width: 8),
                          Text(
                            l10n.cameraSwitchCamera,
                            style: NeoTheme.fontSans(
                              fontSize: 13,
                              color: c.textBright,
                            ),
                          ),
                        ],
                      ),
                    ),
                ],
              ),
            ],
          ),
        ),
      ],
    );
  }

  Widget _roundControl({
    required NeoColors c,
    required String tooltip,
    required VoidCallback? onTap,
    required bool active,
    required Widget child,
  }) {
    return Tooltip(
      message: tooltip,
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(14),
        child: Container(
          width: 48,
          height: 48,
          decoration: BoxDecoration(
            color: active ? c.yellow.withValues(alpha: 0.2) : c.surface,
            borderRadius: BorderRadius.circular(14),
            border: Border.all(color: active ? c.yellow : c.border, width: 1.2),
            boxShadow: [
              BoxShadow(
                color: c.shadow,
                blurRadius: 8,
                offset: const Offset(0, 2),
              ),
            ],
          ),
          child: child,
        ),
      ),
    );
  }

  Widget _modeTab({
    required NeoColors c,
    required String label,
    required IconData icon,
    required _CaptureMode mode,
  }) {
    final selected = _captureMode == mode;
    return Semantics(
      button: true,
      selected: selected,
      label: label,
      child: GestureDetector(
        onTap: () => _setCaptureMode(mode),
        child: AnimatedContainer(
          duration: const Duration(milliseconds: 160),
          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
          decoration: BoxDecoration(
            color: selected ? c.surface : Colors.transparent,
            borderRadius: BorderRadius.circular(12),
            border: Border.all(
              color: selected ? c.cyan.withValues(alpha: 0.6) : c.border,
              width: 1.2,
            ),
            boxShadow: selected
                ? [
                    BoxShadow(
                      color: c.shadow,
                      blurRadius: 8,
                      offset: const Offset(0, 2),
                    ),
                  ]
                : null,
          ),
          child: Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Icon(icon, size: 15, color: selected ? c.cyan : c.textSecondary),
              const SizedBox(width: 7),
              Flexible(
                child: Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: NeoTheme.fontMono(
                    fontSize: 10.5,
                    fontWeight: FontWeight.w700,
                    letterSpacing: 0.4,
                    color: selected ? c.textBright : c.textSecondary,
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildHudOverlay(AppLocalizations l10n) {
    final c = NeoColors.of(context);
    return IgnorePointer(
      child: Stack(
        children: [
          Positioned(
            top: 14,
            left: 16,
            right: 16,
            child: Center(
              child: Container(
                padding: const EdgeInsets.symmetric(
                  horizontal: 12,
                  vertical: 6,
                ),
                decoration: BoxDecoration(
                  color: Colors.black.withValues(alpha: 0.65),
                  borderRadius: BorderRadius.circular(20),
                  border: Border.all(
                    color: c.cyan.withValues(alpha: 0.4),
                    width: 1,
                  ),
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(
                      Icons.center_focus_strong_rounded,
                      size: 14,
                      color: c.cyan,
                    ),
                    const SizedBox(width: 6),
                    Text(
                      _captureMode == _CaptureMode.code
                          ? l10n.cameraAlignCodeHint
                          : l10n.cameraAlignHint,
                      style: NeoTheme.fontMono(
                        fontSize: 10.5,
                        fontWeight: FontWeight.w700,
                        color: c.cyan,
                        letterSpacing: 0.3,
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
          Center(
            child: Container(
              margin: const EdgeInsets.all(36),
              decoration: BoxDecoration(
                border: Border.all(
                  color: c.cyan.withValues(alpha: 0.25),
                  width: 1,
                ),
                borderRadius: BorderRadius.circular(16),
              ),
              child: Stack(
                children: [
                  _cornerBracket(c.cyan, isTop: true, isLeft: true),
                  Positioned(
                    top: 0,
                    right: 0,
                    child: _cornerBracket(c.cyan, isTop: true, isLeft: false),
                  ),
                  Positioned(
                    bottom: 0,
                    left: 0,
                    child: _cornerBracket(c.cyan, isTop: false, isLeft: true),
                  ),
                  Positioned(
                    bottom: 0,
                    right: 0,
                    child: _cornerBracket(c.cyan, isTop: false, isLeft: false),
                  ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _cornerBracket(
    Color color, {
    required bool isTop,
    required bool isLeft,
  }) {
    return SizedBox(
      width: 22,
      height: 22,
      child: DecoratedBox(
        decoration: BoxDecoration(
          border: Border(
            top: isTop ? BorderSide(color: color, width: 3) : BorderSide.none,
            bottom: isTop
                ? BorderSide.none
                : BorderSide(color: color, width: 3),
            left: isLeft ? BorderSide(color: color, width: 3) : BorderSide.none,
            right: isLeft
                ? BorderSide.none
                : BorderSide(color: color, width: 3),
          ),
        ),
      ),
    );
  }

  Widget _buildResultsView(ScanState state) {
    final c = NeoColors.of(context);
    final l10n = AppLocalizations.of(context);
    final result = state.result;
    final findings = state.findings;
    final redactedDocument = result?.redactedDocument ?? '';
    final filteredFindings = _severityFilter == null
        ? findings
        : findings
              .where((Finding finding) => finding.severity == _severityFilter)
              .toList(growable: false);

    return SingleChildScrollView(
      padding: const EdgeInsets.fromLTRB(16, 12, 16, 110),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          StatusBanner(
            findings: findings,
            isScanning: false,
            hasScanned: result != null,
            hasError: state.hasError,
            truncated: state.isTruncated,
            scannedCharacters: state.scannedCharacters,
            onCopyRedacted: redactedDocument.isEmpty
                ? null
                : _copyRedactedDocument,
          ),
          const SizedBox(height: 14),
          Wrap(
            alignment: WrapAlignment.spaceBetween,
            crossAxisAlignment: WrapCrossAlignment.center,
            spacing: 8,
            runSpacing: 8,
            children: [
              GestureDetector(
                onTap: _resetScan,
                child: NeoTheme.sticker(
                  context,
                  text: l10n.scanAgain,
                  icon: Icons.replay_rounded,
                  fontSize: 11,
                ),
              ),
              if (findings.isNotEmpty)
                Semantics(
                  button: true,
                  label: l10n.exportSarif,
                  child: GestureDetector(
                    onTap: _copySarif,
                    child: NeoTheme.sticker(
                      context,
                      text: l10n.copySarif,
                      icon: Icons.data_object_rounded,
                      color: c.cyan,
                      fontSize: 11,
                    ),
                  ),
                ),
              if (widget.onSendToPasteEditor != null &&
                  redactedDocument.isNotEmpty)
                Semantics(
                  button: true,
                  label: l10n.loadRedactedInEditor,
                  child: GestureDetector(
                    onTap: () {
                      unawaited(HapticFeedback.lightImpact());
                      widget.onSendToPasteEditor!(redactedDocument);
                    },
                    child: NeoTheme.sticker(
                      context,
                      text: l10n.loadRedactedInEditor,
                      icon: Icons.edit_note_rounded,
                      color: c.green,
                      fontSize: 11,
                    ),
                  ),
                ),
            ],
          ),
          const SizedBox(height: 14),
          if (state.errorCode != null) ...[
            _errorCard(c, _scanErrorMessage(l10n, state.errorCode!)),
            const SizedBox(height: 14),
          ],
          if (result != null) ...[
            Container(
              decoration: BoxDecoration(
                color: c.surface,
                borderRadius: BorderRadius.circular(16),
                border: Border.all(color: c.border, width: 1.2),
                boxShadow: [
                  BoxShadow(
                    color: c.shadow,
                    blurRadius: 10,
                    offset: const Offset(0, 2),
                  ),
                ],
              ),
              child: ClipRRect(
                borderRadius: BorderRadius.circular(16),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    Container(
                      padding: const EdgeInsets.symmetric(
                        horizontal: 14,
                        vertical: 10,
                      ),
                      decoration: BoxDecoration(
                        color: c.surfaceAlt,
                        border: Border(
                          bottom: BorderSide(color: c.border, width: 1),
                        ),
                      ),
                      child: Row(
                        children: [
                          Icon(
                            _captureMode == _CaptureMode.code
                                ? Icons.qr_code_rounded
                                : Icons.document_scanner_rounded,
                            size: 15,
                            color: c.cyan,
                          ),
                          const SizedBox(width: 8),
                          Expanded(
                            child: Text(
                              _captureMode == _CaptureMode.code
                                  ? l10n.qrDecodedTitle(redactedDocument.length)
                                  : l10n.ocrExtractedTitle(
                                      redactedDocument.length,
                                    ),
                              style: NeoTheme.fontMono(
                                fontSize: 10.5,
                                fontWeight: FontWeight.w700,
                                color: c.textSecondary,
                              ),
                            ),
                          ),
                        ],
                      ),
                    ),
                    Padding(
                      padding: const EdgeInsets.all(14),
                      child: SelectableText(
                        redactedDocument,
                        style: NeoTheme.fontMono(
                          fontSize: 12,
                          height: 1.45,
                          color: c.textPrimary,
                        ),
                      ),
                    ),
                    Container(
                      width: double.infinity,
                      padding: const EdgeInsets.fromLTRB(14, 10, 14, 12),
                      decoration: BoxDecoration(
                        color: c.surfaceAlt.withValues(alpha: 0.5),
                        border: Border(
                          top: BorderSide(color: c.border, width: 1),
                        ),
                      ),
                      child: Row(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Icon(Icons.shield_rounded, size: 14, color: c.green),
                          const SizedBox(width: 8),
                          Expanded(
                            child: Text(
                              l10n.ocrRedactedNotice,
                              style: NeoTheme.fontSans(
                                fontSize: 11.5,
                                height: 1.35,
                                color: c.textSecondary,
                              ),
                            ),
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
            const SizedBox(height: 18),
            if (findings.isNotEmpty) ...[
              Row(
                children: [
                  Text(
                    _captureMode == _CaptureMode.code
                        ? l10n.cameraQrFindings(findings.length)
                        : l10n.cameraOcrFindings(findings.length),
                    style: NeoTheme.fontSans(
                      fontSize: 13,
                      fontWeight: FontWeight.w800,
                      color: c.textSecondary,
                      letterSpacing: 0.4,
                    ),
                  ),
                  const Spacer(),
                  if (filteredFindings.length != findings.length)
                    Text(
                      l10n.showingFiltered(
                        filteredFindings.length,
                        findings.length,
                      ),
                      style: NeoTheme.fontMono(
                        fontSize: 10,
                        color: c.textMuted,
                      ),
                    ),
                ],
              ),
              const SizedBox(height: 8),
              SeverityFilterBar(
                findings: findings,
                selected: _severityFilter,
                onSelected: (severity) {
                  setState(() => _severityFilter = severity);
                },
              ),
              const SizedBox(height: 12),
              ...filteredFindings.map(
                (finding) =>
                    FindingCard(key: ValueKey(finding.id), finding: finding),
              ),
            ],
          ],
        ],
      ),
    );
  }

  Widget _errorCard(NeoColors c, String message) {
    return Container(
      padding: const EdgeInsets.all(14),
      decoration: BoxDecoration(
        color: c.red.withValues(alpha: 0.08),
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: c.red.withValues(alpha: 0.35), width: 1.1),
      ),
      child: Row(
        children: [
          Icon(Icons.error_outline_rounded, color: c.red, size: 18),
          const SizedBox(width: 10),
          Expanded(
            child: Text(
              message,
              style: NeoTheme.fontSans(fontSize: 12.5, color: c.textBright),
            ),
          ),
        ],
      ),
    );
  }

  String? _issueMessage(AppLocalizations l10n) {
    switch (_issue) {
      case _CameraIssue.permissionDenied:
        return l10n.cameraPermissionRequired;
      case _CameraIssue.noCamera:
        return l10n.cameraNoCamera;
      case _CameraIssue.initFailed:
        return l10n.cameraInitFailed;
      case _CameraIssue.captureFailed:
        return l10n.cameraCaptureFailed;
      case _CameraIssue.ocrFailed:
        return l10n.cameraOcrFailed;
      case _CameraIssue.codeNotFound:
        return l10n.cameraCodeNotFound;
      case _CameraIssue.codeFailed:
        return l10n.cameraCodeFailed;
      case null:
        return null;
    }
  }

  String _scanErrorMessage(AppLocalizations l10n, String code) {
    switch (code) {
      case 'empty_input':
        return l10n.errorEmptyInput;
      case 'input_too_large':
        return l10n.errorInputTooLarge;
      default:
        return l10n.errorScanFailed;
    }
  }
}

final class _EmptyOcrText implements Exception {
  const _EmptyOcrText();
}

final class _EmptyBarcodePayload implements Exception {
  const _EmptyBarcodePayload();
}
