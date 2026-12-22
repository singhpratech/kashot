<div align="center">

<img src="docs/assets/kashot-256.png" width="140" height="140" alt="KAShot" />

# KAShot

### The lightweight screenshot tool every platform deserves.

**Drag a region. Annotate. Save, copy, pin, record. Stop screenshotting — start kashoting.**

[**kashot.org**](https://kashot.org)
&nbsp;·&nbsp; [Download](https://kashot.org/#download)
&nbsp;·&nbsp; [Roadmap](PLAN.md)
&nbsp;·&nbsp; [Architecture](ARCHITECTURE.md)

[![License](https://img.shields.io/badge/license-Apache--2.0-22c55e.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS-0ea5e9)
![Binary](https://img.shields.io/badge/binary-4--10MB%20stripped-eab308)
![No telemetry](https://img.shields.io/badge/telemetry-none-ec4899)
[![Build](https://github.com/singhpratech/kashot/actions/workflows/build-rust.yml/badge.svg)](https://github.com/singhpratech/kashot/actions)

</div>

---

## What is KAShot

A tray-resident screenshot + screen-recording tool that ships **the same binary discipline** to Windows, Linux, and macOS. No Electron, no Wine, no bundled browser, no accounts, no telemetry. Hit your hotkey → drag → annotate → save / copy / pin / record → done.

<div align="center">

| Capture | Annotate | Save / Share |
|:---:|:---:|:---:|
| 🎯 Pixel-accurate region select with 7× live magnifier | ✏️ 9 tools, 4 palettes, 16 swatches each | 💾 PNG · JPG · BMP · clipboard · pin-to-screen |
| 🖥️ Spans every monitor, single virtual desktop | ⌨️ Single-key shortcuts for every tool | 🎬 Screen recording → MP4 with mic + system audio |
| ⏱️ Capture-in-3s / 5s / 10s with tray countdown | 🔢 Numbered steps, blur / pixelate, free-text | 🔄 Convert image · MP4 → MOV/WEBM/MKV/GIF |

</div>

---

## The story

Three machines. Three different screenshot tools. Three different sets of habits.

On **Windows**, Snipping Tool is fine but its annotation story is "scribble in MS Paint." Greenshot feels frozen in 2014. ShareX has a thousand options I'd never use. On **Linux**, every native option — Flameshot, Shutter, ksnip, GNOME Screenshot — is either heavyweight, opinionated, or missing the basics. On **macOS**, the built-in capture is genuinely good, but nothing else matches it on the other two operating systems I use every day.

I wanted **one** screenshot tool. Same hotkey, same overlay, same shortcuts, same JSON settings — on every machine I touch.

So I started building. The first cut was a Windows-only C# / WinForms app. Once the workflow felt right I ported it to **Rust** so Linux and macOS could have the same thing natively. No Electron. No Wine. No bundled browser. No accounts. No telemetry.

That's KAShot. Lightweight. One workflow. Everywhere.

— [PrateekSingh](https://github.com/singhpratech)

---

## Install

<table>
<tr>
<th width="33%" align="center">

<img src="docs/assets/kashot-64.png" width="40" alt="Win"/><br>**Windows**

</th>
<th width="33%" align="center">

<img src="docs/assets/kashot-64.png" width="40" alt="Linux"/><br>**Linux**

</th>
<th width="33%" align="center">

<img src="docs/assets/kashot-64.png" width="40" alt="macOS"/><br>**macOS**

</th>
</tr>
<tr>
<td valign="top">

[**Download .msi**](https://github.com/singhpratech/kashot/releases/latest/download/Kashot.msi) &nbsp;·&nbsp;
[portable .zip](https://github.com/singhpratech/kashot/releases/latest/download/kashot-windows-x86_64.zip)

MSI installs + self-updates in-app. The .zip is the same binary, no install. Same Rust binary that ships on Linux and macOS.

```powershell
# one-liner
iwr -useb https://kashot.org/install.ps1 | iex
```

```powershell
# scoop — manifest ships in-repo today
scoop install https://raw.githubusercontent.com/singhpratech/kashot/main/dist/scoop/kashot.json
# chocolatey (queued)
choco install kashot
```

</td>
<td valign="top">

```bash
curl -fsSL https://kashot.org/install.sh | sh
```

One-liner auto-detects **x86_64** and **arm64**, downloads the matching tarball, drops the binary in `~/.local/bin`. Or fetch the tarball directly:

```bash
# x86_64
curl -L https://github.com/singhpratech/kashot/releases/latest/download/kashot-linux-x86_64.tar.gz | tar -xz
# arm64 (Raspberry Pi 4/5, Ampere, Graviton, Asahi)
curl -L https://github.com/singhpratech/kashot/releases/latest/download/kashot-linux-arm64.tar.gz | tar -xz
./kashot/kashot
```

```bash
# Flatpak (official self-hosted repo)
flatpak remote-add --if-not-exists kashot https://repo.kashot.org/kashot.flatpakrepo
flatpak install kashot org.kashot.Kashot

# AppImage — single file, no install
curl -fLO https://github.com/singhpratech/kashot/releases/latest/download/kashot-x86_64.AppImage
chmod +x kashot-x86_64.AppImage && ./kashot-x86_64.AppImage

sudo snap install kashot          # Snap
yay -S kashot                     # AUR (coming soon)
```

</td>
<td valign="top">

[**Apple Silicon .dmg**](https://github.com/singhpratech/kashot/releases/latest/download/Kashot-macos-arm64.dmg) &nbsp;·&nbsp;
[Intel .dmg](https://github.com/singhpratech/kashot/releases/latest/download/Kashot-macos-x64.dmg)

Drag to Applications. Unsigned today, so macOS blocks the first launch: open
Kashot once, dismiss the warning, then go to **System Settings → Privacy &
Security** and click **Open Anyway**. (Right-click → Open no longer bypasses
Gatekeeper as of macOS 15.)

```bash
# terminal alternative to the Open Anyway button
xattr -dr com.apple.quarantine /Applications/Kashot.app

# coming soon
brew install --cask kashot
```

</td>
</tr>
</table>

---

## What you get out of the box

<div align="center">

|  | Feature |
|:---:|:---|
| 🎯 | **Pixel-accurate region select** — 7× live magnifier, drag any edge or corner to resize |
| ⚡ | **One-click full-screen capture** — tray → *Capture Full Screen* → auto-saved, no editor in the way |
| ✏️ | **9 annotation tools** — pen, line, arrow, rectangle, ellipse, marker, text, numbered steps, blur / pixelate |
| 🎨 | **4 palettes × 16 swatches** — Vivid · Highlighter · Pastel · Pro, plus a custom color picker |
| 📌 | **Pin to screen** — borderless top-most window, drag anywhere on the desktop |
| 🎬 | **Screen recording** — MP4 with microphone **and system audio on every platform** (PulseAudio monitor on Linux, WASAPI loopback on Windows, ScreenCaptureKit on macOS) — no Stereo Mix / BlackHole driver needed. The floating STOP control keeps itself out of the recording (Windows / macOS; on Linux it appears for region recordings on X11 when it fits outside the region — otherwise, and for full-screen recordings, stop via the tray). Wayland sessions record through the `xdg-desktop-portal` ScreenCast portal — your desktop asks which screen to share when a recording starts (once per Kashot session) |
| 🖊️ | **Annotate recordings on a timeline** — tray → *Annotate last recording*: drag the timeline to scrub the clip to any moment, draw with the full editor, and pick how long each annotation stays on screen (3 s / 5 s / 10 s / until the clip ends); everything burns into an `_annotated.mp4` copy with audio intact, original untouched |
| 🔄 | **Format conversion** — PNG ↔ JPG / WEBP / BMP · MP4 → MOV / WEBM / MKV / GIF |
| 🏷️ | **Watermark** — editable text, 4 anchors, 0–100 % opacity slider |
| ⌨️ | **Global hotkey** — defaults to `PrintScreen`; remappable via settings. On Linux Wayland the shortcut is requested through the `xdg-desktop-portal` GlobalShortcuts portal, so your desktop has the final say on the binding and lists it under its own keyboard settings |
| ⏱️ | **Delayed capture** — 3 s / 5 s / 10 s with an on-screen countdown; click it to cancel |
| 🖥️ | **Multi-monitor** — single virtual-desktop capture, no per-screen switching |
| 🌗 | **Themed dialogs** — Settings · About · Updates · Convert — same laser-green skin everywhere, dark or light |
| 🔒 | **No accounts. No telemetry. No upsell.** Free, open source (Apache-2.0) |

</div>

---

## Keyboard shortcuts

Once a region is selected:

<table>
<tr><th colspan="2">Tools</th><th colspan="2">Actions</th></tr>
<tr>
<td><kbd>P</kbd> Pen</td><td><kbd>M</kbd> Marker</td>
<td><kbd>Ctrl</kbd>+<kbd>Z</kbd> Undo</td><td><kbd>Ctrl</kbd>+<kbd>C</kbd> Copy</td>
</tr>
<tr>
<td><kbd>L</kbd> Line</td><td><kbd>T</kbd> Text</td>
<td><kbd>Ctrl</kbd>+<kbd>Y</kbd> Redo</td><td><kbd>Ctrl</kbd>+<kbd>S</kbd> Save</td>
</tr>
<tr>
<td><kbd>A</kbd> Arrow</td><td><kbd>N</kbd> Numbered step</td>
<td><kbd>Esc</kbd> Cancel / close</td><td>Drag edges Resize</td>
</tr>
<tr>
<td><kbd>R</kbd> Rectangle</td><td><kbd>B</kbd> Blur / pixelate</td>
<td><kbd>Shift</kbd> Straight / square</td><td>Arrow keys Nudge</td>
</tr>
<tr>
<td><kbd>E</kbd> Ellipse</td><td></td>
<td></td><td></td>
</tr>
</table>

---

## Build from source

The Rust workspace under `kashot-rs/` is the canonical build for every
platform — same source, same UX on Windows, Linux, and macOS:

```sh
cd kashot-rs
cargo test  -p kashot-core               # pure-logic tests, no system deps
cargo build --release --bin kashot       # 4–10 MB stripped binary
./target/release/kashot
```

> The v0.1 Windows-only C# / WinForms build was retired in v0.3.0 once the
> Rust port covered all three platforms. Git history retains it if you need
> to look back.

Linux build deps:
```sh
sudo apt install libwayland-dev libxkbcommon-dev libxcb*-dev \
                 libgtk-3-dev libdbus-1-dev libayatana-appindicator3-dev \
                 libxdo-dev pkg-config ffmpeg
```

macOS + Windows need no extra system packages — winit, softbuffer, tray-icon, and global-hotkey use Cocoa / Win32 directly.

### Bundling ffmpeg for shipping
`kashot-rs/crates/kashot-app/build.rs` copies an ffmpeg binary next to the kashot executable so the Convert-video dialog works without a system install. For release builds, point it at a static binary:
```sh
KASHOT_FFMPEG=/path/to/static/ffmpeg cargo build --release --bin kashot
```

Full architecture notes in [`ARCHITECTURE.md`](ARCHITECTURE.md).

---

## Project layout

```text
kashot-rs/             Rust workspace — canonical build on all 3 platforms
  crates/kashot-core      Tool · Annotation · AppSettings · ThemeColors — pure logic
  crates/kashot-platform  capture · hotkey · tray · recorder · clipboard
  crates/kashot-app       tray-resident binary + overlay editor + themed dialogs
docs/                  kashot.org landing page (GitHub Pages)
dist/                  package-channel metadata: winget, choco, scoop, brew,
                       flatpak, AUR, deb, rpm, snap, appimage
icons/                 branded icon pack (every platform size, one source PNG)
.github/workflows/     CI: matrix tests + multi-platform release builds (Rust);
                       CodeQL scan over the workflow YAML
```

---

## Status

| Surface | Windows | Linux | macOS |
|---|:---:|:---:|:---:|
| Tray + global hotkey | ✅ | ✅ X11 · ✅ Wayland (portal) | ✅ |
| Capture + 9-tool overlay editor | ✅ | ✅ | ✅ |
| Save · Copy · Pin · Watermark | ✅ | ✅ | ✅ |
| Screen recording (MP4) | ✅ mic + system | ✅ mic + system (X11 + Wayland) | ✅ mic + system |
| Themed Settings · About · Updates | ✅ | ✅ | ✅ |
| Image + video format conversion | ✅ | ✅ | ✅ |
| Release artifact | `.msi` + portable `.zip` | `.tar.gz` (x86_64 + arm64) + AppImage + snap + Flatpak repo | `.dmg` (Apple Silicon + Intel) |

### Linux: X11 and Wayland

Both session types are supported by the same binary, which picks its backend at
launch. On Wayland there is no key grab and no readable root window, so the
three things that need one go through `xdg-desktop-portal` instead:

| | X11 | Wayland |
|---|---|---|
| Global hotkey | direct key grab | GlobalShortcuts portal — your desktop assigns and lists the binding |
| Screenshot | direct | GNOME Shell / Screenshot portal / `wlr-screencopy`, whichever your desktop provides |
| Screen recording | `x11grab` | ScreenCast portal + PipeWire — you pick a screen to share when a recording starts |

That means a working `xdg-desktop-portal` plus the backend for your desktop
(`xdg-desktop-portal-gnome`, `-kde`, `-wlr`, …) is a runtime requirement on
Wayland. If one isn't running, Kashot says so and points at the tray menu
rather than failing quietly.

**One Rust binary, three platforms.** Same source, same editor, same feature set — the `kashot-rs/` workspace is the canonical build on Windows, Linux, and macOS as of v0.3.0. The original C# / WinForms build is retired (history retained in git). See [`PLAN.md`](PLAN.md) § "Architecture invariants" for the settings JSON shape and hotkey wire format.

---

## License

Licensed under the **Apache License, Version 2.0** — see [`LICENSE`](LICENSE).

`SPDX-License-Identifier: Apache-2.0`.

Contributions are accepted under the same Apache-2.0 terms (Apache-2.0 §5).

## Credits

Built by [Prateek Singh](https://github.com/singhpratech). Bug reports and PRs welcome at [github.com/singhpratech/kashot](https://github.com/singhpratech/kashot).

---

<div align="center">

<img src="docs/assets/kashot-64.png" width="48" alt="KAShot" />

[**kashot.org**](https://kashot.org)

</div>
