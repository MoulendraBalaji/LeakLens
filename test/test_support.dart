import 'package:flutter/material.dart';
import 'package:leak_lens/l10n/gen/app_localizations.dart';
import 'package:leak_lens/models/finding.dart';
import 'package:leak_lens/theme/neo_theme.dart';

/// Wraps a widget in the real app theme and localizations for widget tests.
Widget bureauApp(Widget child, {bool dark = false}) {
  return MaterialApp(
    theme: NeoTheme.lightTheme,
    darkTheme: NeoTheme.darkTheme,
    themeMode: dark ? ThemeMode.dark : ThemeMode.light,
    localizationsDelegates: AppLocalizations.localizationsDelegates,
    supportedLocales: AppLocalizations.supportedLocales,
    home: Scaffold(body: child),
  );
}

/// A presentation-safe finding with no raw secret in any field.
Finding testFinding(
  Severity severity, {
  int line = 3,
  String type = 'Test Credential',
  String? contextLine = 'TOKEN=••••••••',
}) {
  return Finding(
    id: 'test.rule:$line:${severity.name}',
    ruleId: 'test.rule',
    type: type,
    severity: severity,
    lineNumber: line,
    startIndex: 0,
    endIndex: 8,
    matchedRuneLength: 8,
    redactedText: '••••••••',
    explanation: 'A test credential was found in the buffer.',
    mitigation: 'Rotate the credential and remove it from the source.',
    contextLine: contextLine,
  );
}
