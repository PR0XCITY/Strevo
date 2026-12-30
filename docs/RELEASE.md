# Release and publishing

Strevo ships as a real app: a Windows installer people download, and an Android app. Free stores come later, but the choices below are fixed from phase 1, because they cannot change after the first release.

Store rules change. Before each step, open the official page and follow that if it differs from this file.

## Fixed from day one
| what | value |
|---|---|
| App identifier, Windows and Android | `io.github.pr0xcity.strevo` |
| Product name | Strevo |
| Publisher | Abhyudai Srivastava |
| Version | semver, one number for both apps, Android version code goes up every build |
| User data folder | from the identifier, never next to the program |

- The Android identifier and signing key are permanent. Losing the key means no more updates outside Play. Keep two backups outside the repo.
- Updating never touches user data. Uninstalling asks before deleting it.
- The app works for a stranger with no setup file. Nothing assumes the owner's profile.

## Stage 1. Download from GitHub, version 1.0
- Windows: NSIS installer, per user, no admin rights, Start menu entry, silent mode `/S`, clean uninstall that also removes the start-up entry. File name `Strevo-1.0.0-windows-x64.exe`.
- Android: signed APK, `Strevo-1.0.0-android.apk`.
- SHA-256 file next to both, changelog in the release text.
- A tagged version builds everything in GitHub Actions as a draft release. The owner publishes it by hand. Signing keys live in GitHub secrets, used only by the release job.
- The Windows installer has no paid certificate, so SmartScreen warns. The download page says so and shows the SHA-256.
- One static download page on GitHub Pages: logo, one line, screenshots, two buttons, privacy policy. No tracking.

## Updates
- Settings shows the version and a Check for updates button. Nothing is checked unless it is pressed, or the user turns on a weekly check.
- Tauri updater with its own signing key. The app refuses an update that fails the signature.
- Store builds have no updater. The store does it.
- The address is `releases/latest/download/latest.json` of this repository. The signature carries the version, so an old build cannot be passed off as a new one.
- The public key is in `src-tauri/tauri.conf.json`. The private key and its password are outside the repo, next to the Android key. Losing it means installed apps can never update themselves again. Keep two backups.

## Making a release
1. Raise the version in `package.json`, `Cargo.toml` (workspace and path dependencies) and write the part in `CHANGELOG.md`. `node scripts/release.mjs check` compares them.
2. In GitHub, once: Settings, Environments, make `release` and allow only tags `v*`. Add the secrets `TAURI_SIGNING_PRIVATE_KEY` (the text of `strevo-updater.key`), `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, `ANDROID_KEYSTORE` (the `.jks` file as base64), `ANDROID_KEYSTORE_PASSWORD` and `ANDROID_KEY_ALIAS`. The variable `STREVO_COUNTER` is optional, see `counter/README.md`.
3. Push the tag. `release.yml` checks, builds both apps and makes a draft with the installer, the APK, `SHA256SUMS.txt` and `latest.json`.
4. Download from the draft, install, look, then publish it by hand.
5. Run the workflow Download page. It fills the version and the SHA-256 into `site/` and publishes it. In GitHub Settings, Pages, the source has to be GitHub Actions.

By hand on this PC: `npx tauri build --config src-tauri/tauri.release.conf.json` with the two signing variables set, `npx tauri android build --target aarch64 --apk`, then `node scripts/release.mjs collect <folder with both> out`.

## Stage 2. Microsoft Store
- Submit an MSIX package. The Store signs it for free. An EXE submission would need a paid certificate.
- Tauri makes EXE and MSI, not MSIX, so package the built app as MSIX with Microsoft's own tools as a separate release job. Test it as its own product.
- What differs inside MSIX: start with Windows must use the package's startup task and not the registry, some file paths are redirected, `strevo-mcp.exe` is a second program of the main package, so the installer carries it next to the app and closes it before an update. In the MSIX it needs an app execution alias to be started by Claude Desktop. Put these behind one small platform module.
- Needs: developer account, reserved name, screenshots, age rating, privacy policy link.

## Stage 3. Google Play
- Build an AAB, not an APK, with Play App Signing and the current required target API level.
- New personal accounts need a closed test with at least 12 testers for 14 days in a row before going public. Ask 15 to 18 people, so one leaving does not reset it.
- Needs: privacy policy link, data safety form (see the store privacy answers below), reason for each permission, content rating, the images in `brand/android`.
- Android is also starting to require verified developers for apps installed outside Play, country by country from 2027. Register the identifier and key before sharing the APK widely. Installing over USB from Android Studio tools is not affected.

## Before any public release
- Search the name Strevo in both stores and in trademark databases. A business app called Strev already exists in the same category. If the name changes, change it before stage 2. The identifier can stay.
- LeetCode, Claude and other names appear only as plain text describing a connection, with no logos and a line saying Strevo is not affiliated with them.
- Third-party licences page inside the app, generated from the lock files.
- Privacy policy in `site/privacy.html`: what is stored, where, what can leave the device (LeetCode, the update check, the weekly count), how to delete everything.
- Store privacy answers: without a counter address, nothing collected and nothing shared. With one: app activity and app info, optional, not linked to a person, used for analytics only, sent encrypted.
- A crash never sends anything. A Copy details button lets the user paste the log themselves.
