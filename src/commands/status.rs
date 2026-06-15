use crate::domain::{IssueId, Status};
use crate::service::IssueService;

pub fn run(
    service: &IssueService,
    id: IssueId,
    status: Status,
    commit: Option<&str>,
) -> anyhow::Result<()> {
    let issue = service.set_status(id, status, commit)?;
    match &issue.commit_id {
        Some(commit) => println!("Issue #{} -> {} ({})", issue.id, issue.status, commit),
        None => println!("Issue #{} -> {}", issue.id, issue.status),
    }
    Ok(())
}
