import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

/// Guards the air-gap promise at the source level.
///
/// These tests are intentionally conservative: they inspect every Dart file in
/// `lib/`, the direct dependencies, the Android manifest and network policy, and
/// the web entry point. A failure means LeakLens could gain a network path and
/// the "no network, no upload" claim would stop being true.
void main() {
  final libFiles = Directory('lib')
      .listSync(recursive: true)
      .whereType<File>()
      .where((File file) => file.path.endsWith('.dart'))
      .toList();

  test('the app has Dart sources to inspect', () {
    expect(libFiles, isNotEmpty);
  });

  group('Dart sources', () {
    test('never import a network client library', () {
      final forbidden = RegExp(
        r'''package:(http|dio|web_socket_channel|grpc|socket_io_client|graphql)/''',
      );
      for (final file in libFiles) {
        final text = file.readAsStringSync();
        expect(
          forbidden.hasMatch(text),
          isFalse,
          reason: '${file.path} imports a network client',
        );
      }
    });

    test('never use a browser or socket API', () {
      final forbidden = RegExp(
        r'''dart:(html|js|js_interop)\b|\bHttpClient\b|\bWebSocket\b|\bSocket\.connect\b|\bInternetAddress\b|\bNetworkInterface\b''',
      );
      for (final file in libFiles) {
        final text = file.readAsStringSync();
        expect(
          forbidden.hasMatch(text),
          isFalse,
          reason: '${file.path} references a network API',
        );
      }
    });

    test('contain no remote URL other than the SARIF schema identifier', () {
      final remoteUrl = RegExp(r'''['"]https?://''');
      const allowed = 'https://json.schemastore.org/sarif-2.1.0.json';
      for (final file in libFiles) {
        final lines = file.readAsLinesSync();
        for (var i = 0; i < lines.length; i++) {
          final line = lines[i];
          if (!remoteUrl.hasMatch(line) || line.contains(allowed)) {
            continue;
          }
          fail('${file.path}:${i + 1} contains a remote URL: ${line.trim()}');
        }
      }
    });
  });

  group('dependencies', () {
    test('declare no direct networking package', () {
      final pubspec = File('pubspec.yaml').readAsLinesSync();
      final forbidden = RegExp(
        r'^\s+(http|dio|web_socket_channel|grpc|socket_io_client|google_fonts):\s*$',
      );
      final offenders = pubspec
          .where(forbidden.hasMatch)
          .map((String line) => line.trim())
          .toList();
      expect(offenders, isEmpty, reason: 'remove $offenders');
    });

    test('keep the app free of google_fonts', () {
      final pubspec = File('pubspec.yaml').readAsStringSync();
      expect(pubspec, isNot(contains('google_fonts')));
    });
  });

  group('Android manifest and network policy', () {
    final manifest = File(
      'android/app/src/main/AndroidManifest.xml',
    ).readAsStringSync();

    for (final permission in <String>['INTERNET', 'ACCESS_NETWORK_STATE']) {
      test('$permission is removed from the merged manifest', () {
        final declarations = RegExp(
          '<uses-permission[^>]*android:name="android.permission.$permission"[^>]*>',
        ).allMatches(manifest).map((Match match) => match.group(0)!).toList();

        expect(
          declarations,
          isNotEmpty,
          reason: '$permission should be explicitly removed',
        );
        for (final declaration in declarations) {
          expect(
            declaration,
            contains('tools:node="remove"'),
            reason: '$permission would survive manifest merging',
          );
        }
      });
    }

    test('cleartext traffic is denied globally', () {
      final policy = File(
        'android/app/src/main/res/xml/network_security_config.xml',
      ).readAsStringSync();
      expect(policy, contains('cleartextTrafficPermitted="false"'));
    });

    test('backup and device transfer are disabled', () {
      final extraction = File(
        'android/app/src/main/res/xml/data_extraction_rules.xml',
      ).readAsStringSync();
      expect(extraction, contains('<cloud-backup>'));
      expect(extraction, contains('<device-transfer>'));
      expect(extraction, contains('<exclude domain="root" path="." />'));
    });
  });

  group('web entry point', () {
    final index = File('web/index.html').readAsStringSync();

    test('loads no remote font, script, or stylesheet', () {
      final lower = index.toLowerCase();
      expect(lower, isNot(contains('fonts.googleapis')));
      expect(lower, isNot(contains('fonts.gstatic')));
      expect(lower, isNot(contains('cdn.jsdelivr')));
      expect(lower, isNot(contains('unpkg.com')));
      expect(lower, isNot(contains('http://')));
      expect(lower, isNot(contains('https://')));
      expect(lower, isNot(contains('@import url(')));
    });

    test('loads only same-origin bootstrap assets', () {
      final scripts = RegExp(
        r'<script[^>]+src="([^"]+)"',
      ).allMatches(index).map((Match match) => match.group(1)!).toList();
      expect(scripts, contains('flutter_bootstrap.js'));
      for (final script in scripts) {
        expect(script, isNot(startsWith('http')));
        expect(script, isNot(startsWith('//')));
      }
    });

    test('the manifest starts at its own origin', () {
      final manifest = File('web/manifest.json').readAsStringSync();
      expect(manifest, contains('"start_url": "."'));
      expect(manifest, isNot(contains('http://')));
      expect(manifest, isNot(contains('https://')));
    });
  });
}
