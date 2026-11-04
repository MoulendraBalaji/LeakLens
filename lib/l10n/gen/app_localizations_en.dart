// ignore: unused_import
import 'package:intl/intl.dart' as intl;
import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for English (`en`).
class AppLocalizationsEn extends AppLocalizations {
  AppLocalizationsEn([String locale = 'en']) : super(locale);

  @override
  String get appTitle => 'LeakLens';

  @override
  String get statusIdleTitle => 'AWAITING INPUT';

  @override
  String get statusIdleSubtitle => 'Paste text or import a screenshot to scan';

  @override
  String get statusScanningTitle => 'SCANNING…';

  @override
  String get statusScanningSubtitle => 'Matching credential patterns on-device';

  @override
  String get statusCleanTitle => 'NO SECRETS DETECTED';

  @override
  String get statusCleanSubtitle =>
      'No known credential pattern matched this text';

  @override
  String get statusPartialTitle => 'PARTIAL SCAN';

  @override
  String statusPartialSubtitle(int count) {
    return 'Only the first $count characters were scanned';
  }

  @override
  String statusDetectedTitle(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count SECRETS DETECTED',
      one: '1 SECRET DETECTED',
    );
    return '$_temp0';
  }

  @override
  String get statusDetectedSubtitle => 'Mask or revoke before sharing';

  @override
  String get statusErrorTitle => 'SCAN INCOMPLETE';

  @override
  String get statusErrorSubtitle =>
      'No verdict was produced. Try scanning again.';

  @override
  String get privacyShieldTitle => 'RECORDS SEALED';

  @override
  String get privacyShieldSubtitle =>
      'LeakLens hides its contents whenever it is not in the foreground.';

  @override
  String get errorEmptyInput => 'Paste or import text to scan.';

  @override
  String get errorInputTooLarge => 'That text is too large to scan safely.';

  @override
  String get errorScanFailed => 'The on-device scan could not complete.';

  @override
  String get copyRedactedSuccess => 'Redacted copy saved to clipboard';

  @override
  String get redactAll => 'REDACT ALL';

  @override
  String get copyRedacted => 'COPY REDACTED';

  @override
  String get copyRedactedDocument => 'Copy redacted document';

  @override
  String get copyRedactedSnippet => 'Copy redacted snippet';

  @override
  String get redactedSnippetCopied => 'Redacted snippet copied';

  @override
  String get noCredentialsTitle => 'NO CREDENTIALS DETECTED';

  @override
  String get noCredentialsBody =>
      'Scanned with every enabled detector in the bundled on-device catalogue.';

  @override
  String ocrExtractedTitle(int count) {
    return 'REDACTED OCR TEXT ($count chars)';
  }

  @override
  String get ocrRedactedNotice =>
      'Every detected secret is masked in place. The raw OCR text is discarded.';

  @override
  String get scanAgain => 'SCAN ANOTHER';

  @override
  String get loadInEditor => 'LOAD IN EDITOR';

  @override
  String get loadRedactedInEditor => 'LOAD REDACTED IN EDITOR';

  @override
  String get redactedNotice =>
      'Secrets are masked in place. The original text is never copied.';

  @override
  String lineLabel(int line) {
    return 'LINE $line';
  }

  @override
  String get howToFix => 'HOW TO FIX';

  @override
  String get hideFixSteps => 'HIDE FIX STEPS';

  @override
  String sourceLine(String context) {
    return 'SRC: $context';
  }

  @override
  String detectedCount(int count) {
    return 'DETECTED ($count)';
  }

  @override
  String get filterAll => 'ALL';

  @override
  String get filterHigh => 'HIGH';

  @override
  String get filterMedium => 'MED';

  @override
  String filterFindings(String label) {
    return 'Filter $label findings';
  }

  @override
  String get samples => 'SAMPLES';

  @override
  String get loadSample => 'Load sample';

  @override
  String get paste => 'PASTE';

  @override
  String get pasteFromClipboard => 'Paste from clipboard';

  @override
  String get clearBuffer => 'Clear buffer';

  @override
  String get clear => 'CLEAR';

  @override
  String get bufferFileName => 'buffer.txt';

  @override
  String get bufferHint =>
      'Paste terminal logs, git diffs, curl commands, or .env files here…';

  @override
  String charLineCount(int characters, int lines) {
    return '$characters chars · $lines lines';
  }

  @override
  String get cameraInitializing => 'Initializing on-device camera…';

  @override
  String get cameraPermissionRequired =>
      'Camera permission is required to scan terminal screens.';

  @override
  String get cameraNoCamera =>
      'No camera found. Import a screenshot from the gallery instead.';

  @override
  String get cameraInitFailed =>
      'Unable to initialize the camera. You can still import a screenshot.';

  @override
  String get cameraCaptureFailed => 'The photo could not be captured.';

  @override
  String get cameraOcrFailed => 'On-device OCR could not read that image.';

  @override
  String get cameraGrantPermission => 'GRANT PERMISSION';

  @override
  String get cameraAlignHint => 'ALIGN TERMINAL OR SCREEN';

  @override
  String get cameraExtracting => 'EXTRACTING TEXT';

  @override
  String get cameraExtractingSubtitle => '100% on-device · ML Kit · no upload';

  @override
  String get cameraImportOrSwitch => 'Import or switch';

  @override
  String get cameraImportScreenshot => 'Import Screenshot';

  @override
  String get cameraSwitchCamera => 'Switch Camera';

  @override
  String get cameraToggleFlash => 'Toggle flash';

  @override
  String get cameraCapture => 'Capture and scan';

  @override
  String get cameraSwitch => 'Switch camera';

  @override
  String get cameraImportImage => 'Import image';

  @override
  String get cameraPreviewUnavailable => 'Camera preview unavailable';

  @override
  String cameraOcrFindings(int count) {
    return 'OCR FINDINGS ($count)';
  }

  @override
  String get cameraModeText => 'TEXT · OCR';

  @override
  String get cameraModeQr => 'QR · BARCODE';

  @override
  String get cameraDecoding => 'DECODING CODE';

  @override
  String get cameraDecodingSubtitle => '100% on-device · ML Kit · no upload';

  @override
  String get cameraAlignCodeHint => 'ALIGN QR CODE OR BARCODE';

  @override
  String get cameraCodeNotFound =>
      'No QR code or barcode could be read. Try again or import an image.';

  @override
  String get cameraCodeFailed => 'On-device decoding could not read that code.';

  @override
  String qrDecodedTitle(int count) {
    return 'REDACTED CODE PAYLOAD ($count chars)';
  }

  @override
  String cameraQrFindings(int count) {
    return 'CODE FINDINGS ($count)';
  }

  @override
  String get filterLow => 'LOW';

  @override
  String showingFiltered(int shown, int total) {
    return 'SHOWING $shown OF $total';
  }

  @override
  String get copySarif => 'COPY SARIF';

  @override
  String get exportSarif => 'Copy SARIF report';

  @override
  String get copySarifSuccess => 'SARIF report copied to clipboard';

  @override
  String get detectorsTitle => 'DETECTOR CATALOGUE';

  @override
  String get detectorsSubtitle =>
      'Choose which on-device detectors run. Preferences are stored locally and contain rule IDs only.';

  @override
  String detectorsActive(int active, int total) {
    return '$active of $total detectors active';
  }

  @override
  String get detectorsEnableAll => 'ENABLE ALL';

  @override
  String get detectorsPrivacyNote =>
      'Scan text is never stored. The last active detector cannot be disabled, so a scan can never report a false clean verdict.';

  @override
  String detectorToggle(String name) {
    return 'Toggle $name';
  }
}
