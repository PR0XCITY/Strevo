# Phone and PC sync

Both devices hold everything and work alone. When both are awake on the same network they exchange what the other has not seen. Nothing goes through a server.

## Finding each other
- College Wi-Fi often blocks devices from seeing each other. The normal case for this user is the laptop on the phone's hotspot. Support both.
- The phone looks for the PC: last known address first, then a UDP broadcast on each active interface that the PC answers directly. The probe carries a random value and a keyed hash, so outsiders learn nothing. If both fail, let the user type an address in Settings.
- The PC listens on one TCP port, only while a phone is paired or pairing. Windows Firewall rule for private networks, added by the installer or with a clear prompt.
- The phone syncs on open, on resume, after a log, and every 30 seconds while open. No constant background service.
- Newer Android versions ask permission for local network access. Check the rule for the target API level, ask only when pairing, and explain why in one sentence.

## Pairing
1. PC, Settings, Add phone: shows a QR for 2 minutes with device id, addresses, port and a random 32 byte key.
2. Phone scans it with the camera. The camera is asked for only here.
3. Both derive the session from that key. Both show the same 6 digit code, the user confirms on the PC.
4. Each device has its own key. Remove a device in Settings and its key is gone at once.

Keys: Windows Credential Manager on the PC, Android Keystore on the phone. Never in SQLite, logs or exports.

## Channel
Noise protocol through a maintained crate, pattern `NNpsk0` with X25519, ChaCha20-Poly1305 and BLAKE2s, new handshake per connection. Do not design any cryptography. Frames are length prefixed, at most 64 KB, a sync round at most 8 MB, 10 second timeouts, 5 failed handshakes per minute per address and then ignore it for 10 minutes.

Messages, all versioned and schema checked: `hello(version, device, clock)`, `changes(list)`, `ack(clock)`, `bye`. Different major version: stop and say which app needs an update.

## Merge
- Every write adds a row to `change` with a hybrid logical clock: wall time, counter, device id. Apply changes in one transaction. Applying the same change twice does nothing.
- Default: for each row the newest clock wins. Ties go to the higher device id. Deletes are rows too, kept 90 days.
- `log`: **done stays done.** Each log change also stores the clock of the value it replaced. A lower value wins only if it was made after seeing the higher one, meaning a real undo. Otherwise the higher value wins.
- `deadline.minutes_done` is the sum of its logs, never a synced number.
- `reward_claim`: first claim wins, so a reward opens once.
- A clock more than 10 minutes ahead of local time is refused, with a line telling the user to check the date on that device.

## What the user sees
`Synced with your PC`, `2 logs waiting for your PC`, or `Connect to the same network to sync`. No popups.

## Tests
Property tests: random changes on two devices, delivered in random order, duplicated and cut off half way, always end equal. Then real devices: log offline, wake the PC, count goes to zero.
