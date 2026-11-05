import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../l10n/gen/app_localizations.dart';
import '../models/finding.dart';
import '../theme/neo_theme.dart';

/// Severity stamps shown above a findings list.
///
/// `null` means "all severities". Selecting a stamp filters the cards only; the
/// redacted document and the finding count in the status banner always reflect
/// the full scan.
class SeverityFilterBar extends StatelessWidget {
  const SeverityFilterBar({
    super.key,
    required this.findings,
    required this.selected,
    required this.onSelected,
  });

  final List<Finding> findings;
  final Severity? selected;
  final ValueChanged<Severity?> onSelected;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    return Wrap(
      spacing: 6,
      runSpacing: 6,
      alignment: WrapAlignment.end,
      children: [
        _chip(context, l10n, null, l10n.filterAll),
        _chip(context, l10n, Severity.high, l10n.filterHigh),
        _chip(context, l10n, Severity.medium, l10n.filterMedium),
        _chip(context, l10n, Severity.low, l10n.filterLow),
      ],
    );
  }

  Widget _chip(
    BuildContext context,
    AppLocalizations l10n,
    Severity? severity,
    String label,
  ) {
    final c = NeoColors.of(context);
    final isSelected = selected == severity;
    final count = severity == null
        ? findings.length
        : findings
              .where((Finding finding) => finding.severity == severity)
              .length;
    final accent = severity?.colorFor(c) ?? c.cyan;
    final enabled = count > 0;
    final ink = isSelected
        ? c.surface
        : enabled
        ? c.textSecondary
        : c.textMuted;

    return Semantics(
      button: true,
      selected: isSelected,
      label: l10n.filterFindings(label),
      child: GestureDetector(
        onTap: enabled
            ? () {
                unawaited(HapticFeedback.selectionClick());
                onSelected(severity);
              }
            : null,
        child: AnimatedContainer(
          duration: const Duration(milliseconds: 140),
          padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 5),
          decoration: BoxDecoration(
            color: isSelected ? accent : c.surfaceAlt,
            border: Border.all(
              color: isSelected
                  ? accent
                  : enabled
                  ? c.border
                  : c.border.withValues(alpha: 0.5),
              width: 1,
            ),
          ),
          child: Text(
            '$label $count',
            style: NeoTheme.fontMono(
              fontSize: 10,
              fontWeight: FontWeight.w800,
              color: ink,
              letterSpacing: 0.8,
            ),
          ),
        ),
      ),
    );
  }
}
