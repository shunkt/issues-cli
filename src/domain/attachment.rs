use chrono::{DateTime, Utc};

use super::IssueId;

/// Metadata for a file stored on disk under the attachments directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attachment {
    pub id: i64,
    pub issue_id: IssueId,
    /// Original file name as stored on disk.
    pub filename: String,
    /// Path relative to the data directory, e.g. `attachments/3/diagram.png`.
    pub path: String,
    pub created_at: DateTime<Utc>,
}
