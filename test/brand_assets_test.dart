import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';

/// Guards the Phase 6 brand pipeline: every platform asset exists at the right
/// size, the SVG masters stay vector-only, and no entry point reintroduces a
/// remote font or network reference.
void main() {
  group('SVG masters', () {
    const masters = <String>[
      'assets/brand/leaklens-mark.svg',
      'assets/brand/leaklens-mark-transparent.svg',
      'assets/brand/leaklens-mark-monochrome.svg',
      'assets/brand/leaklens-splash.svg',
      'assets/brand/leaklens-wordmark.svg',
      'assets/brand/leaklens-banner.svg',
      'assets/brand/leaklens-social-preview.svg',
      'web/favicon.svg',
    ];

    for (final path in masters) {
      test('$path is a non-empty, vector-only SVG', () {
        final file = File(path);
        expect(file.existsSync(), isTrue, reason: '$path is missing');
        final text = file.readAsStringSync();
        expect(text, startsWith('<svg'));
        expect(text.length, greaterThan(200));
        expect(text, contains('viewBox='));
        // No embedded rasters, remote references, or scripts.
        final lower = text.toLowerCase();
        expect(lower, isNot(contains('<image')));
        expect(lower, isNot(contains('data:image')));
        expect(lower, isNot(contains('xlink:href')));
        expect(lower, isNot(contains('href="http')));
        expect(lower, isNot(contains('url(http')));
        expect(lower, isNot(contains('@import')));
        expect(lower, isNot(contains('<script')));
      });
    }

    test('mark masters keep the redaction bar geometry', () {
      final text = File('assets/brand/leaklens-mark.svg').readAsStringSync();
      // Outer ring, inner ring, and the 724 x 84 redaction bar.
      expect(text, contains('r="330"'));
      expect(text, contains('r="178"'));
      expect(text, contains('M150,470 H874 V554 H150 Z'));
    });
  });

  group('generated raster exports', () {
    final expected = <String, (int, int)>{
      'assets/brand/generated/leaklens-mark-1024.png': (1024, 1024),
      'assets/brand/generated/leaklens-splash-512.png': (512, 512),
      'assets/brand/generated/leaklens-banner-1600x600.png': (1600, 600),
      'assets/brand/generated/leaklens-social-preview-1280x640.png': (
        1280,
        640,
      ),
      'web/favicon.png': (128, 128),
      'web/icons/Icon-192.png': (192, 192),
      'web/icons/Icon-512.png': (512, 512),
      'web/icons/Icon-maskable-192.png': (192, 192),
      'web/icons/Icon-maskable-512.png': (512, 512),
    };

    expected.forEach((path, size) {
      test('$path is ${size.$1}x${size.$2}', () {
        final file = File(path);
        expect(file.existsSync(), isTrue, reason: '$path is missing');
        expect(_pngSize(file.readAsBytesSync()), size);
      });
    });
  });

  group('Android launcher assets', () {
    const legacy = <String, int>{
      'mipmap-mdpi': 48,
      'mipmap-hdpi': 72,
      'mipmap-xhdpi': 96,
      'mipmap-xxhdpi': 144,
      'mipmap-xxxhdpi': 192,
    };
    const adaptive = <String, int>{
      'mipmap-mdpi': 108,
      'mipmap-hdpi': 162,
      'mipmap-xhdpi': 216,
      'mipmap-xxhdpi': 324,
      'mipmap-xxxhdpi': 432,
    };
    const res = 'android/app/src/main/res';

    legacy.forEach((density, size) {
      test('$density legacy and round icons are $size px', () {
        for (final name in <String>[
          'ic_launcher.png',
          'ic_launcher_round.png',
        ]) {
          final file = File('$res/$density/$name');
          expect(file.existsSync(), isTrue, reason: '${file.path} is missing');
          expect(_pngSize(file.readAsBytesSync()), (size, size));
        }
      });
    });

    adaptive.forEach((density, size) {
      test('$density adaptive foreground and monochrome are $size px', () {
        for (final name in <String>[
          'ic_launcher_foreground.png',
          'ic_launcher_monochrome.png',
        ]) {
          final file = File('$res/$density/$name');
          expect(file.existsSync(), isTrue, reason: '${file.path} is missing');
          expect(_pngSize(file.readAsBytesSync()), (size, size));
        }
      });
    });

    test('adaptive icon XML wires background, foreground, and monochrome', () {
      for (final name in <String>['ic_launcher.xml', 'ic_launcher_round.xml']) {
        final text = File('$res/mipmap-anydpi-v26/$name').readAsStringSync();
        expect(text, contains('@color/ic_launcher_background'));
        expect(text, contains('@mipmap/ic_launcher_foreground'));
        expect(text, contains('@mipmap/ic_launcher_monochrome'));
      }
    });

    test('launcher background is Bureau paper', () {
      final colors = File('$res/values/colors.xml').readAsStringSync();
      expect(colors, contains('<color name="ic_launcher_background">#F2EBDD'));
    });

    test('Android 12 splash uses the paper mark', () {
      final styles = File('$res/values-v31/styles.xml').readAsStringSync();
      expect(styles, contains('windowSplashScreenBackground'));
      expect(styles, contains('@color/leaklens_paper'));
      expect(styles, contains('@drawable/leaklens_splash_mark'));
      final vector = File(
        '$res/drawable/leaklens_splash_mark.xml',
      ).readAsStringSync();
      expect(vector, contains('android:pathData'));
      expect(vector, contains('#A32A20'));
    });

    test('manifest declares the round icon', () {
      final manifest = File(
        'android/app/src/main/AndroidManifest.xml',
      ).readAsStringSync();
      expect(
        manifest,
        contains('android:roundIcon="@mipmap/ic_launcher_round"'),
      );
    });
  });

  group('iOS launch assets', () {
    test('AppIcon set covers every declared size', () {
      final dir = Directory('ios/Runner/Assets.xcassets/AppIcon.appiconset');
      final contents =
          jsonDecode(File('${dir.path}/Contents.json').readAsStringSync())
              as Map<String, dynamic>;
      final images = contents['images'] as List<dynamic>;
      expect(images, isNotEmpty);
      for (final entry in images.cast<Map<String, dynamic>>()) {
        final filename = entry['filename'] as String?;
        if (filename == null) continue;
        final file = File('${dir.path}/$filename');
        expect(file.existsSync(), isTrue, reason: '$filename is missing');
        final points = double.parse((entry['size'] as String).split('x').first);
        final scale = int.parse((entry['scale'] as String).replaceAll('x', ''));
        final pixels = (points * scale).round();
        expect(_pngSize(file.readAsBytesSync()), (pixels, pixels));
      }
    });

    test('LaunchImage has 1x, 2x, and 3x rasters', () {
      final dir = Directory('ios/Runner/Assets.xcassets/LaunchImage.imageset');
      for (final entry in <String, int>{
        'LaunchImage.png': 160,
        'LaunchImage@2x.png': 320,
        'LaunchImage@3x.png': 480,
      }.entries) {
        final file = File('${dir.path}/${entry.key}');
        expect(file.existsSync(), isTrue);
        expect(_pngSize(file.readAsBytesSync()), (entry.value, entry.value));
      }
    });

    test('launch storyboard uses the Bureau paper background', () {
      final text = File(
        'ios/Runner/Base.lproj/LaunchScreen.storyboard',
      ).readAsStringSync();
      expect(text, contains('red="0.94901960784313721"'));
      expect(text, contains('green="0.92156862745098034"'));
      expect(text, contains('blue="0.86666666666666670"'));
      expect(text, isNot(contains('red="1" green="1" blue="1"')));
    });
  });

  group('web entry points stay local-only', () {
    test('index.html loads no remote fonts or scripts', () {
      final text = File('web/index.html').readAsStringSync();
      expect(text.toLowerCase(), isNot(contains('fonts.googleapis.com')));
      expect(text.toLowerCase(), isNot(contains('fonts.gstatic.com')));
      expect(text.toLowerCase(), isNot(contains('preconnect')));
      // No external URL of any kind in the loading page.
      final external = RegExp(r'''(href|src)\s*=\s*["']https?://''');
      expect(external.hasMatch(text), isFalse);
      expect(text, contains('flutter_bootstrap.js'));
      expect(text, contains('#F2EBDD'));
    });

    test('manifest colors match the Bureau paper palette', () {
      final manifest =
          jsonDecode(File('web/manifest.json').readAsStringSync())
              as Map<String, dynamic>;
      expect(manifest['background_color'], '#F2EBDD');
      expect(manifest['theme_color'], '#F2EBDD');
      expect(manifest['icons'], isNotEmpty);
    });

    test('favicon SVG is vector-only and on-palette', () {
      final text = File('web/favicon.svg').readAsStringSync();
      expect(text, contains('#F2EBDD'));
      expect(text, contains('#A32A20'));
      expect(text.toLowerCase(), isNot(contains('<image')));
    });
  });
}

/// Reads width and height from a PNG's IHDR chunk without a raster dependency.
(int, int) _pngSize(Uint8List bytes) {
  expect(bytes.length, greaterThan(24), reason: 'truncated PNG');
  expect(bytes[0], 0x89);
  expect(bytes[1], 0x50); // P
  expect(bytes[2], 0x4E); // N
  expect(bytes[3], 0x47); // G
  final data = ByteData.sublistView(bytes);
  // 8-byte signature, 4-byte length, 4-byte "IHDR", then width/height.
  final width = data.getUint32(16);
  final height = data.getUint32(20);
  return (width, height);
}
