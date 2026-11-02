import 'finding.dart';
import 'severity.dart';

/// A non-fatal failure of a single rule.
///
/// The reason is a stable code (for example `time_limit`), never raw input or
/// exception text.
final class RuleFailure {
  const RuleFailure({required this.ruleId, required this.reason});

  final String ruleId;
  final String reason;

  @override
  String toString() => 'RuleFailure($ruleId: $reason)';
}

/// The complete, immutable result of one scan.
final class ScanResult {
  const ScanResult({
    required this.findings,
    required this.redactedDocument,
    required this.scannedCharacters,
    required this.elapsed,
    this.truncated = false,
    this.ruleFailures = const <RuleFailure>[],
  });

  /// Convenience clean result for callers that have not scanned yet.
  ///
  /// [LeakLensEngine.scan] never returns this for empty input; it throws
  /// `EmptyInputFailure` instead so the UI cannot report a misleading "clean"
  /// verdict for a document that was never scanned.
  static const ScanResult empty = ScanResult(
    findings: <Finding>[],
    redactedDocument: '',
    scannedCharacters: 0,
    elapsed: Duration.zero,
  );

  /// Non-overlapping findings ordered by source position.
  final List<Finding> findings;

  /// The original document with every finding replaced by its mask.
  final String redactedDocument;

  final int scannedCharacters;
  final Duration elapsed;

  /// True if the input was cut short before scanning.
  final bool truncated;

  /// Rules that hit a budget or failed; findings from other rules are valid.
  final List<RuleFailure> ruleFailures;

  bool get isClean => findings.isEmpty;

  int countBySeverity(Severity severity) =>
      findings.where((Finding finding) => finding.severity == severity).length;

  @override
  String toString() =>
      'ScanResult(${findings.length} findings, '
      '$scannedCharacters chars, ${elapsed.inMilliseconds} ms)';
}
