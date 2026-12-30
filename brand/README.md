# Strevo logo

An original mark drawn for this app: the bottle from the Today screen, with liquid in a wave.

- `app-icon.svg` is the master. `app-icon-small.svg` is the simpler drawing for 40 px and under. Never scale the master down to tray or taskbar size.
- `mark.svg` for dark backgrounds, `mark-on-light.svg` for light ones, `lockup.png` is mark plus name.
- `windows/`: `icon.ico` with every size, PNGs and Store tiles.
- `tray/`: five fill levels for dark and light taskbars. Pick the level at or below today's fill. 100 only for a full day.
- `android/res/`: launcher icons, ready to copy, with adaptive and themed versions.
- `android/play-store-512.png` and `android/play-feature-1024x500.png` for the Play listing.

`tauri icon` overwrites icon folders. If it is run, copy these files back afterwards.

Colours: black #000000, glass #f1e9df, liquid #e6b06a, back wave #b06a28. No gradient, shadow or tilt.
