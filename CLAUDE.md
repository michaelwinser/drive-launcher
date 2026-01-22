# Drive Launcher - Project Guide

## Overview

A Tauri application that opens local Google Drive files (.docx, .xlsx, .pptx) in Google Docs, Sheets, or Slides instead of Microsoft Office.

## How It Works

1. User double-clicks a file in Google Drive for Desktop
2. App reads the DriveFS SQLite database (`%LOCALAPPDATA%\Google\DriveFS\<account_id>\metadata_sqlite_db`)
3. Maps the local file path to a Google Drive file ID
4. Opens `https://docs.google.com/document/d/{fileId}/edit` (or sheets/slides) in the browser

## Project Structure

```
src-tauri/src/
├── main.rs        # Entry point
├── lib.rs         # Tauri commands (launch_file, get_accounts)
├── drivefs.rs     # Reads DriveFS SQLite database to get file IDs
└── launcher.rs    # Maps extensions to apps, builds URLs, opens browser
```

## Key Files

- **drivefs.rs** - Core logic that traverses the `items` and `stable_parents` tables to map paths to file IDs
- **launcher.rs** - Extension mapping (.docx→Docs, .xlsx→Sheets, .pptx→Slides)
- **src/index.html** - Simple test UI for manual testing

## Building on Windows

```powershell
# Prerequisites: Node.js 18+, Rust toolchain
npm install
npm run tauri dev    # Development
npm run tauri build  # Production build
```

## Current Status

This is a PoC. The core path-to-fileId lookup is implemented but untested against a real DriveFS database.

## Next Steps

1. **Test on Windows** - Verify DriveFS database path and schema
2. **File association** - Register as handler for .docx/.xlsx/.pptx (see research in plan file)
3. **Configuration** - Add UI to set Drive mount path (currently hardcoded to `G:\My Drive`)
4. **PWA support** - Detect and launch Chrome PWA instead of browser (optional)
5. **Error handling** - Better user feedback when file not found or Drive not syncing

## DriveFS Database Details

Location: `%LOCALAPPDATA%\Google\DriveFS\<21-digit-account-id>\metadata_sqlite_db`

Key tables:
- `items` - Contains `stable_id`, `id` (cloud file ID), `local_title`, `is_folder`, `trashed`
- `stable_parents` - Links items via `item_stable_id` and `parent_stable_id`

The `id` column in `items` is the Google Drive file ID needed for the URL.

## Dependencies

- `rusqlite` - SQLite database access
- `open` - Cross-platform URL opening
- `tauri` - Application framework
- `dirs` - Platform-specific directory paths
