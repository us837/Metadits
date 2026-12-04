# Metadits

Metadits is an offline desktop application for inspecting and editing local file
timestamps. Files are read and written on the device; no upload or network
service is used.

sudo apt install ./src-tauri/target/release/bundle/deb/*.deb

chmod +x src-tauri/target/release/bundle/appimage/*.AppImage
./src-tauri/target/release/bundle/appimage/*.AppImage

## What it edits

- Every file: filesystem modified and accessed timestamps.
- Windows: filesystem creation timestamp.
- PDF files: embedded PDF creation and modification dates, plus the supported
  filesystem timestamps above.

On Linux, filesystem creation timestamps are not writable through the standard
filesystem APIs used by Metadits. For non-PDF files the creation date is shown
as read-only rather than implying it will be changed. PDF creation dates remain
editable because they are stored inside the PDF.

Date values are displayed and entered as UTC using `YYYY-MM-DD HH:MM:SS`.
Saving creates a separate copy; the selected source file is not modified.

## Development

Prerequisites: Node.js/npm, Rust, and the platform dependencies required by
[Tauri 2](https://tauri.app/start/prerequisites/).

```sh
npm install
npm run tauri dev
```

Create a production bundle with:

```sh
npm run tauri build
```

Run the frontend production build and Rust tests independently with:

```sh
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
```
