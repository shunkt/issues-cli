use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};

/// Strongly-typed issue identifier to avoid mixing raw integers at call sites.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IssueId(pub i64);

impl fmt::Display for IssueId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Lifecycle state of an issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Open,
    InProgress,
    Done,
}

impl Status {
    /// Canonical lowercase wire/display form.
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Open => "open",
            Status::InProgress => "in_progress",
            Status::Done => "done",
        }
    }

    /// Validate a status transition and return the commit id to persist.
    ///
    /// Marking an issue [`Status::Done`] requires a non-empty git commit id;
    /// every other status clears the commit id.
    pub fn resolve_commit(self, commit_id: Option<&str>) -> Result<Option<String>, DomainError> {
        match self {
            Status::Done => {
                let id = commit_id
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .ok_or(DomainError::CommitIdRequired)?;
                Ok(Some(id.to_string()))
            }
            _ => Ok(None),
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Status {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "open" => Ok(Status::Open),
            "in_progress" => Ok(Status::InProgress),
            "done" => Ok(Status::Done),
            other => Err(DomainError::InvalidStatus(other.to_string())),
        }
    }
}

/// A single issue. Construction and timestamps are owned by higher layers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub id: IssueId,
    pub title: String,
    pub body: String,
    pub status: Status,
    pub commit_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Errors raised when domain invariants are violated.
#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    #[error("unknown status '{0}' (expected one of: open, in_progress, done)")]
    InvalidStatus(String),
    #[error("a git commit id is required to mark an issue as done")]
    CommitIdRequired,
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("open", Status::Open)]
    #[case("in_progress", Status::InProgress)]
    #[case("done", Status::Done)]
    fn parses_known_status(#[case] input: &str, #[case] expected: Status) {
        assert_eq!(Status::from_str(input).unwrap(), expected);
        assert_eq!(expected.as_str(), input);
    }

    #[test]
    fn rejects_unknown_status() {
        let err = Status::from_str("wip").unwrap_err();
        assert!(matches!(err, DomainError::InvalidStatus(s) if s == "wip"));
    }

    #[test]
    fn done_requires_commit_id() {
        let err = Status::Done.resolve_commit(None).unwrap_err();
        assert!(matches!(err, DomainError::CommitIdRequired));

        let err = Status::Done.resolve_commit(Some("   ")).unwrap_err();
        assert!(matches!(err, DomainError::CommitIdRequired));
    }

    #[test]
    fn done_keeps_trimmed_commit_id() {
        let commit = Status::Done.resolve_commit(Some("  abc123  ")).unwrap();
        assert_eq!(commit, Some("abc123".to_string()));
    }

    #[test]
    fn non_done_status_clears_commit_id() {
        assert_eq!(Status::Open.resolve_commit(Some("abc123")).unwrap(), None);
        assert_eq!(Status::InProgress.resolve_commit(None).unwrap(), None);
    }
}
