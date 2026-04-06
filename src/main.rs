mod cmd_explain;
mod cmd_log;
mod cmd_map;
mod cmd_save;
mod cmd_status;
mod cmd_switch;
mod cmd_undo;
mod git;

use clap::{Parser, Subcommand};
use colored::Colorize;

#[derive(Parser)]
#[command(name = "g", about = "Git that talks back.", version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Show a friendly, actionable status of your repo
    Status,
    /// Stage everything and commit in one step
    Save {
        /// Commit message describing your changes
        message: String,
    },
    /// Undo your last action safely
    Undo,
    /// Explain your recent actions in plain English
    Explain,
    /// Show a human-readable commit log
    Log {
        /// Tell the project story in plain English
        #[arg(long)]
        story: bool,
    },
    /// Switch to a branch (creates it if needed)
    Switch {
        /// Branch name to switch to
        branch: String,
    },
    /// Export repo history as a Graphviz .dot file
    Map {
        /// Output file path (default: repo-map.dot)
        #[arg(short, long)]
        output: Option<String>,
        /// Max commits to include
        #[arg(long, default_value = "50")]
        max_commits: usize,
    },
}

fn main() {
    let cli = Cli::parse();

    if !git::is_git_repo() {
        eprintln!(
            "\n  {} Not a git repository. Run {} to get started.\n",
            "✖".red(),
            "git init".cyan()
        );
        std::process::exit(1);
    }

    match cli.command {
        Some(Commands::Status) => cmd_status::run(),
        Some(Commands::Save { message }) => cmd_save::run(&message),
        Some(Commands::Undo) => cmd_undo::run(),
        Some(Commands::Explain) => cmd_explain::run(),
        Some(Commands::Log { story }) => cmd_log::run(story),
        Some(Commands::Switch { branch }) => cmd_switch::run(&branch),
        Some(Commands::Map { output, max_commits }) => cmd_map::run(output, max_commits),
        None => {
            // Default to status when no command is given
            cmd_status::run();
        }
    }
}
