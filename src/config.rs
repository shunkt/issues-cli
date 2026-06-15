//! Data-directory resolution. The location defaults to `./.issues` and can be
//! overridden with the `ISSUES_CLI_DIR` environment variable.

use anyhow::Context;
use std::path::PathBuf;

pub const ENV_DATA_DIR: &str = "ISSUES_CLI_DIR";
pub const DEFAULT_DATA_DIR: &str = ".issues";

/// Resolved on-disk locations used by the CLI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    pub data_dir: PathBuf,
    pub db_path: PathBuf,
    pub attachments_dir: PathBuf,
}

/// Resolve paths from the environment (or the default) and create the
/// directories if they do not yet exist.
pub fn resolve_paths() -> anyhow::Result<Paths> {
    let data_dir = std::env::var_os(ENV_DATA_DIR)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_DATA_DIR));
    ensure_dirs(data_dir)
}

/// Create the data and attachment directories under `data_dir` and return the
/// derived [`Paths`].
fn ensure_dirs(data_dir: PathBuf) -> anyhow::Result<Paths> {
    std::fs::create_dir_all(&data_dir)
        .with_context(|| format!("failed to create data directory {}", data_dir.display()))?;
    let attachments_dir = data_dir.join("attachments");
    std::fs::create_dir_all(&attachments_dir).with_context(|| {
        format!(
            "failed to create attachments directory {}",
            attachments_dir.display()
        )
    })?;
    let db_path = data_dir.join("issues.db");
    Ok(Paths {
        data_dir,
        db_path,
        attachments_dir,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_data_and_attachment_dirs() {
        let tmp = tempfile::tempdir().unwrap();
        let data_dir = tmp.path().join("store");

        let paths = ensure_dirs(data_dir.clone()).unwrap();

        assert!(paths.data_dir.is_dir());
        assert!(paths.attachments_dir.is_dir());
        assert_eq!(paths.db_path, data_dir.join("issues.db"));
        assert_eq!(paths.attachments_dir, data_dir.join("attachments"));
    }
}
