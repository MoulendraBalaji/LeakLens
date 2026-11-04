import 'package:flutter_test/flutter_test.dart';
import 'package:leak_lens/services/scan_service.dart';
import 'package:leaklens_engine/leaklens_engine.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  group('IsolateScanService', () {
    const service = IsolateScanService();

    test(
      'scans through the isolate and returns only redacted output',
      () async {
        const raw = 'AWS_ACCESS_KEY_ID=AKIAIOSFODNN7EXAMPLE';
        final result = await service.scan(raw, source: ScanSource.paste);

        expect(result.findings, isNotEmpty);
        expect(result.findings.first.type, contains('AWS'));
        expect(result.findings.first.severity, Severity.high);

        // The raw value must not survive anywhere in the result crossing back.
        expect(
          result.redactedDocument.contains('AKIAIOSFODNN7EXAMPLE'),
          isFalse,
        );
        expect(result.redactedDocument.contains('AKIA'), isFalse);
        expect(result.findings.first.redactedText.contains('AKIA'), isFalse);
        expect(result.findings.first.redactedText.contains('MPLE'), isFalse);
      },
    );

    test(
      'surfaces typed failures instead of returning a clean verdict',
      () async {
        await expectLater(
          service.scan('   \n\t  '),
          throwsA(isA<EmptyInputFailure>()),
        );
      },
    );

    test('redacts a database password containing @ characters', () async {
      const raw =
          'DATABASE_URL=postgres://app_user:z9#kL2!vP0@xQ8^mC4&wR1@db/main';
      final result = await service.scan(raw, source: ScanSource.paste);

      expect(result.redactedDocument.contains('z9#kL2!vP0'), isFalse);
      expect(result.redactedDocument.contains('xQ8^mC4&wR1'), isFalse);
      expect(result.redactedDocument.contains('postgres://'), isTrue);
    });

    test('runs only the enabled detectors', () async {
      const raw = 'AWS_ACCESS_KEY_ID=AKIAIOSFODNN7EXAMPLE';
      const jwtOnly = IsolateScanService(enabledRuleIds: {'jwt.token'});
      final result = await jwtOnly.scan(raw);

      expect(result.findings, isEmpty);
      // The engine still returns the document, but nothing matched.
      expect(result.redactedDocument, contains('AKIAIOSFODNN7EXAMPLE'));
    });

    test('an unknown-only detector set falls back to the catalogue', () async {
      const raw = 'AWS_ACCESS_KEY_ID=AKIAIOSFODNN7EXAMPLE';
      const unknownOnly = IsolateScanService(
        enabledRuleIds: {'does.not.exist'},
      );
      final result = await unknownOnly.scan(raw);

      expect(result.findings, isNotEmpty);
      expect(result.redactedDocument.contains('AKIA'), isFalse);
    });
  });
}
