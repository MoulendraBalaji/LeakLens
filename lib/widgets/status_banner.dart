import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../l10n/gen/app_localizations.dart';
import '../models/finding.dart';
import '../theme/neo_theme.dart';
import 'bureau_motifs.dart';

/// Security posture summary for the current scan.
///
/// Rendered as a scan docket: a paper sheet with a severity index bar, a
/// stamped status mark, and count stamps. Never claims "safe" for a partial
/// scan: truncation is surfaced explicitly.
class StatusBanner extends StatelessWidget {
  final List<Finding> findings;
  final bool isScanning;
  final bool truncated;
  final int scannedCharacters;

  /// Whether a scan has actually completed. Without this, an empty finding list
  /// would be presented as a clean verdict before any text was scanned.
  final bool hasScanned;

  /// Whether the last scan failed. A failure must never be rendered as clean.
  final bool hasError;
  final VoidCallback? onCopyRedacted;

  const StatusBanner({
    super.key,
    required this.findings,
    this.isScanning = false,
    this.truncated = false,
    this.scannedCharacters = 0,
    this.hasScanned = false,
    this.hasError = false,
    this.onCopyRedacted,
  });

  @override
  Widget build(BuildContext context) {
    final c = NeoColors.of(context);
    final l10n = AppLocalizations.of(context);
    final bool hasResult = hasScanned || findings.isNotEmpty;
    final bool isSafe = findings.isEmpty && !hasError;
    final highCount = findings.where((f) => f.severity == Severity.high).length;
    final medCount = findings
        .where((f) => f.severity == Severity.medium)
        .length;
    final lowCount = findings.where((f) => f.severity == Severity.low).length;

    final Color statusColor;
    final String title;
    final String subtitle;
    final IconData statusIcon;

    if (isScanning) {
      statusColor = c.cyan;
      title = l10n.statusScanningTitle;
      subtitle = l10n.statusScanningSubtitle;
      statusIcon = Icons.radar_rounded;
    } else if (hasError) {
      statusColor = c.red;
      title = l10n.statusErrorTitle;
      subtitle = l10n.statusErrorSubtitle;
      statusIcon = Icons.error_outline_rounded;
    } else if (!hasResult) {
      statusColor = c.textSecondary;
      title = l10n.statusIdleTitle;
      subtitle = l10n.statusIdleSubtitle;
      statusIcon = Icons.keyboard_alt_outlined;
    } else if (truncated) {
      statusColor = c.yellow;
      title = l10n.statusPartialTitle;
      subtitle = l10n.statusPartialSubtitle(scannedCharacters);
      statusIcon = Icons.content_cut_rounded;
    } else if (isSafe) {
      statusColor = c.green;
      title = l10n.statusCleanTitle;
      subtitle = l10n.statusCleanSubtitle;
      statusIcon = Icons.verified_rounded;
    } else if (highCount > 0) {
      statusColor = c.red;
      title = l10n.statusDetectedTitle(findings.length);
      subtitle = l10n.statusDetectedSubtitle;
      statusIcon = Icons.gpp_maybe_rounded;
    } else {
      statusColor = c.yellow;
      title = l10n.statusDetectedTitle(findings.length);
      subtitle = l10n.statusDetectedSubtitle;
      statusIcon = Icons.warning_amber_rounded;
    }

    return AnimatedContainer(
      duration: const Duration(milliseconds: 220),
      curve: Curves.easeOutCubic,
      padding: const EdgeInsets.fromLTRB(16, 15, 16, 15),
      decoration: BoxDecoration(
        color: c.surface,
        border: Border(
          left: BorderSide(color: statusColor, width: 4),
          top: BorderSide(color: c.border, width: 1),
          right: BorderSide(color: c.border, width: 1),
          bottom: BorderSide(color: c.border, width: 1),
        ),
        boxShadow: [NeoTheme.hardShadow(c.shadow)],
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              _statusMark(statusColor, isScanning, statusIcon),
              const SizedBox(width: 13),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      title,
                      style: NeoTheme.fontDisplay(
                        fontSize: 19,
                        fontWeight: FontWeight.w700,
                        color: c.textBright,
                        height: 1.15,
                      ),
                    ),
                    const SizedBox(height: 4),
                    Text(
                      subtitle,
                      style: NeoTheme.fontSans(
                        fontSize: 12,
                        color: c.textSecondary,
                        height: 1.35,
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
          if (!isSafe) ...[
            const SizedBox(height: 12),
            BureauPerforation(color: c.border),
            const SizedBox(height: 11),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                if (highCount > 0)
                  BureauStamp(
                    label: '$highCount HIGH',
                    color: c.red,
                    icon: Icons.priority_high_rounded,
                  ),
                if (medCount > 0)
                  BureauStamp(label: '$medCount MED', color: c.yellow),
                if (lowCount > 0)
                  BureauStamp(label: '$lowCount LOW', color: c.cyan),
                if (onCopyRedacted != null)
                  _copyStamp(c, l10n, onCopyRedacted!),
              ],
            ),
          ],
        ],
      ),
    );
  }

  static Widget _statusMark(Color color, bool isScanning, IconData statusIcon) {
    return Container(
      width: 44,
      height: 44,
      decoration: BoxDecoration(border: Border.all(color: color, width: 1.4)),
      child: Center(
        child: isScanning
            ? SizedBox(
                width: 20,
                height: 20,
                child: CircularProgressIndicator(
                  strokeWidth: 2.4,
                  color: color,
                ),
              )
            : Icon(statusIcon, color: color, size: 22),
      ),
    );
  }

  static Widget _copyStamp(
    NeoColors c,
    AppLocalizations l10n,
    VoidCallback onCopy,
  ) {
    return Semantics(
      button: true,
      label: l10n.redactAll,
      child: GestureDetector(
        onTap: () {
          unawaited(HapticFeedback.lightImpact());
          onCopy();
        },
        child: BureauStamp(
          label: l10n.redactAll,
          color: c.green,
          icon: Icons.shield_rounded,
        ),
      ),
    );
  }
}
