mod drivefs;
mod launcher;

use std::env;
use std::path::{Path, PathBuf};
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Drive Launcher - Open Google Drive files in Google Workspace");
        eprintln!();
        eprintln!("Usage: {} <file-path> [drive-mount-path]", args[0]);
        eprintln!();
        eprintln!("Examples:");
        eprintln!("  {} \"G:\\My Drive\\report.docx\"", args[0]);
        eprintln!("  {} \"G:\\My Drive\\Taxes\\2024\\return.xlsx\"", args[0]);
        eprintln!("  {} \"G:\\Shared drives\\Team\\file.pptx\"", args[0]);
        eprintln!();
        eprintln!("If drive-mount-path is not specified, defaults to G:\\");
        process::exit(1);
    }

    let file_path = PathBuf::from(&args[1]);
    let drive_mount = if args.len() >= 3 {
        PathBuf::from(&args[2])
    } else {
        default_drive_mount()
    };

    if let Err(e) = run(&file_path, &drive_mount) {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}

fn run(file_path: &Path, drive_mount: &Path) -> Result<(), Box<dyn std::error::Error>> {
    // Find Google Drive accounts
    let accounts = drivefs::find_drive_accounts()?;

    if accounts.is_empty() {
        return Err("No Google Drive accounts found. Is Google Drive for Desktop installed?".into());
    }

    // Try each account's database until we find the file
    let mut last_error = None;
    for account in &accounts {
        match drivefs::get_file_id(file_path, drive_mount, &account.db_path) {
            Ok(file_id) => {
                // Get the workspace app type
                let app = launcher::get_workspace_app(file_path)?;
                let url = launcher::build_edit_url(&file_id, app);

                println!("Opening {} in {}...", file_path.display(), app.name());
                println!("URL: {}", url);

                launcher::open_url(&url)?;
                return Ok(());
            }
            Err(e) => {
                last_error = Some(e);
                continue;
            }
        }
    }

    Err(last_error
        .map(|e| format!("File not found: {}", e))
        .unwrap_or_else(|| "File not found in any Google Drive account".to_string())
        .into())
}

fn default_drive_mount() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        PathBuf::from("G:\\")
    }

    #[cfg(target_os = "macos")]
    {
        PathBuf::from("/Volumes/GoogleDrive")
    }

    #[cfg(target_os = "linux")]
    {
        dirs::home_dir()
            .map(|h| h.join("Google Drive"))
            .unwrap_or_else(|| PathBuf::from("/mnt/google-drive"))
    }
}
