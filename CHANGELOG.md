# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Auto-start support via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
- TOML config for layout selection
- Settings dialog with layout checkboxes and drag-and-drop reorder
- Auto-start toggle in settings
- Keyboard shortcut for toggling layout from any window
- Support for additional layouts beyond two (configurable via TOML)
- Hot-reload config on `WM_SETTINGCHANGE`
- Unit tests for layout detection and toggle logic

## [0.1.0] — 2026-12-10

### Added
- Low-level keyboard hook (`WH_KEYBOARD_LL`) for Caps Lock interception
- Layout toggle on Caps Lock press (English ↔ Russian)
- Tray icon with current layout display (left click) and Exit menu (right click)
- Double-click tray icon toggles layout
- PerMonitorV2 DPI awareness manifest
- Logging to `CapsLockLayout.log`
- Fallback to `IDI_APPLICATION` when `app.ico` is missing
- Auto-repeat prevention in keyboard hook
- Icon loading via `LoadImageW` with shell metrics fallback
- CHANGELOG.md, CONTRIBUTING.md, GitHub issue/PR templates

### Security
- VirusTotal report: 2/49 engines flagged (Bkav, APEX — minor vendors, likely false positives for keyboard hook utilities). 47 engines clean. [View report](https://www.virustotal.com/gui/file/dad4f5f3c9d17e5182687f1059d25cf95e4dfe74c1c287b8bc7c60c97b8464cb)

### Changed
- Standard Caps Lock behavior (caps state + LED) moved to Shift+Caps Lock
- Auto-repeat prevention in keyboard hook
- Icon loading via `LoadImageW` with shell metrics fallback
