mod cli;
mod commands;
mod config;
mod domain;
mod service;
mod storage;

use anyhow::Result;
use clap::Parser;

use cli::Cli;
use service::IssueService;
use storage::attachment_store::AttachmentStore;
use storage::repository::SqliteIssueRepository;

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let paths = config::resolve_paths()?;
    let conn = storage::open_db(&paths.db_path)?;
    let repo = SqliteIssueRepository::new(conn);
    let store = AttachmentStore::new(paths.attachments_dir);
    let service = IssueService::new(Box::new(repo), store);
    commands::dispatch(cli.command, &service)
}
