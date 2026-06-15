use chrono::{DateTime, Utc};

use super::IssueId;

/// A comment attached to an issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
    pub id: i64,
    pub issue_id: IssueId,
    pub body: String,
    pub created_at: DateTime<Utc>,
}
