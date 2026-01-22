# Drive Launcher - Project Guide

## Overview

A pure Rust CLI that opens local Google Drive files (.docx, .xlsx, .pptx) in Google Docs, Sheets, or Slides.

## How It Works

1. User runs: `drive-launcher.exe "G:\My Drive\report.docx"`
2. App reads the DriveFS SQLite database (`%LOCALAPPDATA%\Google\DriveFS\<account_id>\metadata_sqlite_db`)
3. Maps the local file path to a Google Drive file ID by traversing folder hierarchy
4. Opens `https://docs.google.com/document/d/{fileId}/edit` in the default browser

## Project Structure

```
src/
├── main.rs       # CLI entry point, argument parsing
├── drivefs.rs    # Reads DriveFS SQLite database to get file IDs
└── launcher.rs   # Maps extensions to apps, builds URLs, opens browser
```

## Key Files

- **drivefs.rs** - Core logic that traverses the `items` and `stable_parents` tables to map paths to file IDs
- **launcher.rs** - Extension mapping (.docx→Docs, .xlsx→Sheets, .pptx→Slides)
- **main.rs** - Simple CLI that ties it together

## Building

```powershell
cargo build --release
```

Binary will be at `target/release/drive-launcher.exe`

## Current Status

This is a PoC. The core path-to-fileId lookup is implemented but needs testing against a real DriveFS database.

## Next Steps

1. **Test on Windows** - Verify DriveFS database path and schema match expectations
2. **File association** - Register as default handler for .docx/.xlsx/.pptx
3. **Configuration file** - Allow setting Drive mount path without CLI arg
4. **Error messages** - Improve user feedback when file not found
5. **Logging** - Add debug logging for troubleshooting

## DriveFS Database Details

Location: `%LOCALAPPDATA%\Google\DriveFS\<21-digit-account-id>\metadata_sqlite_db`

Key tables:
- `items` - Contains `stable_id`, `id` (cloud file ID), `local_title`, `is_folder`, `trashed`
- `stable_parents` - Links items via `item_stable_id` and `parent_stable_id`

The `id` column in `items` is the Google Drive file ID needed for the URL.

## Dependencies

- `rusqlite` - SQLite database access (bundled, no system SQLite needed)
- `open` - Cross-platform URL opening
- `dirs` - Platform-specific directory paths
- `thiserror` - Error handling
