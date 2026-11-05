<div align="center">

# 🛡️ LeakLens

### **On-Device Credential Leak Detector & OCR Security Scanner**

*Catch secrets, API keys, private keys, and high-entropy environment variables before they hit git history — directly from your camera, clipboard, or code diffs.*

---

[![Flutter](https://img.shields.io/badge/Flutter-3.44.6-02569B?style=for-the-badge&logo=flutter&logoColor=white)](https://flutter.dev)
[![Dart](https://img.shields.io/badge/Dart-3.12.2-0175C2?style=for-the-badge&logo=dart&logoColor=white)](https://dart.dev)
[![CI](https://github.com/MoulendraBalaji/LeakLens/actions/workflows/build-and-release.yml/badge.svg)](https://github.com/MoulendraBalaji/LeakLens/actions/workflows/build-and-release.yml)
[![Platform](https://img.shields.io/badge/Platform-Android%20%7C%20On--Device-3DDC84?style=for-the-badge&logo=android&logoColor=white)](https://github.com/MoulendraBalaji/LeakLens/releases)
[![Security](https://img.shields.io/badge/Security-No%20Upload%20Path-10B981?style=for-the-badge&logo=shield&logoColor=white)](#-on-device-security-architecture)
[![ML Kit](https://img.shields.io/badge/ML%20Kit-On--Device%20OCR-4285F4?style=for-the-badge&logo=google&logoColor=white)](https://developers.google.com/ml-kit)
[![Release](https://img.shields.io/badge/Release-v1.1-F43F5E?style=for-the-badge&logo=github&logoColor=white)](https://github.com/MoulendraBalaji/LeakLens/releases)

<br/>

</div>

---

## 📖 Table of Contents

- [Executive Overview](#-executive-overview)
- [Why LeakLens? (The Problem)](#-why-leaklens-the-problem)
- [Core Capabilities](#-core-capabilities)
  - [1. Optical Screen Scanner (Zero-Cloud OCR)](#1-optical-screen-scanner-zero-cloud-ocr)
  - [2. Shannon Entropy Engine](#2-shannon-entropy-engine)
  - [3. Multi-Vendor Credential Detectors](#3-multi-vendor-credential-detectors)
  - [4. Non-Destructive In-Place Redaction](#4-non-destructive-in-place-redaction)
  - [5. Plain-English Threat Analysis](#5-plain-english-threat-analysis)
- [On-Device Security Architecture](#-on-device-security-architecture)
- [Design System & Aesthetics](#-design-system--aesthetics)
- [Technical Architecture](#-technical-architecture)
- [Supported Credential Signatures](#-supported-credential-signatures)
- [Getting Started & Installation](#-getting-started--installation)
- [Building the Release APK](#-building-the-release-apk)
- [CI/CD & GitHub Actions](#-cicd--github-actions)
- [Verification & Limitations](#-verification--limitations)
- [Contributing](#-contributing)
- [License](#-license)

---

## 🎯 Executive Overview

**LeakLens** is a mobile security utility engineered for developers, devops teams, and security researchers. It transforms any mobile camera or clipboard buffer into an on-device credential auditor.

Whether you are reviewing code on an external workstation, debugging terminal logs over a colleague's shoulder, or verifying your `.env` files before committing, **LeakLens catches hazardous credentials instantly**.

Best of all: **LeakLens has no HTTP client, no telemetry, and no upload path**. Scanned text and images are processed entirely on your device.

```
┌─────────────────┐        ┌───────────────────────┐        ┌──────────────────────┐
│  Camera Capture │ ─────> │   Google ML Kit OCR   │ ─────> │                      │
│   (Laptop/CRT)  │        │  (100% Local Device)  │        │                      │
└─────────────────┘        └───────────────────────┘        │                      │
                                                            │   Scanner Engine     │
┌─────────────────┐        ┌───────────────────────┐        │  - Regex Signatures  │ ───> [ 🛡️ AUDIT REPORT ]
│ Clipboard Paste │ ─────> │ Reactive Buffer Input │ ─────> │  - Shannon Entropy   │      - Severity Levels
│ (.env / Diff)   │        │ (300ms Keystroke Deb) │        │  - Risk Explainer    │      - 1-Tap Redaction
└─────────────────┘        └───────────────────────┘        │                      │      - Mitigation Steps
                                                            └──────────────────────┘
```

---

## ⚡ Why LeakLens? (The Problem)

1. **Automated Scraping Bots**: Public GitHub commits are scraped by threat actors in under **2.4 seconds**. Once an AWS or Stripe key is committed, damage is immediate.
2. **Camera Insecurity**: Developers frequently share screenshots of terminals, error tracebacks, or configurations in Slack or Discord without realizing high-privilege bearer tokens or DB credentials are visible in the background.
3. **Cloud Auditing Risks**: Uploading proprietary code or `.env` files to cloud-based linting or scanning tools presents serious third-party compliance and supply-chain leakage concerns.

**LeakLens solves this by executing 100% of OCR and credential auditing entirely on your local silicon.**

---

## 🚀 Core Capabilities

### 1. Optical Screen Scanner (Zero-Cloud OCR)
- Point your device's camera at any physical monitor, IDE window, or terminal log.
- Utilizes Google ML Kit's Latin Script On-Device Text Recognizer.
- Features flash toggle, autofocus lock, and instant extraction pipeline.
- Automatically transfers OCR output into the interactive audit buffer for deep analysis.

### 2. Shannon Entropy Engine
Standard regex patterns fail on custom, unnamed secrets or ad-hoc API keys. LeakLens integrates a mathematical **Shannon Entropy Engine** to evaluate character distribution and randomness in `.env` pairs:

$$H(X) = -\sum_{i=1}^{n} P(x_i) \log_2 P(x_i)$$

- **Low Entropy (< 3.0 bits)**: Standard identifiers, human words, and common configs (e.g. `DEBUG=true`, `PORT=8080`) are ignored.
- **High Entropy (> 3.5 bits)**: Cryptographically generated secrets, hex digests, and random passwords trigger automated warnings.
- **Critical Entropy (> 4.2 bits)**: High-randomness cryptographic tokens are classified as `HIGH` severity.

### 3. Multi-Vendor Credential Detectors
Built-in heuristic parsers and verified regex engines specifically calibrated to recognize signatures from leading cloud and developer ecosystems:
- **Cloud Providers**: Amazon Web Services (Access Keys & Secret Keys), Google Cloud API keys.
- **Developer Platforms**: GitHub Personal Access Tokens (Classic `ghp_`, Fine-Grained `github_pat_`, OAuth `gho_`, User-to-Server `ghu_`, Refresh `ghr_`).
- **Payment Gateways**: Stripe Secret Keys (`sk_live_`), Restricted Keys (`rk_live_`), and Publishable Keys (`pk_live_`).
- **Collaboration**: Slack Bot and User tokens (`xoxb-`, `xoxp-`, `xoxa-`, `xoxr-`).
- **Database & Protocols**: PostgreSQL, MySQL, MongoDB, Redis connection URIs with embedded passwords.
- **Cryptographic Materials**: RSA, EC, DSA, and OpenSSH `-----BEGIN PRIVATE KEY-----` PEM blocks.
- **Authentication**: Signed JSON Web Tokens (JWT) and RFC 6750 Bearer Tokens.

### 4. Non-Reversible In-Place Redaction
Sharing code for debugging without leaking tokens is seamless:
- Every character of a detected secret is replaced with a fixed mask (8, 12, or 16 bullets by rune length).
- **No prefix or suffix is revealed**, so a shared snippet cannot be correlated or partially recovered.
- **1-Tap "Redact All"**: Instantly generates a sanitized clone of the document directly to your system clipboard, preserving indentation, comments, and spacing.

```diff
- DATABASE_URL=postgres://app_user:z9#kL2!vP0@xQ8^mC4&wR1@db.internal:5432/main
+ DATABASE_URL=postgres://app_user:••••••••••••@db.internal:5432/main

- AWS_ACCESS_KEY_ID=AKIAIOSFODNN7EXAMPLE
+ AWS_ACCESS_KEY_ID=••••••••••••••••••••

- STRIPE_SECRET_KEY=sk_test_51Abcdefghijklmnopqrstuvwx987654321
+ STRIPE_SECRET_KEY=••••••••••••••••••••••••••••••••
```

### 5. Plain-English Threat Analysis
Every detected secret produces an actionable security brief explaining:
- **Blast Radius**: What services an attacker can compromise with this credential.
- **Containment Guidance**: Exact vendor console steps to revoke and rotate the compromised credential.
- **Rule-based explanations**: Every finding carries a short, reviewed blast-radius and mitigation note. No LLM is bundled, downloaded, or claimed.

---

## 🔒 On-Device Security Architecture

LeakLens is built so that scan data has no outbound path:

| Security Property | LeakLens Implementation |
|:---|:---|
| **Network code** | ✅ **None** — no HTTP client, telemetry, or upload path in `lib/` |
| **OCR Processing** | 💻 **Local Device Only** via the bundled Google ML Kit model |
| **Credential Analysis** | ⚙️ **In-Memory Dart Runtime** (no database, no raw-secret persistence) |
| **Redaction** | 🔒 **Non-reversible** fixed masks; no prefix/suffix reveal |
| **Screenshots** | 🚫 **Blocked** by `FLAG_SECURE` on Android |
| **Telemetry / Analytics** | 🚫 **None integrated** (no Firebase Analytics, Sentry, or Crashlytics) |
| **Merged manifest** | ✅ **No `INTERNET` permission.** Debug, profile, and release variants strip it with `tools:node="remove"`. Only `CAMERA` and the AndroidX dynamic-receiver permission remain. |
| **Policy drift** | 🧪 `test/no_network_policy_test.dart` scans every `lib/` source, direct dependency, the manifest, and the web entry; CI runs it explicitly. |

The merged release manifest is the source of truth for runtime permissions, and `tool/assert_apk_permissions.ps1` fails the build check if a forbidden permission reappears. `docs/AUDIT.md` records the original provenance of every permission.

---

## 🎨 Design System & Aesthetics

LeakLens is styled as **THE REDACTION BUREAU**: a records office rather than a
cyberpunk console. Warm paper, ink rules, hard offset shadows, square corners,
numbered file tabs, rubber stamps, typewriter mono labels, and editorial serif
headings.

- **Palette (READING ROOM, light by default)**:
  - `Background`: Aged Paper `#F2EBDD`
  - `Surface`: Sheet `#FAF5E9`
  - `Ink`: `#16120C`
  - `Rule`: `#B7A88C`
  - `Redaction Red`: `#A32A20`
  - `File Green`: `#3E6B4F`
  - `Filing Blue`: `#33566F`
  - `Mustard Annotation`: `#9A6B14`
- **Palette (NIGHT ARCHIVE, optional dark)**:
  - `Background`: `#14110D`, `Surface`: `#1D1913`, `Ink`: `#F6EEDC`
  - `Redaction Red`: `#D96153`, `File Green`: `#87AE90`
- **Typography**: platform `serif` for headings and `monospace` for labels,
  code, and redacted tokens. No font is fetched at runtime.
- **Motifs**: `BureauPaper`, `BureauStamp`, `BureauSectionHeader`, and
  `BureauPerforation` in `lib/widgets/bureau_motifs.dart`.
- **Brand mark**: an ink lens with a redaction bar, drawn in-app by
  `LeakLensMark` and generated for Android, iOS, and web from one geometry
  source. See [`docs/BRAND.md`](docs/BRAND.md).
- **Micro-interactions**: haptic feedback on security actions and copies,
  numbered file-tab navigation, and stamped severity counts. Motion is short
  (140–220 ms) and never decorative at the expense of the security posture.

---

## 🏗️ Technical Architecture

```
lib/
├── dialogs/
│   └── trust_dialog.dart        # Security guarantees & audit summary
├── l10n/                        # ARB strings + generated localizations
├── models/
│   └── finding.dart             # Engine model re-exports + severity presentation
├── providers/
│   └── scan_providers.dart      # Riverpod scan state, controllers, DI
├── screens/
│   ├── camera_scan_screen.dart  # Camera viewfinder & ML Kit OCR pipeline
│   ├── home_screen.dart         # Scaffold host with navigation dock & PageView
│   └── paste_scan_screen.dart   # Interactive buffer, debounced scan, presets
├── services/
│   ├── image_preprocessor.dart  # Disposal-safe contrast/upscale pipeline
│   ├── ocr_service.dart         # Google ML Kit on-device text recognition
│   ├── ocr_text_cleaner.dart    # OCR artifact normalization
│   └── scan_service.dart        # Isolate-backed engine adapter
├── theme/
│   └── neo_theme.dart           # Theme, typography, and color tokens
└── widgets/
    ├── finding_card.dart        # Expandable redacted finding card
    ├── neo_app_bar.dart         # App bar with protection beacon & brand mark
    ├── neo_nav_bar.dart         # Floating navigation dock
    └── status_banner.dart       # Scan posture: idle/scanning/clean/partial/error

packages/leaklens_engine/        # Dependency-free pure-Dart detection engine
├── lib/                         # Rules, redaction, overlap resolution, limits
└── test/                        # 55 engine tests
```

Test coverage is split between `test/` (112 Flutter unit/widget/policy tests)
and `packages/leaklens_engine/test/` (55 pure-Dart tests). See
[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for the full layer and state
model.

---

## 📋 Supported Credential Signatures

| Provider / Type | Detection Pattern | Severity | Blast Radius |
|:---|:---|:---:|:---|
| **AWS Access Key ID** | `\bAKIA[0-9A-Z]{16}\b` | `HIGH` | Rogue EC2 provisioning, S3 exfiltration, IAM escalation |
| **AWS Secret Access Key** | Labeled 40-char Base64 Key | `HIGH` | Root / programmatic AWS infrastructure access |
| **GitHub Tokens** | `ghp_`, `github_pat_`, `gho_`, `ghu_` | `HIGH` | Source code theft, CI/CD pipeline supply-chain attack |
| **Google API Key** | `\bAIza[0-9A-Za-z\-_]{34,35}\b` | `HIGH` | Cloud API billing abuse, Firebase database compromise |
| **Stripe Secret Key** | `sk_live_[0-9a-zA-Z]{24,99}` | `HIGH` | Merchant funds draining, customer billing exfiltration |
| **Stripe Publishable** | `pk_live_[0-9a-zA-Z]{24,99}` | `MEDIUM` | Public API scope, frontend customer session tagging |
| **Slack Token** | `xox[baprs]-[0-9a-zA-Z]{10,48}` | `HIGH` | Workspace chat exfiltration, bot webhook impersonation |
| **Private Keys (PEM)** | `-----BEGIN * PRIVATE KEY-----` | `HIGH` | SSH root server access, TLS traffic decryption |
| **Database URIs** | `postgres://`, `mysql://`, `mongodb://` | `HIGH` | Direct production database read/write access |
| **JSON Web Token** | `eyJ...eyJ...` 3-part Base64URL | `HIGH` | User session hijacking, unauthorized API impersonation |
| **Bearer Tokens** | `Bearer [a-zA-Z0-9_\-\.]{24,}` | `HIGH` | Direct HTTP authentication bypass |
| **High-Entropy Secret** | Shannon Entropy $H > 3.5$ on sensitive keys | `MED/HIGH`| Custom generated secrets, master passwords, salts |

The app ships **26 detectors** in total. The table above lists the core families;
the in-app **RULES** tab is the authoritative catalogue and includes the
additional provider rules (OpenAI, Anthropic, Azure Storage, Twilio, SendGrid,
npm, PyPI, GitLab, Discord webhooks, Telegram bots, Shopify, DigitalOcean,
Hugging Face, and Groq).

---

## 🛠️ Getting Started & Installation

### Prerequisites
- **Flutter SDK**: `3.44.6` (pinned in CI; Dart `3.12.2`)
- **Dart SDK**: `^3.12.2`
- **Android SDK**: `compileSdk 37`; `minSdk 24` (Flutter 3.44 default)
- **Physical Device**: Required for testing camera OCR capabilities

### Local Setup

1. **Clone the repository**:
   ```bash
   git clone https://github.com/MoulendraBalaji/LeakLens.git
   cd LeakLens
   ```

2. **Install Flutter dependencies**:
   ```bash
   flutter pub get
   ```

3. **Verify code quality & run the automated suites**:
   ```bash
   dart format --output=none --set-exit-if-changed lib test \
     packages/leaklens_engine/lib packages/leaklens_engine/test
   flutter analyze
   flutter test
   cd packages/leaklens_engine
   dart pub get
   dart analyze
   dart test
   ```

   The app suite includes the air-gap policy test, which fails if a network
   client, remote URL, or forbidden Android permission is introduced.

4. **Launch on an Android device or emulator**:
   ```bash
   flutter run
   ```

---

## 📦 Building the Release APK

To build the release Android APK:

```bash
# Clean previous builds
flutter clean
flutter pub get

# Compile the release APK
flutter build apk --release
```

The compiled APK will be output to:
```
build/app/outputs/flutter-apk/app-release.apk
```

Verify the package, version, and permissions before installing:

```bash
# Linux/macOS
AAPT2="$ANDROID_HOME/build-tools/$(ls "$ANDROID_HOME/build-tools" | sort -V | tail -1)/aapt2" \
  tool/assert_apk_permissions.sh build/app/outputs/flutter-apk/app-release.apk
```

```powershell
# Windows
.\tool\assert_apk_permissions.ps1 -Apk build\app\outputs\flutter-apk\app-release.apk
```

> **Signing status:** the repository has no production keystore, so release
> builds are currently signed with the Android debug key. Do not present them as
> store-ready production artifacts. CI still verifies the package name
> (`com.leaklens.leak_lens`), version `1.1.0 (2)`, and the permission allowlist.

You can install it directly onto your connected Android device using:
```bash
adb install -r build/app/outputs/flutter-apk/app-release.apk
```

On Windows, build from a path without spaces if the native-assets hook fails
with `objective_c` path-splitting errors.

---

## 🤖 CI/CD & GitHub Actions

LeakLens includes an automated pipeline at
`.github/workflows/build-and-release.yml`:

- **Quality gate** on every push and pull request: Dart format check, app
  `flutter analyze`, 112 app tests with coverage, engine `dart analyze`, 55
  engine tests, and an explicit run of the air-gap policy test.
- **Release build** on non-PR runs: compiles `app-release.apk`, verifies the
  package name, version code/name, and permission allowlist, then uploads the
  artifact.
- **Releases**: pushing a tag matching `v*` (for example `v1.1`) publishes a
  GitHub Release with the verified APK attached.

Flutter `3.44.6` and Java `17` are pinned. See
[`docs/REPORT.md`](docs/REPORT.md) for the verification record and the list of
checks that still require physical hardware.

---

## 🏷️ Releases

Download the latest CI-built Android APK from the
[GitHub Releases](https://github.com/MoulendraBalaji/LeakLens/releases) page.
Release artifacts are debug-signed until a production keystore is configured.

---

## ✅ Verification & Limitations

Verified in this repository:

- 112 app tests and 55 engine tests pass; `flutter analyze` and `dart analyze`
  report no issues.
- Debug and release APKs build; the release artifact is checked for the
  package name, version, and forbidden permissions.
- The source-level air-gap policy test inspects all `lib/` sources, direct
  dependencies, the Android manifest/network policy, and the web entry point.
- Brand assets are generated from one geometry source and guarded by 38 asset
  tests.

Not verifiable without additional hardware or credentials:

- Camera permission flow, live OCR/barcode inference, thermal behaviour, and
  TalkBack on a physical Android device (no `adb`/emulator here).
- Live AR overlay: **not implemented**; the app captures a still, decodes it,
  and deletes it. See `docs/ARCHITECTURE.md` §3.
- iOS build, camera, and icon/splash rendering (no macOS/Xcode).
- Runtime packet capture and production signing.
- First execution of the GitHub-hosted workflow (validated locally, remote run
  happens after push).

See [`docs/MANUAL_TESTS.md`](docs/MANUAL_TESTS.md) for the device test script
and [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for the security model.

---

## 👥 Authors

Developed by:
- **[Moulendra Balaji](https://github.com/MoulendraBalaji)**
- **[Shashvat Reddy](https://github.com/pshashvatreddy)**

---

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
