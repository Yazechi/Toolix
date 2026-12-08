# Toolix

**Local-first all-in-one developer, design, document, and media utility suite — 96+ tools in a single lightweight desktop app or standalone web file.**

[![Release](https://img.shields.io/badge/version-2.0.2-18181b?style=flat-square)](https://github.com/Yazechi/Toolix/releases/latest)
[![Tauri](https://img.shields.io/badge/Tauri-v2-24C8DB?style=flat-square&logo=tauri&logoColor=white)](https://tauri.app)
[![Rust](https://img.shields.io/badge/Rust-Backend-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-22c55e?style=flat-square)](LICENSE)

---

## Overview

Toolix consolidates everyday developer, designer, file conversion, networking, and media utilities into one clean, offline-capable workspace. All processing happens locally on your machine with zero telemetry, zero accounts, and zero third-party upload limits.

Toolix runs in two modes from the exact same codebase:

- **Desktop App (Recommended — Tauri v2 + Rust):** Unlocks native CORS-free network inspection (HTTP headers, SSL/TLS certificates, TCP port scanning, WHOIS, DNS) and a built-in `yt-dlp` + `ffmpeg` media downloader supporting 1,000+ platforms.
- **Standalone Web Mode:** Open `index.html` directly in any modern browser — no server, no build step, and no installation required.

---

## Key Features

### Workspace & Interface
- **Editorial Minimalist UI:** High-contrast dark and light modes, system theme sync, and 6 selectable accent presets saved locally.
- **Spotlight Command Palette (`Ctrl+K` / `Cmd+K`):** Fuzzy search across all 96+ tools and quick workspace actions with full keyboard navigation.
- **Workspace Quick Tabs:** Keep multiple tools open simultaneously and switch between them without losing input state.
- **Collapsible Sidebar (`Ctrl+B`):** Toggle between the full categorized sidebar and a compact icon rail.
- **Compact + Bento Dashboard:** Pinned favorites, recently used tools, featured utilities, and category filter pills.

### Desktop-Native Capabilities (Tauri v2)
- **Universal Media Downloader (`yt-dlp` + `ffmpeg`):**
  - Supports **1,000+ platforms** natively, including YouTube, TikTok, Instagram, Facebook, X (Twitter), Reddit, Twitch, Vimeo, and SoundCloud.
  - Automatically downloads `yt-dlp` and `ffmpeg` on first use into the local app data directory, with 1-click self-updates (`yt-dlp -U`).
  - Video quality selection (`4K`, `1440p`, `1080p`, `720p`, `480p`, `Best`), audio extraction (`MP3`, `M4A`, `WAV`, `OPUS`), optional browser cookie support for login-gated posts, and live progress logs.
- **CORS-Free Network Diagnostics:**
  - **HTTP Header Viewer & CORS Tester:** Direct Rust HTTP requests returning real status codes, latency, and complete response headers.
  - **SSL/TLS Certificate Inspector:** Native TLS handshake and X.509 certificate parsing (subject, issuer, validity window, serial).
  - **TCP Port Scanner:** Concurrent async TCP socket scans with per-port latency.
  - **WHOIS & DNS Lookup:** Direct RDAP / TCP port 43 WHOIS queries and DNS record inspection.

### Built-in Universal File Converter
Client-side document and data conversion powered by `mammoth.js`, `pdf.js`, `jsPDF`, and `JSZip`:
- **DOCX** to PDF, HTML, Markdown, TXT
- **PDF** to DOCX (valid OOXML), TXT, Markdown, HTML, PNG pages
- **Markdown / HTML / TXT** to PDF, DOCX, HTML, Markdown, TXT
- **CSV / TSV / JSON** to JSON, CSV, TSV, HTML Table, Markdown Table, PDF, DOCX
- **Images (PNG / JPG / WEBP / GIF / BMP)** to multi-page PDF or converted image formats

---

## Tool Directory (96 Tools)

| Category | Included Utilities |
| :--- | :--- |
| **Files & Data** | Universal File Converter (DOCX ↔ PDF & more), ZIP Compressor, CSV ↔ JSON, YAML ↔ JSON, JSON ↔ TOML, File Info |
| **Design & CSS** | Color Converter (HEX/RGB/HSL/OKLCH/CMYK + shades), CSS Gradient Builder, WCAG Contrast Checker, Box-Shadow & Glassmorphism Generator, Flexbox & Grid Playground, Palette Extractor |
| **Text & Code** | JSON Tools, JSON Structural Diff, JSON Path Explorer, Live HTML/CSS/JS Sandbox, Markdown Editor, Markdown Table Generator, SQL Formatter, HTML Formatter, XML Formatter, JS Minifier, JSON → TypeScript, HTML → JSX, CSS → Inline, Regex Tester, Text Diff, Base64, URL Encode, Case Converter, String Inspector, Slug Generator, Text Sorter, Word Counter, Lorem Ipsum, ASCII Art, Morse Code, Braille |
| **Dev Utilities** | cURL → Fetch/Axios/Python Converter, Chmod Calculator, CIDR/Subnet Calculator, HTTP Status Codes, `.env` ↔ JSON, JWT Generator & Decoder, Hash Generator (SHA-1/256/384/512), UUID v4, Unix Timestamp, Cron Builder & Validator, Number Base, HTML Entities, CSS Minifier, HTTP Header Viewer, CORS Tester, IP Info, DNS Lookup, WHOIS, SSL Checker, Port Scanner, User-Agent Parser, Aspect Ratio, PX ↔ REM |
| **Media & Images** | Media Downloader (`yt-dlp`), Image Cropper, Resize & Crop, Image Compressor, Format Converter (PNG/JPG/WEBP), Image → Base64, Image Metadata, Image Filters, Image Diff, AI Background Remover, ICO Generator, SVG Optimizer, GIF Frame Extractor, Audio Extractor, File Reducer |
| **Calculators** | Unit Converter, Timezone Converter, Loan & Amortization Calculator |
| **Generators** | QR Code Generator, Password Generator, Mock JSON Data, Meta Tags, Open Graph Preview, README Builder, PDF Invoice Generator, Resume Builder, Favicon Generator, Color Blindness Simulator |
| **Productivity** | Stopwatch & World Clock, Multi-Note Scratchpad (autosave + `.md` export), Keyboard Event / Keycode Inspector, Screen & Viewport Info, Pomodoro Timer |

---

## Installation

### Option 1: Desktop App (Recommended)
Download the latest installer directly below or browse all versions on the [GitHub Releases](https://github.com/Yazechi/Toolix/releases) page:

| Platform | Direct Downloads (v2.0.2) |
| :--- | :--- |
| **Windows (x64)** | [Toolix_2.0.2_x64-setup.exe](https://github.com/Yazechi/Toolix/releases/download/v2.0.2/Toolix_2.0.2_x64-setup.exe) · [Toolix_2.0.2_x64_en-US.msi](https://github.com/Yazechi/Toolix/releases/download/v2.0.2/Toolix_2.0.2_x64_en-US.msi) |
| **macOS (Apple Silicon)** | [Toolix_2.0.2_aarch64.dmg](https://github.com/Yazechi/Toolix/releases/download/v2.0.2/Toolix_2.0.2_aarch64.dmg) · [Toolix_aarch64.app.tar.gz](https://github.com/Yazechi/Toolix/releases/download/v2.0.2/Toolix_aarch64.app.tar.gz) |
| **macOS (Intel)** | [Toolix_2.0.2_x64.dmg](https://github.com/Yazechi/Toolix/releases/download/v2.0.2/Toolix_2.0.2_x64.dmg) · [Toolix_x64.app.tar.gz](https://github.com/Yazechi/Toolix/releases/download/v2.0.2/Toolix_x64.app.tar.gz) |
| **Linux (x86_64)** | [Toolix_2.0.2_amd64.AppImage](https://github.com/Yazechi/Toolix/releases/download/v2.0.2/Toolix_2.0.2_amd64.AppImage) · [Toolix_2.0.2_amd64.deb](https://github.com/Yazechi/Toolix/releases/download/v2.0.2/Toolix_2.0.2_amd64.deb) · [Toolix-2.0.2-1.x86_64.rpm](https://github.com/Yazechi/Toolix/releases/download/v2.0.2/Toolix-2.0.2-1.x86_64.rpm) |

No runtime setup required. On first use of the Media Downloader, Toolix automatically downloads `yt-dlp` and `ffmpeg`.

### Option 2: Standalone Browser Mode
Clone or download the repository and open `index.html` directly in any modern browser.

---

## Building from Source

### Prerequisites
- [Node.js](https://nodejs.org/) (v20 or newer)
- [Rust](https://rustup.rs/) (stable toolchain)
- Platform WebView dependencies required by [Tauri v2](https://v2.tauri.app/start/prerequisites/)

### Local Development
```bash
npm install
npm run dev
```

### Production Build
```bash
npm run build
```

For pre-built installers, download directly from the [GitHub Releases](https://github.com/Yazechi/Toolix/releases/latest) page.

---

## Project Structure

```text
Toolix/
├── index.html                        # Self-contained vanilla HTML/CSS/JS frontend (96+ tools)
├── manifest.json                     # PWA manifest
├── sw.js                             # Service worker for offline caching
├── package.json                      # Tauri CLI scripts
├── scripts/
│   └── prepare-dist.mjs              # Copies web assets into dist/ for Tauri bundling
├── src-tauri/
│   ├── Cargo.toml                    # Rust dependencies
│   ├── tauri.conf.json               # Tauri v2 application configuration
│   ├── capabilities/default.json     # Window & event permissions
│   ├── icons/icon.png                # Application icon source
│   └── src/
│       ├── main.rs                   # Desktop entry point
│       └── lib.rs                    # Native network commands & yt-dlp/ffmpeg engine
└── .github/workflows/
    └── release.yml                   # Cross-platform CI/CD release pipeline
```

---

## License

This project is licensed under the **MIT License**. See the [LICENSE](LICENSE) file for full details.
