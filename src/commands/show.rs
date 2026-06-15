use crate::domain::IssueId;
use crate::service::IssueService;

pub fn run(service: &IssueService, id: IssueId) -> anyhow::Result<()> {
    let detail = service.show(id)?;
    let issue = &detail.issue;

    println!("#{} {}", issue.id, issue.title);
    println!("Status:  {}", issue.status);
    if let Some(commit) = &issue.commit_id {
        println!("Commit:  {commit}");
    }
    println!("Created: {}", issue.created_at.to_rfc3339());
    println!("Updated: {}", issue.updated_at.to_rfc3339());

    println!();
    if issue.body.is_empty() {
        println!("(no description)");
    } else {
        println!("{}", issue.body);
    }

    if !detail.attachments.is_empty() {
        println!("\nAttachments:");
        for attachment in &detail.attachments {
            println!("  - {} ({})", attachment.filename, attachment.path);
        }
    }

    if !detail.comments.is_empty() {
        println!("\nComments:");
        for comment in &detail.comments {
            println!("  [{}] {}", comment.created_at.to_rfc3339(), comment.body);
        }
    }

    Ok(())
}
