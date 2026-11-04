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
  const IsolateScanService({
    this.limits = const ScanLimits(),
    this.enabledRuleIds,
  });

  final ScanLimits limits;

  /// Detector IDs enabled by the user.
  ///
  /// `null` means "use the full bundled catalogue". The controller that owns
  /// this setting never allows an empty set, because scanning with zero
  /// detectors would report a misleading clean verdict.
  final Set<String>? enabledRuleIds;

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
      enabledRuleIds: enabledRuleIds,
    );
    return compute(_runScan, payload, debugLabel: 'leaklens-scan');
  }
}

final class _ScanPayload {
  const _ScanPayload({
    required this.request,
    required this.limits,
    required this.enabledRuleIds,
  });

  final ScanRequest request;
  final ScanLimits limits;
  final Set<String>? enabledRuleIds;
}

ScanResult _runScan(_ScanPayload payload) {
  final enabled = payload.enabledRuleIds;
  var rules = enabled == null
      ? builtinRules
      : builtinRules
            .where((DetectionRule rule) => enabled.contains(rule.id))
            .toList(growable: false);
  // Defensive invariant: a scan with zero detectors would report a clean
  // verdict without analysing anything. Fall back to the full catalogue if a
  // caller ever supplies an unknown-only set.
  if (rules.isEmpty) {
    rules = builtinRules;
  }
  return LeakLensEngine(
    rules: rules,
    limits: payload.limits,
  ).scan(payload.request);
}
