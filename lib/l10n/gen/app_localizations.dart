import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:intl/intl.dart' as intl;

import 'app_localizations_en.dart';

// ignore_for_file: type=lint

/// Callers can lookup localized strings with an instance of AppLocalizations
/// returned by `AppLocalizations.of(context)`.
///
/// Applications need to include `AppLocalizations.delegate()` in their app's
/// `localizationDelegates` list, and the locales they support in the app's
/// `supportedLocales` list. For example:
///
/// ```dart
/// import 'gen/app_localizations.dart';
///
/// return MaterialApp(
///   localizationsDelegates: AppLocalizations.localizationsDelegates,
///   supportedLocales: AppLocalizations.supportedLocales,
///   home: MyApplicationHome(),
/// );
/// ```
///
/// ## Update pubspec.yaml
///
/// Please make sure to update your pubspec.yaml to include the following
/// packages:
///
/// ```yaml
/// dependencies:
///   # Internationalization support.
///   flutter_localizations:
///     sdk: flutter
///   intl: any # Use the pinned version from flutter_localizations
///
///   # Rest of dependencies
/// ```
///
/// ## iOS Applications
///
/// iOS applications define key application metadata, including supported
/// locales, in an Info.plist file that is built into the application bundle.
/// To configure the locales supported by your app, you’ll need to edit this
/// file.
///
/// First, open your project’s ios/Runner.xcworkspace Xcode workspace file.
/// Then, in the Project Navigator, open the Info.plist file under the Runner
/// project’s Runner folder.
///
/// Next, select the Information Property List item, select Add Item from the
/// Editor menu, then select Localizations from the pop-up menu.
///
/// Select and expand the newly-created Localizations item then, for each
/// locale your application supports, add a new item and select the locale
/// you wish to add from the pop-up menu in the Value field. This list should
/// be consistent with the languages listed in the AppLocalizations.supportedLocales
/// property.
abstract class AppLocalizations {
  AppLocalizations(String locale)
    : localeName = intl.Intl.canonicalizedLocale(locale.toString());

  final String localeName;

  static AppLocalizations of(BuildContext context) {
    return Localizations.of<AppLocalizations>(context, AppLocalizations)!;
  }

  static const LocalizationsDelegate<AppLocalizations> delegate =
      _AppLocalizationsDelegate();

  /// A list of this localizations delegate along with the default localizations
  /// delegates.
  ///
  /// Returns a list of localizations delegates containing this delegate along with
  /// GlobalMaterialLocalizations.delegate, GlobalCupertinoLocalizations.delegate,
  /// and GlobalWidgetsLocalizations.delegate.
  ///
  /// Additional delegates can be added by appending to this list in
  /// MaterialApp. This list does not have to be used at all if a custom list
  /// of delegates is preferred or required.
  static const List<LocalizationsDelegate<dynamic>> localizationsDelegates =
      <LocalizationsDelegate<dynamic>>[
        delegate,
        GlobalMaterialLocalizations.delegate,
        GlobalCupertinoLocalizations.delegate,
        GlobalWidgetsLocalizations.delegate,
      ];

  /// A list of this localizations delegate's supported locales.
  static const List<Locale> supportedLocales = <Locale>[Locale('en')];

  /// No description provided for @appTitle.
  ///
  /// In en, this message translates to:
  /// **'LeakLens'**
  String get appTitle;

  /// No description provided for @statusIdleTitle.
  ///
  /// In en, this message translates to:
  /// **'AWAITING INPUT'**
  String get statusIdleTitle;

  /// No description provided for @statusIdleSubtitle.
  ///
  /// In en, this message translates to:
  /// **'Paste text or import a screenshot to scan'**
  String get statusIdleSubtitle;

  /// No description provided for @statusScanningTitle.
  ///
  /// In en, this message translates to:
  /// **'SCANNING…'**
  String get statusScanningTitle;

  /// No description provided for @statusScanningSubtitle.
  ///
  /// In en, this message translates to:
  /// **'Matching credential patterns on-device'**
  String get statusScanningSubtitle;

  /// No description provided for @statusCleanTitle.
  ///
  /// In en, this message translates to:
  /// **'NO SECRETS DETECTED'**
  String get statusCleanTitle;

  /// No description provided for @statusCleanSubtitle.
  ///
  /// In en, this message translates to:
  /// **'No known credential pattern matched this text'**
  String get statusCleanSubtitle;

  /// No description provided for @statusPartialTitle.
  ///
  /// In en, this message translates to:
  /// **'PARTIAL SCAN'**
  String get statusPartialTitle;

  /// No description provided for @statusPartialSubtitle.
  ///
  /// In en, this message translates to:
  /// **'Only the first {count} characters were scanned'**
  String statusPartialSubtitle(int count);

  /// No description provided for @statusDetectedTitle.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =1{1 SECRET DETECTED} other{{count} SECRETS DETECTED}}'**
  String statusDetectedTitle(int count);

  /// No description provided for @statusDetectedSubtitle.
  ///
  /// In en, this message translates to:
  /// **'Mask or revoke before sharing'**
  String get statusDetectedSubtitle;

  /// No description provided for @statusErrorTitle.
  ///
  /// In en, this message translates to:
  /// **'SCAN INCOMPLETE'**
  String get statusErrorTitle;

  /// No description provided for @statusErrorSubtitle.
  ///
  /// In en, this message translates to:
  /// **'No verdict was produced. Try scanning again.'**
  String get statusErrorSubtitle;

  /// No description provided for @privacyShieldTitle.
  ///
  /// In en, this message translates to:
  /// **'RECORDS SEALED'**
  String get privacyShieldTitle;

  /// No description provided for @privacyShieldSubtitle.
  ///
  /// In en, this message translates to:
  /// **'LeakLens hides its contents whenever it is not in the foreground.'**
  String get privacyShieldSubtitle;

  /// No description provided for @errorEmptyInput.
  ///
  /// In en, this message translates to:
  /// **'Paste or import text to scan.'**
  String get errorEmptyInput;

  /// No description provided for @errorInputTooLarge.
  ///
  /// In en, this message translates to:
  /// **'That text is too large to scan safely.'**
  String get errorInputTooLarge;

  /// No description provided for @errorScanFailed.
  ///
  /// In en, this message translates to:
  /// **'The on-device scan could not complete.'**
  String get errorScanFailed;

  /// No description provided for @copyRedactedSuccess.
  ///
  /// In en, this message translates to:
  /// **'Redacted copy saved to clipboard'**
  String get copyRedactedSuccess;

  /// No description provided for @redactAll.
  ///
  /// In en, this message translates to:
  /// **'REDACT ALL'**
  String get redactAll;

  /// No description provided for @copyRedacted.
  ///
  /// In en, this message translates to:
  /// **'COPY REDACTED'**
  String get copyRedacted;

  /// No description provided for @copyRedactedDocument.
  ///
  /// In en, this message translates to:
  /// **'Copy redacted document'**
  String get copyRedactedDocument;

  /// No description provided for @copyRedactedSnippet.
  ///
  /// In en, this message translates to:
  /// **'Copy redacted snippet'**
  String get copyRedactedSnippet;

  /// No description provided for @redactedSnippetCopied.
  ///
  /// In en, this message translates to:
  /// **'Redacted snippet copied'**
  String get redactedSnippetCopied;

  /// No description provided for @noCredentialsTitle.
  ///
  /// In en, this message translates to:
  /// **'NO CREDENTIALS DETECTED'**
  String get noCredentialsTitle;

  /// No description provided for @noCredentialsBody.
  ///
  /// In en, this message translates to:
  /// **'Scanned with every enabled detector in the bundled on-device catalogue.'**
  String get noCredentialsBody;

  /// No description provided for @ocrExtractedTitle.
  ///
  /// In en, this message translates to:
  /// **'REDACTED OCR TEXT ({count} chars)'**
  String ocrExtractedTitle(int count);

  /// No description provided for @ocrRedactedNotice.
  ///
  /// In en, this message translates to:
  /// **'Every detected secret is masked in place. The raw OCR text is discarded.'**
  String get ocrRedactedNotice;

  /// No description provided for @scanAgain.
  ///
  /// In en, this message translates to:
  /// **'SCAN ANOTHER'**
  String get scanAgain;

  /// No description provided for @loadInEditor.
  ///
  /// In en, this message translates to:
  /// **'LOAD IN EDITOR'**
  String get loadInEditor;

  /// No description provided for @loadRedactedInEditor.
  ///
  /// In en, this message translates to:
  /// **'LOAD REDACTED IN EDITOR'**
  String get loadRedactedInEditor;

  /// No description provided for @redactedNotice.
  ///
  /// In en, this message translates to:
  /// **'Secrets are masked in place. The original text is never copied.'**
  String get redactedNotice;

  /// No description provided for @lineLabel.
  ///
  /// In en, this message translates to:
  /// **'LINE {line}'**
  String lineLabel(int line);

  /// No description provided for @howToFix.
  ///
  /// In en, this message translates to:
  /// **'HOW TO FIX'**
  String get howToFix;

  /// No description provided for @hideFixSteps.
  ///
  /// In en, this message translates to:
  /// **'HIDE FIX STEPS'**
  String get hideFixSteps;

  /// No description provided for @sourceLine.
  ///
  /// In en, this message translates to:
  /// **'SRC: {context}'**
  String sourceLine(String context);

  /// No description provided for @detectedCount.
  ///
  /// In en, this message translates to:
  /// **'DETECTED ({count})'**
  String detectedCount(int count);

  /// No description provided for @filterAll.
  ///
  /// In en, this message translates to:
  /// **'ALL'**
  String get filterAll;

  /// No description provided for @filterHigh.
  ///
  /// In en, this message translates to:
  /// **'HIGH'**
  String get filterHigh;

  /// No description provided for @filterMedium.
  ///
  /// In en, this message translates to:
  /// **'MED'**
  String get filterMedium;

  /// No description provided for @filterFindings.
  ///
  /// In en, this message translates to:
  /// **'Filter {label} findings'**
  String filterFindings(String label);

  /// No description provided for @samples.
  ///
  /// In en, this message translates to:
  /// **'SAMPLES'**
  String get samples;

  /// No description provided for @loadSample.
  ///
  /// In en, this message translates to:
  /// **'Load sample'**
  String get loadSample;

  /// No description provided for @paste.
  ///
  /// In en, this message translates to:
  /// **'PASTE'**
  String get paste;

  /// No description provided for @pasteFromClipboard.
  ///
  /// In en, this message translates to:
  /// **'Paste from clipboard'**
  String get pasteFromClipboard;

  /// No description provided for @clearBuffer.
  ///
  /// In en, this message translates to:
  /// **'Clear buffer'**
  String get clearBuffer;

  /// No description provided for @clear.
  ///
  /// In en, this message translates to:
  /// **'CLEAR'**
  String get clear;

  /// No description provided for @bufferFileName.
  ///
  /// In en, this message translates to:
  /// **'buffer.txt'**
  String get bufferFileName;

  /// No description provided for @bufferHint.
  ///
  /// In en, this message translates to:
  /// **'Paste terminal logs, git diffs, curl commands, or .env files here…'**
  String get bufferHint;

  /// No description provided for @charLineCount.
  ///
  /// In en, this message translates to:
  /// **'{characters} chars · {lines} lines'**
  String charLineCount(int characters, int lines);

  /// No description provided for @cameraInitializing.
  ///
  /// In en, this message translates to:
  /// **'Initializing on-device camera…'**
  String get cameraInitializing;

  /// No description provided for @cameraPermissionRequired.
  ///
  /// In en, this message translates to:
  /// **'Camera permission is required to scan terminal screens.'**
  String get cameraPermissionRequired;

  /// No description provided for @cameraNoCamera.
  ///
  /// In en, this message translates to:
  /// **'No camera found. Import a screenshot from the gallery instead.'**
  String get cameraNoCamera;

  /// No description provided for @cameraInitFailed.
  ///
  /// In en, this message translates to:
  /// **'Unable to initialize the camera. You can still import a screenshot.'**
  String get cameraInitFailed;

  /// No description provided for @cameraCaptureFailed.
  ///
  /// In en, this message translates to:
  /// **'The photo could not be captured.'**
  String get cameraCaptureFailed;

  /// No description provided for @cameraOcrFailed.
  ///
  /// In en, this message translates to:
  /// **'On-device OCR could not read that image.'**
  String get cameraOcrFailed;

  /// No description provided for @cameraGrantPermission.
  ///
  /// In en, this message translates to:
  /// **'GRANT PERMISSION'**
  String get cameraGrantPermission;

  /// No description provided for @cameraAlignHint.
  ///
  /// In en, this message translates to:
  /// **'ALIGN TERMINAL OR SCREEN'**
  String get cameraAlignHint;

  /// No description provided for @cameraExtracting.
  ///
  /// In en, this message translates to:
  /// **'EXTRACTING TEXT'**
  String get cameraExtracting;

  /// No description provided for @cameraExtractingSubtitle.
  ///
  /// In en, this message translates to:
  /// **'100% on-device · ML Kit · no upload'**
  String get cameraExtractingSubtitle;

  /// No description provided for @cameraImportOrSwitch.
  ///
  /// In en, this message translates to:
  /// **'Import or switch'**
  String get cameraImportOrSwitch;

  /// No description provided for @cameraImportScreenshot.
  ///
  /// In en, this message translates to:
  /// **'Import Screenshot'**
  String get cameraImportScreenshot;

  /// No description provided for @cameraSwitchCamera.
  ///
  /// In en, this message translates to:
  /// **'Switch Camera'**
  String get cameraSwitchCamera;

  /// No description provided for @cameraToggleFlash.
  ///
  /// In en, this message translates to:
  /// **'Toggle flash'**
  String get cameraToggleFlash;

  /// No description provided for @cameraCapture.
  ///
  /// In en, this message translates to:
  /// **'Capture and scan'**
  String get cameraCapture;

  /// No description provided for @cameraSwitch.
  ///
  /// In en, this message translates to:
  /// **'Switch camera'**
  String get cameraSwitch;

  /// No description provided for @cameraImportImage.
  ///
  /// In en, this message translates to:
  /// **'Import image'**
  String get cameraImportImage;

  /// No description provided for @cameraPreviewUnavailable.
  ///
  /// In en, this message translates to:
  /// **'Camera preview unavailable'**
  String get cameraPreviewUnavailable;

  /// No description provided for @cameraOcrFindings.
  ///
  /// In en, this message translates to:
  /// **'OCR FINDINGS ({count})'**
  String cameraOcrFindings(int count);

  /// No description provided for @cameraModeText.
  ///
  /// In en, this message translates to:
  /// **'TEXT · OCR'**
  String get cameraModeText;

  /// No description provided for @cameraModeQr.
  ///
  /// In en, this message translates to:
  /// **'QR · BARCODE'**
  String get cameraModeQr;

  /// No description provided for @cameraDecoding.
  ///
  /// In en, this message translates to:
  /// **'DECODING CODE'**
  String get cameraDecoding;

  /// No description provided for @cameraDecodingSubtitle.
  ///
  /// In en, this message translates to:
  /// **'100% on-device · ML Kit · no upload'**
  String get cameraDecodingSubtitle;

  /// No description provided for @cameraAlignCodeHint.
  ///
  /// In en, this message translates to:
  /// **'ALIGN QR CODE OR BARCODE'**
  String get cameraAlignCodeHint;

  /// No description provided for @cameraCodeNotFound.
  ///
  /// In en, this message translates to:
  /// **'No QR code or barcode could be read. Try again or import an image.'**
  String get cameraCodeNotFound;

  /// No description provided for @cameraCodeFailed.
  ///
  /// In en, this message translates to:
  /// **'On-device decoding could not read that code.'**
  String get cameraCodeFailed;

  /// No description provided for @qrDecodedTitle.
  ///
  /// In en, this message translates to:
  /// **'REDACTED CODE PAYLOAD ({count} chars)'**
  String qrDecodedTitle(int count);

  /// No description provided for @cameraQrFindings.
  ///
  /// In en, this message translates to:
  /// **'CODE FINDINGS ({count})'**
  String cameraQrFindings(int count);

  /// No description provided for @filterLow.
  ///
  /// In en, this message translates to:
  /// **'LOW'**
  String get filterLow;

  /// No description provided for @showingFiltered.
  ///
  /// In en, this message translates to:
  /// **'SHOWING {shown} OF {total}'**
  String showingFiltered(int shown, int total);

  /// No description provided for @copySarif.
  ///
  /// In en, this message translates to:
  /// **'COPY SARIF'**
  String get copySarif;

  /// No description provided for @exportSarif.
  ///
  /// In en, this message translates to:
  /// **'Copy SARIF report'**
  String get exportSarif;

  /// No description provided for @copySarifSuccess.
  ///
  /// In en, this message translates to:
  /// **'SARIF report copied to clipboard'**
  String get copySarifSuccess;

  /// No description provided for @detectorsTitle.
  ///
  /// In en, this message translates to:
  /// **'DETECTOR CATALOGUE'**
  String get detectorsTitle;

  /// No description provided for @detectorsSubtitle.
  ///
  /// In en, this message translates to:
  /// **'Choose which on-device detectors run. Preferences are stored locally and contain rule IDs only.'**
  String get detectorsSubtitle;

  /// No description provided for @detectorsActive.
  ///
  /// In en, this message translates to:
  /// **'{active} of {total} detectors active'**
  String detectorsActive(int active, int total);

  /// No description provided for @detectorsEnableAll.
  ///
  /// In en, this message translates to:
  /// **'ENABLE ALL'**
  String get detectorsEnableAll;

  /// No description provided for @detectorsPrivacyNote.
  ///
  /// In en, this message translates to:
  /// **'Scan text is never stored. The last active detector cannot be disabled, so a scan can never report a false clean verdict.'**
  String get detectorsPrivacyNote;

  /// No description provided for @detectorToggle.
  ///
  /// In en, this message translates to:
  /// **'Toggle {name}'**
  String detectorToggle(String name);
}

class _AppLocalizationsDelegate
    extends LocalizationsDelegate<AppLocalizations> {
  const _AppLocalizationsDelegate();

  @override
  Future<AppLocalizations> load(Locale locale) {
    return SynchronousFuture<AppLocalizations>(lookupAppLocalizations(locale));
  }

  @override
  bool isSupported(Locale locale) =>
      <String>['en'].contains(locale.languageCode);

  @override
  bool shouldReload(_AppLocalizationsDelegate old) => false;
}

AppLocalizations lookupAppLocalizations(Locale locale) {
  // Lookup logic when only language code is specified.
  switch (locale.languageCode) {
    case 'en':
      return AppLocalizationsEn();
  }

  throw FlutterError(
    'AppLocalizations.delegate failed to load unsupported locale "$locale". This is likely '
    'an issue with the localizations generation tool. Please file an issue '
    'on GitHub with a reproducible sample app and the gen-l10n configuration '
    'that was used.',
  );
}
