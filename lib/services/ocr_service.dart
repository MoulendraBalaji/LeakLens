import 'package:google_mlkit_text_recognition/google_mlkit_text_recognition.dart';

/// On-device OCR service using Google ML Kit Text Recognition.
///
/// The recognizer runs entirely offline. It is created lazily, reused across
/// captures, and closed by the owning screen. No OCR text or exception detail is
/// ever logged.
class OcrService {
  OcrService._();

  static final OcrService instance = OcrService._();

  TextRecognizer? _recognizer;

  TextRecognizer get _activeRecognizer {
    return _recognizer ??= TextRecognizer(script: TextRecognitionScript.latin);
  }

  /// Extracts plain text from an image file on disk.
  ///
  /// The returned string is raw OCR output. Callers must scan it immediately and
  /// must never display, log, or persist it.
  Future<String> extractTextFromImagePath(String imagePath) async {
    final inputImage = InputImage.fromFilePath(imagePath);
    final recognizedText = await _activeRecognizer.processImage(inputImage);
    return recognizedText.text;
  }

  /// Disposes of the underlying ML Kit recognizer resources.
  ///
  /// Safe to call more than once.
  void dispose() {
    _recognizer?.close();
    _recognizer = null;
  }
}
