use crate::domain::IssueId;
use crate::service::IssueService;

pub fn run(service: &IssueService, id: IssueId, body: &str) -> anyhow::Result<()> {
    service.comment(id, body)?;
    println!("Added comment to issue #{id}");
    Ok(())
}
