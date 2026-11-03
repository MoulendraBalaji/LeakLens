import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

/// Static policy checks that run without an Android device or APK build.
///
/// The APK-level assertion lives in `tool/assert_apk_permissions.sh`; this test
/// catches accidental manifest edits before a build starts.
void main() {
  group('Android manifest policy', () {
    final manifest = File(
      'android/app/src/main/AndroidManifest.xml',
    ).readAsStringSync();

    const forbidden = <String>[
      'INTERNET',
      'ACCESS_NETWORK_STATE',
      'RECORD_AUDIO',
      'READ_EXTERNAL_STORAGE',
      'WRITE_EXTERNAL_STORAGE',
    ];

    for (final permission in forbidden) {
      test('removes $permission with tools:node="remove"', () {
        final line = manifest
            .split('\n')
            .where(
              (candidate) =>
                  candidate.contains('android.permission.$permission'),
            )
            .toList();
        expect(
          line,
          isNotEmpty,
          reason: '$permission must be explicitly removed',
        );
        expect(
          line.any((candidate) => candidate.contains('tools:node="remove"')),
          isTrue,
          reason: '$permission must use tools:node="remove"',
        );
      });
    }

    test('disables backup and cleartext traffic', () {
      expect(manifest, contains('android:allowBackup="false"'));
      expect(manifest, contains('android:fullBackupContent="false"'));
      expect(manifest, contains('android:usesCleartextTraffic="false"'));
      expect(manifest, contains('android:dataExtractionRules='));
      expect(manifest, contains('android:networkSecurityConfig='));
    });

    test('does not request dynamic ML Kit model downloads', () {
      expect(
        manifest,
        isNot(
          matches(
            RegExp(r'<meta-data[^>]*com\.google\.mlkit\.vision\.DEPENDENCIES'),
          ),
        ),
        reason: 'Bundled models must not be fetched through Play Services',
      );
    });

    for (final variant in ['debug', 'profile']) {
      test('$variant build does not request INTERNET', () {
        final variantManifest = File(
          'android/app/src/$variant/AndroidManifest.xml',
        ).readAsStringSync();
        expect(
          variantManifest.contains('android.permission.INTERNET'),
          isFalse,
          reason: 'Every build variant must stay network-free',
        );
      });
    }

    test('MainActivity applies FLAG_SECURE', () {
      final activity = File(
        'android/app/src/main/kotlin/com/leaklens/leak_lens/MainActivity.kt',
      ).readAsStringSync();
      expect(activity, contains('WindowManager.LayoutParams.FLAG_SECURE'));
    });
  });

  group('Logging policy', () {
    test('lib/ contains no print or debugPrint calls', () {
      final offenders = <String>[];
      final dartFiles = Directory('lib')
          .listSync(recursive: true)
          .whereType<File>()
          .where((file) => file.path.endsWith('.dart'));
      final callPattern = RegExp(r'\b(?:debugPrint|print)\s*\(');
      for (final file in dartFiles) {
        final source = file.readAsStringSync();
        if (callPattern.hasMatch(source)) {
          offenders.add(file.path);
        }
      }
      expect(offenders, isEmpty, reason: 'Logging can leak secret material');
    });
  });
}
