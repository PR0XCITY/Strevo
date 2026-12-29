# Before phase 1

Unzip this folder to `D:\Projects\Strevo`, open PowerShell there and run the check first. Install only what it says is missing. The Android part can wait until phase 5.

```powershell
cd D:\Projects\Strevo
powershell -ExecutionPolicy Bypass -File scripts\check-setup.ps1
```

## Needed now
```powershell
winget install Gitleaks.Gitleaks
winget install Rustlang.Rustup
winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
rustup default stable-msvc
```
The Build Tools are a few GB. If `rustup` is not found, close and reopen PowerShell. Then run the check again. Every line should say OK, except the Android ones until phase 5.

## Start
```powershell
cd D:\Projects\Strevo
git init
git config core.hooksPath .githooks
git config user.name "Abhyudai Srivastava"
claude
```
Set `user.email` to the address on your GitHub account if it is not set already. Then paste phase 1 from `PROMPTS.md`.

## Needed for phase 5
1. If the check says the Android SDK is missing: `winget install Google.AndroidStudio`. Open it once, then More Actions, SDK Manager, SDK Tools tab. Tick Android SDK Build-Tools, NDK (Side by side), Android SDK Command-line Tools and Android SDK Platform-Tools.
2. Then in PowerShell:
```powershell
$v = Get-ChildItem -Name "$env:LOCALAPPDATA\Android\Sdk\ndk" | Select-Object -Last 1
[Environment]::SetEnvironmentVariable("ANDROID_HOME", "$env:LOCALAPPDATA\Android\Sdk", "User")
[Environment]::SetEnvironmentVariable("NDK_HOME", "$env:LOCALAPPDATA\Android\Sdk\ndk\$v", "User")
[Environment]::SetEnvironmentVariable("JAVA_HOME", "C:\Program Files\Android\Android Studio\jbr", "User")
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
```
This points JAVA_HOME at the Java that comes with Android Studio, in place of your Temurin 21. To leave Temurin as the default, set JAVA_HOME only in the terminal you build from.

3. On the phone: Settings, About phone, Software information, tap Build number seven times, then turn on USB debugging in Developer options.
