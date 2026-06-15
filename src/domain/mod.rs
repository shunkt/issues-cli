//! Core domain types shared across the storage, service, and CLI layers.

mod attachment;
mod comment;
mod issue;

pub use attachment::Attachment;
pub use comment::Comment;
pub use issue::{Issue, IssueId, Status};
