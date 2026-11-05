import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../l10n/gen/app_localizations.dart';
import '../models/finding.dart';
import '../services/secure_clipboard.dart';
import '../theme/neo_theme.dart';
import 'bureau_motifs.dart';

/// Case-file card for a single finding.
///
/// The card never receives or displays the raw secret. There is deliberately no
/// "reveal" affordance: the engine discards raw values before the UI sees them.
class FindingCard extends StatefulWidget {
  final Finding finding;
  const FindingCard({super.key, required this.finding});

  @override
  State<FindingCard> createState() => _FindingCardState();
}

class _FindingCardState extends State<FindingCard> {
  bool _isExpanded = false;

  Future<void> _copyRedacted() async {
    unawaited(HapticFeedback.lightImpact());
    await SecureClipboard.copyRedacted(widget.finding.redactedText);
    if (!mounted) {
      return;
    }
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        duration: const Duration(milliseconds: 900),
        content: Text(
          AppLocalizations.of(context).redactedSnippetCopied,
          style: NeoTheme.fontSans(fontSize: 12),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final c = NeoColors.of(context);
    final l10n = AppLocalizations.of(context);
    final finding = widget.finding;
    final sev = finding.severity;
    final sevColor = sev.colorFor(c);

    return Container(
      margin: const EdgeInsets.only(bottom: 12),
      decoration: BoxDecoration(
        color: c.surface,
        border: Border.all(color: c.border, width: 1),
        boxShadow: [NeoTheme.hardShadow(c.shadow)],
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          // File header.
          Container(
            padding: const EdgeInsets.fromLTRB(14, 12, 14, 12),
            decoration: BoxDecoration(
              color: c.surfaceAlt,
              border: Border(
                left: BorderSide(color: sevColor, width: 4),
                bottom: BorderSide(color: c.border, width: 1),
              ),
            ),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Icon(sev.icon, color: sevColor, size: 18),
                const SizedBox(width: 10),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        finding.type,
                        style: NeoTheme.fontDisplay(
                          fontSize: 15.5,
                          fontWeight: FontWeight.w700,
                          color: c.textBright,
                          height: 1.2,
                        ),
                      ),
                      const SizedBox(height: 6),
                      Wrap(
                        spacing: 6,
                        runSpacing: 5,
                        crossAxisAlignment: WrapCrossAlignment.center,
                        children: [
                          _dataChip(
                            c,
                            l10n.lineLabel(finding.lineNumber),
                            c.blue,
                          ),
                          BureauStamp(label: sev.label, color: sevColor),
                        ],
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ),

          // Masked snippet in a redaction well.
          Padding(
            padding: const EdgeInsets.fromLTRB(14, 12, 14, 10),
            child: Container(
              padding: const EdgeInsets.fromLTRB(12, 10, 8, 10),
              decoration: BoxDecoration(
                color: c.background,
                border: Border(
                  left: BorderSide(color: c.red, width: 3),
                  top: BorderSide(color: c.border, width: 1),
                  right: BorderSide(color: c.border, width: 1),
                  bottom: BorderSide(color: c.border, width: 1),
                ),
              ),
              child: Row(
                children: [
                  Expanded(
                    child: SelectableText(
                      finding.redactedText,
                      style: NeoTheme.fontMono(
                        fontSize: 12,
                        color: c.textBright,
                        letterSpacing: 0.6,
                      ),
                    ),
                  ),
                  const SizedBox(width: 6),
                  Semantics(
                    button: true,
                    label: l10n.copyRedactedSnippet,
                    child: InkWell(
                      onTap: _copyRedacted,
                      child: Container(
                        padding: const EdgeInsets.all(6),
                        decoration: BoxDecoration(
                          color: c.surfaceAlt,
                          border: Border.all(color: c.border, width: 1),
                        ),
                        child: Icon(
                          Icons.copy_rounded,
                          size: 15,
                          color: c.textSecondary,
                        ),
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),

          if (finding.contextLine != null && finding.contextLine!.isNotEmpty)
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 14),
              child: Text(
                l10n.sourceLine(finding.contextLine!),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: NeoTheme.fontMono(fontSize: 10, color: c.textMuted),
              ),
            ),
          if (finding.contextLine != null && finding.contextLine!.isNotEmpty)
            const SizedBox(height: 8),

          // Case note.
          Padding(
            padding: const EdgeInsets.fromLTRB(14, 0, 14, 12),
            child: Container(
              padding: const EdgeInsets.fromLTRB(10, 8, 10, 8),
              decoration: BoxDecoration(
                border: Border(left: BorderSide(color: c.yellow, width: 2)),
              ),
              child: Text(
                finding.explanation,
                style: NeoTheme.fontSans(
                  fontSize: 12.5,
                  height: 1.45,
                  color: c.textSecondary,
                ),
              ),
            ),
          ),

          // Fix-steps toggle.
          Semantics(
            button: true,
            expanded: _isExpanded,
            label: _isExpanded ? l10n.hideFixSteps : l10n.howToFix,
            child: InkWell(
              onTap: () {
                unawaited(HapticFeedback.selectionClick());
                setState(() => _isExpanded = !_isExpanded);
              },
              child: Container(
                width: double.infinity,
                padding: const EdgeInsets.symmetric(
                  horizontal: 14,
                  vertical: 10,
                ),
                decoration: BoxDecoration(
                  color: _isExpanded ? c.surfaceAlt : c.surface,
                  border: Border(top: BorderSide(color: c.border, width: 1)),
                ),
                child: Row(
                  children: [
                    Icon(
                      _isExpanded ? Icons.remove_rounded : Icons.add_rounded,
                      size: 16,
                      color: c.cyan,
                    ),
                    const SizedBox(width: 6),
                    Text(
                      _isExpanded ? l10n.hideFixSteps : l10n.howToFix,
                      style: NeoTheme.fontMono(
                        fontSize: 10.5,
                        fontWeight: FontWeight.w800,
                        color: c.cyan,
                        letterSpacing: 1,
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
          if (_isExpanded)
            Container(
              width: double.infinity,
              padding: const EdgeInsets.all(14),
              decoration: BoxDecoration(
                color: c.background,
                border: Border(top: BorderSide(color: c.border, width: 1)),
              ),
              child: Text(
                finding.mitigation,
                style: NeoTheme.fontMono(
                  fontSize: 11.5,
                  height: 1.5,
                  color: c.textPrimary,
                ),
              ),
            ),
        ],
      ),
    );
  }

  static Widget _dataChip(NeoColors c, String text, Color accent) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
      decoration: BoxDecoration(
        color: accent.withValues(alpha: c.isDark ? 0.12 : 0.08),
        border: Border.all(color: accent.withValues(alpha: 0.35), width: 1),
      ),
      child: Text(
        text,
        style: NeoTheme.fontMono(
          fontSize: 9.5,
          fontWeight: FontWeight.w700,
          color: accent,
          letterSpacing: 0.6,
        ),
      ),
    );
  }
}
