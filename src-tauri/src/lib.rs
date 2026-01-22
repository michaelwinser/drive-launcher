pub mod drivefs;
pub mod launcher;

use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use tauri::Manager;

/// Configuration for the application
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Path to the Google Drive mount (e.g., "G:\My Drive" on Windows)
    pub drive_mount_path: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            // Default Windows path - user should configure this
            #[cfg(target_os = "windows")]
            drive_mount_path: PathBuf::from("G:\\My Drive"),

            #[cfg(target_os = "macos")]
            drive_mount_path: PathBuf::from("/Volumes/GoogleDrive/My Drive"),

            #[cfg(target_os = "linux")]
            drive_mount_path: dirs::home_dir()
                .map(|h| h.join("Google Drive"))
                .unwrap_or_else(|| PathBuf::from("/mnt/google-drive")),
        }
    }
}

/// Result of launching a file
#[derive(Debug, Clone, Serialize)]
pub struct LaunchResult {
    pub success: bool,
    pub file_id: Option<String>,
    pub url: Option<String>,
    pub app_name: Option<String>,
    pub error: Option<String>,
}

/// Tauri command to launch a file in Google Workspace
#[tauri::command]
pub fn launch_file(file_path: String, drive_mount_path: String) -> LaunchResult {
    let file_path = Path::new(&file_path);
    let drive_mount = Path::new(&drive_mount_path);

    // Find Google Drive accounts
    let accounts = match drivefs::find_drive_accounts() {
        Ok(accounts) => accounts,
        Err(e) => {
            return LaunchResult {
                success: false,
                file_id: None,
                url: None,
                app_name: None,
                error: Some(format!("Failed to find Google Drive accounts: {}", e)),
            };
        }
    };

    // Try each account's database
    for account in &accounts {
        match drivefs::get_file_id(file_path, drive_mount, &account.db_path) {
            Ok(file_id) => {
                // Get the workspace app type
                let app = match launcher::get_workspace_app(file_path) {
                    Ok(app) => app,
                    Err(e) => {
                        return LaunchResult {
                            success: false,
                            file_id: Some(file_id),
                            url: None,
                            app_name: None,
                            error: Some(e.to_string()),
                        };
                    }
                };

                let url = launcher::build_edit_url(&file_id, app);

                // Open in browser
                if let Err(e) = launcher::open_url(&url) {
                    return LaunchResult {
                        success: false,
                        file_id: Some(file_id),
                        url: Some(url),
                        app_name: Some(app.name().to_string()),
                        error: Some(e.to_string()),
                    };
                }

                return LaunchResult {
                    success: true,
                    file_id: Some(file_id),
                    url: Some(url),
                    app_name: Some(app.name().to_string()),
                    error: None,
                };
            }
            Err(_) => {
                // Try next account
                continue;
            }
        }
    }

    LaunchResult {
        success: false,
        file_id: None,
        url: None,
        app_name: None,
        error: Some("File not found in any Google Drive account".to_string()),
    }
}

/// Tauri command to get list of Google Drive accounts
#[tauri::command]
pub fn get_accounts() -> Vec<String> {
    match drivefs::find_drive_accounts() {
        Ok(accounts) => accounts.into_iter().map(|a| a.account_id).collect(),
        Err(_) => vec![],
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![launch_file, get_accounts])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
