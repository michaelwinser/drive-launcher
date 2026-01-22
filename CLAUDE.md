# Drive Launcher - Project Guide

## Overview

A pure Rust CLI that opens local Google Drive files (.docx, .xlsx, .pptx) in Google Docs, Sheets, or Slides.

## How It Works

1. User runs: `drive-launcher.exe "G:\My Drive\report.docx"`
2. App reads the DriveFS SQLite database (`%LOCALAPPDATA%\Google\DriveFS\<account_id>\metadata_sqlite_db`)
3. Maps the local file path to a Google Drive file ID by traversing folder hierarchy
   - Strips the mount point (default: `G:\`) to get relative path
   - Traverses through "My Drive" or "Shared drives" folders in the database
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

**Working!** The core functionality is complete and tested on Windows:
- Successfully reads DriveFS database and maps file paths to Google Drive IDs
- Opens .docx, .xlsx, .pptx files in Google Docs/Sheets/Slides
- Handles nested folder structures
- Works with multiple Google accounts

**Note:** Files must be synced to the local DriveFS database. Google Drive streams files by default, so files may need to be marked "Available offline" or accessed once before they appear in the database.

## Next Steps

1. **File association** - Register as default handler for .docx/.xlsx/.pptx files in Windows
2. **Configuration file** - Allow setting Drive mount path (default is G:\)
3. **Better error messages** - Help users understand when files aren't synced
4. **Support Google Docs native files** - Handle .gdoc/.gsheet/.gslides file stubs

## DriveFS Database Details

Location: `%LOCALAPPDATA%\Google\DriveFS\<21-digit-account-id>\metadata_sqlite_db`

Key tables:
- `items` - Contains `stable_id`, `id` (cloud file ID), `local_title`, `is_folder`, `trashed`
- `stable_parents` - Links items via `item_stable_id` and `parent_stable_id`

The `id` column in `items` is the Google Drive file ID needed for the URL.

**File System Structure:**
- Google Drive mounts at `G:\` (configurable)
- Under `G:\` you have:
  - `G:\My Drive\` - Your personal files
  - `G:\Shared drives\` - Team/shared drives (if any)
- In the database, "My Drive" and "Shared drives" are folders with `parent_stable_id = NULL` (root level)
- The tool traverses from root, through these folders, to find your files

## Dependencies

- `rusqlite` - SQLite database access (bundled, no system SQLite needed)
- `open` - Cross-platform URL opening
- `dirs` - Platform-specific directory paths
- `thiserror` - Error handling
