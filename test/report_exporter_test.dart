import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:leak_lens/services/report_exporter.dart';
import 'package:leaklens_engine/leaklens_engine.dart';

const String _awsKey = 'AKIAIOSFODNN7EXAMPLE';

ScanResult _scan(String text) {
  return LeakLensEngine().scan(
    ScanRequest(text: SecretValue.fromString(text), source: ScanSource.paste),
  );
}

Map<String, dynamic> _map(Object? value) => value! as Map<String, dynamic>;

List<dynamic> _list(Object? value) => value! as List<dynamic>;

Map<String, dynamic> _firstRun(Map<String, dynamic> document) =>
    _map(_list(document['runs']).single);

void main() {
  group('ReportExporter', () {
    test('emits a SARIF 2.1.0 document with rule metadata', () {
      final result = _scan('AWS_ACCESS_KEY_ID=$_awsKey');
      final sarif = ReportExporter.toSarif(result, source: 'paste');
      final document = _map(jsonDecode(sarif));

      expect(document['version'], '2.1.0');
      expect(document[r'$schema'], contains('sarif-2.1.0'));
      final run = _firstRun(document);
      final driver = _map(_map(run['tool'])['driver']);
      expect(driver['name'], 'LeakLens');

      final rules = _list(driver['rules']);
      final rule = _map(rules.single);
      expect(rule['id'], 'aws.access_key_id');
      expect(_map(rule['properties'])['severity'], 'HIGH');

      final sarifResult = _map(_list(run['results']).single);
      expect(sarifResult['ruleId'], 'aws.access_key_id');
      expect(sarifResult['level'], 'error');
      final location = _map(_list(sarifResult['locations']).single);
      final region = _map(_map(location['physicalLocation'])['region']);
      expect(region['startLine'], 1);
    });

    test('never includes raw secrets, context lines, or redacted text', () {
      const secret = 'ghp_123456789012345678901234567890123456';
      final result = _scan('GITHUB_TOKEN=$secret');
      final sarif = ReportExporter.toSarif(result);

      expect(result.findings, isNotEmpty);
      expect(sarif, isNot(contains(secret)));
      expect(sarif, isNot(contains('ghp_')));
      expect(sarif, isNot(contains(result.redactedDocument)));
      expect(
        sarif,
        isNot(contains(RedactionPolicy.maskCharacter)),
        reason: 'Exported reports must not carry masked document text either',
      );
      for (final finding in result.findings) {
        expect(sarif, isNot(contains(finding.contextLine ?? '«no-context»')));
      }
    });

    test('reports truncation and rule failures as metadata only', () {
      final engine = LeakLensEngine(
        limits: const ScanLimits(maxCharacters: 32),
      );
      final result = engine.scan(
        ScanRequest(
          text: SecretValue.fromString('$_awsKey ${'x' * 100}'),
          maxCharacters: 32,
        ),
      );
      final document = _map(jsonDecode(ReportExporter.toSarif(result)));
      final run = _firstRun(document);
      final properties = _map(run['properties']);

      expect(properties['truncated'], isTrue);
      expect(properties['scannedCharacters'], 32);
    });

    test('an empty result still produces a valid SARIF envelope', () {
      final result = _scan('nothing sensitive here');
      final document = _map(jsonDecode(ReportExporter.toSarif(result)));
      final run = _firstRun(document);

      expect(_list(run['results']), isEmpty);
      expect(_list(_map(_map(run['tool'])['driver'])['rules']), isEmpty);
    });
  });
}
