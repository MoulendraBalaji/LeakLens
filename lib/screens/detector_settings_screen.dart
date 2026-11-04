import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:leaklens_engine/leaklens_engine.dart';

import '../l10n/gen/app_localizations.dart';
import '../models/finding.dart';
import '../providers/rule_settings_provider.dart';
import '../theme/neo_theme.dart';

/// Lists every bundled detector and lets the user disable individual rules.
///
/// Only rule IDs are persisted. Scan text is never written to preferences.
/// The controller refuses to disable the last active detector so the app can
/// never produce a misleading clean verdict from an empty rule set.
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
          Container(
            padding: const EdgeInsets.all(16),
            decoration: BoxDecoration(
              color: c.surface,
              borderRadius: BorderRadius.circular(18),
              border: Border.all(color: c.border, width: 1.2),
              boxShadow: [
                BoxShadow(
                  color: c.shadow,
                  blurRadius: 12,
                  offset: const Offset(0, 4),
                ),
              ],
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Row(
                  children: [
                    Icon(Icons.tune_rounded, size: 18, color: c.cyan),
                    const SizedBox(width: 8),
                    Expanded(
                      child: Text(
                        l10n.detectorsTitle,
                        style: NeoTheme.fontMono(
                          fontSize: 12,
                          fontWeight: FontWeight.w800,
                          color: c.textBright,
                          letterSpacing: 0.6,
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
                const SizedBox(height: 14),
                Row(
                  children: [
                    Expanded(
                      child: Text(
                        l10n.detectorsActive(enabled.length, allRuleIds.length),
                        style: NeoTheme.fontMono(
                          fontSize: 11,
                          fontWeight: FontWeight.w700,
                          color: enabled.length == allRuleIds.length
                              ? c.green
                              : c.yellow,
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
              ],
            ),
          ),
          const SizedBox(height: 14),
          for (final rule in builtinRules)
            _DetectorTile(
              rule: rule,
              enabled: enabled.contains(rule.id),
              onChanged: (value) {
                unawaited(HapticFeedback.selectionClick());
                unawaited(controller.setEnabled(rule.id, value));
              },
            ),
          const SizedBox(height: 14),
          Container(
            padding: const EdgeInsets.all(14),
            decoration: BoxDecoration(
              color: c.surfaceAlt,
              borderRadius: BorderRadius.circular(14),
              border: Border.all(color: c.border, width: 1),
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
    required this.rule,
    required this.enabled,
    required this.onChanged,
  });

  final DetectionRule rule;
  final bool enabled;
  final ValueChanged<bool> onChanged;

  @override
  Widget build(BuildContext context) {
    final c = NeoColors.of(context);
    final l10n = AppLocalizations.of(context);
    final accent = rule.severity.color;

    return Container(
      margin: const EdgeInsets.only(bottom: 8),
      padding: const EdgeInsets.fromLTRB(14, 10, 8, 10),
      decoration: BoxDecoration(
        color: c.surface,
        borderRadius: BorderRadius.circular(14),
        border: Border.all(
          color: enabled ? accent.withValues(alpha: 0.35) : c.border,
          width: 1,
        ),
      ),
      child: Row(
        children: [
          Container(
            width: 7,
            height: 7,
            decoration: BoxDecoration(
              color: enabled ? accent : c.textMuted,
              shape: BoxShape.circle,
            ),
          ),
          const SizedBox(width: 10),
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
          Text(
            rule.severity.label,
            style: NeoTheme.fontMono(
              fontSize: 9.5,
              fontWeight: FontWeight.w700,
              color: accent,
              letterSpacing: 0.4,
            ),
          ),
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
