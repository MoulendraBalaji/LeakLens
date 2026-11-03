import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:google_fonts/google_fonts.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'l10n/gen/app_localizations.dart';
import 'screens/home_screen.dart';
import 'services/secure_clipboard.dart';
import 'services/temp_file_janitor.dart';
import 'theme/neo_theme.dart';
import 'widgets/privacy_shield.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();

  // No-network guarantee: prevent google_fonts from attempting runtime fetches.
  GoogleFonts.config.allowRuntimeFetching = false;

  // Remove OCR temp files left behind by a previous crash or force-kill.
  await TempFileJanitor.sweep();

  final prefs = await SharedPreferences.getInstance();
  final isDark = prefs.getBool('theme_dark') ?? true;

  runApp(ProviderScope(child: LeakLensApp(initialDark: isDark)));
}

/// Root application widget for LeakLens.
class LeakLensApp extends StatefulWidget {
  final bool initialDark;

  const LeakLensApp({super.key, this.initialDark = true});

  @override
  State<LeakLensApp> createState() => _LeakLensAppState();
}

class _LeakLensAppState extends State<LeakLensApp> with WidgetsBindingObserver {
  late bool _isDark = widget.initialDark;
  bool _isObscured = false;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    _applySystemOverlay();
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    SecureClipboard.cancelPendingClear();
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    final shouldObscure = state != AppLifecycleState.resumed;
    if (shouldObscure != _isObscured) {
      setState(() => _isObscured = shouldObscure);
    }
  }

  void _applySystemOverlay() {
    SystemChrome.setSystemUIOverlayStyle(
      SystemUiOverlayStyle(
        statusBarColor: Colors.transparent,
        statusBarIconBrightness: _isDark ? Brightness.light : Brightness.dark,
        statusBarBrightness: _isDark ? Brightness.dark : Brightness.light,
        systemNavigationBarColor: _isDark
            ? const Color(0xFF080B11)
            : const Color(0xFFF8FAFC),
        systemNavigationBarIconBrightness: _isDark
            ? Brightness.light
            : Brightness.dark,
      ),
    );
  }

  void _toggleTheme() {
    setState(() => _isDark = !_isDark);
    _applySystemOverlay();
    SharedPreferences.getInstance().then(
      (prefs) => prefs.setBool('theme_dark', _isDark),
    );
  }

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      onGenerateTitle: (context) => AppLocalizations.of(context).appTitle,
      debugShowCheckedModeBanner: false,
      theme: NeoTheme.lightTheme,
      darkTheme: NeoTheme.darkTheme,
      themeMode: _isDark ? ThemeMode.dark : ThemeMode.light,
      localizationsDelegates: AppLocalizations.localizationsDelegates,
      supportedLocales: AppLocalizations.supportedLocales,
      home: Stack(
        children: [
          HomeScreen(isDark: _isDark, onToggleTheme: _toggleTheme),
          if (_isObscured) const Positioned.fill(child: PrivacyShield()),
        ],
      ),
    );
  }
}
