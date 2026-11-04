import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../dialogs/trust_dialog.dart';
import '../theme/neo_theme.dart';

/// Bureau masthead: registry mark, wordmark, on-device stamp, and theme switch.
///
/// At narrow widths the version and on-device text stamps collapse into a
/// single privacy button so the masthead never overflows at large text scales.
class NeoAppBar extends StatelessWidget implements PreferredSizeWidget {
  final bool isDark;
  final VoidCallback onToggleTheme;

  const NeoAppBar({
    super.key,
    required this.isDark,
    required this.onToggleTheme,
  });

  @override
  Size get preferredSize => const Size.fromHeight(72);

  @override
  Widget build(BuildContext context) {
    final c = NeoColors.of(context);

    return Container(
      color: c.background,
      child: SafeArea(
        bottom: false,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            SizedBox(
              height: 70,
              child: Padding(
                padding: const EdgeInsets.symmetric(horizontal: 16),
                child: LayoutBuilder(
                  builder: (context, constraints) {
                    final compact = constraints.maxWidth < 420;
                    return Row(
                      children: [
                        // Registry mark. The production brand asset arrives in a
                        // later phase; this monogram keeps the masthead honest.
                        Container(
                          width: 36,
                          height: 36,
                          decoration: BoxDecoration(
                            color: c.red.withValues(alpha: 0.08),
                            border: Border.all(color: c.red, width: 1.4),
                          ),
                          child: Center(
                            child: Text(
                              'LL',
                              style: NeoTheme.fontMono(
                                fontSize: 13,
                                fontWeight: FontWeight.w800,
                                color: c.red,
                                letterSpacing: 1,
                              ),
                            ),
                          ),
                        ),
                        const SizedBox(width: 10),
                        Expanded(
                          child: Column(
                            mainAxisAlignment: MainAxisAlignment.center,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                'LeakLens',
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: NeoTheme.fontDisplay(
                                  fontSize: 21,
                                  fontWeight: FontWeight.w700,
                                  color: c.textBright,
                                  height: 1,
                                ),
                              ),
                              const SizedBox(height: 3),
                              Text(
                                'THE REDACTION BUREAU',
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: NeoTheme.fontMono(
                                  fontSize: 8,
                                  fontWeight: FontWeight.w700,
                                  color: c.textSecondary,
                                  letterSpacing: 1.3,
                                ),
                              ),
                            ],
                          ),
                        ),
                        if (!compact) ...[
                          const SizedBox(width: 8),
                          _versionStamp(c),
                          const SizedBox(width: 8),
                          _privacyStamp(context, c),
                        ] else ...[
                          const SizedBox(width: 6),
                          _privacyIcon(context, c),
                        ],
                        const SizedBox(width: 8),
                        Tooltip(
                          message: 'Toggle light / dark mode',
                          child: InkWell(
                            onTap: () {
                              HapticFeedback.selectionClick();
                              onToggleTheme();
                            },
                            child: Container(
                              width: 36,
                              height: 36,
                              decoration: BoxDecoration(
                                color: c.surface,
                                border: Border.all(color: c.border, width: 1),
                              ),
                              child: Icon(
                                isDark
                                    ? Icons.light_mode_rounded
                                    : Icons.dark_mode_rounded,
                                size: 17,
                                color: c.textPrimary,
                              ),
                            ),
                          ),
                        ),
                      ],
                    );
                  },
                ),
              ),
            ),
            Row(
              children: [
                Container(width: 72, height: 2, color: c.red),
                Expanded(child: Container(height: 1, color: c.border)),
              ],
            ),
          ],
        ),
      ),
    );
  }

  Widget _versionStamp(NeoColors c) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 5, vertical: 2),
      decoration: BoxDecoration(border: Border.all(color: c.border, width: 1)),
      child: Text(
        'v1.1',
        style: NeoTheme.fontMono(
          fontSize: 9.5,
          fontWeight: FontWeight.w700,
          color: c.textSecondary,
        ),
      ),
    );
  }

  Widget _privacyStamp(BuildContext context, NeoColors c) {
    return Semantics(
      button: true,
      label: 'On-device privacy statement',
      child: GestureDetector(
        onTap: () => _openTrustDialog(context),
        child: Container(
          padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 5),
          decoration: BoxDecoration(
            border: Border.all(color: c.green.withValues(alpha: 0.7), width: 1),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Container(width: 5, height: 5, color: c.green),
              const SizedBox(width: 5),
              Text(
                'ON-DEVICE',
                style: NeoTheme.fontMono(
                  fontSize: 9,
                  fontWeight: FontWeight.w800,
                  color: c.green,
                  letterSpacing: 0.6,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _privacyIcon(BuildContext context, NeoColors c) {
    return Semantics(
      button: true,
      label: 'On-device privacy statement',
      child: GestureDetector(
        onTap: () => _openTrustDialog(context),
        child: Container(
          width: 36,
          height: 36,
          decoration: BoxDecoration(
            border: Border.all(color: c.green.withValues(alpha: 0.7), width: 1),
          ),
          child: Icon(Icons.verified_user_rounded, size: 17, color: c.green),
        ),
      ),
    );
  }

  void _openTrustDialog(BuildContext context) {
    HapticFeedback.lightImpact();
    showDialog<void>(context: context, builder: (_) => const TrustDialog());
  }
}
