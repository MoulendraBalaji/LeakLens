import 'dart:async';

import 'package:flutter/services.dart';

/// Clipboard helper that limits how long a redacted document stays available.
///
/// Only redacted text is ever copied. The clipboard is cleared after
/// [defaultClearAfter] unless the user has copied something else in the
/// meantime. This reduces the window in which another app or a shoulder surfer
/// can read a pasted document.
abstract final class SecureClipboard {
  static const Duration defaultClearAfter = Duration(seconds: 45);

  static Timer? _clearTimer;
  static String? _lastCopied;

  /// Copies [redactedText] and schedules a best-effort clipboard clear.
  ///
  /// The caller must only pass text produced by the redaction engine.
  static Future<void> copyRedacted(
    String redactedText, {
    Duration clearAfter = defaultClearAfter,
  }) => _copy(redactedText, clearAfter: clearAfter);

  /// Copies an exported report (for example SARIF) and schedules a clear.
  ///
  /// The caller must only pass a report derived from redacted findings.
  static Future<void> copyReport(
    String report, {
    Duration clearAfter = defaultClearAfter,
  }) => _copy(report, clearAfter: clearAfter);

  static Future<void> _copy(String text, {required Duration clearAfter}) async {
    if (text.isEmpty) {
      return;
    }
    await Clipboard.setData(ClipboardData(text: text));
    _lastCopied = text;
    _clearTimer?.cancel();
    _clearTimer = Timer(clearAfter, _clearIfUnchanged);
  }

  static Future<void> _clearIfUnchanged() async {
    final expected = _lastCopied;
    _lastCopied = null;
    if (expected == null) {
      return;
    }
    try {
      final current = await Clipboard.getData(Clipboard.kTextPlain);
      if (current?.text == expected) {
        await Clipboard.setData(const ClipboardData(text: ''));
      }
    } catch (_) {
      // Clipboard access can be denied while the app is backgrounded. The
      // redacted text is still bounded by the platform clipboard lifecycle.
    }
  }

  /// Cancels a pending clear. Intended for tests and lifecycle cleanup.
  static void cancelPendingClear() {
    _clearTimer?.cancel();
    _clearTimer = null;
    _lastCopied = null;
  }
}
