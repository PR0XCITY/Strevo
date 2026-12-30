# Building Strevo

This is for Windows. To only use Strevo, download it instead.

## Tools
Check what is there first. It only looks and changes nothing.
```powershell
powershell -ExecutionPolicy Bypass -File scripts\check-setup.ps1
```
Install what is missing:
```powershell
winget install OpenJS.NodeJS.LTS
winget install Rustlang.Rustup
winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
winget install Gitleaks.Gitleaks
```
Close and reopen PowerShell after that.

## Before the first commit
```powershell
git config core.hooksPath .githooks
```
The hook refuses keys and personal files. `npm run check` has to pass before every commit.

## Android
1. Install Android Studio. In SDK Manager, SDK Tools, tick Build-Tools, NDK (Side by side), Command-line Tools and Platform-Tools.
2. Tell the build where they are:
```powershell
$v = Get-ChildItem -Name "$env:LOCALAPPDATA\Android\Sdk\ndk" | Select-Object -Last 1
[Environment]::SetEnvironmentVariable("ANDROID_HOME", "$env:LOCALAPPDATA\Android\Sdk", "User")
[Environment]::SetEnvironmentVariable("NDK_HOME", "$env:LOCALAPPDATA\Android\Sdk\ndk\$v", "User")
[Environment]::SetEnvironmentVariable("JAVA_HOME", "C:\Program Files\Android\Android Studio\jbr", "User")
rustup target add aarch64-linux-android x86_64-linux-android
```
3. On the phone, turn on USB debugging in Developer options, then run `npm run tauri android dev`.

A release APK needs your own signing key in `src-tauri/gen/android/key.properties`, with `storeFile`, `password` and `keyAlias`. That file is never committed.
