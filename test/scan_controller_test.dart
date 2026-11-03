import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:leak_lens/providers/scan_providers.dart';
import 'package:leak_lens/services/scan_service.dart';
import 'package:leaklens_engine/leaklens_engine.dart';

final class _ControllableScanService implements ScanService {
  final List<Completer<ScanResult>> pending = <Completer<ScanResult>>[];

  @override
  Future<ScanResult> scan(
    String text, {
    ScanSource source = ScanSource.unknown,
  }) {
    final completer = Completer<ScanResult>();
    pending.add(completer);
    return completer.future;
  }
}

final class _ImmediateScanService implements ScanService {
  @override
  Future<ScanResult> scan(
    String text, {
    ScanSource source = ScanSource.unknown,
  }) async {
    return LeakLensEngine().scan(
      ScanRequest(text: SecretValue.fromString(text), source: source),
    );
  }
}

void main() {
  group('ScanController', () {
    test('discards a stale result from an older keystroke', () async {
      final service = _ControllableScanService();
      final container = ProviderContainer(
        overrides: [scanServiceProvider.overrideWithValue(service)],
      );
      addTearDown(container.dispose);
      final controller = container.read(scanControllerProvider.notifier);

      final first = controller.scan('first');
      final second = controller.scan('second');
      expect(service.pending, hasLength(2));

      final newest = LeakLensEngine().scan(
        ScanRequest(text: SecretValue.fromString('second')),
      );
      service.pending[1].complete(newest);
      await second;
      expect(container.read(scanControllerProvider).result, newest);

      final stale = LeakLensEngine().scan(
        ScanRequest(text: SecretValue.fromString('first')),
      );
      service.pending[0].complete(stale);
      await first;

      // The older future must not overwrite the newer result.
      expect(container.read(scanControllerProvider).result, newest);
    });

    test('maps typed failures to stable error codes', () async {
      final service = _ControllableScanService();
      final container = ProviderContainer(
        overrides: [scanServiceProvider.overrideWithValue(service)],
      );
      addTearDown(container.dispose);
      final controller = container.read(scanControllerProvider.notifier);

      final pending = controller.scan('anything');
      service.pending.single.completeError(const EmptyInputFailure());
      await pending;

      final state = container.read(scanControllerProvider);
      expect(state.errorCode, 'empty_input');
      expect(state.result, isNull);
      expect(state.findings, isEmpty);
    });

    test('clear invalidates an in-flight scan', () async {
      final service = _ControllableScanService();
      final container = ProviderContainer(
        overrides: [scanServiceProvider.overrideWithValue(service)],
      );
      addTearDown(container.dispose);
      final controller = container.read(scanControllerProvider.notifier);

      final pending = controller.scan('anything');
      controller.clear();
      final result = LeakLensEngine().scan(
        ScanRequest(text: SecretValue.fromString('anything')),
      );
      service.pending.single.complete(result);
      await pending;

      expect(container.read(scanControllerProvider).result, isNull);
      expect(container.read(scanControllerProvider).isScanning, isFalse);
    });

    test('scans a real document and exposes only redacted findings', () async {
      final container = ProviderContainer(
        overrides: [
          scanServiceProvider.overrideWithValue(_ImmediateScanService()),
        ],
      );
      addTearDown(container.dispose);
      final controller = container.read(scanControllerProvider.notifier);

      await controller.scan(
        'GITHUB_TOKEN=ghp_123456789012345678901234567890123456',
      );

      final state = container.read(scanControllerProvider);
      expect(state.hasFindings, isTrue);
      expect(state.result?.redactedDocument.contains('ghp_'), isFalse);
      expect(state.findings.first.redactedText, isNot(contains('ghp_')));
    });
  });
}
