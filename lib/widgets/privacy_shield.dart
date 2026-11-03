import 'package:flutter/material.dart';

import '../l10n/gen/app_localizations.dart';
import '../theme/neo_theme.dart';

/// Opaque cover shown whenever the app is not the active foreground app.
///
/// `FLAG_SECURE` already blocks OS screenshots and screen recording. This shield
/// is a second layer for the app-switcher snapshot and for devices where the
/// flag is ignored by an OEM skin.
class PrivacyShield extends StatelessWidget {
  const PrivacyShield({super.key});

  @override
  Widget build(BuildContext context) {
    final c = NeoColors.of(context);
    final l10n = AppLocalizations.of(context);

    return Semantics(
      container: true,
      label: l10n.privacyShieldTitle,
      child: ColoredBox(
        color: c.background,
        child: Center(
          child: Padding(
            padding: const EdgeInsets.all(32),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Container(
                  width: 64,
                  height: 64,
                  decoration: BoxDecoration(
                    color: c.surface,
                    borderRadius: BorderRadius.circular(18),
                    border: Border.all(color: c.border, width: 1.2),
                  ),
                  child: Icon(
                    Icons.visibility_off_rounded,
                    size: 30,
                    color: c.textSecondary,
                  ),
                ),
                const SizedBox(height: 18),
                Text(
                  l10n.privacyShieldTitle,
                  textAlign: TextAlign.center,
                  style: NeoTheme.fontDisplay(
                    fontSize: 20,
                    fontWeight: FontWeight.w800,
                    color: c.textBright,
                  ),
                ),
                const SizedBox(height: 8),
                Text(
                  l10n.privacyShieldSubtitle,
                  textAlign: TextAlign.center,
                  style: NeoTheme.fontSans(
                    fontSize: 13,
                    height: 1.4,
                    color: c.textSecondary,
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
