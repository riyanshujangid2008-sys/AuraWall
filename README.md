<p align="center">
  <img src="crates/ui/assets/logo.png" alt="AuraWall Logo" width="112" />
</p>

<h1 align="center">AuraWall</h1>

<p align="center">
  <strong>Ultra-lightweight, transparent glass live wallpaper engine &amp; desktop widget suite for Windows 10 &amp; 11.</strong>
</p>

<p align="center">
  <a href="https://github.com/riyanshujangid2008-sys/AuraWall/releases/latest"><img src="https://img.shields.io/github/v/release/riyanshujangid2008-sys/AuraWall?color=38bdf8&label=release" alt="Latest Release" /></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-818cf8.svg" alt="License: MIT OR Apache-2.0" /></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0078D4.svg" alt="Platform: Windows 10/11" />
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20wgpu%20%2B%20WebView2-34d399.svg" alt="Built with Rust" />
</p>

---

## Why AuraWall?

**AuraWall** pairs a silky-smooth **Windows 11 Acrylic transparent floating-dock UI** with an isolated, ultra-low-RAM wallpaper engine — so your desktop looks alive while your games and apps stay at 100% performance.

### Signature Features

- **Transparent Floating-Dock UI** — Real Windows 11 DWM Acrylic glass window with a bottom-centered floating dock, rounded translucent bento wallpaper tiles, and zero flat gray clutter.
- **Live Glass Opacity Slider** — Dial the see-through transparency of the entire AuraWall window (`10%`–`85%`) in real time so your live desktop wallpaper shines straight through.
- **Theme Studio (5 Instant Themes)** — Switch between **Aurora Cyan**, **Sunset Ember**, **Emerald Forest**, **Royal Violet**, and **Arctic Silver** with a single click.
- **Desktop Widgets Overlay** — Ultra-lightweight on-demand frosted glass widgets pinned right onto your desktop (`0 MB` extra RAM when turned off):
  - **Live Clock & Date** (Frosted Glass / Neon Gradient / Minimal Floating, 12h/24h, seconds toggle)
  - **System Monitor** (real Win32 CPU %, RAM GB/%, and uptime)
  - **Quick Notes** (persistent sticky glass notes)
  - **Greeting Badge**, 5 position presets, scale, opacity & click-through mode
- **Quick Command Palette (`Ctrl+K`)** — Spotlight-style launcher to search wallpapers, switch views, trigger random wallpaper, toggle widgets, or swap themes from the keyboard.
- **Zen Mode & Surprise Me** — Hide the inspector for a full-bleed transparent tile grid, or apply a random installed wallpaper instantly.
- **Custom Taskbar Tray Menu** — Redesigned midnight-obsidian & aurora-cyan tray popup with quick **Open AuraWall**, **Pause/Resume**, **Mute/Unmute**, **Next Wallpaper**, **Toggle Desktop Widgets**, **Reload**, and **Exit**.
- **Built-in Free Sources** — Browse **Wallhaven (4K)**, **NASA Live Loops**, **Wikimedia Commons**, and the built-in **AuraWall Open Catalog** — no Steam required.
- **Broad Format Support** — Plays **Video** (`MP4`, `MKV`, `WebM`, `MOV`, `AVI` via dynamic `libmpv-2.dll`), **GIF / Images**, **HTML/JS Web wallpapers**, **Live2D** (`.model3.json` / `.zip` / `.7z`), **Windows Apps (`.exe`)**, **YouTube URLs** (with external `yt-dlp`), and **Wallpaper Engine scenes** (when installed locally).
- **Zero-Bloat Performance** — Automatically pauses on fullscreen/maximized apps, on battery, or screen lock. Prefers your iGPU on hybrid laptops, trims WebView2 working sets aggressively, and destroys the UI browser completely on close to tray (`0 MB` UI RAM).

---

## AuraWall vs Typical Wallpaper Managers

| Capability | AuraWall | Typical Heavy Managers |
| --- | :---: | :---: |
| True Acrylic transparent glass UI + live opacity slider | **Yes** | Rare / opaque |
| Built-in Desktop Widgets (Clock, CPU/RAM, Notes) | **Yes (`0 MB` when off)** | Separate app required |
| Theme Studio (5 live accent themes) + `Ctrl+K` Command Palette | **Yes** | No |
| On-demand UI (closes to tray = `0 MB` UI RAM) | **Yes** | Keeps heavy UI resident |
| Auto-pause on fullscreen / maximized / battery | **Yes** | Varies |
| Hybrid laptop iGPU preference (`0%` dGPU idle) | **Yes** | Often locks dGPU |
| Custom midnight-cyan tray menu with widget toggle | **Yes** | Basic OS menu |
| Standalone app data (`%APPDATA%\AuraWall`, `%LOCALAPPDATA%\AuraWall`) | **Yes** | Shared / cluttered |

---

## Install & Run

1. Download **`AuraWall-v2.4.0-win64-setup.msi`** (installer) or **`AuraWall-v2.4.0-win64-portable.zip`** from **[Releases](https://github.com/riyanshujangid2008-sys/AuraWall/releases)**.
2. Run **`AuraWall.exe`** — hardware video decoding (`bin\libmpv-2.dll`, LGPL-2.1) is included.
3. Click **`Widgets`** in the floating dock to pin translucent Clock, System Monitor, or Notes onto your desktop, or press **`Ctrl+K`** to jump anywhere instantly.

---

## Hotkeys & Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+K` | Open Quick Command Palette |
| `Ctrl+Alt+P` | Pause / Resume active wallpaper |
| `Ctrl+Alt+M` | Mute / Unmute wallpaper audio |
| `Ctrl+Alt+N` | Next wallpaper |
| `/` | Focus library search |

---

## Building from Source

Requires Windows 10/11, **Rust** (stable, Edition 2024), and **Visual Studio C++ Build Tools**:

```powershell
cargo build --release --locked -p frame-ui -p frame-tools
```

Or run the included **GitHub Actions → Release → Run workflow** to build `AuraWall.exe`, `AuraWall-*-win64-setup.msi`, and `AuraWall-*-win64-portable.zip` automatically in the cloud.

### Project Structure

```text
AuraWall/
├── crates/
│   ├── ui/            Transparent Acrylic UI, Theme Studio, Ctrl+K Palette, Desktop Widgets, Updater
│   ├── desktop-host/  Win32 desktop embedding, multi-monitor DPI, pause policy, AuraWall tray menu
│   ├── render/        wgpu DX12 renderer, GLSL->WGSL translator, particles, 3D, Live2D
│   ├── video/         Dynamic libmpv-2.dll wrapper (D3D11VA)
│   ├── web/           Sandboxed WebView2 wallpaper host
│   ├── audio/         WASAPI FFT audio reactivity & SMTC media monitor
│   ├── scene/         Settings (%APPDATA%\AuraWall), library scanner & WidgetSettings
│   ├── pkg/           Asset package & texture parsers
│   ├── script/        rquickjs sandbox
│   └── tools/         Isolated wallpaper worker binary
├── installer/         WiX v5 Windows Installer (unique AuraWall UpgradeCode)
└── .github/           Automated Windows Release & CI workflows
```

---

## License & Notices

- **Repository:** [github.com/riyanshujangid2008-sys/AuraWall](https://github.com/riyanshujangid2008-sys/AuraWall)
- **License:** Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
- **Open-Source Attribution:** AuraWall builds upon and significantly redesigns the open-source `frame-rust` wallpaper engine foundation (`MIT OR Apache-2.0`), preserving required copyright and third-party license notices in [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), and [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt).
- **Trademarks:** AuraWall is an independent project and is not affiliated with Wallpaper Engine, Steam, Valve Corporation, or Live2D Inc.
