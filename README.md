# Drive Launcher

A simple Rust CLI that opens local Google Drive files in Google Docs, Sheets, or Slides.

## How It Works

1. Reads the Google Drive for Desktop local SQLite database
2. Maps local file paths to Google Drive file IDs
3. Opens the appropriate Google Workspace URL in your browser

## Building

Requires Rust toolchain. Install from https://rustup.rs/

```powershell
# Debug build
cargo build

# Release build (smaller, optimized)
cargo build --release
```

The binary will be at `target/release/drive-launcher.exe`

## Usage

```powershell
# Basic usage (assumes G:\My Drive as mount point)
drive-launcher.exe "G:\My Drive\Documents\report.docx"

# Specify custom mount point
drive-launcher.exe "H:\My Drive\report.xlsx" "H:\My Drive"
```

## Supported File Types

| Extension | Opens In |
|-----------|----------|
| .docx, .doc, .odt, .rtf, .txt | Google Docs |
| .xlsx, .xls, .ods, .csv | Google Sheets |
| .pptx, .ppt, .odp | Google Slides |

## Project Structure

```
src/
├── main.rs       # CLI entry point
├── drivefs.rs    # Reads DriveFS SQLite database
└── launcher.rs   # Maps extensions to apps, opens URLs
```

## Setting as Default File Handler

To open .docx files with this app by default:

1. Right-click a .docx file → "Open with" → "Choose another app"
2. Select "More apps" → "Look for another app on this PC"
3. Navigate to `drive-launcher.exe`
4. Check "Always use this app"

Repeat for .xlsx and .pptx files.

## License

MIT
