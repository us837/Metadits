<div align="center">

# Metadits

**Fast, private, 100% offline desktop file metadata & timestamp editor.**

Built with **Tauri v2**, **Rust**, and **TypeScript** for Linux and Windows.

[![Website](https://img.shields.io/badge/Website-metadits.pages.dev-e04f16?style=for-the-badge)](https://metadits.pages.dev/)
[![Release](https://img.shields.io/badge/Release-v0.1.0-3b1d4a?style=for-the-badge)](https://github.com/us837/Metadits/releases)
[![Built with Tauri](https://img.shields.io/badge/Built%20with-Tauri%20v2-24C8DB?style=for-the-badge&logo=tauri&logoColor=white)](https://tauri.app/)
[![Rust](https://img.shields.io/badge/Backend-Rust-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg?style=for-the-badge)](LICENSE)

[Live Download Page](https://metadits.pages.dev/) • [Features](#-features) • [Installation](#-installation) • [Platform Behavior](#-platform-timestamp-behavior) • [Build from Source](#-building-from-source) • [Contributing](#-contributing)

</div>

---

## ✨ Overview

**Metadits** lets you inspect and rewrite local file creation and modification timestamps directly on your computer—without uploading sensitive documents to third-party websites.

Unlike basic filesystem touch utilities, Metadits updates **both** OS-level file timestamps and **embedded PDF metadata** (`/CreationDate` and `/ModDate` inside the PDF `/Info` dictionary), ensuring your edited dates persist even after sharing files via email, chat, or cloud drives.

---

## 🚀 Features

- **100% Offline & Private:** Zero cloud uploads, zero telemetry, zero accounts. Everything happens locally in Rust.
- **Embedded PDF Metadata Writing:** Uses [`lopdf`](https://crates.io/crates/lopdf) to read and rewrite internal PDF `/CreationDate` and `/ModDate` tags (`D:YYYYMMDDHHmmSSZ`) so timestamps travel inside the file.
- **Cross-Platform Filesystem Timestamps:** Updates OS timestamps via Rust's `std::fs::FileTimes` (and `FileTimesExt::set_created` on Windows NTFS).
- **Non-Destructive "Save As" Flow:** Protects your original file from accidental overwrites by exporting a fresh copy to a chosen path.
- **Lightweight Native Binary:** Powered by Tauri v2—no bundled Chromium overhead, low memory footprint, and instant startup.
- **Keyboard-Accessible UI:** Click or tab into any editable timestamp row, edit in UTC (`YYYY-MM-DD HH:MM:SS`), and press `Enter` to confirm.

---

## 📦 Installation

Download prebuilt packages from the **[Official Website](https://metadits.pages.dev/)** or **[GitHub Releases](https://github.com/us837/Metadits/releases)**:

### Linux (`x86_64`)

| Package | Best For | Install / Run |
| :--- | :--- | :--- |
| **`.AppImage`** | Universal (all distros) | `chmod +x metadits_0.1.0_amd64.AppImage && ./metadits_0.1.0_amd64.AppImage` |
| **`.deb`** | Ubuntu, Debian, Linux Mint, Pop!_OS | `sudo apt install ./metadits_0.1.0_amd64.deb` |
| **`.rpm`** | Fedora, RHEL, CentOS, openSUSE | `sudo dnf install ./metadits-0.1.0-1.x86_64.rpm` |

### Windows (`x64`)
- Windows `.msi` and `.exe` (NSIS) installers are supported by the codebase and planned for upcoming release builds (or can be built locally using the steps below).

---

## 🖥️ Platform Timestamp Behavior

Operating systems handle filesystem creation dates differently at the kernel/inode level, whereas internal document tags live inside the file bytes:

| Target Layer | Linux (`ext4` / `Btrfs`) | Windows (`NTFS`) |
| :--- | :---: | :---: |
| **PDF Internal `/CreationDate` & `/ModDate`** | ✅ Editable & Persistent | ✅ Editable & Persistent |
| **OS Modified Time (`mtime`)** | ✅ Editable | ✅ Editable |
| **OS Accessed Time (`atime`)** | ✅ Editable | ✅ Editable |
| **OS Filesystem Creation Time (`birthtime`)** | 🔒 Read-only (OS/filesystem restriction) | ✅ Editable (`FileTimesExt::set_created`) |

> **Tip:** When sharing PDFs across devices or messaging apps, embedded PDF metadata (`/CreationDate` & `/ModDate`) is what PDF viewers and document inspectors display—and Metadits updates it on both Linux and Windows.

---

## 🛠️ Building from Source

### Prerequisites
- [Node.js](https://nodejs.org/) (v18+) & `npm`
- [Rust & Cargo](https://rustup.rs/) (stable toolchain)
- [Tauri v2 System Prerequisites](https://v2.tauri.app/start/prerequisites/) (e.g., `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `librsvg2-dev` on Debian/Ubuntu)

### Setup & Development

```bash
# 1. Clone the repository
git clone https://github.com/us837/Metadits.git
cd Metadits

# 2. Install frontend dependencies
npm install

# 3. Run in development mode
npm run tauri dev
```

### Production Release Build & Tests

```bash
# Run Rust backend unit & integration tests
cargo test --manifest-path src-tauri/Cargo.toml

# Build production desktop installers
npm run tauri build
```

Generated bundles will appear in `src-tauri/target/release/bundle/`.

---

## 📁 Project Structure

```text
Metadits/
├── landing/              # Static landing & download page (hosted at metadits.pages.dev)
│   └── index.html
├── src/                  # Frontend TypeScript & CSS for the Tauri desktop app
│   ├── main.ts
│   └── styles.css
├── src-tauri/            # Rust backend, Tauri commands & PDF/OS metadata logic
│   ├── src/
│   │   ├── lib.rs
│   │   ├── main.rs
│   │   └── metadata.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── index.html            # Desktop app HTML entry point
├── package.json
└── README.md
```

---

## 🤝 Contributing

Contributions, bug reports, and feature ideas are welcome!

1. **Fork** the repository and create a feature branch (`git checkout -b feat/exif-support`).
2. **Make your changes** and ensure frontend build + Rust tests pass (`npm run build && cargo test --manifest-path src-tauri/Cargo.toml`).
3. **Open a Pull Request** describing what you changed and why.

### Ideas for Future Contributions
- EXIF / XMP date editing for `.jpg`, `.png`, and `.webp` images
- Office Open XML (`docProps/core.xml`) timestamp editing for `.docx` / `.xlsx`
- Batch file processing mode
- Automated GitHub Actions release builds for Linux, Windows, and macOS

---

## 📄 License

This project is open source and available under the **MIT License**. See [`LICENSE`](LICENSE) for details.