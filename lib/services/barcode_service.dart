import 'package:google_mlkit_barcode_scanning/google_mlkit_barcode_scanning.dart';

/// On-device QR/barcode decoder using Google ML Kit.
///
/// The scanner runs entirely offline with bundled models. It is created lazily,
/// reused across captures, and closed by the owning screen.
///
/// Decoded payloads are raw secret material. Callers must hand them to the
/// scanning engine immediately and must never render, log, copy, or persist the
/// undecoded payload.
class BarcodeService {
  BarcodeService._();

  static final BarcodeService instance = BarcodeService._();

  BarcodeScanner? _scanner;

  BarcodeScanner get _activeScanner {
    return _scanner ??= BarcodeScanner(
      formats: const [
        BarcodeFormat.qrCode,
        BarcodeFormat.dataMatrix,
        BarcodeFormat.aztec,
        BarcodeFormat.pdf417,
        BarcodeFormat.code128,
        BarcodeFormat.code39,
        BarcodeFormat.code93,
        BarcodeFormat.codabar,
        BarcodeFormat.ean13,
        BarcodeFormat.ean8,
        BarcodeFormat.itf,
        BarcodeFormat.upca,
        BarcodeFormat.upce,
      ],
    );
  }

  /// Decodes every barcode/QR payload found in the image at [imagePath].
  ///
  /// Returns an empty list when nothing decodes. Payloads are ordered as the
  /// scanner reports them and are joined by the caller with newlines before
  /// scanning, so each code is analysed on its own line.
  Future<List<String>> decodeFromImagePath(String imagePath) async {
    final inputImage = InputImage.fromFilePath(imagePath);
    final barcodes = await _activeScanner.processImage(inputImage);
    final payloads = <String>[];
    for (final barcode in barcodes) {
      final value = barcode.rawValue;
      if (value != null && value.trim().isNotEmpty) {
        payloads.add(value);
      }
    }
    return payloads;
  }

  /// Releases the underlying ML Kit scanner resources.
  ///
  /// Safe to call more than once.
  void dispose() {
    _scanner?.close();
    _scanner = null;
  }
}
