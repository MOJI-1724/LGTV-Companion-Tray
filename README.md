## System Tray Fork (`LGTV-Companion-Tray`)

This fork adds a lightweight **Rust system tray utility** (`tray/`) built on top of `LGTVcli.exe`, designed for quick daily brightness control and OLED panel care without opening a terminal or the main configuration UI.

![LGTV Companion Rust Tray Menu](Docs/tray-screenshot.png)

### What's Added
- **Live Brightness Indicator:** Displays your current TV brightness percentage directly on the Windows tray icon.
- **Adjust Brightness:** Manual brightness control straight from the tray menu.
- **OLED Blackout Screen:** Quick one-click toggle to black out the screen for burn-in protection.
- **OLED Black Bars:** Optional backdrop toggle (off by default) that fills the area around non-maximized windows with pure black (`#000000`) to hide desktop icons and reduce static OLED wear; click the black bars anytime to unfocus and reveal the desktop.
- **Auto Time-Based Brightness:** Automatically adjusts TV brightness based on the time of day.
- **Run at Windows Startup:** Built-in toggle to launch the tray automatically on login.
- **Quick Presets:** One-click switching between **50%**, **60%**, **80%**, and **100%** brightness.

### Prerequisites
- [LGTV Companion](https://github.com/JPersson77/LGTVCompanion) installed and paired with your LG webOS TV (with `LGTVcli.exe` available).
- Windows 10 or 11.

### Usage
- **Prebuilt binary:** Download the latest executable from the [Releases](https://github.com/MOJI-1724/LGTV-Companion-Tray/releases) page and run it alongside your LGTV Companion installation.
- **Build from source:** Requires the [Rust toolchain](https://rustup.rs/).
  ```bash
  cd tray
  cargo build --release
  ```
