# Root Path Issue - Handoff Document

## Problem Summary

The drive-launcher tool needs to correctly map local Google Drive file paths to Google Drive file IDs by querying the DriveFS SQLite database. The main issue is understanding and correctly handling the relationship between:
1. The filesystem mount point (where Google Drive appears on disk)
2. The database structure (how files are organized in the SQLite database)

## Google Drive File System Structure

**Key Discovery:**
- Google Drive mounts at `G:\` on Windows
- Under `G:\` there are folders:
  - `G:\My Drive\` - User's personal files
  - `G:\Shared drives\` - Shared/team drives (if any)
- In the DriveFS database:
  - "My Drive" is a folder with `parent_stable_id = NULL` (root level)
  - Files in `G:\My Drive\` are children of the "My Drive" database entry
  - Similarly, "Shared drives" would also be at root level

## Database Structure

Database location: `%LOCALAPPDATA%\Google\DriveFS\<account-id>\metadata_sqlite_db`

Tables:
- `items` - Contains file/folder metadata
  - `stable_id` - Local database ID
  - `id` - Google Drive cloud file ID (needed for URLs)
  - `local_title` - File/folder name
  - `is_folder` - Boolean
  - `trashed` - Boolean
- `stable_parents` - Parent-child relationships
  - `item_stable_id` - Child's stable_id
  - `parent_stable_id` - Parent's stable_id (NULL for root items)

Example from actual database:
```
stable_id=101, cloud_id=0AKC4LRmB8KEoUk9PVA, title='My Drive', is_folder=true, parent=None
stable_id=106, cloud_id=0B6C4LRmB8KEodE9pTm5vY2JzcHRfREdZUjFWMkc3QUdlTkl3, title='AMCT.xlsx', parent=Some(101)
```

## Important Discovery: File Streaming

**NOT all files visible in the filesystem are in the database!**

Google Drive uses "streaming" - files appear in File Explorer but may not be fully synced to the local DriveFS database unless they:
1. Were recently accessed
2. Are marked "Available offline"
3. Are being cached

Example: `TestExcelDeleteThis.xlsx` was visible at `G:\My Drive\TestExcelDeleteThis.xlsx` but NOT in the database.

## Current Implementation

The tool should:
1. Take a file path like `G:\My Drive\Taxes\2005\file.xlsx`
2. Strip the mount point (`G:\`) to get `My Drive\Taxes\2005\file.xlsx`
3. Split into components: `["My Drive", "Taxes", "2005", "file.xlsx"]`
4. Traverse the database:
   - Find "My Drive" at root level (parent=NULL)
   - Find "Taxes" as child of "My Drive"
   - Find "2005" as child of "Taxes"
   - Find "file.xlsx" as child of "2005"
5. Return the cloud file ID

## Code Changes Made

### drivefs.rs - traverse_path()
Changed to start from root level (parent=NULL) instead of hardcoding "My Drive":

```rust
// Look for root-level items when current_stable_id is None
if current_stable_id.is_none() {
    // Query: parent_stable_id IS NULL
} else {
    // Query: parent_stable_id = current_stable_id
}
```

### main.rs - default_drive_mount()
Changed default from `G:\My Drive` to `G:\`:

```rust
#[cfg(target_os = "windows")]
{
    PathBuf::from("G:\\")
}
```

### Case Sensitivity Fix (attempted)
Added Windows-specific path normalization to handle `g:\` vs `G:\`:

```rust
#[cfg(target_os = "windows")]
let relative_path = {
    let local_str = local_path.to_string_lossy().to_lowercase();
    let mount_str = drive_mount_path.to_string_lossy().to_lowercase();
    // ... case-insensitive comparison
};
```

## Test Results

### Working Cases
```powershell
# Works when explicitly specifying mount point
target\debug\drive-launcher.exe "g:\My Drive\Book.xlsx" "g:\"
# Output: Opens in Google Sheets successfully
```

### Failing Cases
```powershell
# Fails with default mount point
target\debug\drive-launcher.exe "g:\My Drive\Book.xlsx"
# Error: File not found: Path component 'Book.xlsx' not found
```

The failure suggests either:
1. Case sensitivity issue not fully resolved
2. Path stripping not working correctly
3. Files not synced to database (but Book.xlsx was confirmed in database as shown in inspect_db output)

## Files to Check/Update on Windows

Key files that were modified:
- `src/drivefs.rs` - Core lookup logic
- `src/main.rs` - Default mount path and CLI
- `Cargo.toml` - Added inspect_db binary
- `src/bin/inspect_db.rs` - Diagnostic tool

## Diagnostic Tool

Use the inspect_db tool to see what's in the database:

```powershell
cargo build --bin inspect_db
.\target\debug\inspect_db.exe
```

This shows:
- Database schema
- Root-level items
- What files are actually synced
- Whether specific files exist in database

## Next Steps for Fixing

1. **Verify file sync on Windows:**
   ```powershell
   # Check which files exist
   dir "g:\My Drive\*.xlsx"

   # Run diagnostic
   .\target\debug\inspect_db.exe

   # See if Book.xlsx is in the output
   ```

2. **Add debug output temporarily:**
   ```rust
   // In drivefs.rs get_file_id()
   eprintln!("DEBUG: local_path = {:?}", local_path);
   eprintln!("DEBUG: drive_mount_path = {:?}", drive_mount_path);
   eprintln!("DEBUG: relative_path = {:?}", relative_path);
   eprintln!("DEBUG: path_components = {:?}", path_components);
   ```

3. **Test with both lowercase and uppercase:**
   ```powershell
   .\target\debug\drive-launcher.exe "G:\My Drive\Book.xlsx"
   .\target\debug\drive-launcher.exe "g:\My Drive\Book.xlsx"
   ```

4. **Verify the path components are correct:**
   Should be `["My Drive", "Book.xlsx"]` not `["My Drive\\Book.xlsx"]` or similar

5. **Check case sensitivity in database queries:**
   The database query uses `WHERE i.local_title = ?1` - this might be case-sensitive
   May need to use `WHERE LOWER(i.local_title) = LOWER(?1)`

## Known Working Configuration

When tested with explicit mount point, this worked:
```powershell
.\target\debug\drive-launcher.exe "g:\My Drive\Book.xlsx" "g:\"
```

This proves:
- Database lookup logic works
- File traversal works
- URL generation works

The issue is specifically with the default mount path handling.

## Questions to Answer

1. Is the case sensitivity fix actually working?
2. Is `strip_prefix` working correctly with the normalized paths?
3. Are there any trailing/leading slashes causing issues?
4. Should we just canonicalize paths on Windows to handle all these edge cases?

## Recommended Fix Approach

Consider using Windows path canonicalization:
```rust
#[cfg(target_os = "windows")]
let local_path_canonical = local_path.canonicalize()?;
let mount_path_canonical = drive_mount_path.canonicalize()?;
// Then use these for strip_prefix
```

Or use a more robust path comparison that handles:
- Case insensitivity
- Forward vs backward slashes
- Trailing slashes
- Relative vs absolute paths
