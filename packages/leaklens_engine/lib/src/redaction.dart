import 'finding.dart';

/// How a matched span is replaced in the redacted document.
enum RedactionStyle {
  /// Replace the whole span with a single fixed-length mask.
  standard,

  /// Replace each non-empty line in the span with a mask, preserving line
  /// breaks and leading indentation (used for PEM bodies).
  preserveLineBreaks,
}

/// Length-aware, non-reversible redaction policy.
///
/// The policy never reveals any character of the secret. It is deliberately
/// not a "show the first and last few characters" scheme: that pattern leaks a
/// useful fingerprint and is unsafe for short credentials.
final class RedactionPolicy {
  const RedactionPolicy({
    this.shortMaskLength = 8,
    this.mediumMaskLength = 12,
    this.longMaskLength = 16,
    this.mediumThreshold = 16,
  });

  /// Mask length used for empty or very short values.
  final int shortMaskLength;

  /// Mask length used for values up to [mediumThreshold] runes.
  final int mediumMaskLength;

  /// Mask length used for longer values.
  final int longMaskLength;

  /// Rune-length boundary between the medium and long masks.
  final int mediumThreshold;

  /// The character used for masks.
  static const String maskCharacter = '\u2022';

  /// Returns a safe replacement for [raw].
  String redact(String raw, {RedactionStyle style = RedactionStyle.standard}) {
    if (raw.isEmpty) {
      return maskCharacter * shortMaskLength;
    }
    if (style == RedactionStyle.preserveLineBreaks) {
      return _redactPreservingLines(raw);
    }
    final runeLength = raw.runes.length;
    final maskLength = runeLength <= mediumThreshold
        ? mediumMaskLength
        : longMaskLength;
    return maskCharacter * maskLength;
  }

  String _redactPreservingLines(String raw) {
    final lines = raw.split('\n');
    final redacted = <String>[];
    for (final line in lines) {
      if (line.trim().isEmpty) {
        redacted.add(line);
        continue;
      }
      final leadingMatch = RegExp(r'^\s*').firstMatch(line);
      final leading = leadingMatch?.group(0) ?? '';
      final body = line.substring(leading.length);
      if (body.isEmpty) {
        redacted.add(line);
        continue;
      }
      redacted.add('$leading${maskCharacter * longMaskLength}');
    }
    return redacted.join('\n');
  }
}

/// Rebuilds [original] with every [finding] replaced by its mask.
///
/// Findings must be non-overlapping and sorted by [Finding.startIndex]; the
/// engine guarantees both. Runs in O(n).
String buildRedactedDocument(String original, List<Finding> findings) {
  if (findings.isEmpty) {
    return original;
  }

  final buffer = StringBuffer();
  var cursor = 0;
  for (final finding in findings) {
    if (finding.startIndex < cursor ||
        finding.endIndex > original.length ||
        finding.startIndex > finding.endIndex) {
      continue;
    }
    buffer
      ..write(original.substring(cursor, finding.startIndex))
      ..write(finding.redactedText);
    cursor = finding.endIndex;
  }
  buffer.write(original.substring(cursor));
  return buffer.toString();
}
