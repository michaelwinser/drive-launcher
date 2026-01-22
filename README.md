# Drive Launcher

A Tauri application that opens local Google Drive files in Google Docs, Sheets, or Slides.

## How It Works

1. Reads the Google Drive for Desktop local SQLite database (`metadata_sqlite_db`)
2. Maps local file paths to Google Drive file IDs
3. Opens the appropriate Google Workspace URL in your browser

## Development

### Prerequisites

- Node.js 18+
- Rust toolchain (stable)
- Google Drive for Desktop installed and syncing

### Using DevContainer (Recommended)

Open this folder in VS Code and use "Reopen in Container" for a fully configured development environment.

### Local Development

```bash
# Install dependencies
npm install

# Run in development mode
npm run tauri dev

# Build for production
npm run tauri build
```

## Project Structure

```
drive-launcher/
├── .devcontainer/          # Development container config
├── src/                    # Frontend (HTML/JS)
│   ├── index.html
│   └── main.js
├── src-tauri/              # Rust backend
│   ├── src/
│   │   ├── main.rs         # Entry point
│   │   ├── lib.rs          # Tauri commands
│   │   ├── drivefs.rs      # SQLite database reader
│   │   └── launcher.rs     # URL builder
│   ├── Cargo.toml
│   └── tauri.conf.json
└── package.json
```

## Configuration

The app needs to know your Google Drive mount path:
- **Windows**: Typically `G:\My Drive` or similar
- **macOS**: `/Volumes/GoogleDrive/My Drive`

## Supported File Types

| Extension | Opens In |
|-----------|----------|
| .docx, .doc, .odt, .rtf, .txt | Google Docs |
| .xlsx, .xls, .ods, .csv | Google Sheets |
| .pptx, .ppt, .odp | Google Slides |

## Cross-Compiling for Windows

From the devcontainer:

```bash
npm run tauri build -- --target x86_64-pc-windows-gnu
```

## License

MIT
