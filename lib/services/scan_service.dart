import 'package:flutter/foundation.dart';
import 'package:leaklens_engine/leaklens_engine.dart';

/// Scans text without blocking the UI isolate.
///
/// Implementations must never persist, log, or transmit the input.
abstract interface class ScanService {
  /// Scans [text] and returns a fully redacted result.
  ///
  /// Throws [ScanFailure] for typed, user-mappable failures.
  Future<ScanResult> scan(String text, {ScanSource source});
}

/// Runs [LeakLensEngine] in a background isolate via [compute].
///
/// The raw document crosses the isolate boundary once, wrapped in a
/// [SecretValue]; the result crossing back contains only masks and spans.
final class IsolateScanService implements ScanService {
  const IsolateScanService({this.limits = const ScanLimits()});

  final ScanLimits limits;

  @override
  Future<ScanResult> scan(
    String text, {
    ScanSource source = ScanSource.unknown,
  }) {
    final payload = _ScanPayload(
      request: ScanRequest(
        text: SecretValue.fromString(text),
        source: source,
        maxCharacters: limits.maxCharacters,
      ),
      limits: limits,
    );
    return compute(_runScan, payload, debugLabel: 'leaklens-scan');
  }
}

final class _ScanPayload {
  const _ScanPayload({required this.request, required this.limits});

  final ScanRequest request;
  final ScanLimits limits;
}

ScanResult _runScan(_ScanPayload payload) =>
    LeakLensEngine(limits: payload.limits).scan(payload.request);
