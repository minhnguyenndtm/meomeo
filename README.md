# MeoMeo

**English** · [Tiếng Việt](README.vi.md)

A tiny native Windows desktop pixel cat (~1.6 MB) that sits behind a horizontal RGB mechanical keyboard while you work or game — and hops down to roam around your desktop when you step away.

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

- **Two-paw real-time typing** — reads hardware scan codes via Windows Raw Input (`RIDEV_INPUTSINK`) so the cat slaps both paws onto the horizontal RGB mechanical keyboard even inside full-screen games.
- **Shortcut chord pop-ups** — dynamic floating keycap badges show individual keys and full modifier combos (`ALT+TAB`, `CTRL+SHIFT+S`, `WIN+D`, `WIN+R`, etc.) with key-repeat blocking and stuck-modifier protection.
- **Cursor eye-tracking & directional hunting** — the cat's pupils smoothly follow your cursor; shake the mouse fast and it leans toward the cursor side with dilated boba eyes.
- **Headphones & music mode** — after 10s of inactivity (or anytime via the menu toggle), the cat puts on dark RGB-LED headphones, sways to ~110 BPM with floating music notes, and returns immediately when you type, click, or hunt. Configure *Desk idle behavior* between *Listen to music, then doze*, *Music only*, or *Doze only*.
- **Automatic desktop roaming** — after `N` minutes of inactivity (default 3 min; configurable 1/3/5/10/Never), the cat jumps off the desk to walk, sit, loaf, groom, and curl up to sleep with floating `Zzz`s. Click the roaming cat for a heart bubble or drag it around.
- **Quick return** — press any key or click the mouse to call the cat sprinting back to its keyboard (plain mouse movement won't interrupt its nap).
- **4 skins & bilingual UI** — Classic Black, Orange, White, and Grey Tabby; Vietnamese & English UI (`Tiếng Việt` / `English`).
- **Click-through & tray controls** — transparent regions pass clicks through; toggle **Full Click-Through** anytime with `Ctrl + Alt + Shift + M` or by launching `MeoMeo` again.
- **Verified self-updater** — checks GitHub Releases and verifies the SHA-256 checksum before installing.

## Download & Run (Windows x64)

1. Download `MeoMeo-Windows-x64.exe` from the [Latest Release](https://github.com/minhnguyenndtm/meomeo/releases/latest).
2. Double-click to run (single portable file, lives in the system tray).

> **Windows SmartScreen notice:** Because the binary is not commercially code-signed, Windows SmartScreen may show *"Windows protected your PC"*. Click **More info → Run anyway**.
>
> **Antivirus notice:** Because MeoMeo reads global keyboard/mouse hardware events via Raw Input so it can react inside games and other apps, some antivirus scanners may flag it as a false positive.

## Usage

- **Right-click the cat**, click the **system tray icon**, or press `Ctrl + Alt + Shift + M` to open the menu:
  - *Send cat roaming* / *Call cat back to desk*
  - *Put on headphones now* / *Take off headphones*
  - *Size* (60% – 150%)
  - *Idle before roaming* (1 / 3 / 5 / 10 min / Never)
  - *Desk idle behavior* (*Listen to music, then doze* / *Music only* / *Doze only*)
  - *Coat (Skin)* (Black, Orange, White, Grey)
  - *Language* (Tiếng Việt / English)
  - *Full Click-Through* (`Ctrl + Alt + Shift + M`)
  - *Launch at login*
  - *Check for updates*
- **Left-drag** the cat on the desk or while roaming to move it anywhere on your monitors.
- To exit **Full Click-Through**, press `Ctrl + Alt + Shift + M`, use the tray icon, or double-click `MeoMeo-Windows-x64.exe` again.

## Privacy

All keyboard and mouse input is processed **strictly in local memory** in real time. No keystrokes or mouse data are ever logged, saved to disk (including in `%APPDATA%\MeoMeo\crash.log` diagnostics), or sent anywhere. The only network request MeoMeo makes is checking GitHub Releases for updates.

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
