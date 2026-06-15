//! Business logic orchestrating the repository and attachment store.

use std::path::PathBuf;

use chrono::Utc;

use crate::domain::{Comment, Issue, IssueId, Status};
use crate::storage::attachment_store::AttachmentStore;
use crate::storage::repository::{IssueRepository, NewIssue};

/// An issue together with its comments and attachments.
pub struct IssueDetail {
    pub issue: Issue,
    pub comments: Vec<Comment>,
    pub attachments: Vec<crate::domain::Attachment>,
}

/// Application service. There is intentionally no delete operation.
pub struct IssueService {
    repo: Box<dyn IssueRepository>,
    attachments: AttachmentStore,
}

impl IssueService {
    pub fn new(repo: Box<dyn IssueRepository>, attachments: AttachmentStore) -> Self {
        Self { repo, attachments }
    }

    /// Create an issue and copy in any attachments.
    pub fn create(
        &self,
        title: &str,
        body: &str,
        attachments: &[PathBuf],
    ) -> anyhow::Result<Issue> {
        let issue = self.repo.create(&NewIssue {
            title: title.to_string(),
            body: body.to_string(),
            created_at: Utc::now(),
        })?;
        self.attach_all(issue.id, attachments)?;
        Ok(issue)
    }

    pub fn list(&self, status: Option<Status>) -> anyhow::Result<Vec<Issue>> {
        Ok(self.repo.list(status)?)
    }

    pub fn show(&self, id: IssueId) -> anyhow::Result<IssueDetail> {
        let issue = self.repo.get(id)?;
        let comments = self.repo.list_comments(id)?;
        let attachments = self.repo.list_attachments(id)?;
        Ok(IssueDetail {
            issue,
            comments,
            attachments,
        })
    }

    /// Edit an issue's title and/or body and optionally add attachments.
    pub fn edit(
        &self,
        id: IssueId,
        title: Option<&str>,
        body: Option<&str>,
        attachments: &[PathBuf],
    ) -> anyhow::Result<Issue> {
        let current = self.repo.get(id)?;
        let updated = Issue {
            id: current.id,
            title: match title {
                Some(t) => t.to_string(),
                None => current.title,
            },
            body: match body {
                Some(b) => b.to_string(),
                None => current.body,
            },
            status: current.status,
            commit_id: current.commit_id,
            created_at: current.created_at,
            updated_at: Utc::now(),
        };
        self.repo.update(&updated)?;
        self.attach_all(id, attachments)?;
        Ok(updated)
    }

    /// Transition an issue to `status`, enforcing the commit-id rule for `done`.
    pub fn set_status(
        &self,
        id: IssueId,
        status: Status,
        commit_id: Option<&str>,
    ) -> anyhow::Result<Issue> {
        let current = self.repo.get(id)?;
        let resolved_commit = status.resolve_commit(commit_id)?;
        let updated = Issue {
            id: current.id,
            title: current.title,
            body: current.body,
            status,
            commit_id: resolved_commit,
            created_at: current.created_at,
            updated_at: Utc::now(),
        };
        self.repo.update(&updated)?;
        Ok(updated)
    }

    /// Add a comment to an existing issue.
    pub fn comment(&self, id: IssueId, body: &str) -> anyhow::Result<Comment> {
        self.repo.get(id)?; // ensure the issue exists
        Ok(self.repo.add_comment(id, body, Utc::now())?)
    }

    fn attach_all(&self, id: IssueId, attachments: &[PathBuf]) -> anyhow::Result<()> {
        for path in attachments {
            let (filename, relative) = self.attachments.save(id, path)?;
            self.repo
                .add_attachment(id, &filename, &relative, Utc::now())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::open_memory;
    use crate::storage::repository::SqliteIssueRepository;

    fn service(tmp: &tempfile::TempDir) -> IssueService {
        let repo = SqliteIssueRepository::new(open_memory());
        let store = AttachmentStore::new(tmp.path().join("attachments"));
        IssueService::new(Box::new(repo), store)
    }

    #[test]
    fn create_then_show_roundtrip() {
        let tmp = tempfile::tempdir().unwrap();
        let svc = service(&tmp);

        let issue = svc.create("title", "body", &[]).unwrap();
        let detail = svc.show(issue.id).unwrap();

        assert_eq!(detail.issue.title, "title");
        assert_eq!(detail.issue.status, Status::Open);
        assert!(detail.comments.is_empty());
    }

    #[test]
    fn edit_changes_only_provided_fields() {
        let tmp = tempfile::tempdir().unwrap();
        let svc = service(&tmp);
        let issue = svc.create("old", "old body", &[]).unwrap();

        let edited = svc.edit(issue.id, Some("new"), None, &[]).unwrap();
        assert_eq!(edited.title, "new");
        assert_eq!(edited.body, "old body");
    }

    #[test]
    fn marking_done_without_commit_is_rejected() {
        let tmp = tempfile::tempdir().unwrap();
        let svc = service(&tmp);
        let issue = svc.create("t", "b", &[]).unwrap();

        let err = svc.set_status(issue.id, Status::Done, None).unwrap_err();
        assert!(err.to_string().contains("commit id is required"));

        // Status must not have changed.
        assert_eq!(svc.show(issue.id).unwrap().issue.status, Status::Open);
    }

    #[test]
    fn marking_done_with_commit_succeeds() {
        let tmp = tempfile::tempdir().unwrap();
        let svc = service(&tmp);
        let issue = svc.create("t", "b", &[]).unwrap();

        let done = svc
            .set_status(issue.id, Status::Done, Some("deadbeef"))
            .unwrap();
        assert_eq!(done.status, Status::Done);
        assert_eq!(done.commit_id, Some("deadbeef".to_string()));
    }

    #[test]
    fn create_with_attachment_copies_and_records_it() {
        let tmp = tempfile::tempdir().unwrap();
        let svc = service(&tmp);
        let src = tmp.path().join("note.txt");
        std::fs::write(&src, b"hello").unwrap();

        let issue = svc.create("t", "b", std::slice::from_ref(&src)).unwrap();
        let detail = svc.show(issue.id).unwrap();

        assert_eq!(detail.attachments.len(), 1);
        assert_eq!(detail.attachments[0].filename, "note.txt");
    }

    #[test]
    fn comment_on_missing_issue_errors() {
        let tmp = tempfile::tempdir().unwrap();
        let svc = service(&tmp);
        assert!(svc.comment(IssueId(123), "hi").is_err());
    }
}
