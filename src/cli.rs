//! Command-line interface definition.

use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "issues", about = "Local-first issue tracker", version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Create a new issue
    New {
        #[arg(long)]
        title: String,
        #[arg(long, default_value = "")]
        body: String,
        /// Attach a file (repeatable)
        #[arg(long = "attach", value_name = "FILE")]
        attach: Vec<PathBuf>,
    },
    /// List issues, optionally filtered by status
    List {
        #[arg(long)]
        status: Option<String>,
    },
    /// Show a single issue with its comments and attachments
    Show { id: i64 },
    /// Edit an issue's title and/or body
    Edit {
        id: i64,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        body: Option<String>,
        #[arg(long = "attach", value_name = "FILE")]
        attach: Vec<PathBuf>,
    },
    /// Update an issue's status (done requires --commit)
    Status {
        id: i64,
        /// One of: open, in_progress, done
        status: String,
        #[arg(long)]
        commit: Option<String>,
    },
    /// Add a comment to an issue
    Comment { id: i64, body: String },
}
