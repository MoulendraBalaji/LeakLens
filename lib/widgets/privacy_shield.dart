import 'package:flutter/material.dart';

import '../l10n/gen/app_localizations.dart';
import '../theme/neo_theme.dart';
import 'bureau_motifs.dart';

/// Opaque cover shown whenever the app is not the active foreground app.
///
/// `FLAG_SECURE` already blocks OS screenshots and screen recording. This shield
/// is a second layer for the app-switcher snapshot and for devices where the
/// flag is ignored by an OEM skin. Presented as a sealed records envelope.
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
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(28),
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 360),
              child: Container(
                decoration: BoxDecoration(
                  color: c.surface,
                  border: Border.all(color: c.border, width: 1.4),
                  boxShadow: [
                    NeoTheme.hardShadow(
                      c.shadow,
                      offset: NeoTheme.hardOffsetLg,
                    ),
                  ],
                ),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    Container(height: 7, color: c.red),
                    Padding(
                      padding: const EdgeInsets.fromLTRB(24, 26, 24, 24),
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Container(
                            width: 60,
                            height: 60,
                            decoration: BoxDecoration(
                              border: Border.all(color: c.red, width: 1.6),
                            ),
                            child: Center(
                              child: Text(
                                'LL',
                                style: NeoTheme.fontMono(
                                  fontSize: 19,
                                  fontWeight: FontWeight.w800,
                                  color: c.red,
                                  letterSpacing: 1,
                                ),
                              ),
                            ),
                          ),
                          const SizedBox(height: 20),
                          Text(
                            l10n.privacyShieldTitle,
                            textAlign: TextAlign.center,
                            style: NeoTheme.fontDisplay(
                              fontSize: 22,
                              fontWeight: FontWeight.w700,
                              color: c.textBright,
                              letterSpacing: 0.5,
                            ),
                          ),
                          const SizedBox(height: 10),
                          Text(
                            l10n.privacyShieldSubtitle,
                            textAlign: TextAlign.center,
                            style: NeoTheme.fontSans(
                              fontSize: 13,
                              height: 1.45,
                              color: c.textSecondary,
                            ),
                          ),
                          const SizedBox(height: 20),
                          BureauPerforation(color: c.border),
                          const SizedBox(height: 16),
                          Row(
                            mainAxisAlignment: MainAxisAlignment.center,
                            children: [
                              Container(width: 7, height: 7, color: c.green),
                              const SizedBox(width: 6),
                              Container(width: 7, height: 7, color: c.red),
                              const SizedBox(width: 6),
                              Container(width: 7, height: 7, color: c.cyan),
                            ],
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
