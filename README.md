# MeoMeo

**English** · [Tiếng Việt](README.vi.md)

A tiny native Windows desktop pixel cat (~1.8 MB) that sits behind a horizontal RGB mechanical keyboard while you work or game — and hops down to roam around your desktop when you step away.

<p align="center">
  <img src="docs/screenshots/desk_idle.png" width="30%" alt="MeoMeo sitting at desk"/>
  <img src="docs/screenshots/desk_typing.png" width="30%" alt="MeoMeo two-paw typing"/>
  <img src="docs/screenshots/desk_music_black.png" width="30%" alt="MeoMeo listening to music"/>
</p>
<p align="center">
  <img src="docs/screenshots/desk_hunting.png" width="23%" alt="MeoMeo hunting mode"/>
  <img src="docs/screenshots/desk_orange.png" width="23%" alt="MeoMeo orange skin"/>
  <img src="docs/screenshots/roam_walk_0.png" width="22%" alt="MeoMeo walking"/>
  <img src="docs/screenshots/roam_sleep.png" width="22%" alt="MeoMeo sleeping"/>
</p>

## Features

- **Two-paw real-time typing & Turbo Flow** — reads hardware scan codes via Windows Raw Input (`RIDEV_INPUTSINK`) so the cat slaps both paws onto the horizontal RGB mechanical keyboard (rotated 180° from the cat's perspective) even inside full-screen games. Maintain sustained high KPM (`100–500`, default `200`) to enter *Turbo Typing* mode with focus eyes, animated sparks, and boosted keyboard RGB speed.
- **Shortcut chord pop-ups** — dynamic floating keycap badges show individual keys and full modifier combos (`ALT+TAB`, `CTRL+SHIFT+S`, `WIN+D`, `WIN+R`, etc.) with key-repeat blocking and stuck-modifier protection.
- **Cursor eye-tracking, Petting & directional hunting** — the cat's pupils smoothly follow your cursor; gently stroke the cat's head to trigger happy `^ ^` eyes, blush, and an optional synthesized soft purr; shake the mouse fast and it leans toward the cursor side with dilated boba eyes.
- **Smart Audio Sync & Beat-Reactive headphones** — after 10s of inactivity (or anytime via the menu toggle), the cat puts on dark RGB-LED headphones and sways with floating music notes. Choose *Audio Sync* mode (*Off*, *Media only* via Windows SMTC + Core Audio, or *Any audio* via Core Audio peak) and *Beat sensitivity* (*Low* / *Normal* / *High*) so head bobs, headphone LEDs, and keyboard RGB pulse to the beat.
- **Living Pet roaming, Window Perching & Laser Pointer** — after `N` minutes of inactivity (default 3 min; configurable 1/3/5/10/Never), the cat jumps off the desk to walk, sit, loaf, groom, and curl up to sleep with floating `Zzz`s. Enable *Window Perching* so the cat hops onto visible window top edges, switch *Roam zone* between *Full screen* or *Along Taskbar*, or launch *Laser Pointer* mode (`Esc` to exit) so the cat chases and pounces on the cursor dot.
- **Enhanced Pomodoro Focus Companion** — 3 built-in presets (`25/5/15`, `50/10/20`, `15/3/10`) plus custom intervals, *Pause / Resume*, *Skip phase*, *Long Break*, auto-repeat, daily focus stats & streak tracking, 4-state HUD bar, and synthesized RAM WAV completion chimes.
- **7 built-in skins, layered accessories (Desk & Roam) & custom TOML palettes** — Classic Black, Orange, White, Grey Tabby, Tuxedo, Siamese, and Calico; equip *Glasses*, *Beanie*, or *Ribbon bow* (rendered in both Desk and Roam modes), place a *Coffee mug* or *Mini plant* on the desk, or create/edit custom `.toml` palettes in `%APPDATA%\MeoMeo\skins\`.
- **Native 4-tab Settings window & privacy controls** — DPI-aware Win32 Settings window (*General*, *Appearance*, *Audio Sync*, *Pomodoro*) with live sliders, *Auto-hide in fullscreen*, *Opacity* (50%–100%), *Show key popups* privacy toggle, *Show typing speed (KPM)* badge, and *Reset desk position*.
- **Click-through & tray controls** — transparent regions pass clicks through; toggle **Full Click-Through** anytime with `Ctrl + Alt + Shift + M` or by launching `MeoMeo` again.
- **Verified self-updater** — checks GitHub Releases, previews release notes, and verifies the SHA-256 checksum before installing.

## Download & Run (Windows x64)

1. Download `MeoMeo-Windows-x64.exe` from the [Latest Release](https://github.com/minhnguyenndtm/meomeo/releases/latest).
2. Double-click to run (single portable file, lives in the system tray).

> **Windows SmartScreen notice:** Because the binary is not commercially code-signed, Windows SmartScreen may show *"Windows protected your PC"*. Click **More info → Run anyway**.
>
> **Antivirus notice:** Because MeoMeo reads global keyboard/mouse hardware events via Raw Input so it can react inside games and other apps, some antivirus scanners may flag it as a false positive.

## Usage

- **Right-click the cat**, click the **system tray icon**, or press `Ctrl + Alt + Shift + M` to open the menu:
  - *Settings...* (4-tab native settings window for General, Appearance, Audio Sync, and Pomodoro)
  - *Send cat roaming* / *Call cat back to desk*
  - *Laser Pointer* (`Esc` to cancel)
  - *Put on headphones now* / *Take off headphones*
  - *Audio Sync* (*Off* / *Media only* / *Any audio*) & *Beat sensitivity* (*Low* / *Normal* / *High*)
  - *Pomodoro* (*25/5/15*, *50/10/20*, *15/3/10*, *Pause / Resume*, *Skip phase*, *Stop*)
  - *Size* (60% – 150%) & *Opacity* (50% – 100%)
  - *Coat (Skin)* (7 built-in + *Custom skins* & *Open skins folder* in `%APPDATA%\MeoMeo\skins\`)
  - *Head accessory* (*Glasses* / *Beanie* / *Ribbon bow*) & *Desk prop* (*Coffee mug* / *Mini plant*)
  - *Language* (Tiếng Việt / English)
  - *Full Click-Through* (`Ctrl + Alt + Shift + M`), *Launch at login*, *Check for updates*
- **Left-drag** the cat on the desk or while roaming to move it anywhere on your monitors.
- To exit **Full Click-Through**, press `Ctrl + Alt + Shift + M`, use the tray icon, or double-click `MeoMeo-Windows-x64.exe` again.

## Privacy

All keyboard and mouse input is processed **strictly in local memory** in real time. No keystrokes or mouse data are ever logged, saved to disk (including in `%APPDATA%\MeoMeo\crash.log` diagnostics), or sent anywhere. *Media only* audio sync reads only Windows SMTC `PlaybackStatus` (never track titles, artists, or app names), and *Window Perching* inspects only visible window geometry via DWM bounds (never window titles or process names). The only network request MeoMeo makes is checking GitHub Releases for updates.

## Build from Source

Requires Rust (`stable` toolchain):

```powershell
cargo build --release -p meomeo-win
```

The compiled executable is written to `target\release\meomeo.exe`.

## Credits & License

- Design ideas and desk geometry reference adapted from [KuroCat](https://github.com/chanke17/KuroCat) (MIT License).
- Desktop roaming behaviour concepts inspired by [Catppuccino](https://github.com/DongH-Chen/Catppuccino) (no code or artwork from Catppuccino is used).
- Pixel art sprite sheets are original to MeoMeo.

Licensed under the [MIT License](LICENSE).
