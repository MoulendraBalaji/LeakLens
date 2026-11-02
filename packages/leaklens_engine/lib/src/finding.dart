import 'severity.dart';

/// An immutable, presentation-safe finding.
///
/// A finding never stores the raw secret. It stores only the redacted form and
/// the span in the original document, so the engine can rebuild a redacted
/// document without exposing the credential to the UI layer.
final class Finding {
  const Finding({
    required this.id,
    required this.ruleId,
    required this.type,
    required this.severity,
    required this.lineNumber,
    required this.startIndex,
    required this.endIndex,
    required this.matchedRuneLength,
    required this.redactedText,
    required this.explanation,
    required this.mitigation,
    this.contextLine,
    this.entropy,
  });

  /// Stable identifier derived from the rule and source span.
  final String id;

  /// Identifier of the rule that produced this finding.
  final String ruleId;

  /// Human-readable credential type.
  final String type;

  final Severity severity;

  /// 1-based line number in the original document.
  final int lineNumber;

  /// UTF-16 start offset in the original document (inclusive).
  final int startIndex;

  /// UTF-16 end offset in the original document (exclusive).
  final int endIndex;

  /// Number of Unicode scalar values that were matched.
  final int matchedRuneLength;

  /// Safe replacement text. Never contains any character of the secret.
  final String redactedText;

  final String explanation;
  final String mitigation;

  /// The source line with every finding on that line already redacted.
  final String? contextLine;

  /// Shannon entropy of the matched value, when the rule computed it.
  final double? entropy;

  Finding copyWith({String? contextLine}) => Finding(
    id: id,
    ruleId: ruleId,
    type: type,
    severity: severity,
    lineNumber: lineNumber,
    startIndex: startIndex,
    endIndex: endIndex,
    matchedRuneLength: matchedRuneLength,
    redactedText: redactedText,
    explanation: explanation,
    mitigation: mitigation,
    contextLine: contextLine ?? this.contextLine,
    entropy: entropy,
  );

  @override
  String toString() => 'Finding($type, line $lineNumber, ${severity.name})';

  @override
  bool operator ==(Object other) =>
      other is Finding &&
      other.id == id &&
      other.ruleId == ruleId &&
      other.type == type &&
      other.severity == severity &&
      other.lineNumber == lineNumber &&
      other.startIndex == startIndex &&
      other.endIndex == endIndex &&
      other.redactedText == redactedText &&
      other.contextLine == contextLine;

  @override
  int get hashCode => Object.hash(
    id,
    ruleId,
    type,
    severity,
    lineNumber,
    startIndex,
    endIndex,
    redactedText,
    contextLine,
  );
}
