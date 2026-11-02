import '../entropy.dart';
import '../line_index.dart';
import '../redaction.dart';
import '../secret_value.dart';
import '../severity.dart';

/// Hard limits applied to every scan.
final class ScanLimits {
  const ScanLimits({
    this.maxCharacters = 1000000,
    this.perRuleBudget = const Duration(milliseconds: 250),
    this.maxMatchesPerRule = 10000,
  });

  /// Maximum number of UTF-16 code units accepted for one scan.
  final int maxCharacters;

  /// Soft time budget for a single rule.
  final Duration perRuleBudget;

  /// Maximum number of matches a single rule may produce.
  final int maxMatchesPerRule;
}

/// Thrown when a rule exceeds its time or match budget.
final class RuleBudgetExceeded implements Exception {
  const RuleBudgetExceeded(this.reason);

  final String reason;

  @override
  String toString() => 'RuleBudgetExceeded($reason)';
}

/// Shared, read-only state passed to every rule for one scan.
final class RuleContext {
  RuleContext({required this.text, required this.lines, required this.limits});

  final String text;
  final LineIndex lines;
  final ScanLimits limits;

  final Stopwatch _stopwatch = Stopwatch();
  int _matches = 0;

  /// Resets the budget clock before a rule runs.
  void beginRule() {
    _matches = 0;
    _stopwatch
      ..reset()
      ..start();
  }

  /// Throws [RuleBudgetExceeded] when the current rule exceeds its budget.
  void checkBudget() {
    _matches++;
    if (_matches > limits.maxMatchesPerRule) {
      throw const RuleBudgetExceeded('match_limit');
    }
    if (_stopwatch.elapsed > limits.perRuleBudget) {
      throw const RuleBudgetExceeded('time_limit');
    }
  }
}

/// A raw match produced by a rule, before redaction and overlap resolution.
final class RawMatch {
  const RawMatch({
    required this.rule,
    required this.start,
    required this.end,
    required this.secret,
    this.entropy,
    this.label,
    this.severityOverride,
    this.redactionStyle = RedactionStyle.standard,
  });

  final DetectionRule rule;
  final int start;
  final int end;
  final SecretValue secret;
  final double? entropy;
  final String? label;
  final Severity? severityOverride;
  final RedactionStyle redactionStyle;

  Severity get severity => severityOverride ?? rule.severity;
}

/// A declarative detection rule.
///
/// Rules are data objects: the engine owns iteration, budgeting, overlap
/// resolution, redaction, and presentation mapping.
abstract class DetectionRule {
  const DetectionRule({
    required this.id,
    required this.name,
    required this.severity,
    required this.explanation,
    required this.mitigation,
    this.priority = 0,
  });

  /// Stable rule identifier used in findings and diagnostics.
  final String id;

  /// Human-readable credential type.
  final String name;

  final Severity severity;
  final String explanation;
  final String mitigation;

  /// Higher priority wins when two findings overlap.
  final int priority;

  /// Finds matches in [context].
  Iterable<RawMatch> detect(RuleContext context);
}

/// A regex-backed rule with an optional capture group and length/entropy gates.
final class RegexRule extends DetectionRule {
  const RegexRule({
    required super.id,
    required super.name,
    required super.severity,
    required super.explanation,
    required super.mitigation,
    required this.pattern,
    super.priority,
    this.captureGroup = 0,
    this.minRuneLength = 1,
    this.maxRuneLength,
    this.minEntropy,
  });

  final RegExp pattern;
  final int captureGroup;
  final int minRuneLength;
  final int? maxRuneLength;
  final double? minEntropy;

  @override
  Iterable<RawMatch> detect(RuleContext context) sync* {
    for (final match in pattern.allMatches(context.text)) {
      context.checkBudget();
      final whole = match.group(0);
      if (whole == null) {
        continue;
      }
      final value = match.group(captureGroup);
      if (value == null || value.isEmpty) {
        continue;
      }

      final int start;
      final int end;
      if (captureGroup == 0) {
        start = match.start;
        end = match.end;
      } else {
        final offset = whole.lastIndexOf(value);
        if (offset < 0) {
          continue;
        }
        start = match.start + offset;
        end = start + value.length;
      }

      final runeLength = value.runes.length;
      if (runeLength < minRuneLength) {
        continue;
      }
      final maximum = maxRuneLength;
      if (maximum != null && runeLength > maximum) {
        continue;
      }

      double? entropy;
      final threshold = minEntropy;
      if (threshold != null) {
        entropy = shannonEntropy(value);
        if (entropy < threshold) {
          continue;
        }
      }

      yield RawMatch(
        rule: this,
        start: start,
        end: end,
        secret: SecretValue.fromString(value),
        entropy: entropy,
      );
    }
  }
}

/// Detects high-entropy values assigned to credential-like key names.
final class EnvEntropyRule extends DetectionRule {
  const EnvEntropyRule({
    required super.id,
    required super.name,
    required super.severity,
    required super.explanation,
    required super.mitigation,
    required this.linePattern,
    required this.sensitiveSegments,
    super.priority,
    this.minRuneLength = 12,
    this.mediumEntropy = 3.5,
    this.highEntropy = 4.2,
    this.excludedValues = const <String>{},
  });

  final RegExp linePattern;

  /// Whole key-name segments that indicate a credential, e.g. `PASSWORD`.
  final Set<String> sensitiveSegments;

  final int minRuneLength;
  final double mediumEntropy;
  final double highEntropy;

  /// Lower-case values that are known placeholders and must never be flagged.
  final Set<String> excludedValues;

  @override
  Iterable<RawMatch> detect(RuleContext context) sync* {
    for (final match in linePattern.allMatches(context.text)) {
      context.checkBudget();
      final key = match.group(1) ?? '';
      final value = match.group(2) ?? match.group(3) ?? '';
      if (key.isEmpty || value.isEmpty) {
        continue;
      }
      if (!_isSensitiveKey(key)) {
        continue;
      }
      if (value.runes.length < minRuneLength) {
        continue;
      }
      final normalized = value.toLowerCase();
      if (excludedValues.contains(normalized) ||
          _looksLikePlaceholder(normalized)) {
        continue;
      }

      final entropy = shannonEntropy(value);
      if (entropy < mediumEntropy) {
        continue;
      }

      final whole = match.group(0);
      if (whole == null) {
        continue;
      }
      final offset = whole.lastIndexOf(value);
      if (offset < 0) {
        continue;
      }
      final start = match.start + offset;
      final end = start + value.length;

      yield RawMatch(
        rule: this,
        start: start,
        end: end,
        secret: SecretValue.fromString(value),
        entropy: entropy,
        label: key,
        severityOverride: entropy > highEntropy
            ? Severity.high
            : Severity.medium,
      );
    }
  }

  bool _isSensitiveKey(String key) {
    final spaced = key.replaceAllMapped(
      RegExp(r'([a-z0-9])([A-Z])'),
      (Match match) => '${match[1]}_${match[2]}',
    );
    final segments = spaced
        .toUpperCase()
        .split(RegExp('[^A-Z0-9]+'))
        .where((String segment) => segment.isNotEmpty)
        .toSet();

    if (segments.contains('PUBLIC') &&
        !segments.contains('PRIVATE') &&
        !segments.contains('SECRET')) {
      return false;
    }
    return segments.any(sensitiveSegments.contains);
  }

  bool _looksLikePlaceholder(String value) {
    return value.contains('example') ||
        value.contains('changeme') ||
        value.contains('dummy') ||
        value.contains('placeholder') ||
        RegExp('x{4,}').hasMatch(value) ||
        RegExp(r'^<.*>$').hasMatch(value);
  }
}

/// Extracts the password portion of a database or broker connection URI.
///
/// Passwords may contain `@`, so the last `@` is treated as the userinfo
/// separator. Only the password span is reported and redacted.
final class ConnectionUriRule extends DetectionRule {
  const ConnectionUriRule({
    required super.id,
    required super.name,
    required super.severity,
    required super.explanation,
    required super.mitigation,
    required this.pattern,
    super.priority,
    this.minPasswordRuneLength = 1,
  });

  final RegExp pattern;
  final int minPasswordRuneLength;

  @override
  Iterable<RawMatch> detect(RuleContext context) sync* {
    for (final match in pattern.allMatches(context.text)) {
      context.checkBudget();
      final token = match.group(0);
      if (token == null) {
        continue;
      }
      final schemeEnd = token.indexOf('://');
      if (schemeEnd <= 0) {
        continue;
      }
      final restStart = schemeEnd + 3;
      if (restStart >= token.length) {
        continue;
      }
      final rest = token.substring(restStart);
      final lastAt = rest.lastIndexOf('@');
      if (lastAt < 0) {
        continue;
      }
      final userInfo = rest.substring(0, lastAt);
      final colon = userInfo.indexOf(':');
      if (colon < 0) {
        continue;
      }
      final password = userInfo.substring(colon + 1);
      if (password.runes.length < minPasswordRuneLength) {
        continue;
      }

      final start = match.start + restStart + colon + 1;
      final end = start + password.length;
      yield RawMatch(
        rule: this,
        start: start,
        end: end,
        secret: SecretValue.fromString(password),
      );
    }
  }
}

/// Reports the body of a PEM private-key block while preserving its markers.
final class PemBlockRule extends DetectionRule {
  const PemBlockRule({
    required super.id,
    required super.name,
    required super.severity,
    required super.explanation,
    required super.mitigation,
    required this.pattern,
    super.priority,
  });

  final RegExp pattern;

  @override
  Iterable<RawMatch> detect(RuleContext context) sync* {
    for (final match in pattern.allMatches(context.text)) {
      context.checkBudget();
      final body = match.group(1);
      final whole = match.group(0);
      if (body == null || whole == null) {
        continue;
      }
      final offset = whole.indexOf(body);
      if (offset < 0) {
        continue;
      }
      final start = match.start + offset;
      final end = start + body.length;
      if (context.text.substring(start, end).trim().isEmpty) {
        continue;
      }
      yield RawMatch(
        rule: this,
        start: start,
        end: end,
        secret: SecretValue.fromString(body),
        redactionStyle: RedactionStyle.preserveLineBreaks,
      );
    }
  }
}
