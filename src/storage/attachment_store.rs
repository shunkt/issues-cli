use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, anyhow, bail};

use crate::domain::IssueId;

/// Copies attachment files into a per-issue directory on disk.
pub struct AttachmentStore {
    /// Root attachments directory, e.g. `<data_dir>/attachments`.
    root: PathBuf,
}

impl AttachmentStore {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Copy `src` into `attachments/<issue_id>/<filename>`.
    ///
    /// Returns the stored file name and a path relative to the data directory.
    /// The file name is taken from `src` and validated to prevent path
    /// traversal or directory components from leaking into the destination.
    pub fn save(&self, issue_id: IssueId, src: &Path) -> anyhow::Result<(String, String)> {
        let filename = sanitize_filename(src)?;
        let dir = self.root.join(issue_id.0.to_string());
        fs::create_dir_all(&dir)
            .with_context(|| format!("failed to create attachment directory {}", dir.display()))?;
        let dest = dir.join(&filename);
        fs::copy(src, &dest)
            .with_context(|| format!("failed to copy attachment from {}", src.display()))?;
        let relative = format!("attachments/{}/{}", issue_id.0, filename);
        Ok((filename, relative))
    }
}

/// Extract a safe, single-component file name from `src`.
fn sanitize_filename(src: &Path) -> anyhow::Result<String> {
    let name = src
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| anyhow!("attachment path has no valid file name: {}", src.display()))?;
    if name.is_empty() || name == "." || name == ".." || name.contains('/') || name.contains('\\') {
        bail!("unsafe attachment file name: {name}");
    }
    Ok(name.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> (tempfile::TempDir, AttachmentStore) {
        let tmp = tempfile::tempdir().unwrap();
        let store = AttachmentStore::new(tmp.path().join("attachments"));
        (tmp, store)
    }

    #[test]
    fn copies_file_into_per_issue_dir() {
        let (tmp, store) = store();
        let src = tmp.path().join("diagram.png");
        fs::write(&src, b"binary-bytes").unwrap();

        let (filename, relative) = store.save(IssueId(3), &src).unwrap();

        assert_eq!(filename, "diagram.png");
        assert_eq!(relative, "attachments/3/diagram.png");
        let stored = tmp.path().join("attachments/3/diagram.png");
        assert_eq!(fs::read(stored).unwrap(), b"binary-bytes");
    }

    #[test]
    fn neutralizes_path_traversal_in_source_name() {
        let (tmp, store) = store();
        let nested = tmp.path().join("evil");
        fs::create_dir_all(&nested).unwrap();
        let src = nested.join("payload.bin");
        fs::write(&src, b"x").unwrap();

        // Source path has directory components; only the file name is kept and
        // the file lands inside the per-issue directory.
        let (filename, relative) = store.save(IssueId(1), &src).unwrap();
        assert_eq!(filename, "payload.bin");
        assert_eq!(relative, "attachments/1/payload.bin");
        assert!(tmp.path().join("attachments/1/payload.bin").exists());
    }
}
