# FXCalc

An offline calculator with a currency converter and a scientific calculator, built in Rust with GPUI.
No account, no API key, no internet needed — exchange rates are bundled.

| Converter | Calculator | Scientific |
| --- | --- | --- |
| ![FXCalc converter tab](assets/shot-converter.png) | ![FXCalc calculator tab](assets/shot-calculator.png) | ![FXCalc scientific tab](assets/shot-scientific.png) |

- **Converter tab:** amount entry (keyboard or mini keypad — independent
  from the calculator), live board of all 165 bundled currencies with
  flags and symbols (Middle East listed up front); click a row or the
  base-currency button to change the base, and click any converted value
  to copy it. The rates-snapshot date is shown top-right. The picker has search (type a
  code or region name), region filters (All / Middle East / Europe /
  Americas / Asia / Africa / Oceania) that also filter the board, fade
  in/out, and click-outside to close. Scrolling is by mouse wheel.
- **Calculator tab:** keypad + keyboard, `+ − × ÷`, parentheses, percent,
  unary minus. Click the display to copy the current result.
- **Scientific tab:** trig and inverse trig, `ln`/`log`, `√`, powers (`^`,
  `x²`), factorial, `π`/`e`, `1/x`, `±`, with a Deg/Rad toggle.
  `Ctrl+Tab` switches tabs.
- **Settings (gear button, top-right):** theme (System/Dark/Light) and
  accent color, interface language (14 languages — Arabic, Persian, and
  Urdu are right-to-left), default base currency, animations toggle,
  all-currencies vs pinned shortlist, trim trailing zeros, live-rates
  refresh, optional auto-update, Linux window-controls toggle, and an
  optional "Remember window" (reopens on the same tab and position). A "Reset to defaults"
  button at the bottom restores every setting. Settings save to
  `%APPDATA%\FXCalc\settings.txt` (the old RateCalc folder is still read
  as a fallback).
- **About (i button):** version, rates snapshot, what's new, update check, and
  GitHub link.
- Rates: bundled snapshot dated **2026-12-10** (units per EUR) for offline
  use. On launch the app refreshes rates online from ExchangeRate-API and
  caches them next to settings; the header and About page show the date
  actually in use. Turn this off in Settings -> Live rates.

## Run

Download `fxcalc.exe` (Windows), `fxcalc-x86_64.AppImage` (Linux — `chmod +x` and run), or `fxcalc-linux-x64.tar.gz` (Linux — extract and run `./fxcalc`) from Releases — no installer needed.
The exe is unsigned, so SmartScreen may warn: **More info → Run anyway**.
Verify any download against `SHA256SUMS.txt` from the same release
(`Get-FileHash` in PowerShell, `sha256sum -c SHA256SUMS.txt` on Linux).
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
