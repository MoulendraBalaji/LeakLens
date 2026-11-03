# Fails if a built APK contains a permission LeakLens must never request.
#
# Usage:
#   .\tool\assert_apk_permissions.ps1 -Apk build\app\outputs\flutter-apk\app-release.apk
param(
    [string]$Apk = "build\app\outputs\flutter-apk\app-release.apk",
    [string]$Aapt2 = ""
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path $Apk)) {
    Write-Error "APK not found: $Apk"
}

if ([string]::IsNullOrWhiteSpace($Aapt2)) {
    $candidate = Get-ChildItem "$env:LOCALAPPDATA\Android\Sdk\build-tools" -Directory |
        Sort-Object Name -Descending |
        ForEach-Object { Join-Path $_.FullName "aapt2.exe" } |
        Where-Object { Test-Path $_ } |
        Select-Object -First 1
    if (-not $candidate) {
        Write-Error "aapt2 not found; pass -Aapt2 with its absolute path"
    }
    $Aapt2 = $candidate
}

$permissions = & $Aapt2 dump permissions $Apk
$permissions | Write-Output

$forbidden = @(
    "android.permission.INTERNET",
    "android.permission.ACCESS_NETWORK_STATE",
    "android.permission.RECORD_AUDIO",
    "android.permission.READ_EXTERNAL_STORAGE",
    "android.permission.WRITE_EXTERNAL_STORAGE"
)

$failed = $false
foreach ($permission in $forbidden) {
    if ($permissions -match [regex]::Escape($permission)) {
        Write-Error "FORBIDDEN PERMISSION: $permission"
        $failed = $true
    }
}

if ($failed) {
    exit 1
}

Write-Output "OK: no forbidden permissions in $Apk"
