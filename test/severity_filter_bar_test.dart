import 'package:flutter_test/flutter_test.dart';
import 'package:leak_lens/models/finding.dart';
import 'package:leak_lens/widgets/severity_filter_bar.dart';

import 'test_support.dart';

void main() {
  final findings = <Finding>[
    testFinding(Severity.high, line: 1),
    testFinding(Severity.medium, line: 2),
    testFinding(Severity.low, line: 3),
  ];

  testWidgets('counts every severity and defaults to ALL', (tester) async {
    await tester.pumpWidget(
      bureauApp(
        SeverityFilterBar(
          findings: findings,
          selected: null,
          onSelected: (_) {},
        ),
      ),
    );

    expect(find.text('ALL 3'), findsOneWidget);
    expect(find.text('HIGH 1'), findsOneWidget);
    expect(find.text('MED 1'), findsOneWidget);
    expect(find.text('LOW 1'), findsOneWidget);
  });

  testWidgets('selecting a severity reports it', (tester) async {
    Severity? selected;
    await tester.pumpWidget(
      bureauApp(
        SeverityFilterBar(
          findings: findings,
          selected: null,
          onSelected: (value) => selected = value,
        ),
      ),
    );

    await tester.tap(find.text('HIGH 1'));
    await tester.pump();

    expect(selected, Severity.high);
  });

  testWidgets('ALL clears the filter', (tester) async {
    Severity? selected = Severity.high;
    await tester.pumpWidget(
      bureauApp(
        SeverityFilterBar(
          findings: findings,
          selected: Severity.high,
          onSelected: (value) => selected = value,
        ),
      ),
    );

    await tester.tap(find.text('ALL 3'));
    await tester.pump();

    expect(selected, isNull);
  });

  testWidgets('a severity with no findings is disabled', (tester) async {
    var calls = 0;
    await tester.pumpWidget(
      bureauApp(
        SeverityFilterBar(
          findings: <Finding>[testFinding(Severity.high)],
          selected: null,
          onSelected: (_) => calls++,
        ),
      ),
    );

    expect(find.text('MED 0'), findsOneWidget);
    await tester.tap(find.text('MED 0'));
    await tester.pump();

    expect(calls, 0);
  });
}
