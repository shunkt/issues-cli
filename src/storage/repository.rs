use std::str::FromStr;

use chrono::{DateTime, Utc};
use rusqlite::{Connection, Row, params};

use super::StorageError;
use crate::domain::{Attachment, Comment, Issue, IssueId, Status};

const ISSUE_COLUMNS: &str = "id, title, body, status, commit_id, created_at, updated_at";

/// Fields required to create a new issue.
pub struct NewIssue {
    pub title: String,
    pub body: String,
    pub created_at: DateTime<Utc>,
}

/// Data-access boundary for issues and their associated records.
///
/// There is intentionally no `delete` operation: issues are append-only.
pub trait IssueRepository {
    fn create(&self, new: &NewIssue) -> Result<Issue, StorageError>;
    fn get(&self, id: IssueId) -> Result<Issue, StorageError>;
    fn list(&self, status: Option<Status>) -> Result<Vec<Issue>, StorageError>;
    fn update(&self, issue: &Issue) -> Result<(), StorageError>;
    fn add_comment(
        &self,
        issue_id: IssueId,
        body: &str,
        created_at: DateTime<Utc>,
    ) -> Result<Comment, StorageError>;
    fn list_comments(&self, issue_id: IssueId) -> Result<Vec<Comment>, StorageError>;
    fn add_attachment(
        &self,
        issue_id: IssueId,
        filename: &str,
        path: &str,
        created_at: DateTime<Utc>,
    ) -> Result<Attachment, StorageError>;
    fn list_attachments(&self, issue_id: IssueId) -> Result<Vec<Attachment>, StorageError>;
}

/// SQLite-backed [`IssueRepository`].
pub struct SqliteIssueRepository {
    conn: Connection,
}

impl SqliteIssueRepository {
    pub fn new(conn: Connection) -> Self {
        Self { conn }
    }
}

fn parse_dt(s: &str) -> rusqlite::Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
        })
}

fn parse_status(s: &str) -> rusqlite::Result<Status> {
    Status::from_str(s).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
    })
}

fn row_to_issue(row: &Row<'_>) -> rusqlite::Result<Issue> {
    let status_raw: String = row.get("status")?;
    let created_raw: String = row.get("created_at")?;
    let updated_raw: String = row.get("updated_at")?;
    Ok(Issue {
        id: IssueId(row.get("id")?),
        title: row.get("title")?,
        body: row.get("body")?,
        status: parse_status(&status_raw)?,
        commit_id: row.get("commit_id")?,
        created_at: parse_dt(&created_raw)?,
        updated_at: parse_dt(&updated_raw)?,
    })
}

fn row_to_comment(row: &Row<'_>) -> rusqlite::Result<Comment> {
    let created_raw: String = row.get("created_at")?;
    Ok(Comment {
        id: row.get("id")?,
        issue_id: IssueId(row.get("issue_id")?),
        body: row.get("body")?,
        created_at: parse_dt(&created_raw)?,
    })
}

fn row_to_attachment(row: &Row<'_>) -> rusqlite::Result<Attachment> {
    let created_raw: String = row.get("created_at")?;
    Ok(Attachment {
        id: row.get("id")?,
        issue_id: IssueId(row.get("issue_id")?),
        filename: row.get("filename")?,
        path: row.get("path")?,
        created_at: parse_dt(&created_raw)?,
    })
}

impl IssueRepository for SqliteIssueRepository {
    fn create(&self, new: &NewIssue) -> Result<Issue, StorageError> {
        let ts = new.created_at.to_rfc3339();
        self.conn.execute(
            "INSERT INTO issues (title, body, status, commit_id, created_at, updated_at) \
             VALUES (?1, ?2, 'open', NULL, ?3, ?3)",
            params![new.title, new.body, ts],
        )?;
        self.get(IssueId(self.conn.last_insert_rowid()))
    }

    fn get(&self, id: IssueId) -> Result<Issue, StorageError> {
        let sql = format!("SELECT {ISSUE_COLUMNS} FROM issues WHERE id = ?1");
        self.conn
            .query_row(&sql, params![id.0], row_to_issue)
            .map_err(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => StorageError::IssueNotFound(id.0),
                other => StorageError::Sqlite(other),
            })
    }

    fn list(&self, status: Option<Status>) -> Result<Vec<Issue>, StorageError> {
        match status {
            Some(s) => {
                let sql =
                    format!("SELECT {ISSUE_COLUMNS} FROM issues WHERE status = ?1 ORDER BY id");
                let mut stmt = self.conn.prepare(&sql)?;
                let rows = stmt.query_map(params![s.as_str()], row_to_issue)?;
                rows.collect::<rusqlite::Result<Vec<_>>>()
                    .map_err(Into::into)
            }
            None => {
                let sql = format!("SELECT {ISSUE_COLUMNS} FROM issues ORDER BY id");
                let mut stmt = self.conn.prepare(&sql)?;
                let rows = stmt.query_map([], row_to_issue)?;
                rows.collect::<rusqlite::Result<Vec<_>>>()
                    .map_err(Into::into)
            }
        }
    }

    fn update(&self, issue: &Issue) -> Result<(), StorageError> {
        let affected = self.conn.execute(
            "UPDATE issues SET title = ?2, body = ?3, status = ?4, commit_id = ?5, \
             updated_at = ?6 WHERE id = ?1",
            params![
                issue.id.0,
                issue.title,
                issue.body,
                issue.status.as_str(),
                issue.commit_id,
                issue.updated_at.to_rfc3339(),
            ],
        )?;
        if affected == 0 {
            return Err(StorageError::IssueNotFound(issue.id.0));
        }
        Ok(())
    }

    fn add_comment(
        &self,
        issue_id: IssueId,
        body: &str,
        created_at: DateTime<Utc>,
    ) -> Result<Comment, StorageError> {
        self.conn.execute(
            "INSERT INTO comments (issue_id, body, created_at) VALUES (?1, ?2, ?3)",
            params![issue_id.0, body, created_at.to_rfc3339()],
        )?;
        Ok(Comment {
            id: self.conn.last_insert_rowid(),
            issue_id,
            body: body.to_string(),
            created_at,
        })
    }

    fn list_comments(&self, issue_id: IssueId) -> Result<Vec<Comment>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, issue_id, body, created_at FROM comments WHERE issue_id = ?1 ORDER BY id",
        )?;
        let rows = stmt.query_map(params![issue_id.0], row_to_comment)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into)
    }

    fn add_attachment(
        &self,
        issue_id: IssueId,
        filename: &str,
        path: &str,
        created_at: DateTime<Utc>,
    ) -> Result<Attachment, StorageError> {
        self.conn.execute(
            "INSERT INTO attachments (issue_id, filename, path, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![issue_id.0, filename, path, created_at.to_rfc3339()],
        )?;
        Ok(Attachment {
            id: self.conn.last_insert_rowid(),
            issue_id,
            filename: filename.to_string(),
            path: path.to_string(),
            created_at,
        })
    }

    fn list_attachments(&self, issue_id: IssueId) -> Result<Vec<Attachment>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, issue_id, filename, path, created_at FROM attachments \
             WHERE issue_id = ?1 ORDER BY id",
        )?;
        let rows = stmt.query_map(params![issue_id.0], row_to_attachment)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::open_memory;

    fn repo() -> SqliteIssueRepository {
        SqliteIssueRepository::new(open_memory())
    }

    fn new_issue(title: &str) -> NewIssue {
        NewIssue {
            title: title.to_string(),
            body: "body".to_string(),
            created_at: Utc::now(),
        }
    }

    #[test]
    fn creates_and_reads_back_issue() {
        let repo = repo();
        let created = repo.create(&new_issue("first")).unwrap();

        assert_eq!(created.id, IssueId(1));
        assert_eq!(created.status, Status::Open);
        assert_eq!(created.commit_id, None);

        let fetched = repo.get(created.id).unwrap();
        assert_eq!(created, fetched);
    }

    #[test]
    fn get_missing_issue_returns_not_found() {
        let repo = repo();
        let err = repo.get(IssueId(99)).unwrap_err();
        assert!(matches!(err, StorageError::IssueNotFound(99)));
    }

    #[test]
    fn lists_and_filters_by_status() {
        let repo = repo();
        let a = repo.create(&new_issue("a")).unwrap();
        repo.create(&new_issue("b")).unwrap();

        let done = Issue {
            status: Status::Done,
            commit_id: Some("abc".to_string()),
            updated_at: Utc::now(),
            ..a
        };
        repo.update(&done).unwrap();

        assert_eq!(repo.list(None).unwrap().len(), 2);
        let open = repo.list(Some(Status::Open)).unwrap();
        assert_eq!(open.len(), 1);
        assert_eq!(open[0].title, "b");
        assert_eq!(repo.list(Some(Status::Done)).unwrap().len(), 1);
    }

    #[test]
    fn update_missing_issue_returns_not_found() {
        let repo = repo();
        let ghost = Issue {
            id: IssueId(42),
            title: "x".to_string(),
            body: String::new(),
            status: Status::Open,
            commit_id: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        assert!(matches!(
            repo.update(&ghost).unwrap_err(),
            StorageError::IssueNotFound(42)
        ));
    }

    #[test]
    fn stores_comments_and_attachments() {
        let repo = repo();
        let issue = repo.create(&new_issue("with extras")).unwrap();

        repo.add_comment(issue.id, "first comment", Utc::now())
            .unwrap();
        repo.add_comment(issue.id, "second comment", Utc::now())
            .unwrap();
        repo.add_attachment(issue.id, "img.png", "attachments/1/img.png", Utc::now())
            .unwrap();

        let comments = repo.list_comments(issue.id).unwrap();
        assert_eq!(comments.len(), 2);
        assert_eq!(comments[0].body, "first comment");

        let attachments = repo.list_attachments(issue.id).unwrap();
        assert_eq!(attachments.len(), 1);
        assert_eq!(attachments[0].filename, "img.png");
    }
}
