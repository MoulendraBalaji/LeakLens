import 'dart:io';

/// Deletes stale LeakLens OCR temp files left behind by a crash or kill.
///
/// Normal capture/OCR paths delete their temp files in `finally`. This sweep is
/// a startup safety net for files that could not be removed because the process
/// died mid-scan. Only files with the LeakLens prefix are touched.
abstract final class TempFileJanitor {
  static const String prefix = 'leaklens_ocr_';

  static Future<void> sweep({
    Duration maxAge = const Duration(hours: 1),
  }) async {
    try {
      final directory = Directory.systemTemp;
      if (!await directory.exists()) {
        return;
      }
      final cutoff = DateTime.now().subtract(maxAge);
      await for (final entity in directory.list(followLinks: false)) {
        if (entity is! File) {
          continue;
        }
        final name = entity.uri.pathSegments.last;
        if (!name.startsWith(prefix) || !name.endsWith('.png')) {
          continue;
        }
        try {
          final stat = await entity.stat();
          if (stat.modified.isBefore(cutoff)) {
            await entity.delete();
          }
        } catch (_) {
          // Best effort only. Never log the path or its contents.
        }
      }
    } catch (_) {
      // A missing or unreadable temp directory must not block startup.
    }
  }
}
