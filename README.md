<div align="center">

<img src="site/assets/logo.svg" width="84" height="84" alt="CheckState logo">

# CheckState
<sub>by Sen1ireeshk0</sub>

**Portable pre-purchase hardware diagnostic & USB utility launcher for Windows, Linux, and macOS.**

[![Release](https://img.shields.io/github/v/release/Seniireeshk0/CheckState?color=5b40c6&label=release)](https://github.com/Seniireeshk0/CheckState/releases/latest)
[![Platforms](https://img.shields.io/badge/platforms-Windows%20x64%2Fx86%20%7C%20Linux%20%7C%20macOS-5b40c6)](#downloads)
[![Languages](https://img.shields.io/badge/languages-EN%20%7C%20UK%20%7C%20RU-10644c)](#multilingual-interface)

[Website](https://checkstate.pages.dev) · [Downloads](#downloads) · [Screenshots](#screenshots) · [Features](#features) · [Build from source](#build-from-source)

</div>

---

CheckState helps you inspect a used laptop, tablet, or desktop **before you buy** — right off a USB stick, with zero installation. On Windows it ships as a fast native **Rust (`egui` / `eframe`)** desktop app with a Material 3 Expressive interface, automatic administrator elevation when needed, and a built-in launcher for portable diagnostic utilities. On Linux and macOS it runs as a standalone **Go** companion with a local browser UI.

## Screenshots

### Home & Portable Utility Launcher (Light & Dark)

| Light mode | Dark mode |
| :---: | :---: |
| ![CheckState Home Light](screenshots/home-light-en.png) | ![CheckState Home Dark](screenshots/home-dark-en.png) |

### Diagnostics & Built-in Hardware Tests

| 100-point diagnostic verdict | Interactive keyboard test |
| :---: | :---: |
| ![CheckState Diagnostics](screenshots/diagnostics-en.png) | ![CheckState Keyboard Test](screenshots/keyboard-en.png) |

![CheckState Wavy Scanning Indicator](screenshots/scanning-en.png)

---

## Downloads

Grab the latest builds from [GitHub Releases (`v2.1.0`)](https://github.com/Seniireeshk0/CheckState/releases/latest):

| Package | Size | Description |
| --- | ---: | --- |
| **[CheckState-Full-Bundle.zip](https://github.com/Seniireeshk0/CheckState/releases/download/v2.1.0/CheckState-Full-Bundle.zip)** | **111.18 MB** | **Recommended for USB drives.** Includes Windows (`x64` & `x86`), Linux (`x64` & `ARM64`), macOS (`Intel` & `Apple Silicon`), and portable `Tools/` (CrystalDiskInfo, FurMark + GPU-Z, CPU-Z, HWMonitor). |
| [CheckState.exe](https://github.com/Seniireeshk0/CheckState/releases/download/v2.1.0/CheckState.exe) | 10.87 MB | Standalone Windows 10/11 (64-bit) executable. |
| [CheckState-x86.exe](https://github.com/Seniireeshk0/CheckState/releases/download/v2.1.0/CheckState-x86.exe) | 9.44 MB | Standalone Windows 10/11 (32-bit) executable. |
| [CheckState-Linux.zip](https://github.com/Seniireeshk0/CheckState/releases/download/v2.1.0/CheckState-Linux.zip) | 5.27 MB | Linux x64 and ARM64 binaries (executable permissions preserved). |
| [CheckState-macOS.zip](https://github.com/Seniireeshk0/CheckState/releases/download/v2.1.0/CheckState-macOS.zip) | 5.58 MB | macOS Intel and Apple Silicon binaries (*unsigned build*). |

> **Full Check Bundle tip:** Extract the entire `CheckState/` folder onto a USB drive to inspect Windows, Linux, or macOS from one stick. CheckState on Windows automatically scans nested folders across your PC and USB drives to locate AIDA64 and other portable tools.

---

## Features

- **Pre-purchase 100-point verdict** — Clear status (`Safe to buy`, `Buy, but ask for a discount`, `Hold off before buying`, `Better skip this one`) with transparent point deductions. Unknown values are never silently treated as healthy.
- **Battery wear & cycles** — Reads design capacity, full-charge capacity, and cycle count via `Windows.Devices.Power` with WMI fallback.
- **NVMe & SATA SMART diagnostics** — Direct read-only NVMe Health Log (`02h`) and SATA `SMART READ DATA` parsing, including vendor-specific wear life support for **SK hynix SC311 / SC401** (`0xE9`), Kingston SA400 (`0xE7`), and Samsung SSDs (`0xB1`).
- **Hardware profile** — Detects CPU, installed RAM, GPU(s), chassis form factor, and applies optional device-specific checks (such as Dell Latitude 7320 Detachable).
- **Enterprise lock & security checks** — Checks MDM enrollment (`MDMRegistration.dll`), Microsoft Entra ID / Azure AD, Domain join, workplace accounts (`dsregcmd /status`), Windows activation, TPM 2.0, and BitLocker encryption status.
- **Device Manager error scan** — Flags present hardware reporting non-zero `ConfigManagerErrorCode` errors.
- **Built-in interactive tests** — Full matrix **keyboard test** (highlights pressed and tested keys) and 6-color fullscreen **display test** for dead pixels.
- **Portable USB utility launcher with full PC & USB scanning** — Automatically finds `CrystalDiskInfo`, `FurMark`, `CPU-Z`, `HWMonitor`, `GPU-Z`, and optional `AIDA64` even inside nested subfolders across the app directory, USB flash drives, secondary drives, and user folders (`Desktop`, `Downloads`, `Documents`, `Program Files`). Missing utilities show a **Download** button that opens the official developer download page.
- **Automatic admin elevation** — When Windows restricts access to SMART, TPM, or BitLocker, CheckState offers to re-run the scan with administrator privileges while preserving your chosen language.
- **Offline text report export** — Saves a UTF-8 `checkstate_report.txt` next to the app with all findings and manual checklist ticks.
- **Cross-platform Linux & macOS companion** — Standalone Go binary serving a local loopback browser UI with hardware, battery, drive/SMART (`smartmontools`), security (TPM/Secure Boot on Linux; FileVault/SIP/MDM/DEP on macOS), keyboard, and display checks.

## Multilingual interface

Switch between **English (`EN`)**, **Ukrainian (`UK`)**, and **Russian (`RU`)** at any time using the language pill in the top bar (or pass `--lang en|uk|ru` / `CHECKSTATE_LANG=en|uk|ru`).

## Notes & limitations

- **Windows Autopilot:** Offline inspection cannot rule out Autopilot enrollment. Always verify initial OOBE setup with internet access before paying.
- **Linux & macOS builds:** Cross-compiled on Windows and verified with unit tests; not yet tested on physical Linux/Mac hardware.
- **macOS Gatekeeper:** The macOS binary is unsigned. If blocked, run `xattr -d com.apple.quarantine CheckState-darwin-*` and `chmod +x CheckState-darwin-*`.

## Build from source

### Windows (Rust)

```bash
cargo test -- --test-threads=1
cargo build --release --target x86_64-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc
```

### Linux & macOS (Go)

```bash
cd unix
go test -v ./...
GOOS=linux GOARCH=amd64 CGO_ENABLED=0 go build -ldflags="-s -w" -o CheckState-linux-amd64 .
GOOS=darwin GOARCH=arm64 CGO_ENABLED=0 go build -ldflags="-s -w" -o CheckState-darwin-arm64 .
```

## License

Font assets use the [SIL Open Font License 1.1](assets/OFL.txt) (Noto Sans).
