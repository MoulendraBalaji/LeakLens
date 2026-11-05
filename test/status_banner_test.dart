import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:leak_lens/models/finding.dart';
import 'package:leak_lens/widgets/status_banner.dart';

import 'test_support.dart';

void main() {
  group('StatusBanner states', () {
    testWidgets('idle never claims a clean scan', (tester) async {
      await tester.pumpWidget(
        bureauApp(const StatusBanner(findings: <Finding>[], hasScanned: false)),
      );

      expect(find.text('AWAITING INPUT'), findsOneWidget);
      expect(find.text('NO SECRETS DETECTED'), findsNothing);
    });

    testWidgets('scanning shows progress instead of a verdict', (tester) async {
      await tester.pumpWidget(
        bureauApp(const StatusBanner(findings: <Finding>[], isScanning: true)),
      );

      expect(find.text('SCANNING…'), findsOneWidget);
      expect(find.byType(CircularProgressIndicator), findsOneWidget);
      expect(find.text('AWAITING INPUT'), findsNothing);
      expect(find.text('NO SECRETS DETECTED'), findsNothing);
    });

    testWidgets('a completed clean scan is the only clean verdict', (
      tester,
    ) async {
      await tester.pumpWidget(
        bureauApp(const StatusBanner(findings: <Finding>[], hasScanned: true)),
      );

      expect(find.text('NO SECRETS DETECTED'), findsOneWidget);
      expect(find.text('AWAITING INPUT'), findsNothing);
    });

    testWidgets('an error is never rendered as clean or idle', (tester) async {
      await tester.pumpWidget(
        bureauApp(
          StatusBanner(
            findings: <Finding>[testFinding(Severity.high)],
            hasScanned: true,
            hasError: true,
          ),
        ),
      );

      expect(find.text('SCAN INCOMPLETE'), findsOneWidget);
      expect(find.text('NO SECRETS DETECTED'), findsNothing);
      expect(find.text('AWAITING INPUT'), findsNothing);
    });

    testWidgets('a truncated scan is partial, not clean', (tester) async {
      await tester.pumpWidget(
        bureauApp(
          const StatusBanner(
            findings: <Finding>[],
            hasScanned: true,
            truncated: true,
            scannedCharacters: 50000,
          ),
        ),
      );

      expect(find.text('PARTIAL SCAN'), findsOneWidget);
      expect(
        find.text('Only the first 50000 characters were scanned'),
        findsOneWidget,
      );
      expect(find.text('NO SECRETS DETECTED'), findsNothing);
    });

    testWidgets('a single finding uses the singular verdict and stamps', (
      tester,
    ) async {
      await tester.pumpWidget(
        bureauApp(
          StatusBanner(
            findings: <Finding>[testFinding(Severity.high)],
            hasScanned: true,
            onCopyRedacted: () {},
          ),
        ),
      );

      expect(find.text('1 SECRET DETECTED'), findsOneWidget);
      expect(find.text('1 HIGH'), findsOneWidget);
      expect(find.text('REDACT ALL'), findsOneWidget);
    });

    testWidgets('mixed severities show one stamp per severity', (tester) async {
      await tester.pumpWidget(
        bureauApp(
          StatusBanner(
            findings: <Finding>[
              testFinding(Severity.high, line: 1),
              testFinding(Severity.medium, line: 2),
              testFinding(Severity.low, line: 3),
            ],
            hasScanned: true,
          ),
        ),
      );

      expect(find.text('3 SECRETS DETECTED'), findsOneWidget);
      expect(find.text('1 HIGH'), findsOneWidget);
      expect(find.text('1 MED'), findsOneWidget);
      expect(find.text('1 LOW'), findsOneWidget);
    });

    testWidgets('the copy stamp invokes the callback once', (tester) async {
      var copies = 0;
      await tester.pumpWidget(
        bureauApp(
          StatusBanner(
            findings: <Finding>[testFinding(Severity.high)],
            hasScanned: true,
            onCopyRedacted: () => copies++,
          ),
        ),
      );

      await tester.tap(find.text('REDACT ALL'));
      await tester.pump();

      expect(copies, 1);
    });
  });
}
