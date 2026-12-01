<p align="center">
  <img src="docs/demo.gif" alt="NAJM Studio in motion: a live KPI card, 30 designs, then the DAX pasted into a report" width="480" />
</p>

<h1 align="center">NAJM Studio</h1>

<p align="center">
  <b>SVG visuals, Deneb templates and period measures for Power BI.</b><br />
  A free Windows app. Your data never leaves your computer.
</p>

<p align="center">
  <a href="https://github.com/7ehsaCodes/najm-studio/releases/latest"><b>⬇ Download the latest version</b></a>
</p>

---

## What NAJM Studio does

| | |
| --- | --- |
| **30 SVG visuals** | KPI cards, targets, comparisons, trends and status indicators. Tweak a design with live sample values, then **Copy the DAX** to get an *Image URL* measure ready to paste into Power BI. |
| **10 Deneb templates** | Charts ready to import into the Deneb visual, with the roles to map to your fields. |
| **Period comparisons** | Measures comparing the first N business days of the month with the previous month, public holidays excluded. |

> The app interface is in French.

<p align="center">
  <img src="docs/galerie-svg.png" alt="SVG visuals gallery" width="760" />
</p>

<p align="center">
  <img src="docs/editeur-kpi.png" alt="KPI card editor and DAX copy" width="760" />
</p>

<p align="center">
  <img src="docs/galerie-deneb.png" alt="Deneb templates" width="375" />
  <img src="docs/periodes.png" alt="Period comparison" width="375" />
</p>

## Installation

1. Download **`NAJM-Studio-<version>-x64-setup.exe`** from the [Releases](https://github.com/7ehsaCodes/najm-studio/releases/latest) page.
2. Run the file, then click **Installer** (Install).
3. Open NAJM Studio from the Start menu or the desktop shortcut.

NAJM Studio installs for your Windows account only. No administrator rights are needed.

### "Windows protected your PC"

The installer is not signed with a paid certificate, so Windows may show this warning the first time you run it.
Click **More info**, then **Run anyway**.

To check that your file is the one published here, compare its SHA-256 fingerprint with the one listed in the release:

```powershell
Get-FileHash .\NAJM-Studio-0.1.0-x64-setup.exe -Algorithm SHA256
```

## Updates

When it starts, NAJM Studio checks this page for a new version and offers to download it.
Run the new file, then click **Mettre à jour** (Update).

## Uninstall

**Settings › Apps › Installed apps › NAJM Studio › Uninstall.**
Files you exported to Documents are kept.

## Requirements

- Windows 10 or 11, 64-bit
- Microsoft Edge WebView2, already included in Windows 11 and up-to-date Windows 10

## Privacy

NAJM Studio runs entirely on your computer and sends no data. Its only connection checks GitHub for a new version.

## Build from source

The full source is in this repository: a Rust engine (`crates/core`), the Windows app (`src-tauri`, Tauri 2) and the interface (`src/web`, React and TypeScript).

Requirements: Windows 10/11, [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 22.12 or later, and Microsoft Edge WebView2.

```powershell
npm ci
npm test                          # interface tests
cargo test --workspace            # engine tests
npm run tauri dev                 # run the app in development
.scriptsuild-release.ps1      # build the release executable
```

`scriptserify.ps1` runs every check: formatting, Clippy, tests and the dependency audit.

## Feedback

Ideas, bugs or a visual you rebuild over and over? Open an [issue](https://github.com/7ehsaCodes/najm-studio/issues) or start a [discussion](https://github.com/7ehsaCodes/najm-studio/discussions).
If NAJM Studio saves you time, a ⭐ on this repository helps other Power BI users find it.

## License

[PolyForm Noncommercial 1.0.0](LICENSE): you may read, build, modify and use NAJM Studio for any non-commercial purpose. Commercial use needs written permission.

---

<p align="center">NAJM · Studio</p>
