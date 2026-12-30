# Security

Personal data on personal devices. The realistic risks are other people on the same Wi-Fi, a hostile file or message, a bad dependency, and losing the data.

## Threat model (STRIDE)
| threat | example | control |
|---|---|---|
| Spoofing | a stranger's phone tries to sync | key from QR, code confirmed on the PC, revoke per device |
| Tampering | changed or replayed sync traffic | Noise channel, fresh handshake, idempotent changes |
| Tampering | hostile inbox file, profile or class pack | size limit, strict schema, plain text rendering, all or nothing import |
| Information disclosure | personal data in a shared class pack | built from an allow list of fields, shown in full before saving, extra fields refused on import |
| Repudiation | which device changed this | device id and clock on every change |
| Information disclosure | hotel or college Wi-Fi watcher | encrypted sync, silent discovery, listener only when paired |
| Information disclosure | logs or exports | no task text or keys in logs, export only on request to a chosen file |
| Information disclosure | body weight seen by others | never in logs, notifications, error text or the tray panel, tested in core. It leaves the devices only in an export, or when Claude asks while its switch is on |
| Information disclosure | personal data in the repo | personal/ ignored, pre-commit guard, history check in phase 7 |
| Denial of service | flood on the sync port | frame, round and rate limits, timeouts |
| Tampering | fake update or installer | signed updater, SHA-256 published, keys only in the release job |
| Elevation | text runs as code in the webview | strict CSP, no remote origin, no raw HTML, minimal Tauri capabilities |
| Elevation | Claude or a file changes the plan | proposals only, core enforces it, not the UI |

Accepted: someone logged in as the user on the PC can read the database. Strevo does not encrypt its database. The README says so and suggests disk encryption.

## Required settings
- CSP: `default-src 'self'`; no `unsafe-eval`, no remote sources. Use `'unsafe-inline'` for styles only if there is no other way, and note it in STATUS.md.
- Tauri capabilities per window. The tray panel gets only the commands it uses. Names in a Windows notification are added as text nodes, and only four fixed words are accepted back from a click. No shell plugin. The webview opens a link only by the id of a find, core checks again that it is a plain https address. File access only through the system file picker, and the chosen inbox folder.
- Every command validates its input in Rust. Every query uses parameters.
- Android: `allowBackup=false`, no cleartext web traffic, no exported components except the launcher, only the permissions in use (network, camera at pairing, notifications).
- Errors show a short sentence. Details go to a rotating local log, 5 files of 1 MB.
- Lock files committed. `cargo audit` or `cargo deny`, and `npm audit`, in CI.

## CI
On every push and pull request: `npm run check`, Windows build, Android build, Semgrep, Trivy, gitleaks. Dependabot weekly for cargo, npm and actions. Actions pinned by commit hash, token read only.

## Before 1.0
- Every row above has a test or a written manual check.
- Database upgrade tested from the first released version.
- Fresh install with no profile shows nothing personal.
- Installer and APK are not signed by a paid certificate, so Windows will warn on first run. Say so in the README and on the download page.
