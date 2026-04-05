use colored::Colorize;
use dialoguer::Select;

use crate::git;

pub fn run() {
    // Determine what the last action was
    let action = git::last_action_type();
    let last_msg = git::last_commit_message();

    println!();

    match action.as_deref() {
        Some(desc) if desc.starts_with("commit") => {
            let msg = last_msg.unwrap_or_else(|| "(unknown)".to_string());
            println!("  Last action detected:");
            println!("    commit: \"{}\"", msg.bold());
            println!();

            let options = &[
                "Undo commit, keep changes (soft reset)",
                "Undo commit, discard changes (hard reset)",
                "Cancel",
            ];

            let selection = Select::new()
                .with_prompt("  What would you like to undo?")
                .items(options)
                .default(0)
                .interact();

            let selection = match selection {
                Ok(s) => s,
                Err(_) => {
                    println!("  Cancelled.");
                    return;
                }
            };

            println!();

            let is_initial = !git::run(&["rev-parse", "--verify", "HEAD~1"]).success;

            match selection {
                0 => {
                    let ok = if is_initial {
                        // Initial commit: remove HEAD ref, unstage files
                        let r = git::run(&["update-ref", "-d", "HEAD"]);
                        if r.success { git::run(&["rm", "-r", "--cached", "."]).success } else { false }
                    } else {
                        git::run(&["reset", "--soft", "HEAD~1"]).success
                    };
                    if ok {
                        println!("  {} Commit undone.", "✔".green().bold());
                        println!("  Your changes are back in your working directory.");
                    } else {
                        println!("  {} Failed to undo commit.", "✖".red());
                    }
                }
                1 => {
                    let ok = if is_initial {
                        // Initial commit: remove HEAD ref, clean working tree
                        let r = git::run(&["update-ref", "-d", "HEAD"]);
                        if r.success {
                            git::run(&["rm", "-r", "--cached", "."]).success
                                && git::run(&["checkout", "--", "."]).success
                                || git::run(&["clean", "-fd"]).success
                        } else { false }
                    } else {
                        git::run(&["reset", "--hard", "HEAD~1"]).success
                    };
                    if ok {
                        println!("  {} Commit undone and changes discarded.", "✔".green().bold());
                    } else {
                        println!("  {} Failed to undo commit.", "✖".red());
                    }
                }
                _ => {
                    println!("  Cancelled.");
                }
            }
        }
        Some(desc) if desc.starts_with("pull") || desc.contains("merge") => {
            println!("  Last action detected:");
            println!("    {}", desc.bold());
            println!();

            let options = &[
                "Undo merge/pull (reset to before)",
                "Cancel",
            ];

            let selection = Select::new()
                .with_prompt("  What would you like to undo?")
                .items(options)
                .default(0)
                .interact();

            let selection = match selection {
                Ok(s) => s,
                Err(_) => {
                    println!("  Cancelled.");
                    return;
                }
            };

            println!();

            match selection {
                0 => {
                    let result = git::run(&["reset", "--hard", "HEAD@{1}"]);
                    if result.success {
                        println!("  {} Merge/pull undone.", "✔".green().bold());
                        println!("  You're back to the state before the last action.");
                    } else {
                        println!("  {} Failed: {}", "✖".red(), result.stderr);
                    }
                }
                _ => {
                    println!("  Cancelled.");
                }
            }
        }
        Some(desc) => {
            println!("  Last action detected:");
            println!("    {}", desc.bold());
            println!();

            let options = &[
                "Reset to previous state (HEAD@{1})",
                "Cancel",
            ];

            let selection = Select::new()
                .with_prompt("  What would you like to undo?")
                .items(options)
                .default(0)
                .interact();

            let selection = match selection {
                Ok(s) => s,
                Err(_) => {
                    println!("  Cancelled.");
                    return;
                }
            };

            println!();

            match selection {
                0 => {
                    let result = git::run(&["reset", "--hard", "HEAD@{1}"]);
                    if result.success {
                        println!("  {} Undone. Back to previous state.", "✔".green().bold());
                    } else {
                        println!("  {} Failed: {}", "✖".red(), result.stderr);
                    }
                }
                _ => {
                    println!("  Cancelled.");
                }
            }
        }
        None => {
            println!("  {} No recent actions found to undo.", "⚠".yellow());
        }
    }

    println!();
}
