# CapsLockLayout

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Windows](https://img.shields.io/badge/OS-Windows-blue.svg)](https://www.windows.com/)
[![Rust](https://img.shields.io/badge/Rust-stable-orange.svg)](https://www.rust-lang.org/)
[![Created with GigaCode](https://img.shields.io/badge/Created%20with-GigaCode-0078D4?logo=data:image/svg+xml;base64,PHN2ZyB3aWR0aD0iMTYiIGhlaWdodD0iMTYiIHZpZXdCb3g9IjAgMCAxNiAxNiIgZmlsbD0id2hpdGUiIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyI+PHBhdGCBQz0iTTIgNGg1djFoLTV6bTAgNGg1djFoLTV6bTAgNGg1djFoLTV6bTctOGg1djFoLTV6bTAgNGg1djFoLTV6bTAgNGg1djFoLTV6Ii8+PC9zdmc+)](https://github.com/gigacode)

Switch keyboard layout on Caps Lock press — a compact, single-module Rust binary for Windows.

## Features (MVP)

- Low-level keyboard hook via `SetWindowsHookEx` (`WH_KEYBOARD_LL`)
- Toggles between English (US) and Russian layouts on Caps Lock press
- The standard Caps Lock function (caps state + LED) moves to Shift+Caps Lock
- Single-module, minimal dependencies

## Requirements

- Windows 10/11
- Rust toolchain (stable)

## Building

```bash
cargo build --release
```

The binary will be in `target/release/CapsLockLayout.exe`. The app embeds its icon from `app.ico` (16×16 tray, 32×32 window) and declares PerMonitorV2 DPI awareness via the manifest.

## Usage

Run the binary. Caps Lock toggles between English and Russian layouts for the
focused window and is consumed, so it does not change the caps state. The
standard Caps Lock behaviour is available on **Shift+Caps Lock** (toggles caps
state and LED). The app lives in the tray: left click shows the current layout,
right click opens the Exit menu, double click toggles the layout.

There is no console window. Startup and errors are written to
`CapsLockLayout.log` next to the executable.

## Architecture

- Single `main.rs` module
- Uses `winapi` crate for Windows API access
- Low-level keyboard hook intercepts Caps Lock key (down and up), ignores auto-repeat
- Caps Lock alone switches layout; Shift+Caps Lock is passed to the system for the
  regular caps-state toggle
- `PostMessageW(WM_INPUTLANGCHANGEREQUEST)` to the focused window switches layout;
  the current layout is read back from the system at each press, so the state never desyncs
- Explorer, the desktop and other shell windows ignore that message; for them the app
  falls back to the system-wide **Win+Space** cycle (a small language flyout may flash).
  The switch itself runs in the app's message loop, never inside the hook callback

## License

MIT — see [LICENSE](LICENSE)
Copyright (c) 2026 Q8b1Q
