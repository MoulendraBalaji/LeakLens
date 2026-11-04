import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:leaklens_engine/leaklens_engine.dart';

import '../services/scan_service.dart';
import 'rule_settings_provider.dart';

/// Immutable state of one scan session.
final class ScanState {
  const ScanState({this.result, this.isScanning = false, this.errorCode});

  /// The latest completed result, or null before the first scan.
  final ScanResult? result;

  /// True while an isolate scan is running.
  final bool isScanning;

  /// Stable failure code from [ScanFailure], or `scan_failed`.
  final String? errorCode;

  List<Finding> get findings => result?.findings ?? const <Finding>[];

  bool get hasFindings => findings.isNotEmpty;

  bool get isTruncated => result?.truncated ?? false;

  int get scannedCharacters => result?.scannedCharacters ?? 0;

  bool get hasError => errorCode != null;
}

/// Overridable in tests so the UI can be exercised without spawning isolates.
///
/// The service is rebuilt when the detector selection changes, so an in-flight
/// scan keeps the rules it started with while the next scan uses the new set.
final scanServiceProvider = Provider<ScanService>((ref) {
  final enabled = ref.watch(ruleSettingsProvider);
  return IsolateScanService(enabledRuleIds: enabled);
});

/// Owns the paste-buffer scan and discards stale results from earlier keystrokes.
final scanControllerProvider = NotifierProvider<ScanController, ScanState>(
  ScanController.new,
);

/// Owns the camera/OCR scan independently of the paste buffer.
///
/// Keeping the sessions separate means switching tabs never shows one source's
/// findings under the other source's input.
final ocrScanControllerProvider = NotifierProvider<ScanController, ScanState>(
  ScanController.new,
);

final class ScanController extends Notifier<ScanState> {
  int _generation = 0;

  @override
  ScanState build() => const ScanState();

  /// Scans [text], ignoring the result if a newer scan has started.
  Future<void> scan(
    String text, {
    ScanSource source = ScanSource.unknown,
  }) async {
    final generation = ++_generation;

    if (text.trim().isEmpty) {
      state = const ScanState();
      return;
    }

    state = const ScanState(isScanning: true);

    try {
      final result = await ref
          .read(scanServiceProvider)
          .scan(text, source: source);
      if (!ref.mounted || generation != _generation) {
        return;
      }
      state = ScanState(result: result);
    } on ScanFailure catch (failure) {
      if (!ref.mounted || generation != _generation) {
        return;
      }
      state = ScanState(errorCode: failure.code);
    } catch (_) {
      if (!ref.mounted || generation != _generation) {
        return;
      }
      state = const ScanState(errorCode: 'scan_failed');
    }
  }

  /// Clears the current result and invalidates any in-flight scan.
  void clear() {
    _generation++;
    state = const ScanState();
  }
}
