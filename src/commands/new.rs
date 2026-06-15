use std::path::PathBuf;

use crate::service::IssueService;

pub fn run(
    service: &IssueService,
    title: &str,
    body: &str,
    attach: &[PathBuf],
) -> anyhow::Result<()> {
    let issue = service.create(title, body, attach)?;
    println!("Created issue #{}: {}", issue.id, issue.title);
    Ok(())
}
