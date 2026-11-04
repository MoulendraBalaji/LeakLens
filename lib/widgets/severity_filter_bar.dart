import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../l10n/gen/app_localizations.dart';
import '../models/finding.dart';
import '../theme/neo_theme.dart';

/// Severity chips shown above a findings list.
///
/// `null` means "all severities". Selecting a chip filters the cards only; the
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
      spacing: 5,
      runSpacing: 5,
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
    final accent = severity?.color ?? c.cyan;
    final enabled = count > 0;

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
          duration: const Duration(milliseconds: 150),
          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
          decoration: BoxDecoration(
            color: isSelected
                ? accent.withValues(alpha: c.isDark ? 0.20 : 0.14)
                : c.surfaceAlt,
            borderRadius: BorderRadius.circular(16),
            border: Border.all(
              color: isSelected ? accent.withValues(alpha: 0.5) : c.border,
              width: 1,
            ),
          ),
          child: Text(
            '$label $count',
            style: NeoTheme.fontMono(
              fontSize: 10,
              fontWeight: FontWeight.w700,
              color: isSelected
                  ? accent
                  : enabled
                  ? c.textSecondary
                  : c.textMuted,
              letterSpacing: 0.3,
            ),
          ),
        ),
      ),
    );
  }
}
