import 'dart:io';
import 'dart:math' as math;
import 'dart:ui' as ui;

/// A non-fatal image preprocessing failure.
///
/// Carries a stable code instead of exception text so callers can fall back to
/// the original image without leaking paths or decoder internals.
final class ImagePreprocessingException implements Exception {
  const ImagePreprocessingException(this.code);

  final String code;

  @override
  String toString() => 'ImagePreprocessingException($code)';
}

/// Boosts contrast of captured images so on-device ML Kit OCR reads terminal
/// text more reliably. Also upscales small captures (e.g. gallery picks) for
/// better character recognition.
///
/// All processing is pixel-level; no network calls. The returned temp file is
/// owned by the caller and must be deleted after OCR completes.
class ImagePreprocessor {
  ImagePreprocessor._();

  /// Takes [srcPath], applies contrast enhancement and a mild upscale for
  /// screens narrower than 2 000 px, writes a temp PNG, and returns its path.
  static Future<String> enhanceForOcr(String srcPath) async {
    final bytes = await File(srcPath).readAsBytes();

    ui.Codec? codec;
    ui.Image? sourceImage;
    ui.Picture? picture;
    ui.Image? outputImage;

    try {
      codec = await ui.instantiateImageCodec(bytes);
      final frame = await codec.getNextFrame();
      sourceImage = frame.image;

      // Upscale small images (typically gallery picks) to improve OCR accuracy.
      final bool shouldUpscale =
          sourceImage.width < 2000 || sourceImage.height < 2000;
      final double scale = shouldUpscale
          ? math
                .min(2000 / sourceImage.width, 2000 / sourceImage.height)
                .clamp(1.0, 2.5)
          : 1.0;

      final int outW = (sourceImage.width * scale).round();
      final int outH = (sourceImage.height * scale).round();

      final recorder = ui.PictureRecorder();
      final canvas = ui.Canvas(
        recorder,
        ui.Rect.fromLTWH(0, 0, outW.toDouble(), outH.toDouble()),
      );

      // Contrast boost colour matrix:
      //  – lifts dark tones toward mid-grey so faint white-on-black text pops
      //  – pushes brights closer to pure white
      const double contrast = 1.45;
      const double brightness = -38.0;
      final paint = ui.Paint()
        ..filterQuality = ui.FilterQuality.high
        ..colorFilter = ui.ColorFilter.matrix(<double>[
          contrast,
          0,
          0,
          0,
          brightness,
          0,
          contrast,
          0,
          0,
          brightness,
          0,
          0,
          contrast,
          0,
          brightness,
          0,
          0,
          0,
          1,
          0,
        ]);

      canvas.drawImageRect(
        sourceImage,
        ui.Rect.fromLTWH(
          0,
          0,
          sourceImage.width.toDouble(),
          sourceImage.height.toDouble(),
        ),
        ui.Rect.fromLTWH(0, 0, outW.toDouble(), outH.toDouble()),
        paint,
      );

      picture = recorder.endRecording();
      outputImage = await picture.toImage(outW, outH);
      final byteData = await outputImage.toByteData(
        format: ui.ImageByteFormat.png,
      );
      if (byteData == null) {
        throw const ImagePreprocessingException('png_encode_failed');
      }

      final tempDir = Directory.systemTemp;
      final outPath =
          '${tempDir.path}${Platform.pathSeparator}'
          'leaklens_ocr_${DateTime.now().millisecondsSinceEpoch}.png';
      await File(outPath).writeAsBytes(byteData.buffer.asUint8List());
      return outPath;
    } finally {
      // Release every native image reference even when encoding or writing
      // fails. Without this, repeated captures leak decoded bitmaps.
      outputImage?.dispose();
      picture?.dispose();
      sourceImage?.dispose();
      codec?.dispose();
    }
  }
}
