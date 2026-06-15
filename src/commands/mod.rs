//! CLI command handlers.

mod comment;
mod edit;
mod list;
mod new;
mod show;
mod status;

use std::str::FromStr;

use crate::cli::Command;
use crate::domain::{IssueId, Status};
use crate::service::IssueService;

/// Dispatch a parsed command to its handler.
pub fn dispatch(command: Command, service: &IssueService) -> anyhow::Result<()> {
    match command {
        Command::New {
            title,
            body,
            attach,
        } => new::run(service, &title, &body, &attach),
        Command::List { status } => {
            let status = status.as_deref().map(Status::from_str).transpose()?;
            list::run(service, status)
        }
        Command::Show { id } => show::run(service, IssueId(id)),
        Command::Edit {
            id,
            title,
            body,
            attach,
        } => edit::run(
            service,
            IssueId(id),
            title.as_deref(),
            body.as_deref(),
            &attach,
        ),
        Command::Status { id, status, commit } => {
            let status = Status::from_str(&status)?;
            status::run(service, IssueId(id), status, commit.as_deref())
        }
        Command::Comment { id, body } => comment::run(service, IssueId(id), &body),
    }
}
