import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:leaklens_engine/leaklens_engine.dart';

import '../l10n/gen/app_localizations.dart';
import '../providers/scan_providers.dart';
import '../services/report_exporter.dart';
import '../services/secure_clipboard.dart';
import '../theme/neo_theme.dart';
import '../widgets/finding_card.dart';
import '../widgets/severity_filter_bar.dart';
import '../widgets/status_banner.dart';

/// Paste / buffer screen — paste terminal output or .env files for
/// instant on-device credential scanning.
class PasteScanScreen extends ConsumerStatefulWidget {
  final String? initialText;
  const PasteScanScreen({super.key, this.initialText});

  @override
  ConsumerState<PasteScanScreen> createState() => _PasteScanScreenState();
}

class _PasteScanScreenState extends ConsumerState<PasteScanScreen> {
  late final TextEditingController _textController;
  Timer? _debounceTimer;
  bool _isDebouncing = false;
  Severity? _selectedSeverityFilter;

  static const Map<String, String> _samplePresets = {
    'AWS & Stripe .env': '''# Production Environment Secrets
APP_ENV=production
PORT=8080
DATABASE_URL=postgres://app_user:z9#kL2!vP0@xQ8^mC4&wR1@db.internal:5432/main
AWS_ACCESS_KEY_ID=AKIAIOSFODNN7EXAMPLE
AWS_SECRET_ACCESS_KEY=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY
STRIPE_SECRET_KEY=sk_test_51Abcdefghijklmnopqrstuvwx987654321
STRIPE_PUBLIC_KEY=pk_test_51Abcdefghijklmnopqrstuvwx987654321
REDIS_PASSWORD=mypassword123456789!@#
''',
    'Git Diff / Tokens': '''diff --git a/config.json b/config.json
--- a/config.json
+++ b/config.json
@@ -1,5 +1,6 @@
 {
   "version": "1.0.0",
+  "github_token": "ghp_123456789012345678901234567890123456",
+  "google_api_key": "AIzaSyD-1234567890abcdefghijklmnopqrst",
   "debug": false
 }
-----BEGIN RSA PRIVATE KEY-----
MIIEowIBAAKCAQEA0mY8...fake_private_key_pem_block...
-----END RSA PRIVATE KEY-----
''',
    'Terminal Logs / Auth':
        '''[2026-09-14 12:04:15] [INFO] Outgoing request to Slack bot
[2026-09-14 12:04:16] [DEBUG] Auth Header: Bearer xoxb-9999999999mocktokenforexample9999
[2026-09-14 12:04:17] [WARN] Session token in payload:
Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkpvaG4gRG9lIiwiaWF0IjoxNTE2MjM5MDIyfQ.SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c
''',
    'Clean Terminal Code': '''git status
On branch main
Your branch is up to date with 'origin/main'.

nothing to commit, working tree clean
npm run test
PASS src/index.test.ts (4 tests passed)
''',
  };

  @override
  void initState() {
    super.initState();
    _textController = TextEditingController(text: widget.initialText ?? '');
    if (_textController.text.isNotEmpty) {
      _runScanImmediately(_textController.text);
    }
  }

  @override
  void didUpdateWidget(PasteScanScreen oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (widget.initialText != null &&
        widget.initialText != _textController.text) {
      _textController.text = widget.initialText!;
      _runScanImmediately(widget.initialText!);
    }
  }

  @override
  void dispose() {
    _debounceTimer?.cancel();
    _textController.dispose();
    super.dispose();
  }

  void _onTextChanged(String text) {
    _debounceTimer?.cancel();
    if (text.trim().isEmpty) {
      setState(() => _isDebouncing = false);
      ref.read(scanControllerProvider.notifier).clear();
      return;
    }
    setState(() => _isDebouncing = true);
    _debounceTimer = Timer(const Duration(milliseconds: 300), () {
      if (!mounted) {
        return;
      }
      setState(() => _isDebouncing = false);
      _runScanImmediately(text);
    });
  }

  void _runScanImmediately(String text) {
    _debounceTimer?.cancel();
    if (!mounted) {
      return;
    }
    setState(() => _isDebouncing = false);
    unawaited(
      ref
          .read(scanControllerProvider.notifier)
          .scan(text, source: ScanSource.paste),
    );
  }

  Future<void> _copyRedactedVersion() async {
    final redacted = ref.read(scanControllerProvider).result?.redactedDocument;
    if (redacted == null || redacted.isEmpty) {
      return;
    }
    unawaited(HapticFeedback.lightImpact());
    await SecureClipboard.copyRedacted(redacted);
    if (!mounted) {
      return;
    }
    _showCopySnackBar(AppLocalizations.of(context).copyRedactedSuccess);
  }

  Future<void> _copySarif() async {
    final result = ref.read(scanControllerProvider).result;
    if (result == null || result.findings.isEmpty) {
      return;
    }
    unawaited(HapticFeedback.lightImpact());
    await SecureClipboard.copyReport(
      ReportExporter.toSarif(result, source: 'paste'),
    );
    if (!mounted) {
      return;
    }
    _showCopySnackBar(AppLocalizations.of(context).copySarifSuccess);
  }

  void _showCopySnackBar(String message) {
    final c = NeoColors.of(context);
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        backgroundColor: c.surfaceAlt,
        behavior: SnackBarBehavior.floating,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(14),
          side: BorderSide(color: c.green.withValues(alpha: 0.5), width: 1),
        ),
        content: Row(
          children: [
            Icon(Icons.check_circle_rounded, color: c.green, size: 20),
            const SizedBox(width: 10),
            Expanded(
              child: Text(
                message,
                style: NeoTheme.fontSans(fontSize: 12.5, color: c.textBright),
              ),
            ),
          ],
        ),
      ),
    );
  }

  void _setText(String text) {
    _textController.text = text;
    _textController.selection = TextSelection.collapsed(offset: text.length);
    _runScanImmediately(text);
  }

  void _loadPreset(String key) {
    final sample = _samplePresets[key];
    if (sample != null) {
      unawaited(HapticFeedback.selectionClick());
      _setText(sample);
    }
  }

  Future<void> _pasteFromClipboard() async {
    unawaited(HapticFeedback.selectionClick());
    final data = await Clipboard.getData(Clipboard.kTextPlain);
    final text = data?.text;
    if (text != null && text.isNotEmpty && mounted) {
      _setText(text);
    }
  }

  void _clear() {
    unawaited(HapticFeedback.selectionClick());
    _debounceTimer?.cancel();
    _textController.clear();
    ref.read(scanControllerProvider.notifier).clear();
    setState(() {
      _isDebouncing = false;
      _selectedSeverityFilter = null;
    });
  }

  String _errorMessage(BuildContext context, String code) {
    final l10n = AppLocalizations.of(context);
    switch (code) {
      case 'empty_input':
        return l10n.errorEmptyInput;
      case 'input_too_large':
        return l10n.errorInputTooLarge;
      default:
        return l10n.errorScanFailed;
    }
  }

  @override
  Widget build(BuildContext context) {
    final c = NeoColors.of(context);
    final l10n = AppLocalizations.of(context);
    final state = ref.watch(scanControllerProvider);
    final findings = state.findings;
    final isScanning = state.isScanning || _isDebouncing;
    final filteredFindings = _selectedSeverityFilter == null
        ? findings
        : findings.where((f) => f.severity == _selectedSeverityFilter).toList();

    return SingleChildScrollView(
      padding: const EdgeInsets.fromLTRB(16, 16, 16, 110),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          StatusBanner(
            findings: findings,
            isScanning: isScanning,
            hasScanned: state.result != null,
            hasError: state.hasError,
            truncated: state.isTruncated,
            scannedCharacters: state.scannedCharacters,
            onCopyRedacted: findings.isNotEmpty ? _copyRedactedVersion : null,
          ),

          const SizedBox(height: 14),

          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              PopupMenuButton<String>(
                tooltip: l10n.loadSample,
                onSelected: _loadPreset,
                itemBuilder: (ctx) => _samplePresets.keys
                    .map(
                      (name) => PopupMenuItem(
                        value: name,
                        child: Row(
                          children: [
                            Icon(Icons.code_rounded, size: 16, color: c.cyan),
                            const SizedBox(width: 8),
                            Text(
                              name,
                              style: NeoTheme.fontSans(
                                fontSize: 13,
                                color: c.textBright,
                              ),
                            ),
                          ],
                        ),
                      ),
                    )
                    .toList(),
                child: NeoTheme.sticker(
                  context,
                  text: l10n.samples,
                  icon: Icons.auto_awesome_rounded,
                  color: c.cyan,
                  fontSize: 11,
                ),
              ),
              Semantics(
                button: true,
                label: l10n.pasteFromClipboard,
                child: GestureDetector(
                  onTap: _pasteFromClipboard,
                  child: NeoTheme.sticker(
                    context,
                    text: l10n.paste,
                    icon: Icons.content_paste_rounded,
                    color: c.yellow,
                    fontSize: 11,
                  ),
                ),
              ),
              if (_textController.text.isNotEmpty)
                Semantics(
                  button: true,
                  label: l10n.clearBuffer,
                  child: GestureDetector(
                    onTap: _clear,
                    child: NeoTheme.sticker(
                      context,
                      text: l10n.clear,
                      icon: Icons.close_rounded,
                      color: c.red,
                      fontSize: 11,
                    ),
                  ),
                ),
              if (findings.isNotEmpty)
                Semantics(
                  button: true,
                  label: l10n.copyRedactedDocument,
                  child: GestureDetector(
                    onTap: _copyRedactedVersion,
                    child: NeoTheme.sticker(
                      context,
                      text: l10n.copyRedacted,
                      icon: Icons.copy_rounded,
                      color: c.green,
                      fontSize: 11,
                    ),
                  ),
                ),
              if (findings.isNotEmpty)
                Semantics(
                  button: true,
                  label: l10n.exportSarif,
                  child: GestureDetector(
                    onTap: _copySarif,
                    child: NeoTheme.sticker(
                      context,
                      text: l10n.copySarif,
                      icon: Icons.data_object_rounded,
                      color: c.cyan,
                      fontSize: 11,
                    ),
                  ),
                ),
            ],
          ),

          const SizedBox(height: 14),

          Container(
            decoration: BoxDecoration(
              color: c.surface,
              borderRadius: BorderRadius.circular(16),
              border: Border.all(color: c.border, width: 1.2),
              boxShadow: [
                BoxShadow(
                  color: c.shadow,
                  blurRadius: 12,
                  offset: const Offset(0, 4),
                ),
              ],
            ),
            child: ClipRRect(
              borderRadius: BorderRadius.circular(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Container(
                    padding: const EdgeInsets.symmetric(
                      horizontal: 14,
                      vertical: 10,
                    ),
                    decoration: BoxDecoration(
                      color: c.surfaceAlt,
                      border: Border(
                        bottom: BorderSide(color: c.border, width: 1),
                      ),
                    ),
                    child: Row(
                      children: [
                        Container(
                          width: 8,
                          height: 8,
                          decoration: BoxDecoration(
                            color: c.green,
                            shape: BoxShape.circle,
                          ),
                        ),
                        const SizedBox(width: 8),
                        Text(
                          l10n.bufferFileName,
                          style: NeoTheme.fontMono(
                            fontSize: 11.5,
                            fontWeight: FontWeight.w700,
                            color: c.textSecondary,
                          ),
                        ),
                        const Spacer(),
                        ValueListenableBuilder<TextEditingValue>(
                          valueListenable: _textController,
                          builder: (context, value, child) {
                            final text = value.text;
                            final lines = text.isEmpty
                                ? 1
                                : '\n'.allMatches(text).length + 1;
                            return Text(
                              l10n.charLineCount(text.length, lines),
                              style: NeoTheme.fontMono(
                                fontSize: 10.5,
                                color: c.textMuted,
                              ),
                            );
                          },
                        ),
                      ],
                    ),
                  ),
                  TextField(
                    controller: _textController,
                    maxLines: 8,
                    minLines: 5,
                    onChanged: _onTextChanged,
                    enableSuggestions: false,
                    autocorrect: false,
                    smartDashesType: SmartDashesType.disabled,
                    smartQuotesType: SmartQuotesType.disabled,
                    keyboardType: TextInputType.multiline,
                    style: NeoTheme.fontMono(
                      fontSize: 12.5,
                      height: 1.5,
                      color: c.textBright,
                    ),
                    decoration: InputDecoration(
                      hintText: l10n.bufferHint,
                      hintStyle: NeoTheme.fontMono(
                        fontSize: 12,
                        color: c.textMuted.withValues(alpha: 0.6),
                      ),
                      filled: false,
                      border: InputBorder.none,
                      enabledBorder: InputBorder.none,
                      focusedBorder: InputBorder.none,
                      contentPadding: const EdgeInsets.all(14),
                    ),
                  ),
                ],
              ),
            ),
          ),

          const SizedBox(height: 18),

          if (state.errorCode != null) ...[
            _errorCard(c, _errorMessage(context, state.errorCode!)),
            const SizedBox(height: 18),
          ],

          if (findings.isNotEmpty) ...[
            Row(
              children: [
                Text(
                  l10n.detectedCount(findings.length),
                  style: NeoTheme.fontSans(
                    fontSize: 13,
                    fontWeight: FontWeight.w800,
                    color: c.textSecondary,
                    letterSpacing: 0.4,
                  ),
                ),
                const Spacer(),
                if (filteredFindings.length != findings.length)
                  Text(
                    l10n.showingFiltered(
                      filteredFindings.length,
                      findings.length,
                    ),
                    style: NeoTheme.fontMono(fontSize: 10, color: c.textMuted),
                  ),
              ],
            ),
            const SizedBox(height: 8),
            SeverityFilterBar(
              findings: findings,
              selected: _selectedSeverityFilter,
              onSelected: (severity) {
                setState(() => _selectedSeverityFilter = severity);
              },
            ),
            const SizedBox(height: 12),
            ...filteredFindings.map(
              (f) => FindingCard(
                key: ValueKey('${f.ruleId}_${f.startIndex}'),
                finding: f,
              ),
            ),
          ] else if (_textController.text.isNotEmpty &&
              !isScanning &&
              state.errorCode == null &&
              state.result != null &&
              !state.isTruncated) ...[
            Container(
              padding: const EdgeInsets.all(28),
              decoration: BoxDecoration(
                color: c.surface,
                borderRadius: BorderRadius.circular(16),
                border: Border.all(
                  color: c.green.withValues(alpha: c.isDark ? 0.35 : 0.25),
                  width: 1.2,
                ),
                boxShadow: [
                  BoxShadow(
                    color: c.green.withValues(alpha: 0.05),
                    blurRadius: 16,
                    offset: const Offset(0, 4),
                  ),
                  BoxShadow(
                    color: c.shadow,
                    blurRadius: 10,
                    offset: const Offset(0, 2),
                  ),
                ],
              ),
              child: Column(
                children: [
                  Container(
                    width: 48,
                    height: 48,
                    decoration: BoxDecoration(
                      color: c.green.withValues(alpha: 0.15),
                      borderRadius: BorderRadius.circular(12),
                      border: Border.all(
                        color: c.green.withValues(alpha: 0.35),
                        width: 1.2,
                      ),
                    ),
                    child: Center(
                      child: Icon(
                        Icons.shield_rounded,
                        size: 24,
                        color: c.green,
                      ),
                    ),
                  ),
                  const SizedBox(height: 14),
                  Text(
                    l10n.noCredentialsTitle,
                    textAlign: TextAlign.center,
                    style: NeoTheme.fontDisplay(
                      fontSize: 16,
                      fontWeight: FontWeight.w700,
                      color: c.textBright,
                    ),
                  ),
                  const SizedBox(height: 6),
                  Text(
                    l10n.noCredentialsBody,
                    textAlign: TextAlign.center,
                    style: NeoTheme.fontSans(
                      fontSize: 12,
                      color: c.textSecondary,
                    ),
                  ),
                ],
              ),
            ),
          ],
        ],
      ),
    );
  }

  Widget _errorCard(NeoColors c, String message) {
    return Container(
      padding: const EdgeInsets.all(14),
      decoration: BoxDecoration(
        color: c.red.withValues(alpha: 0.08),
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: c.red.withValues(alpha: 0.35), width: 1.1),
      ),
      child: Row(
        children: [
          Icon(Icons.error_outline_rounded, color: c.red, size: 18),
          const SizedBox(width: 10),
          Expanded(
            child: Text(
              message,
              style: NeoTheme.fontSans(fontSize: 12.5, color: c.textBright),
            ),
          ),
        ],
      ),
    );
  }
}
