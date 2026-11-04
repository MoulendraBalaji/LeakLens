import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../theme/neo_theme.dart';
import '../widgets/bureau_motifs.dart';

/// On-device security guarantee, presented as a Bureau memo.
class TrustDialog extends StatelessWidget {
  const TrustDialog({super.key});

  @override
  Widget build(BuildContext context) {
    final c = NeoColors.of(context);

    return Dialog(
      backgroundColor: Colors.transparent,
      elevation: 0,
      insetPadding: const EdgeInsets.symmetric(horizontal: 20, vertical: 24),
      child: Container(
        decoration: BoxDecoration(
          color: c.surface,
          border: Border.all(color: c.border, width: 1.4),
          boxShadow: [
            NeoTheme.hardShadow(c.shadow, offset: NeoTheme.hardOffsetLg),
          ],
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Container(height: 6, color: c.red),
            Flexible(
              child: SingleChildScrollView(
                padding: const EdgeInsets.fromLTRB(22, 20, 22, 20),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        Container(
                          width: 44,
                          height: 44,
                          decoration: BoxDecoration(
                            border: Border.all(color: c.green, width: 1.4),
                          ),
                          child: Center(
                            child: Icon(
                              Icons.verified_user_rounded,
                              color: c.green,
                              size: 22,
                            ),
                          ),
                        ),
                        const SizedBox(width: 14),
                        Expanded(
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                'NO UPLOAD',
                                style: NeoTheme.fontDisplay(
                                  fontSize: 20,
                                  fontWeight: FontWeight.w700,
                                  color: c.textBright,
                                  height: 1.1,
                                ),
                              ),
                              const SizedBox(height: 3),
                              Text(
                                '100% ON-DEVICE — NO NETWORK CODE',
                                style: NeoTheme.fontMono(
                                  fontSize: 9.5,
                                  color: c.green,
                                  letterSpacing: 0.6,
                                  fontWeight: FontWeight.w800,
                                ),
                              ),
                            ],
                          ),
                        ),
                      ],
                    ),
                    const SizedBox(height: 16),
                    BureauPerforation(color: c.border),
                    const SizedBox(height: 14),
                    Text(
                      'LeakLens is engineered with verifiable on-device privacy guarantees:',
                      style: NeoTheme.fontSans(
                        fontSize: 13,
                        height: 1.45,
                        color: c.textSecondary,
                      ),
                    ),
                    const SizedBox(height: 14),
                    _auditItem(
                      c,
                      '01',
                      Icons.wifi_off_rounded,
                      'No Upload Path',
                      'LeakLens contains no HTTP client, telemetry, or upload code. Scanned text and images never leave this device.',
                    ),
                    _auditItem(
                      c,
                      '02',
                      Icons.memory_rounded,
                      'Ephemeral In-Memory Only',
                      'No local database stores scan content. Scanned credentials are discarded when the app closes.',
                    ),
                    _auditItem(
                      c,
                      '03',
                      Icons.document_scanner_rounded,
                      'On-Device ML Kit OCR',
                      'Text recognition runs locally on the bundled ML Kit model. Images are never uploaded.',
                    ),
                    _auditItem(
                      c,
                      '04',
                      Icons.phonelink_off_rounded,
                      'No Analytics or Trackers',
                      'No Firebase Analytics, Crashlytics, or advertising SDKs are integrated.',
                    ),
                    _auditItem(
                      c,
                      '05',
                      Icons.lock_outline_rounded,
                      'Minimal Local Storage',
                      'Only your UI theme preference and enabled detector IDs are saved in SharedPreferences. Scan text and secrets are never stored.',
                      last: true,
                    ),
                    const SizedBox(height: 20),
                    Align(
                      alignment: Alignment.centerRight,
                      child: Semantics(
                        button: true,
                        label: 'DONE',
                        child: InkWell(
                          onTap: () {
                            HapticFeedback.lightImpact();
                            Navigator.of(context).pop();
                          },
                          child: Container(
                            padding: const EdgeInsets.symmetric(
                              horizontal: 22,
                              vertical: 10,
                            ),
                            decoration: BoxDecoration(
                              color: c.green.withValues(alpha: 0.10),
                              border: Border.all(color: c.green, width: 1.4),
                            ),
                            child: Text(
                              'DONE',
                              style: NeoTheme.fontMono(
                                fontSize: 11,
                                fontWeight: FontWeight.w800,
                                color: c.green,
                                letterSpacing: 1.4,
                              ),
                            ),
                          ),
                        ),
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  static Widget _auditItem(
    NeoColors c,
    String number,
    IconData icon,
    String title,
    String description, {
    bool last = false,
  }) {
    return Container(
      padding: const EdgeInsets.symmetric(vertical: 11),
      decoration: BoxDecoration(
        border: last
            ? null
            : Border(
                bottom: BorderSide(
                  color: c.border.withValues(alpha: 0.6),
                  width: 1,
                ),
              ),
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          SizedBox(
            width: 26,
            child: Text(
              number,
              style: NeoTheme.fontMono(
                fontSize: 10,
                fontWeight: FontWeight.w800,
                color: c.red,
                letterSpacing: 0.6,
              ),
            ),
          ),
          Padding(
            padding: const EdgeInsets.only(top: 1),
            child: Icon(icon, size: 16, color: c.cyan),
          ),
          const SizedBox(width: 10),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  title,
                  style: NeoTheme.fontSans(
                    fontSize: 13,
                    fontWeight: FontWeight.w700,
                    color: c.textBright,
                  ),
                ),
                const SizedBox(height: 2),
                Text(
                  description,
                  style: NeoTheme.fontSans(
                    fontSize: 11.5,
                    height: 1.45,
                    color: c.textSecondary,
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
