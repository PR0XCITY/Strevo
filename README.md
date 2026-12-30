<p align="center"><img src="brand/mark.svg" width="72" alt=""></p>

<h1 align="center">Strevo</h1>

<p align="center">Do the work, fill the bottle, open the reward.<br>A calm planner for Windows and Android that keeps everything on your devices.</p>

<p align="center"><b><a href="https://github.com/PR0XCITY/Strevo/releases/latest">Download for Windows or Android</a></b><br>Free. No account, no ads, no tracking.</p>

![Today: four task bottles on a wooden shelf and three reward bottles below](site/img/today.webp)

Each task for today is a small bottle. Finishing it pours into a reward you picked yourself. A full day opens something small, five full days something better, and twenty in a month the big one.

| Shelf | Workout |
|---|---|
| ![Shelf](site/img/shelf.webp) | ![Workout](site/img/workout.webp) |

<p align="center"><img src="site/img/phone-today.webp" width="230" alt="Today on a phone"> <img src="site/img/phone-shelf.webp" width="230" alt="Shelf on a phone"></p>

<p align="center"><sub>All pictures show made up data.</sub></p>

## What it does
- **Plans deadlines.** It spreads the work over your free days, and says plainly when it does not fit.
- **Knows your week.** Import a class timetable with holidays and exams, or just mark days Busy, Free or Light.
- **Keeps you going.** A focus timer, a quiet nudge on Windows, one reminder a day on Android, and a look back on Sunday.
- **Tracks workouts.** A plan for the week, your weight and a gym log.
- **Helps you eat enough.** Log meals in one tap, with suggestions from your own foods and targets. Off until you want it, and no calorie policing.
- **Syncs PC and phone** straight over your own network, encrypted. Each also works alone.
- **Connects if you want.** LeetCode, Claude and an inbox folder are all off until you turn them on.

## Install
Get the files from the [newest release](https://github.com/PR0XCITY/Strevo/releases/latest).

| | Windows | Android |
|---|---|---|
| File | `Strevo-<version>-windows-x64.exe` | `Strevo-<version>-android.apk` |
| Needs | Windows 10 or 11, 64-bit | Android 7 or newer, 64-bit ARM |
| Size | 6 MB | 14 MB |

### Windows
1. Download the `.exe` and open it.
2. Windows will say it does not know the app, because the installer has no paid certificate. Choose **More info**, then **Run anyway**.
3. It installs for you only and needs no administrator. Closing the window keeps Strevo in the tray. Quit is in the tray menu.

### Android
1. Download the `.apk` on your phone and open it.
2. Android asks you to allow installs from your browser. Allow it, then install.

### Use both together
1. Put the PC and the phone on the same network. The phone's hotspot works too.
2. On the PC open **Settings** and choose **Add a phone**. If Windows asks whether Strevo may use the network, say yes.
3. On the phone open **More**, **Settings**, **Connect**, and point the camera at the code.
4. Check that both show the same number, then confirm on the PC.

### Check the file
`SHA256SUMS.txt` in the release lists the right values. In PowerShell:
```powershell
Get-FileHash .\Strevo-*-windows-x64.exe
```

### Update or remove
- **Windows:** Settings, Check for updates. Strevo refuses an update without its own signature. Remove it in Windows Settings, Apps.
- **Android:** install the newer APK over the old one. Removing the app also removes its data, so export first.

## Your data
Everything stays on your devices. Strevo goes online only for what you switch on or ask for: LeetCode, an update check, and sync between your own devices. Settings has an export to one file, daily backups and Delete everything.

**The database is not encrypted.** Someone logged in as you can read it. Turn on disk encryption, like BitLocker or Device encryption, if that matters to you.

## How it is built
```mermaid
flowchart LR
  subgraph PC
    W[React webview] -->|Tauri commands| S[src-tauri<br>tray, nudges, updates]
    S --> C[crates/core<br>planner, storage, merge]
    M[crates/mcp<br>reads and suggests] --> C
    C --> D[(SQLite)]
  end
  subgraph Phone
    P[Same app] --> E[(SQLite)]
  end
  S <-->|encrypted, own network| P
  A[Claude app] -->|only if switched on| M
```
The planner exists once, in Rust. The windows, the nudges, the phone and Claude all ask the same code, and the webview never sees the database. [docs/SPEC.md](docs/SPEC.md) has the rules, [docs/SECURITY.md](docs/SECURITY.md) the threat model.

## Build it yourself
[SETUP.md](SETUP.md) lists the tools. Then:
```powershell
git clone https://github.com/PR0XCITY/Strevo
cd Strevo
npm ci
npm run tauri dev
```
`npm run check` runs every test. `npm run tauri build` makes the Windows installer, and `npx tauri android build --target aarch64 --apk` the APK, which needs your own signing key.

## Measured
Version 1.0.0 on a Ryzen AI 9 465 laptop with 32 GB and Windows 11, 30 December 2026.

| | |
|---|---|
| Start to first content | 0.4 s (the very first start shows its window after 1.4 s) |
| Memory in the tray, after starting with Windows | 4 MB |
| Memory with the window open | 200 MB, nearly all of it the Windows web view |
| Processor when idle | 0% in the tray, 0.25% of one core with the window open |
| Installer | 6.0 MB for Windows, 14 MB for Android |
| Planning a whole year | 1.7 ms |

After the window was opened once, the web view stays loaded and memory stays near 200 MB until Strevo is quit.

## Counting users
Off by default, and version 1.0.0 is built without it.
Where it is built in, Strevo asks once after 7 days of use. After a Yes it sends five facts once a week: version, system, week installed, days used that week, and which of four features are used.
Never your tasks, names or an id. Settings shows the exact message, and the server in [counter/](counter/) keeps only weekly totals.

## Licence
[MIT](LICENSE). The parts it is built from are listed in the app under Settings, Licences.

Strevo is not affiliated with LeetCode or Anthropic.
