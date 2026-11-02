import 'dart:math' as math;

import 'finding.dart';
import 'line_index.dart';
import 'redaction.dart';
import 'rules/builtin_rules.dart';
import 'rules/rule.dart';
import 'scan_failure.dart';
import 'scan_request.dart';
import 'scan_result.dart';
import 'severity.dart';

/// Runs the declarative rule catalogue over one document.
///
/// The engine is pure and synchronous. It never performs I/O, never touches the
/// network, and never retains a document after [scan] returns. Callers that
/// need to keep the UI responsive should run it inside a background isolate.
final class LeakLensEngine {
  LeakLensEngine({
    List<DetectionRule>? rules,
    this.limits = const ScanLimits(),
    this.redaction = const RedactionPolicy(),
  }) : rules = List<DetectionRule>.unmodifiable(rules ?? builtinRules);

  /// Ordered rules applied to every scan.
  final List<DetectionRule> rules;

  /// Hard input, time, and match limits.
  final ScanLimits limits;

  /// Redaction policy used for every matched span.
  final RedactionPolicy redaction;

  /// Scans [request] and returns a fully redacted result.
  ///
  /// Throws [EmptyInputFailure] when the document has no scannable characters
  /// and [InputTooLargeFailure] when the document exceeds the effective limit
  /// and [allowTruncation] is false. With the default `allowTruncation: true`,
  /// oversized documents are cut to the limit and the result is flagged with
  /// [ScanResult.truncated]; callers must surface that flag to the user.
  ScanResult scan(ScanRequest request, {bool allowTruncation = true}) {
    final stopwatch = Stopwatch()..start();
    final source = request.text.reveal();
    if (source.trim().isEmpty) {
      throw const EmptyInputFailure();
    }

    final limit = math.min(request.maxCharacters, limits.maxCharacters);
    if (limit <= 0) {
      throw InputTooLargeFailure(length: source.length, limit: limit);
    }

    var text = source;
    var truncated = false;
    if (text.length > limit) {
      if (!allowTruncation) {
        throw InputTooLargeFailure(length: text.length, limit: limit);
      }
      text = text.substring(0, _safeCut(text, limit));
      truncated = true;
    }

    final lines = LineIndex.from(text);
    final context = RuleContext(text: text, lines: lines, limits: limits);
    final matches = <RawMatch>[];
    final failures = <RuleFailure>[];

    for (final rule in rules) {
      context.beginRule();
      try {
        for (final match in rule.detect(context)) {
          final normalized = _normalizeSpan(match, text);
          if (normalized != null) {
            matches.add(normalized);
          }
        }
      } on RuleBudgetExceeded catch (error) {
        failures.add(RuleFailure(ruleId: rule.id, reason: error.reason));
      } on Exception {
        // A single malformed rule must never invalidate other detectors. The
        // reason is a stable code; exception text is never surfaced because it
        // may contain document content.
        failures.add(RuleFailure(ruleId: rule.id, reason: 'rule_error'));
      }
    }

    final findings = _merge(matches, text, lines);
    final withContext = <Finding>[];
    for (final finding in findings) {
      withContext.add(
        finding.copyWith(
          contextLine: _contextLine(finding, findings, text, lines),
        ),
      );
    }

    stopwatch.stop();
    return ScanResult(
      findings: List<Finding>.unmodifiable(withContext),
      redactedDocument: buildRedactedDocument(text, withContext),
      scannedCharacters: text.length,
      elapsed: stopwatch.elapsed,
      truncated: truncated,
      ruleFailures: List<RuleFailure>.unmodifiable(failures),
    );
  }

  /// Cuts [text] at [limit] without splitting a surrogate pair.
  static int _safeCut(String text, int limit) {
    if (limit <= 0) {
      return 0;
    }
    if (limit >= text.length) {
      return text.length;
    }
    final before = text.codeUnitAt(limit - 1);
    final after = text.codeUnitAt(limit);
    if (_isHighSurrogate(before) && _isLowSurrogate(after)) {
      return limit - 1;
    }
    return limit;
  }

  /// Clamps a raw span to the document and expands it to rune boundaries.
  static RawMatch? _normalizeSpan(RawMatch match, String text) {
    var start = match.start.clamp(0, text.length);
    var end = match.end.clamp(0, text.length);
    if (start >= end) {
      return null;
    }

    if (start > 0 &&
        start < text.length &&
        _isLowSurrogate(text.codeUnitAt(start)) &&
        _isHighSurrogate(text.codeUnitAt(start - 1))) {
      start--;
    }
    if (end > 0 &&
        end < text.length &&
        _isHighSurrogate(text.codeUnitAt(end - 1)) &&
        _isLowSurrogate(text.codeUnitAt(end))) {
      end++;
    }

    if (start >= end) {
      return null;
    }
    if (start == match.start && end == match.end) {
      return match;
    }
    return RawMatch(
      rule: match.rule,
      start: start,
      end: end,
      secret: match.secret,
      entropy: match.entropy,
      label: match.label,
      severityOverride: match.severityOverride,
      redactionStyle: match.redactionStyle,
    );
  }

  /// Resolves overlapping matches into sorted, non-overlapping findings.
  ///
  /// Overlap is resolved by span union; the surviving metadata comes from the
  /// most severe, then highest-priority, then longest match, with the rule id as
  /// a deterministic tie-breaker.
  List<Finding> _merge(List<RawMatch> matches, String text, LineIndex lines) {
    if (matches.isEmpty) {
      return const <Finding>[];
    }

    final sorted = List<RawMatch>.of(matches)..sort(_compareMatches);
    final clusters = <_Cluster>[];
    for (final match in sorted) {
      if (clusters.isNotEmpty && match.start < clusters.last.end) {
        clusters.last.absorb(match);
      } else {
        clusters.add(_Cluster(match));
      }
    }

    final findings = <Finding>[];
    for (final cluster in clusters) {
      final representative = cluster.representative;
      final rule = representative.rule;
      final span = text.substring(cluster.start, cluster.end);
      final style = span.contains('\n') || span.contains('\r')
          ? RedactionStyle.preserveLineBreaks
          : representative.redactionStyle;
      final label = representative.label;

      findings.add(
        Finding(
          id: '${rule.id}:${cluster.start}:${cluster.end}',
          ruleId: rule.id,
          type: label == null ? rule.name : '${rule.name} ($label)',
          severity: cluster.severity,
          lineNumber: lines.lineNumberAt(cluster.start),
          startIndex: cluster.start,
          endIndex: cluster.end,
          matchedRuneLength: span.runes.length,
          redactedText: redaction.redact(span, style: style),
          explanation: rule.explanation,
          mitigation: rule.mitigation,
          entropy: representative.entropy,
        ),
      );
    }
    return List<Finding>.unmodifiable(findings);
  }

  /// Builds the safe context line for [target].
  ///
  /// Every finding that intersects the same source line is masked, so two
  /// secrets on one line cannot reveal each other. Very long lines are windowed
  /// around the target span and collapsed for display.
  String _contextLine(
    Finding target,
    List<Finding> all,
    String text,
    LineIndex lines,
  ) {
    final lineStart = lines.lineStart(target.lineNumber);
    final lineEnd = lines.lineEnd(target.lineNumber);
    if (lineStart >= lineEnd) {
      return '';
    }

    final buffer = StringBuffer();
    var cursor = lineStart;
    var focusStart = -1;
    var focusEnd = -1;

    for (final finding in all) {
      if (finding.endIndex <= lineStart) {
        continue;
      }
      if (finding.startIndex >= lineEnd) {
        break;
      }
      final start = math.max(finding.startIndex, lineStart);
      final end = math.min(finding.endIndex, lineEnd);
      if (end <= cursor) {
        continue;
      }
      if (start > cursor) {
        buffer.write(text.substring(cursor, start));
      }
      if (finding.id == target.id) {
        focusStart = buffer.length;
      }
      final wholeSpan = start == finding.startIndex && end == finding.endIndex;
      buffer.write(
        wholeSpan
            ? finding.redactedText
            : redaction.redact(text.substring(start, end)),
      );
      if (finding.id == target.id) {
        focusEnd = buffer.length;
      }
      cursor = end;
    }
    if (cursor < lineEnd) {
      buffer.write(text.substring(cursor, lineEnd));
    }

    final line = buffer.toString();
    var snippet = line;
    var prefix = '';
    var suffix = '';
    const maxContextLength = 240;
    if (line.length > maxContextLength && focusStart >= 0) {
      final focusLength = math
          .min(focusEnd - focusStart, maxContextLength)
          .clamp(0, maxContextLength);
      final room = maxContextLength - focusLength;
      var start = math.max(0, focusStart - room ~/ 2);
      final end = math.min(line.length, start + maxContextLength);
      start = math.max(0, end - maxContextLength);
      snippet = line.substring(start, end);
      if (start > 0) {
        prefix = '\u2026';
      }
      if (end < line.length) {
        suffix = '\u2026';
      }
    }

    final collapsed = snippet.replaceAll(RegExp(r'\s+'), ' ').trim();
    if (collapsed.isEmpty) {
      return '';
    }
    return '$prefix$collapsed$suffix';
  }
}

/// A group of overlapping matches resolved into one span.
final class _Cluster {
  _Cluster(RawMatch match)
    : start = match.start,
      end = match.end,
      representative = match,
      severity = match.severity;

  int start;
  int end;
  RawMatch representative;
  Severity severity;

  void absorb(RawMatch match) {
    if (match.start < start) {
      start = match.start;
    }
    if (match.end > end) {
      end = match.end;
    }
    severity = Severity.max(severity, match.severity);
    if (_precedes(match, representative)) {
      representative = match;
    }
  }
}

/// Ordering used while sweeping matches: earlier, longer, more severe, then
/// higher priority, then rule id.
int _compareMatches(RawMatch a, RawMatch b) {
  var result = a.start.compareTo(b.start);
  if (result != 0) {
    return result;
  }
  result = b.end.compareTo(a.end);
  if (result != 0) {
    return result;
  }
  result = b.severity.weight.compareTo(a.severity.weight);
  if (result != 0) {
    return result;
  }
  result = b.rule.priority.compareTo(a.rule.priority);
  if (result != 0) {
    return result;
  }
  return a.rule.id.compareTo(b.rule.id);
}

/// True when [candidate] should represent a cluster better than [current].
bool _precedes(RawMatch candidate, RawMatch current) {
  if (candidate.severity.weight != current.severity.weight) {
    return candidate.severity.weight > current.severity.weight;
  }
  if (candidate.rule.priority != current.rule.priority) {
    return candidate.rule.priority > current.rule.priority;
  }
  final candidateLength = candidate.end - candidate.start;
  final currentLength = current.end - current.start;
  if (candidateLength != currentLength) {
    return candidateLength > currentLength;
  }
  return candidate.rule.id.compareTo(current.rule.id) < 0;
}

bool _isHighSurrogate(int unit) => unit >= 0xD800 && unit <= 0xDBFF;

bool _isLowSurrogate(int unit) => unit >= 0xDC00 && unit <= 0xDFFF;
