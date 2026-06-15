use std::path::PathBuf;

use crate::domain::IssueId;
use crate::service::IssueService;

pub fn run(
    service: &IssueService,
    id: IssueId,
    title: Option<&str>,
    body: Option<&str>,
    attach: &[PathBuf],
) -> anyhow::Result<()> {
    let issue = service.edit(id, title, body, attach)?;
    println!("Updated issue #{}", issue.id);
    Ok(())
}
