use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum LauncherError {
    #[error("Unsupported file type: {0}")]
    UnsupportedFileType(String),

    #[error("Failed to open URL: {0}")]
    OpenError(String),
}

/// The type of Google Workspace application
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WorkspaceApp {
    Docs,
    Sheets,
    Slides,
}

impl WorkspaceApp {
    /// Get the base URL for this workspace app
    pub fn base_url(&self) -> &'static str {
        match self {
            WorkspaceApp::Docs => "https://docs.google.com/document/d",
            WorkspaceApp::Sheets => "https://docs.google.com/spreadsheets/d",
            WorkspaceApp::Slides => "https://docs.google.com/presentation/d",
        }
    }

    /// Get the display name
    pub fn name(&self) -> &'static str {
        match self {
            WorkspaceApp::Docs => "Google Docs",
            WorkspaceApp::Sheets => "Google Sheets",
            WorkspaceApp::Slides => "Google Slides",
        }
    }
}

/// Determine the workspace app based on file extension
pub fn get_workspace_app(file_path: &Path) -> Result<WorkspaceApp, LauncherError> {
    let extension = file_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();

    match extension.as_str() {
        // Word documents
        "docx" | "doc" | "odt" | "rtf" | "txt" => Ok(WorkspaceApp::Docs),

        // Spreadsheets
        "xlsx" | "xls" | "ods" | "csv" | "tsv" => Ok(WorkspaceApp::Sheets),

        // Presentations
        "pptx" | "ppt" | "odp" => Ok(WorkspaceApp::Slides),

        // Native Google formats (shortcuts)
        "gdoc" => Ok(WorkspaceApp::Docs),
        "gsheet" => Ok(WorkspaceApp::Sheets),
        "gslides" => Ok(WorkspaceApp::Slides),

        _ => Err(LauncherError::UnsupportedFileType(extension)),
    }
}

/// Build a Google Workspace URL for editing a file
pub fn build_edit_url(file_id: &str, app: WorkspaceApp) -> String {
    format!("{}/{}/edit", app.base_url(), file_id)
}

/// Build a Google Workspace URL for viewing a file (read-only)
pub fn build_view_url(file_id: &str, app: WorkspaceApp) -> String {
    format!("{}/{}/view", app.base_url(), file_id)
}

/// Open a URL in the default browser
pub fn open_url(url: &str) -> Result<(), LauncherError> {
    open::that(url).map_err(|e| LauncherError::OpenError(e.to_string()))
}

/// High-level function to open a file in Google Workspace
pub fn launch_workspace_editor(file_id: &str, file_path: &Path) -> Result<String, LauncherError> {
    let app = get_workspace_app(file_path)?;
    let url = build_edit_url(file_id, app);

    open_url(&url)?;

    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_get_workspace_app() {
        assert_eq!(
            get_workspace_app(Path::new("test.docx")).unwrap(),
            WorkspaceApp::Docs
        );
        assert_eq!(
            get_workspace_app(Path::new("test.xlsx")).unwrap(),
            WorkspaceApp::Sheets
        );
        assert_eq!(
            get_workspace_app(Path::new("test.pptx")).unwrap(),
            WorkspaceApp::Slides
        );
    }

    #[test]
    fn test_build_edit_url() {
        let url = build_edit_url("abc123", WorkspaceApp::Docs);
        assert_eq!(url, "https://docs.google.com/document/d/abc123/edit");
    }

    #[test]
    fn test_unsupported_extension() {
        let result = get_workspace_app(Path::new("test.exe"));
        assert!(result.is_err());
    }
}
