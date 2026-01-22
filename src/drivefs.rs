use rusqlite::{Connection, OpenFlags};
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DriveFsError {
    #[error("DriveFS database not found at {0}")]
    DatabaseNotFound(PathBuf),

    #[error("File not in Google Drive path")]
    NotInDrivePath,

    #[error("File not found in DriveFS database: {0}")]
    FileNotFound(String),

    #[error("SQLite error: {0}")]
    SqliteError(#[from] rusqlite::Error),

    #[error("No Google Drive accounts found")]
    NoAccountsFound,

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// Represents a Google Drive account's local configuration
#[derive(Debug, Clone)]
pub struct DriveAccount {
    pub account_id: String,
    pub db_path: PathBuf,
}

/// Find all Google Drive accounts on this system
pub fn find_drive_accounts() -> Result<Vec<DriveAccount>, DriveFsError> {
    let drivefs_path = get_drivefs_base_path()?;

    if !drivefs_path.exists() {
        return Err(DriveFsError::NoAccountsFound);
    }

    let mut accounts = Vec::new();

    for entry in std::fs::read_dir(&drivefs_path)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            let folder_name = path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");

            // Account folders are long numeric IDs (21 digits)
            if folder_name.len() >= 15 && folder_name.chars().all(|c| c.is_ascii_digit()) {
                let db_path = path.join("metadata_sqlite_db");
                if db_path.exists() {
                    accounts.push(DriveAccount {
                        account_id: folder_name.to_string(),
                        db_path,
                    });
                }
            }
        }
    }

    if accounts.is_empty() {
        Err(DriveFsError::NoAccountsFound)
    } else {
        Ok(accounts)
    }
}

/// Get the base path where Google DriveFS stores its data
fn get_drivefs_base_path() -> Result<PathBuf, DriveFsError> {
    #[cfg(target_os = "windows")]
    {
        if let Some(local_app_data) = dirs::data_local_dir() {
            return Ok(local_app_data.join("Google").join("DriveFS"));
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(home) = dirs::home_dir() {
            return Ok(home.join("Library").join("Application Support").join("Google").join("DriveFS"));
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Some(home) = dirs::home_dir() {
            return Ok(home.join(".config").join("Google").join("DriveFS"));
        }
    }

    Err(DriveFsError::NoAccountsFound)
}

/// Given a local file path and a drive mount path, find the Google Drive file ID
pub fn get_file_id(
    local_path: &Path,
    drive_mount_path: &Path,
    db_path: &Path,
) -> Result<String, DriveFsError> {
    // Normalize paths for case-insensitive comparison on Windows
    #[cfg(target_os = "windows")]
    let relative_path = {
        let local_str = local_path.to_string_lossy().to_lowercase();
        let mount_str = drive_mount_path.to_string_lossy().to_lowercase();

        if !local_str.starts_with(&mount_str) {
            return Err(DriveFsError::NotInDrivePath);
        }

        // Get the part after the mount point using the original path
        let suffix_len = mount_str.len();
        let original_str = local_path.to_string_lossy();
        let relative_str = original_str[suffix_len..].trim_start_matches('\\').trim_start_matches('/');
        PathBuf::from(relative_str)
    };

    #[cfg(not(target_os = "windows"))]
    let relative_path = local_path
        .strip_prefix(drive_mount_path)
        .map_err(|_| DriveFsError::NotInDrivePath)?
        .to_path_buf();

    let path_components: Vec<&str> = relative_path
        .as_path()
        .components()
        .filter_map(|c| {
            if let std::path::Component::Normal(s) = c {
                s.to_str()
            } else {
                None
            }
        })
        .collect();

    // Open database in read-only mode to avoid locking issues
    let conn = Connection::open_with_flags(
        db_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;

    // Find the file by traversing the folder hierarchy
    traverse_path(&conn, &path_components)
}

/// Traverse the folder hierarchy in the database to find the file ID
fn traverse_path(conn: &Connection, path_components: &[&str]) -> Result<String, DriveFsError> {
    // Start from root level (items with parent=None)
    // First component should be "My Drive" or "Shared drives"

    if path_components.is_empty() {
        return Err(DriveFsError::FileNotFound("Empty path".to_string()));
    }

    let mut current_stable_id: Option<i64> = None;

    for (i, component) in path_components.iter().enumerate() {
        let is_last = i == path_components.len() - 1;

        let result: Option<(i64, String, bool)> = if current_stable_id.is_none() {
            // Look for root-level items (parent=None)
            let query = r#"
                SELECT i.stable_id, i.id, i.is_folder
                FROM items i
                LEFT JOIN stable_parents sp ON i.stable_id = sp.item_stable_id
                WHERE i.local_title = ?1
                  AND i.trashed = 0
                  AND sp.parent_stable_id IS NULL
                ORDER BY i.stable_id
                LIMIT 1
            "#;

            conn.query_row(query, [*component], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            }).ok()
        } else {
            // Look for this component as a child of current_stable_id
            let query = r#"
                SELECT i.stable_id, i.id, i.is_folder
                FROM items i
                JOIN stable_parents sp ON i.stable_id = sp.item_stable_id
                WHERE i.local_title = ?1
                  AND i.trashed = 0
                  AND sp.parent_stable_id = ?2
                ORDER BY i.stable_id
                LIMIT 1
            "#;

            conn.query_row(
                query,
                rusqlite::params![*component, current_stable_id.unwrap()],
                |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?))
                }
            ).ok()
        };

        match result {
            Some((stable_id, cloud_id, is_folder)) => {
                if is_last {
                    // Found the target file/folder
                    return Ok(cloud_id);
                } else if is_folder {
                    // Continue traversing into this folder
                    current_stable_id = Some(stable_id);
                } else {
                    // Expected folder but found file
                    return Err(DriveFsError::FileNotFound(
                        format!("'{}' is not a folder", component)
                    ));
                }
            }
            None => {
                return Err(DriveFsError::FileNotFound(
                    format!("Path component '{}' not found", component)
                ));
            }
        }
    }

    Err(DriveFsError::FileNotFound("Path traversal failed".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_drive_accounts() {
        // This test only works on systems with Google Drive installed
        match find_drive_accounts() {
            Ok(accounts) => {
                println!("Found {} accounts", accounts.len());
                for acc in &accounts {
                    println!("  Account: {} at {:?}", acc.account_id, acc.db_path);
                }
            }
            Err(e) => {
                println!("No accounts found (expected on CI): {}", e);
            }
        }
    }
}
