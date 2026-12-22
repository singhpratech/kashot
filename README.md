<div align="center">

<img src="docs/assets/kashot-256.png" width="112" height="112" alt="KAShot logo" />

# KAShot

**Drag a region. Annotate. Save, copy, pin or record.**

The same lightweight screenshot tool on Windows, Linux and macOS.

[**Website**](https://kashot.org) &nbsp;·&nbsp; [Story](#the-story) &nbsp;·&nbsp; [**Download**](#download) &nbsp;·&nbsp; [Install](#install) &nbsp;·&nbsp; [Shortcuts](#keyboard-shortcuts) &nbsp;·&nbsp; [Roadmap](PLAN.md)

[![Release](https://img.shields.io/github/v/release/singhpratech/kashot?color=22c55e&label=release)](https://github.com/singhpratech/kashot/releases/latest)
[![Build](https://github.com/singhpratech/kashot/actions/workflows/build-rust.yml/badge.svg)](https://github.com/singhpratech/kashot/actions/workflows/build-rust.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-0ea5e9.svg)](LICENSE)
[![Website](https://img.shields.io/badge/website-kashot.org-14b8a6)](https://kashot.org)
[![Snap Store](https://img.shields.io/snapcraft/v/kashot/latest/stable?label=snap&color=e95420)](https://snapcraft.io/kashot)

![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS-0ea5e9)
![Rust](https://img.shields.io/badge/made%20with-Rust-b7410e?logo=rust)
![Size](https://img.shields.io/badge/program-4--10%20MB-eab308)
![Telemetry](https://img.shields.io/badge/telemetry-none-ec4899)

[![Download for Windows](https://img.shields.io/badge/Download-Windows-0078d4?style=for-the-badge)](https://github.com/singhpratech/kashot/releases/latest/download/Kashot.msi)
[![Download for Linux](https://img.shields.io/badge/Download-Linux-e8a317?style=for-the-badge)](https://github.com/singhpratech/kashot/releases/latest/download/kashot-x86_64.AppImage)
[![Download for macOS](https://img.shields.io/badge/Download-macOS-444444?style=for-the-badge)](https://github.com/singhpratech/kashot/releases/latest/download/Kashot-macos-arm64.dmg)

<br>

<img src="docs/assets/screenshots/editor.png" width="860" alt="The KAShot editor open over a chart: a box, an arrow, a numbered step and a text label drawn on the selected region, with the toolbars beside it" />

</div>

## The story

Three machines. Three different screenshot tools. Three different sets of habits.

On **Windows**, Snipping Tool is fine but its annotation story is "scribble in MS Paint." Greenshot feels frozen in 2014. ShareX has a thousand options I'd never use. On **Linux**, every native option — Flameshot, Shutter, ksnip, GNOME Screenshot — is either heavyweight, opinionated, or missing the basics. On **macOS**, the built-in capture is genuinely good, but nothing else matches it on the other two operating systems I use every day.

I wanted **one** screenshot tool. Same hotkey, same overlay, same shortcuts, same JSON settings — on every machine I touch.

So I started building. The first cut was a Windows-only C# / WinForms app. Once the workflow felt right I ported it to **Rust** so Linux and macOS could have the same thing natively. No Electron. No Wine. No bundled browser. No accounts. No telemetry.

That's KAShot. Lightweight. One workflow. Everywhere.

— [Prateek Singh](https://theaivibe.org/about)

## Why KAShot

KAShot sits in your tray until you press the hotkey. Drag over what you want, mark it up in place, and save, copy, pin or record it.

- **Light.** One native Rust program of 4 to 10 MB. No Electron, no Wine, no bundled browser. The downloads are larger because they include ffmpeg for recording and conversion.
- **The same everywhere.** Same overlay, same shortcuts and same JSON settings on all three systems.
- **Private.** No accounts, no telemetry, no upsell. Free and open source.

## Video: record, draw, convert

**Record a region.** Pick *Record region* in the tray menu, drag over the part you want and press record. The STOP control stays out of your video.

<img src="docs/assets/screenshots/record-region.gif" width="860" alt="Dragging a region around a live chart, pressing record, and stopping the recording with the floating STOP control" />

**Draw on a recording.** Pick *Annotate last recording*, drag the timeline to the right moment and draw. Choose how long each mark stays on screen: 3, 5 or 10 seconds, or until the end.

<img src="docs/assets/screenshots/annotate-recording.gif" width="860" alt="Moving along the timeline of a recording, drawing a box and a label at one moment for three seconds, then saving" />

**Convert it.** Turn a recording into MOV, WEBM, MKV or a GIF.

<img src="docs/assets/screenshots/convert-video.gif" width="600" alt="Choosing GIF in the Convert video window and converting a recording" />

## Download

Every file comes from the [latest release](https://github.com/singhpratech/kashot/releases/latest), with [SHA256 checksums](https://github.com/singhpratech/kashot/releases/latest/download/SHA256SUMS). On Linux you need Ubuntu 24.04, Linux Mint 22 or anything newer (glibc 2.39+).

| System | File | Good for |
|:---|:---|:---|
| **Windows** 10 / 11 | [Kashot.msi](https://github.com/singhpratech/kashot/releases/latest/download/Kashot.msi) | installing, with updates inside the app |
| | [kashot-windows-x86_64.zip](https://github.com/singhpratech/kashot/releases/latest/download/kashot-windows-x86_64.zip) | running without installing |
| **Linux** x86_64 | [kashot-x86_64.AppImage](https://github.com/singhpratech/kashot/releases/latest/download/kashot-x86_64.AppImage) | one file, nothing to install |
| | [kashot-linux-x86_64.tar.gz](https://github.com/singhpratech/kashot/releases/latest/download/kashot-linux-x86_64.tar.gz) | unpacking it yourself |
| **Linux** arm64 | [kashot-linux-arm64.tar.gz](https://github.com/singhpratech/kashot/releases/latest/download/kashot-linux-arm64.tar.gz) | Raspberry Pi 4/5, Ampere, Graviton, Asahi |
| **macOS** Apple Silicon | [Kashot-macos-arm64.dmg](https://github.com/singhpratech/kashot/releases/latest/download/Kashot-macos-arm64.dmg) | M1 and newer |
| **macOS** Intel | [Kashot-macos-x64.dmg](https://github.com/singhpratech/kashot/releases/latest/download/Kashot-macos-x64.dmg) | Intel Macs |

## Install

### Windows

[**Download the .msi**](https://github.com/singhpratech/kashot/releases/latest/download/Kashot.msi) or the [portable .zip](https://github.com/singhpratech/kashot/releases/latest/download/kashot-windows-x86_64.zip), or run this in PowerShell:

```powershell
iwr -useb https://kashot.org/install.ps1 | iex
```

<details>
<summary>Scoop</summary>

```powershell
scoop install https://raw.githubusercontent.com/singhpratech/kashot/main/dist/scoop/kashot.json
```

</details>

### Linux

The installer picks the x86_64 or arm64 build and puts it in `~/.local/bin`:

```bash
curl -fsSL https://kashot.org/install.sh | sh
```

<details>
<summary>Snap, Flatpak, AppImage or tarball</summary>

```bash
# Snap
sudo snap install kashot

# Flatpak, from KAShot's own repository
flatpak remote-add --if-not-exists kashot https://repo.kashot.org/kashot.flatpakrepo
flatpak install kashot org.kashot.Kashot

# AppImage, x86_64
curl -fLO https://github.com/singhpratech/kashot/releases/latest/download/kashot-x86_64.AppImage
chmod +x kashot-x86_64.AppImage && ./kashot-x86_64.AppImage

# Tarball, x86_64
curl -L https://github.com/singhpratech/kashot/releases/latest/download/kashot-linux-x86_64.tar.gz | tar -xz
./kashot/kashot

# Tarball, arm64 (Raspberry Pi 4/5, Ampere, Graviton, Asahi)
curl -L https://github.com/singhpratech/kashot/releases/latest/download/kashot-linux-arm64.tar.gz | tar -xz
./kashot/kashot
```

</details>

### macOS

Download the .dmg for [**Apple Silicon**](https://github.com/singhpratech/kashot/releases/latest/download/Kashot-macos-arm64.dmg) or [**Intel**](https://github.com/singhpratech/kashot/releases/latest/download/Kashot-macos-x64.dmg) and drag KAShot to Applications.

The app isn't signed yet, so macOS blocks the first launch. Open it once, dismiss the warning, then go to **System Settings → Privacy & Security** and click **Open Anyway**.

<details>
<summary>Terminal alternative to Open Anyway</summary>

```bash
xattr -dr com.apple.quarantine /Applications/Kashot.app
```

</details>

Chocolatey, AUR and Homebrew packages are on the way.

## What it does

**Capture**
- Select a region with a 7× magnifier, then move it or resize it from any edge or corner.
- Capture the full screen in one click, or start a capture after 3, 5 or 10 seconds with an on-screen countdown.
- Work across every monitor, and set your own hotkeys (`PrintScreen` by default).

**Annotate**
- Nine tools: pen, line, arrow, rectangle, ellipse, marker, text, numbered steps and blur / pixelate.
- Four palettes of 16 colors plus a custom color picker. Your last tool, color and thickness are remembered.
- Select, move or delete anything you have drawn, with full undo and redo.

**Save and share**
- Save as PNG, JPG or BMP, copy to the clipboard, or pin the capture on top of your other windows.
- Add an optional watermark with your own text, position and opacity.

**Record**
- Record the screen or one region to MP4, with microphone and system audio. No extra audio driver needed.
- Draw on a finished recording along a timeline. The result is a new file, and the original stays untouched.

**Convert**
- Images to PNG, JPG, WEBP or BMP. MP4 recordings to MOV, WEBM, MKV or GIF.

<div align="center">
<br>
<img src="docs/assets/screenshots/capture-with-watermark.png" width="700" alt="An annotated capture pinned on top of the desktop, with a small KAShot watermark in the corner" />
<br>
<sub>A capture pinned to the desktop, with the optional watermark.</sub>
</div>

## Keyboard shortcuts

Once a region is selected:

| Tool | Key | Action | Key |
|:---|:---:|:---|:---:|
| Select / move | <kbd>S</kbd> | Undo | <kbd>Ctrl</kbd>+<kbd>Z</kbd> |
| Pen | <kbd>P</kbd> | Redo | <kbd>Ctrl</kbd>+<kbd>Y</kbd> |
| Line | <kbd>L</kbd> | Copy | <kbd>Ctrl</kbd>+<kbd>C</kbd> |
| Arrow | <kbd>A</kbd> | Save | <kbd>Ctrl</kbd>+<kbd>S</kbd> |
| Rectangle | <kbd>R</kbd> | Pin | <kbd>Ctrl</kbd>+<kbd>P</kbd> |
| Ellipse | <kbd>E</kbd> | Straight line, square, circle | hold <kbd>Shift</kbd> |
| Marker | <kbd>M</kbd> | Nudge | arrow keys |
| Text | <kbd>T</kbd> | Cancel / close | <kbd>Esc</kbd> |
| Numbered step | <kbd>N</kbd> | | |
| Blur / pixelate | <kbd>B</kbd> | | |

## Good to know

<details>
<summary><b>Linux: X11 and Wayland</b></summary>
<br>

One program supports both and picks its backend at launch. Wayland doesn't let apps grab keys or read the screen directly, so KAShot goes through `xdg-desktop-portal` there:

| | X11 | Wayland |
|---|---|---|
| Global hotkey | direct key grab | GlobalShortcuts portal; your desktop assigns and lists the binding |
| Screenshot | direct | GNOME Shell, Screenshot portal or `wlr-screencopy`, whichever your desktop provides |
| Screen recording | `x11grab` | ScreenCast portal + PipeWire; you pick a screen to share, once per session |

On Wayland you need `xdg-desktop-portal` and the backend for your desktop (`xdg-desktop-portal-gnome`, `-kde`, `-wlr`, …). If one isn't running, KAShot says so and points you at the tray menu.

</details>

<details>
<summary><b>How recording works on each system</b></summary>
<br>

| | System audio | Floating STOP button |
|---|---|---|
| Windows | WASAPI loopback | yes, kept out of the recording |
| macOS | ScreenCaptureKit | yes, kept out of the recording |
| Linux X11 | PulseAudio monitor | for region recordings, when it fits outside the region |
| Linux Wayland | PulseAudio monitor | no |

You can always stop a recording from the tray.

</details>

<details>
<summary><b>Build from source</b></summary>
<br>

```sh
cd kashot-rs
cargo test -p kashot-core             # pure logic, no system packages needed
cargo build --release --bin kashot
./target/release/kashot
```

Windows and macOS need no extra system packages. On Debian or Ubuntu:

```sh
sudo apt install pkg-config libwayland-dev libxkbcommon-dev libxcb*-dev \
                 libgtk-3-dev libdbus-1-dev libayatana-appindicator3-dev \
                 libpipewire-0.3-dev libgbm-dev libxdo-dev libssl-dev ffmpeg
```

The build copies ffmpeg next to the program. For a build you plan to share, point it at a static one:

```sh
KASHOT_FFMPEG=/path/to/static/ffmpeg cargo build --release --bin kashot
```

</details>

<details>
<summary><b>Project layout</b></summary>
<br>

```text
kashot-rs/crates/kashot-core      tools, annotations, settings: pure logic
kashot-rs/crates/kashot-platform  capture, hotkey, tray, recorder, clipboard
kashot-rs/crates/kashot-app       the program: editor and dialogs
docs/                             the kashot.org website
dist/, snap/                      packaging for each channel
icons/                            icon pack for every platform
```

See [ARCHITECTURE.md](ARCHITECTURE.md) for how it fits together and [PLAN.md](PLAN.md) for the roadmap.

</details>

## Contributing

Bug reports and pull requests are welcome: [open an issue](https://github.com/singhpratech/kashot/issues). For security problems, see [SECURITY.md](SECURITY.md).

## License

[Apache License 2.0](LICENSE). Contributions are accepted under the same terms. Bundled components are listed in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

<div align="center">
<br>

Built by [**Prateek Singh**](https://theaivibe.org/about) &nbsp;·&nbsp; [kashot.org](https://kashot.org)

</div>
