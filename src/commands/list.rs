use crate::domain::Status;
use crate::service::IssueService;

pub fn run(service: &IssueService, status: Option<Status>) -> anyhow::Result<()> {
    let issues = service.list(status)?;
    if issues.is_empty() {
        println!("No issues found.");
        return Ok(());
    }
    for issue in &issues {
        println!("#{} [{}] {}", issue.id, issue.status, issue.title);
    }
    Ok(())
}
