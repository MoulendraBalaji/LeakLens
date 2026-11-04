import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:leak_lens/main.dart';
import 'package:leak_lens/providers/rule_settings_provider.dart';
import 'package:leak_lens/providers/scan_providers.dart';
import 'package:leak_lens/services/scan_service.dart';
import 'package:leak_lens/widgets/leaklens_mark.dart';
import 'package:leaklens_engine/leaklens_engine.dart';
import 'package:shared_preferences/shared_preferences.dart';

final class _ImmediateScanService implements ScanService {
  @override
  Future<ScanResult> scan(
    String text, {
    ScanSource source = ScanSource.unknown,
  }) async {
    return LeakLensEngine().scan(
      ScanRequest(text: SecretValue.fromString(text), source: source),
    );
  }
}

final class _FailingScanService implements ScanService {
  @override
  Future<ScanResult> scan(
    String text, {
    ScanSource source = ScanSource.unknown,
  }) async {
    throw const InputTooLargeFailure(length: 10, limit: 5);
  }
}

Widget _app() {
  return const ProviderScope(child: LeakLensApp());
}

void main() {
  testWidgets('LeakLens launches with the idle security posture', (
    WidgetTester tester,
  ) async {
    SharedPreferences.setMockInitialValues(<String, Object>{});
    await tester.pumpWidget(_app());
    await tester.pump();

    // Brand + version badge.
    expect(find.text('LeakLens'), findsOneWidget);
    expect(find.byType(LeakLensMark), findsWidgets);
    expect(find.text('v1.1'), findsOneWidget);
    expect(find.text('ON-DEVICE'), findsOneWidget);

    // Navigation labels.
    expect(find.text('PASTE'), findsWidgets);
    expect(find.text('SCAN'), findsOneWidget);
    expect(find.text('RULES'), findsOneWidget);

    // An empty buffer is not a clean scan.
    expect(find.text('AWAITING INPUT'), findsOneWidget);
    expect(find.text('NO SECRETS DETECTED'), findsNothing);

    // Theme toggle present.
    expect(find.byTooltip('Toggle light / dark mode'), findsOneWidget);
  });

  testWidgets('theme toggle switches between dark and light', (
    WidgetTester tester,
  ) async {
    SharedPreferences.setMockInitialValues(<String, Object>{});
    await tester.pumpWidget(_app());
    await tester.pump();

    BuildContext appContext() => tester.element(find.text('LeakLens'));
    expect(Theme.of(appContext()).brightness, Brightness.light);

    await tester.tap(find.byTooltip('Toggle light / dark mode'));
    await tester.pumpAndSettle();
    expect(Theme.of(appContext()).brightness, Brightness.dark);

    await tester.tap(find.byTooltip('Toggle light / dark mode'));
    await tester.pumpAndSettle();
    expect(Theme.of(appContext()).brightness, Brightness.light);
  });

  testWidgets('pasted secret is detected and the card shows only a mask', (
    WidgetTester tester,
  ) async {
    SharedPreferences.setMockInitialValues(<String, Object>{});
    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          scanServiceProvider.overrideWithValue(_ImmediateScanService()),
        ],
        child: const LeakLensApp(),
      ),
    );
    await tester.pump();

    const raw = 'GITHUB_TOKEN=ghp_123456789012345678901234567890123456';
    await tester.enterText(find.byType(TextField), raw);
    await tester.pump(const Duration(milliseconds: 350));
    await tester.pumpAndSettle();

    expect(find.text('1 SECRET DETECTED'), findsOneWidget);

    final snippet = tester.widget<SelectableText>(
      find.byType(SelectableText).first,
    );
    expect(snippet.data, isNot(contains('ghp_')));
    expect(snippet.data, contains('•'));
  });

  testWidgets('a failed scan is never presented as a clean result', (
    WidgetTester tester,
  ) async {
    SharedPreferences.setMockInitialValues(<String, Object>{});
    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          scanServiceProvider.overrideWithValue(_FailingScanService()),
        ],
        child: const LeakLensApp(),
      ),
    );
    await tester.pump();

    await tester.enterText(find.byType(TextField), 'some text');
    await tester.pump(const Duration(milliseconds: 350));
    await tester.pumpAndSettle();

    expect(find.text('SCAN INCOMPLETE'), findsOneWidget);
    expect(find.text('NO SECRETS DETECTED'), findsNothing);
    expect(find.text('AWAITING INPUT'), findsNothing);
  });

  testWidgets('detector catalogue lists every bundled rule', (
    WidgetTester tester,
  ) async {
    SharedPreferences.setMockInitialValues(<String, Object>{});
    await tester.pumpWidget(_app());
    await tester.pump();

    await tester.tap(find.text('RULES'));
    await tester.pumpAndSettle();

    expect(find.text('DETECTOR CATALOGUE'), findsOneWidget);
    expect(find.text('AWS Access Key ID'), findsOneWidget);
    expect(find.text('OpenAI API Key'), findsOneWidget);
    expect(find.text('Hugging Face Access Token'), findsOneWidget);
    expect(
      find.text(
        '${allRuleIds.length} of ${allRuleIds.length} detectors active',
      ),
      findsOneWidget,
    );
    expect(find.byType(Switch), findsWidgets);
  });

  testWidgets('paste and catalogue layouts survive 360dp at 200% text', (
    WidgetTester tester,
  ) async {
    SharedPreferences.setMockInitialValues(<String, Object>{});
    tester.view.physicalSize = const Size(360, 800);
    tester.view.devicePixelRatio = 1;
    tester.binding.platformDispatcher.textScaleFactorTestValue = 2;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);
    addTearDown(
      tester.binding.platformDispatcher.clearTextScaleFactorTestValue,
    );

    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          scanServiceProvider.overrideWithValue(_ImmediateScanService()),
        ],
        child: const LeakLensApp(),
      ),
    );
    await tester.pump();
    expect(tester.takeException(), isNull);

    await tester.enterText(
      find.byType(TextField),
      'GITHUB_TOKEN=ghp_123456789012345678901234567890123456',
    );
    await tester.pump(const Duration(milliseconds: 350));
    await tester.pumpAndSettle();
    expect(tester.takeException(), isNull);

    await tester.tap(find.text('RULES'));
    await tester.pumpAndSettle();
    expect(tester.takeException(), isNull);
  });
}
