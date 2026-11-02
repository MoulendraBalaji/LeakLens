import 'secret_value.dart';

/// Where the scanned text came from.
enum ScanSource { paste, ocr, qr, file, unknown }

/// A request to scan one document.
final class ScanRequest {
  const ScanRequest({
    required this.text,
    this.source = ScanSource.unknown,
    this.maxCharacters = 1000000,
  });

  final SecretValue text;
  final ScanSource source;

  /// Hard upper bound for this request. The engine also applies its own limit.
  final int maxCharacters;

  @override
  String toString() => 'ScanRequest(${source.name}, ${text.length} chars)';
}
