import 'package:flutter_test/flutter_test.dart';
import 'package:leak_lens/services/ocr_text_cleaner.dart';
import 'package:leaklens_engine/leaklens_engine.dart';

void main() {
  group('OcrTextCleaner', () {
    test('strips invisible OCR artifacts while preserving content', () {
      const raw =
          'AWS_SECRET\u00ad_ACCESS_KEY=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY '
          '\u200b\n';
      final cleaned = OcrTextCleaner.clean(raw);

      expect(cleaned.contains('\u00ad'), isFalse);
      expect(cleaned.contains('\u200b'), isFalse);
      expect(cleaned.contains('AWS_SECRET_ACCESS_KEY'), isTrue);
      expect(
        cleaned.contains('wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY'),
        isTrue,
      );
      expect(cleaned.endsWith('\n '), isFalse);
    });

    test('normalises non-breaking spaces to regular spaces', () {
      const raw = 'ghp_\u00a0abc123';
      expect(OcrTextCleaner.clean(raw), equals('ghp_ abc123'));
    });

    test('cleaned OCR output still detects secrets', () {
      const raw = 'TOKEN\u00ad=ghp_123456789012345678901234567890123456 \u200b';
      final cleaned = OcrTextCleaner.clean(raw);
      final result = LeakLensEngine().scan(
        ScanRequest(text: SecretValue.fromString(cleaned)),
      );

      expect(result.findings.any((f) => f.type.contains('GitHub')), isTrue);
    });
  });
}
