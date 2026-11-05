import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:leak_lens/theme/neo_theme.dart';
import 'package:leak_lens/widgets/leaklens_mark.dart';
import 'package:leak_lens/widgets/privacy_shield.dart';

import 'test_support.dart';

void main() {
  group('PrivacyShield', () {
    testWidgets('announces that records are sealed', (tester) async {
      await tester.pumpWidget(bureauApp(const PrivacyShield()));

      expect(find.text('RECORDS SEALED'), findsOneWidget);
      expect(
        find.text(
          'LeakLens hides its contents whenever it is not in the foreground.',
        ),
        findsOneWidget,
      );
      expect(find.byType(LeakLensMark), findsOneWidget);
    });

    testWidgets('is opaque in the light theme', (tester) async {
      await tester.pumpWidget(bureauApp(const PrivacyShield()));

      final cover = tester.widget<ColoredBox>(
        find.byWidgetPredicate(
          (Widget widget) =>
              widget is ColoredBox &&
              widget.color == NeoColors.light.background,
        ),
      );
      expect(cover.color.a, 1.0);
    });

    testWidgets('is opaque in the night theme', (tester) async {
      await tester.pumpWidget(bureauApp(const PrivacyShield(), dark: true));

      expect(
        find.byWidgetPredicate(
          (Widget widget) =>
              widget is ColoredBox && widget.color == NeoColors.dark.background,
        ),
        findsOneWidget,
      );
    });

    testWidgets('never renders scan content behind the seal', (tester) async {
      await tester.pumpWidget(bureauApp(const PrivacyShield()));

      // The shield is a standalone cover; it must not inherit or display any
      // previous scan surface such as a status verdict or finding card.
      expect(find.text('NO SECRETS DETECTED'), findsNothing);
      expect(find.text('AWAITING INPUT'), findsNothing);
      expect(find.text('REDACT ALL'), findsNothing);
    });
  });
}
