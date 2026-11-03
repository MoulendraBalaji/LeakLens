#!/usr/bin/env bash
# Fails if a built APK contains a permission LeakLens must never request.
#
# Usage:
#   tool/assert_apk_permissions.sh [path/to/app-release.apk]
#
# Requires aapt2 from the Android SDK build-tools on PATH, or AAPT2 set to its
# absolute path.
set -euo pipefail

APK="${1:-build/app/outputs/flutter-apk/app-release.apk}"
AAPT2="${AAPT2:-aapt2}"

if [[ ! -f "$APK" ]]; then
  echo "APK not found: $APK" >&2
  exit 1
fi

if ! command -v "$AAPT2" >/dev/null 2>&1; then
  echo "aapt2 not found; set AAPT2 to the SDK build-tools binary" >&2
  exit 1
fi

PERMISSIONS="$("$AAPT2" dump permissions "$APK")"
echo "$PERMISSIONS"

FORBIDDEN=(
  "android.permission.INTERNET"
  "android.permission.ACCESS_NETWORK_STATE"
  "android.permission.RECORD_AUDIO"
  "android.permission.READ_EXTERNAL_STORAGE"
  "android.permission.WRITE_EXTERNAL_STORAGE"
)

FAILED=0
for permission in "${FORBIDDEN[@]}"; do
  if grep -q "$permission" <<<"$PERMISSIONS"; then
    echo "FORBIDDEN PERMISSION: $permission" >&2
    FAILED=1
  fi
done

if [[ "$FAILED" -ne 0 ]]; then
  exit 1
fi

echo "OK: no forbidden permissions in $APK"
