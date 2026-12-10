# FXCalc

An offline calculator with a currency converter, built in Rust with GPUI.
No account, no API key, no internet needed — exchange rates are bundled.

![FXCalc](assets/screenshot.png)

- **Converter tab:** amount entry (keyboard or mini keypad — independent
  from the calculator), live board of all 166 bundled currencies with
  flags and symbols (Middle East listed up front); click a row or the
  base-currency button to change the base. The picker has search (type a
  code or region name), region filters (All / Middle East / Europe /
  Americas / Asia / Africa / Oceania) that also filter the board, fade
  in/out, and click-outside to close. Scrolling is by mouse wheel.
- **Calculator tab:** keypad + keyboard, `+ − × ÷`, parentheses, percent,
  unary minus. `Ctrl+Tab` switches tabs.
- **Settings (gear button, top-right):** theme (System/Dark/Light) and
  accent color, default base currency, animations toggle, all-currencies
  vs pinned shortlist, trim trailing zeros, and an optional "Remember
  window" (reopens on the same tab and position). Settings save to
  `%APPDATA%\FXCalc\settings.txt` (the old RateCalc folder is still read
  as a fallback).
- **About (i button):** version, rates-snapshot info, update check, and
  GitHub link.
- Rates: public exchange-rate snapshot dated **2026-12-10**, converted to
  units per EUR. Bundled for offline use and refreshed with each release —
  the About page shows the packaged snapshot date.

## Run

Download `fxcalc.exe` (Windows), `fxcalc-x86_64.AppImage` (Linux — `chmod +x` and run), or `fxcalc-linux-x64.tar.gz` (Linux — extract and run `./fxcalc`) from Releases — no installer needed.
The exe is unsigned, so SmartScreen may warn: **More info → Run anyway**.
Typing digits/operators goes to the active tab, `Enter` evaluates, `Esc`
clears (or closes the currency menu).

## Build

Requires Rust (MSVC toolchain on Windows with Visual Studio Build Tools;
on Linux a stable toolchain plus Wayland/XkbCommon/FontConfig dev
libraries).

```powershell
cargo build --release
# Windows binary: target\release\fxcalc.exe
# Linux binary:   target\release\fxcalc
```

## Test

```powershell
cargo test -p fxcalc-core
```

## Layout

- `crates/core` — expression parser + currency conversion (no GUI deps)
- `crates/app` — GPUI window, currency board, keypad
