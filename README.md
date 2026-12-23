# MeoMeo

**English** · [Tiếng Việt](README.vi.md)

A tiny native Windows desktop pixel cat (~2.1 MB) that sits behind a horizontal RGB mechanical keyboard while you work or game — and hops down to roam around your desktop when you step away.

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
<p align="center">
  <img src="docs/screenshots/desk_theme_pastel.png" width="23%" alt="MeoMeo pastel keyboard theme"/>
  <img src="docs/screenshots/desk_flipped.png" width="23%" alt="MeoMeo flipped desk"/>
  <img src="docs/screenshots/desk_crown.png" width="23%" alt="MeoMeo mini crown and desk lamp"/>
  <img src="docs/screenshots/desk_nudge.png" width="23%" alt="MeoMeo gentle hydration nudge"/>
</p>
<p align="center">
  <img src="docs/screenshots/settings_general.png" width="48%" alt="MeoMeo Neo-Brutalist 3-column Settings window — General tab"/>
  <img src="docs/screenshots/settings_pomodoro.png" width="48%" alt="MeoMeo Neo-Brutalist 3-column Settings window — Pomodoro 7-day chart"/>
</p>

## Features

- **Two-paw real-time typing, Sprite Atlas v2 & Turbo Flow** — reads hardware scan codes via Windows Raw Input (`RIDEV_INPUTSINK`) with crisp Sprite Atlas v2 (`150×120` Desk sprites featuring intermediate `Mid` paw swings and `HalfBlink` eye transitions, plus 24-frame `84×96` Roam animations) so the cat slaps both paws onto the horizontal RGB mechanical keyboard (rotated 180° from the cat's perspective) even inside full-screen games. Maintain sustained high KPM (`100–500`, default `200`) to enter *Turbo Typing* mode with focus eyes, animated sparks, and boosted keyboard RGB speed.
- **Shortcut chord pop-ups** — dynamic floating keycap badges show individual keys and full modifier combos (`ALT+TAB`, `CTRL+SHIFT+S`, `WIN+D`, `WIN+R`, etc.) with key-repeat blocking and stuck-modifier protection.
- **Cursor eye-tracking, Petting & directional hunting** — the cat's pupils smoothly follow your cursor; gently stroke the cat's head to trigger happy `^ ^` eyes, blush, and an optional synthesized soft purr; shake the mouse fast and it leans toward the cursor side with dilated boba eyes.
- **Smart Audio Sync & Beat-Reactive headphones** — after 10s of inactivity (or anytime via the menu toggle), the cat puts on dark RGB-LED headphones and sways with floating music notes. Choose *Audio Sync* mode (*Off*, *Media only* via Windows SMTC + Core Audio, or *Any audio* via Core Audio peak) and *Beat sensitivity* (*Low* / *Normal* / *High*) so head bobs, headphone LEDs, and keyboard RGB pulse to the beat.
- **Living Pet roaming, Window Perching & Laser Pointer** — after `N` minutes of inactivity (default 3 min; configurable 1/3/5/10/Never), the cat jumps off the desk to walk, sit, loaf, groom, and curl up to sleep with floating `Zzz`s. Enable *Window Perching* so the cat hops onto visible window top edges, switch *Roam zone* between *Full screen* or *Along Taskbar*, or launch *Laser Pointer* mode (`Esc` to exit) so the cat chases and pounces on the cursor dot.
- **Enhanced Pomodoro Focus Companion** — 3 built-in presets (`25/5/15`, `50/10/20`, `15/3/10`) plus custom intervals, *Start / Pause / Resume / Skip / Stop* controls in both the tray menu and Settings window, *Long Break*, auto-repeat, daily focus stats & streak tracking, a 7-day history bar chart, 4-state HUD bar, and synthesized RAM WAV completion chimes.
- **Daily Rhythm & Gentle Nudge** — adapts to your local time of day (morning stretch between `05:00–10:59`, late-night yawn and faster dozing between `23:00–04:59`) and shows a calm hydration/break nudge (`WaterDrop` bubble + soft cyan keyboard rim glow, prioritized even while listening to music) after sustained typing when Pomodoro is off.
- **Setup & Desk Master: Themes, RGB Modes, Custom Palettes & Frame Packs** — 7 built-in skins, 4 keyboard themes (*Dark*, *Retro Beige*, *Pastel*, *Mono*), 5 RGB LED modes (*Off*, *Rainbow Wave*, *Breathing*, *Reactive Flash*, *Static*), *Flip Desk horizontally (180°)*, head accessories (*Glasses*, *Beanie*, *Ribbon bow*, *Mini crown* in both Desk and Roam), desk props (*Coffee mug*, *Mini plant*, *Desk lamp*, *Pixel cactus*), built-in 7-color custom `.toml` palette editor in `skins\`, and **Custom Frame Packs** (`5×3` / smooth `5×4` Desk + `6×4` Roam sheets) with HiDPI `2×`/`4×` source preservation, ghost-alpha cleanup, structured VI/EN PNG import diagnostics, atomic Rename/Duplicate, and an optional post-processing CLI (`scripts/process_frame_pack.py`).
- **Neo-Brutalist 3-column Settings, Global Hotkeys & Portable Mode** — Per-Monitor DPIv2 native Win32 Settings window with dynamic DPI clamping (`WM_DPICHANGED`), 5 tabs (*General*, *Appearance* with *Skin & Look* / *Frame Packs* sub-tabs, *Audio Sync*, *Pomodoro*, *Hotkeys*), and a Live *Cat Spec Sheet* preview pane with interactive *Live Pose Preview* switcher; includes direct *Check for updates* & Pomodoro controls, 4 customizable global hotkeys with conflict warning & rollback, multi-monitor display topology position memory (`WM_DISPLAYCHANGE`), Windows Battery Saver adaptive throttling, *Auto-hide in fullscreen*, *Opacity* (40%–100%), *Show key popups* privacy toggle, *Show typing speed (KPM)* badge, *Mute all sounds*, and Portable Mode (`--portable` or `meomeo.portable`).
- **Click-through, Atomic Config & Verified Self-Updater** — transparent regions pass clicks through; toggle **Full Click-Through** anytime with `Ctrl + Alt + Shift + M` or by launching `MeoMeo` again. Config saves use atomic writes with `config.toml.bak` auto-recovery, and the self-updater checks GitHub Releases (delayed 15s on startup, or manually from the tray / Settings) with SHA-256 verification.

## Download & Run (Windows x64)

1. Download `MeoMeo-Windows-x64.exe` (single executable) or `MeoMeo-Windows-x64-Portable.zip` (pre-configured with `meomeo.portable`) from the [Latest Release](https://github.com/minhnguyenndtm/meomeo/releases/latest).
2. Double-click to run (lives in the system tray). Scoop and Winget manifest templates are also provided in `packaging/`.

> **Windows SmartScreen notice:** Because the binary is not commercially code-signed, Windows SmartScreen may show *"Windows protected your PC"*. Click **More info → Run anyway**.
>
> **Antivirus notice:** Because MeoMeo reads global keyboard/mouse hardware events via Raw Input so it can react inside games and other apps, some antivirus scanners may flag it as a false positive.

## Usage

- **Right-click the cat**, click the **system tray icon**, or press `Ctrl + Alt + Shift + M` to toggle Full Click-Through and open the menu:
  - *Send cat roaming* / *Call cat back to desk*
  - *Put on headphones now* / *Take off headphones*
  - *Laser Pointer* (`Esc` to cancel)
  - *Audio Sync* (*Off* / *Media only* / *Any audio*, *Beat Reactive Visuals*, *Beat sensitivity* *Low* / *Normal* / *High*)
  - *Pomodoro* (*Start / Pause / Resume*, *Skip phase*, *Stop*, presets `25/5/15`, `50/10/20`, `15/3/10`, *Auto-repeat*, *Phase chime*)
  - *Settings...* (Neo-Brutalist 3-column native settings window with *Cat Spec Sheet* live preview & pose switcher: *General* — Language, Scale `60%–150%`, Opacity `40%–100%`, Idle & Roam zone, Window Perching, Petting, Daily Rhythm, Gentle Nudge, *Check for updates*; *Appearance* — *Skin & Look* [Skins, 7-color Custom Palette editor, Head accessories, Desk props, Keyboard themes, RGB LED modes, Flip Desk, Turbo Typing] and *Frame Packs* [import/manage `5×3`/`5×4` Desk & `6×4` Roam sheets, Rename/Duplicate, prompt spec]; *Audio Sync* & *Mute all sounds*; *Pomodoro* presets/custom intervals, *Start/Pause/Skip/Stop* buttons & 7-day chart; *Hotkeys* with conflict rollback)
  - *Coat (Skin)* (7 built-in + *Custom skins* & *Open skins folder* in `%APPDATA%\MeoMeo\skins\` or `skins\` in Portable mode)
  - *Head accessory* (*None* / *Glasses* / *Beanie* / *Ribbon bow* / *Mini crown*)
  - *Reset desk position*, *Mute all sounds*, *Full Click-Through* (`Ctrl + Alt + Shift + M`), *Check for updates*, *Quit*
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
