import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:leaklens_engine/leaklens_engine.dart';

import '../l10n/gen/app_localizations.dart';
import '../models/finding.dart';
import '../providers/rule_settings_provider.dart';
import '../theme/neo_theme.dart';
import '../widgets/bureau_motifs.dart';

/// Lists every bundled detector and lets the user disable individual rules.
///
/// Presented as a Bureau catalogue: numbered rows, a severity stamp per rule,
/// and an ink index bar on every enabled entry. Only rule IDs are persisted.
/// Scan text is never written to preferences. The controller refuses to disable
/// the last active detector so the app can never produce a misleading clean
/// verdict from an empty rule set.
class DetectorSettingsScreen extends ConsumerWidget {
  const DetectorSettingsScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final c = NeoColors.of(context);
    final l10n = AppLocalizations.of(context);
    final enabled = ref.watch(ruleSettingsProvider);
    final controller = ref.read(ruleSettingsProvider.notifier);

    return SingleChildScrollView(
      padding: const EdgeInsets.fromLTRB(16, 14, 16, 110),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          BureauSectionHeader(label: l10n.detectorsTitle),
          BureauPaper(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Row(
                    children: [
                      Icon(Icons.tune_rounded, size: 18, color: c.red),
                      const SizedBox(width: 8),
                      Expanded(
                        child: Text(
                          l10n.detectorsActive(
                            enabled.length,
                            allRuleIds.length,
                          ),
                          style: NeoTheme.fontMono(
                            fontSize: 11,
                            fontWeight: FontWeight.w800,
                            color: enabled.length == allRuleIds.length
                                ? c.green
                                : c.yellow,
                            letterSpacing: 0.6,
                          ),
                        ),
                      ),
                      if (enabled.length != allRuleIds.length)
                        Semantics(
                          button: true,
                          label: l10n.detectorsEnableAll,
                          child: GestureDetector(
                            onTap: () {
                              unawaited(HapticFeedback.selectionClick());
                              unawaited(controller.enableAll());
                            },
                            child: NeoTheme.sticker(
                              context,
                              text: l10n.detectorsEnableAll,
                              icon: Icons.done_all_rounded,
                              color: c.green,
                              fontSize: 10.5,
                            ),
                          ),
                        ),
                    ],
                  ),
                  const SizedBox(height: 10),
                  Text(
                    l10n.detectorsSubtitle,
                    style: NeoTheme.fontSans(
                      fontSize: 12.5,
                      height: 1.4,
                      color: c.textSecondary,
                    ),
                  ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 16),
          for (var index = 0; index < builtinRules.length; index++)
            _DetectorTile(
              index: index,
              rule: builtinRules[index],
              enabled: enabled.contains(builtinRules[index].id),
              onChanged: (value) {
                unawaited(HapticFeedback.selectionClick());
                unawaited(controller.setEnabled(builtinRules[index].id, value));
              },
            ),
          const SizedBox(height: 8),
          Container(
            padding: const EdgeInsets.all(14),
            decoration: BoxDecoration(
              color: c.surfaceAlt,
              border: Border(
                left: BorderSide(color: c.green, width: 3),
                top: BorderSide(color: c.border, width: 1),
                right: BorderSide(color: c.border, width: 1),
                bottom: BorderSide(color: c.border, width: 1),
              ),
            ),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Icon(Icons.shield_rounded, size: 16, color: c.green),
                const SizedBox(width: 10),
                Expanded(
                  child: Text(
                    l10n.detectorsPrivacyNote,
                    style: NeoTheme.fontSans(
                      fontSize: 11.5,
                      height: 1.4,
                      color: c.textSecondary,
                    ),
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class _DetectorTile extends StatelessWidget {
  const _DetectorTile({
    required this.index,
    required this.rule,
    required this.enabled,
    required this.onChanged,
  });

  final int index;
  final DetectionRule rule;
  final bool enabled;
  final ValueChanged<bool> onChanged;

  @override
  Widget build(BuildContext context) {
    final c = NeoColors.of(context);
    final l10n = AppLocalizations.of(context);
    final accent = rule.severity.colorFor(c);

    return Container(
      margin: const EdgeInsets.only(bottom: 8),
      decoration: BoxDecoration(
        color: c.surface,
        border: Border(
          left: BorderSide(
            color: enabled ? accent : c.border,
            width: enabled ? 4 : 1,
          ),
          top: BorderSide(color: c.border, width: 1),
          right: BorderSide(color: c.border, width: 1),
          bottom: BorderSide(color: c.border, width: 1),
        ),
      ),
      padding: const EdgeInsets.fromLTRB(12, 8, 4, 8),
      child: Row(
        children: [
          SizedBox(
            width: 22,
            child: Text(
              '${index + 1}'.padLeft(2, '0'),
              style: NeoTheme.fontMono(
                fontSize: 9.5,
                fontWeight: FontWeight.w700,
                color: enabled ? c.red : c.textMuted,
                letterSpacing: 0.6,
              ),
            ),
          ),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  rule.name,
                  style: NeoTheme.fontSans(
                    fontSize: 13,
                    fontWeight: FontWeight.w700,
                    color: enabled ? c.textBright : c.textSecondary,
                  ),
                ),
                const SizedBox(height: 2),
                Text(
                  rule.id,
                  style: NeoTheme.fontMono(fontSize: 10, color: c.textMuted),
                ),
              ],
            ),
          ),
          const SizedBox(width: 6),
          BureauStamp(label: rule.severity.label, color: accent, fontSize: 9),
          Semantics(
            label: l10n.detectorToggle(rule.name),
            toggled: enabled,
            child: Switch(
              value: enabled,
              onChanged: onChanged,
              activeThumbColor: accent,
              activeTrackColor: accent.withValues(alpha: 0.3),
            ),
          ),
        ],
      ),
    );
  }
}
