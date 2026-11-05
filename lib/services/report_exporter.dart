import 'dart:convert';

import 'package:leaklens_engine/leaklens_engine.dart';

/// Serialises a [ScanResult] as a SARIF 2.1.0 document.
///
/// The output intentionally contains only rule metadata, severity, line
/// numbers, and span lengths. It never includes the raw document, the redacted
/// context line, or any matched value, so exporting a report cannot leak a
/// credential.
abstract final class ReportExporter {
  static const String _schema = 'https://json.schemastore.org/sarif-2.1.0.json';

  /// Returns an indented SARIF JSON document for [result].
  ///
  /// [source] is a short label such as `paste`, `ocr`, or `qr`; it becomes the
  /// artifact URI so consumers can tell which surface produced the result.
  static String toSarif(ScanResult result, {String source = 'unknown'}) {
    final usedRuleIds = result.findings
        .map((Finding finding) => finding.ruleId)
        .toSet();
    final rules = <Map<String, Object?>>[];
    for (final rule in builtinRules) {
      if (!usedRuleIds.contains(rule.id)) {
        continue;
      }
      rules.add(<String, Object?>{
        'id': rule.id,
        'name': rule.name,
        'shortDescription': <String, Object?>{'text': rule.name},
        'fullDescription': <String, Object?>{'text': rule.explanation},
        'help': <String, Object?>{'text': rule.mitigation},
        'properties': <String, Object?>{'severity': rule.severity.label},
      });
    }

    final results = <Map<String, Object?>>[
      for (final finding in result.findings)
        <String, Object?>{
          'ruleId': finding.ruleId,
          'level': _level(finding.severity),
          'message': <String, Object?>{'text': '${finding.type} detected'},
          'locations': <Map<String, Object?>>[
            <String, Object?>{
              'physicalLocation': <String, Object?>{
                'artifactLocation': <String, Object?>{
                  'uri': 'leaklens/$source',
                },
                'region': <String, Object?>{'startLine': finding.lineNumber},
              },
            },
          ],
          'properties': <String, Object?>{
            'severity': finding.severity.label,
            'startOffset': finding.startIndex,
            'endOffset': finding.endIndex,
            'matchedRuneLength': finding.matchedRuneLength,
            if (finding.entropy != null) 'entropy': finding.entropy,
          },
        },
    ];

    final document = <String, Object?>{
      r'$schema': _schema,
      'version': '2.1.0',
      'runs': <Map<String, Object?>>[
        <String, Object?>{
          'tool': <String, Object?>{
            'driver': <String, Object?>{
              'name': 'LeakLens',
              'semanticVersion': '1.2.0',
              'rules': rules,
            },
          },
          'results': results,
          'properties': <String, Object?>{
            'scannedCharacters': result.scannedCharacters,
            'truncated': result.truncated,
            'ruleFailures': <String>[
              for (final failure in result.ruleFailures)
                '${failure.ruleId}:${failure.reason}',
            ],
          },
        },
      ],
    };

    return const JsonEncoder.withIndent('  ').convert(document);
  }

  static String _level(Severity severity) {
    switch (severity) {
      case Severity.high:
        return 'error';
      case Severity.medium:
        return 'warning';
      case Severity.low:
        return 'note';
    }
  }
}
