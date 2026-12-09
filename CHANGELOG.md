# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Low-level keyboard hook (`WH_KEYBOARD_LL`) for Caps Lock interception
- Layout toggle on Caps Lock press (English ↔ Russian)
- Tray icon with current layout display (left click) and Exit menu (right click)
- Double-click tray icon toggles layout
- Auto-start support via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
- PerMonitorV2 DPI awareness manifest
- Logging to `CapsLockLayout.log`
- TOML config for layout selection
- Settings dialog with layout checkboxes and drag-and-drop reorder
- Auto-start toggle in settings
- Tray icon reflects current layout state (EN/RU)
- Fallback to `IDI_APPLICATION` when `app.ico` is missing
- Keyboard shortcut for toggling layout from any window
- Support for additional layouts beyond two (configurable via TOML)
- Hot-reload config on `WM_SETTINGCHANGE`
- Unit tests for layout detection and toggle logic
- CHANGELOG.md

### Changed
- Standard Caps Lock behavior (caps state + LED) moved to Shift+Caps Lock
- Auto-repeat prevention in keyboard hook
- Icon loading via `LoadImageW` with shell metrics fallback
