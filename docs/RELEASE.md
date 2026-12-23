# Release & Verification Guide (`docs/RELEASE.md`)

**Release channel:** Beta pre-release only while Gate G1 is
`DEFERRED – unmeasured on device`.
**Mandatory notice:** *OCR accuracy not yet validated on real-world photos.*

## Artifact Verification

1. **SHA-256 Checksums** (`dist/SHA256SUMS.txt`):
   ```powershell
   Get-FileHash <artifact> -Algorithm SHA256
   ```
2. **CycloneDX SBOM** (`dist/leaklens-sbom.cdx.json`): generated reproducibly
   by `cargo xtask sbom` from `cargo metadata --format-version=1`.
3. **Build Provenance Attestation:**
   ```powershell
   gh attestation verify <artifact> --repo MoulendraBalaji/LeakLens
   ```
4. **Air-gap Check (Android APK):**
   ```powershell
   aapt2 dump permissions <apk>
   ```
   Confirm `android.permission.INTERNET` does not appear.

## Signing Secrets (Never Committed)

### Android
Generate a release keystore locally:
```powershell
keytool -genkeypair -v -keystore leaklens-release.jks -alias leaklens -keyalg RSA -keysize 4096 -validity 10000
```
Add `ANDROID_KEYSTORE_B64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`,
and `ANDROID_KEY_PASSWORD` to GitHub repository secrets. When absent, CI labels
builds as **debug-signed only**.

### iOS (macOS runner)
Supply `APPLE_CERT_P12_B64`, `APPLE_CERT_PASSWORD`, and
`APPLE_PROVISIONING_PROFILE_B64` for signed ad-hoc / TestFlight / App Store
`.ipa` output. When absent, any `.ipa` is **unsigned (sideload only)** via
AltStore or Sideloadly (note: free Apple IDs expire every 7 days and do not
install like a normal App Store app).
