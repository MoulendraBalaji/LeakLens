# Release Signing Setup (Windows PowerShell)

By default, `.github/workflows/release.yml` produces:
- **Android:** `leaklens-universal-debug-signed.apk` and `leaklens-app-debug-signed.aab`
- **iOS:** `LeakLens-unsigned-sideload.ipa` (sideload-only via AltStore / Sideloadly)

When the GitHub Actions secrets below are set, the workflow automatically switches
to **release-signed** Android builds and **signed ad-hoc** iOS `.ipa` builds.
Never commit keystores, `.key`, `.p12`, or `.mobileprovision` files to git.

---

## 1. Android Release Keystore (from Windows PowerShell)

Generate a PKCS12 upload keystore using the JDK `keytool` (already installed with Java 17/24):

```powershell
$ks = "$env:USERPROFILE\leaklens-release.jks"
keytool -genkeypair `
  -v `
  -storetype PKCS12 `
  -keystore $ks `
  -alias leaklens-upload `
  -keyalg RSA `
  -keysize 4096 `
  -validity 10000
```

Base64-encode it (single line, no line breaks):

```powershell
$b64 = [Convert]::ToBase64String([IO.File]::ReadAllBytes($ks))
$b64 | Set-Clipboard
```

Add these **4 GitHub Repository Secrets** (`Settings -> Secrets and variables -> Actions`, or via `gh`):

| Secret Name | Value |
|---|---|
| `ANDROID_KEYSTORE_BASE64` | Base64 output copied above |
| `ANDROID_KEYSTORE_PASSWORD` | Store password chosen in `keytool` |
| `ANDROID_KEY_ALIAS` | `leaklens-upload` |
| `ANDROID_KEY_PASSWORD` | Key password (same as store password for PKCS12) |

```powershell
gh secret set ANDROID_KEYSTORE_BASE64 --body $b64
gh secret set ANDROID_KEYSTORE_PASSWORD
gh secret set ANDROID_KEY_ALIAS --body "leaklens-upload"
gh secret set ANDROID_KEY_PASSWORD
```

Back up `leaklens-release.jks` offline (password manager / encrypted USB). Losing it prevents updating the same Android package ID.

---

## 2. Apple Distribution Certificate & Provisioning Profile (from Windows via OpenSSL CSR)

You do **not** need a Mac to generate the certificate signing request (CSR) and `.p12` bundle.

### Step A — Generate private key + CSR with OpenSSL (Git for Windows includes `openssl.exe`)

```powershell
$dir = "$env:USERPROFILE\leaklens-ios-signing"
New-Item -ItemType Directory -Force $dir | Out-Null
$openssl = "C:\Program Files\Git\usr\bin\openssl.exe"

# 1. 2048-bit RSA private key (keep strictly secret!)
& $openssl genrsa -out "$dir\apple_dist.key" 2048

# 2. Certificate Signing Request (CSR)
& $openssl req -new `
  -key "$dir\apple_dist.key" `
  -out "$dir\LeakLens.certSigningRequest" `
  -subj "/emailAddress=YOUR_APPLE_ID_EMAIL/CN=LeakLens Distribution/C=US"
```

### Step B — Upload CSR in Apple Developer Portal

1. Open **developer.apple.com/account -> Certificates, Identifiers & Profiles -> Certificates -> +**.
2. Choose **Apple Distribution** (requires paid Apple Developer Program).
3. Upload `$dir\LeakLens.certSigningRequest` and download **`distribution.cer`** into `$dir\`.
4. Under **Identifiers**, register App ID **`com.leaklens.app`** (no network/iCloud entitlements needed).
5. Under **Profiles -> +**, create an **Ad Hoc** (or App Store) provisioning profile for `com.leaklens.app` using your new certificate, and download **`LeakLens.mobileprovision`** into `$dir\`.

### Step C — Convert `.cer` + `.key` into a `.p12` file

```powershell
# Convert DER .cer to PEM
& $openssl x509 -in "$dir\distribution.cer" -inform DER -out "$dir\distribution.pem" -outform PEM

# Export PKCS12 (.p12) protected by a strong password
& $openssl pkcs12 -export `
  -inkey "$dir\apple_dist.key" `
  -in "$dir\distribution.pem" `
  -out "$dir\distribution.p12"
```

### Step D — Base64-encode and upload the 4 iOS secrets

```powershell
$p12B64 = [Convert]::ToBase64String([IO.File]::ReadAllBytes("$dir\distribution.p12"))
$provB64 = [Convert]::ToBase64String([IO.File]::ReadAllBytes("$dir\LeakLens.mobileprovision"))

gh secret set IOS_P12_BASE64 --body $p12B64
gh secret set IOS_P12_PASSWORD
gh secret set IOS_PROVISION_PROFILE_BASE64 --body $provB64
gh secret set KEYCHAIN_PASSWORD
```

(`KEYCHAIN_PASSWORD` is any random strong password used only for the ephemeral macOS runner keychain created and deleted during the CI job.)

---

## 3. Trigger a Signed Build

Push a new tag (e.g. `git tag -a v0.1.0-beta.7 -m "..." && git push origin v0.1.0-beta.7`) or run manually:

```powershell
gh workflow run release.yml --ref rust-rewrite -f tag=v0.1.0-beta.7
```

Delete the temporary local `$dir` folder once safely backed up offline.
