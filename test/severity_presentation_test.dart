import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:leak_lens/models/finding.dart';
import 'package:leak_lens/theme/neo_theme.dart';

void main() {
  group('SeverityPresentation follows the active palette', () {
    test('light severity accents are the Bureau ink set', () {
      expect(Severity.high.colorFor(NeoColors.light), NeoColors.light.red);
      expect(Severity.medium.colorFor(NeoColors.light), NeoColors.light.yellow);
      expect(Severity.low.colorFor(NeoColors.light), NeoColors.light.cyan);
    });

    test('dark severity accents are the night archive ink set', () {
      expect(Severity.high.colorFor(NeoColors.dark), NeoColors.dark.red);
      expect(Severity.medium.colorFor(NeoColors.dark), NeoColors.dark.yellow);
      expect(Severity.low.colorFor(NeoColors.dark), NeoColors.dark.cyan);
    });

    test('backgrounds are translucent versions of the accent', () {
      expect(
        Severity.high.backgroundColorFor(NeoColors.light),
        NeoColors.light.red.withValues(alpha: 0.10),
      );
      expect(
        Severity.high.backgroundColorFor(NeoColors.dark),
        NeoColors.dark.red.withValues(alpha: 0.18),
      );
    });

    test('every severity has a distinct icon', () {
      final icons = {
        Severity.high.icon,
        Severity.medium.icon,
        Severity.low.icon,
      };
      expect(icons, hasLength(3));
    });

    test('severity accents are not hard-coded cyberpunk colours', () {
      for (final colors in <NeoColors>[NeoColors.light, NeoColors.dark]) {
        for (final severity in Severity.values) {
          final accent = severity.colorFor(colors);
          expect(accent, isNot(const Color(0xFFF43F5E)));
          expect(accent, isNot(const Color(0xFFF59E0B)));
          expect(accent, isNot(const Color(0xFF38BDF8)));
        }
      }
    });
  });
}
