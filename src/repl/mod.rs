pub mod parser;
pub mod renderer;

use crate::error::Result;
use rustyline::DefaultEditor;
use rustyline::error::ReadlineError;
use colored::*;

/// REPL context for maintaining state between commands
pub struct ReplContext {
    pub history_file: Option<std::path::PathBuf>,
    pub verbose: bool,
}

impl ReplContext {
    pub fn new() -> Self {
        let history_file = dirs::data_dir()
            .map(|dir| dir.join("tx2").join("repl_history.txt"));

        Self {
            history_file,
            verbose: false,
        }
    }
}

impl Default for ReplContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Start a generic REPL with custom command handler
pub async fn start_repl<F, Fut>(
    prompt: &str,
    help_message: &str,
    mut handler: F,
) -> Result<()>
where
    F: FnMut(String) -> Fut,
    Fut: std::future::Future<Output = Result<bool>>, // Returns true to continue, false to exit
{
    let mut context = ReplContext::new();

    let mut rl = DefaultEditor::new()
        .map_err(|e| crate::error::CliError::Other(format!("Failed to create REPL: {}", e)))?;

    if let Some(ref history) = context.history_file {
        if let Some(parent) = history.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = rl.load_history(history);
    }

    println!("{}", help_message);
    println!();

    loop {
        let readline = rl.readline(prompt);

        match readline {
            Ok(line) => {
                let line = line.trim();

                if line.is_empty() {
                    continue;
                }

                let _ = rl.add_history_entry(line);

                // Handle built-in commands
                if line == ".exit" || line == ".quit" {
                    break;
                }

                if line == ".help" {
                    println!("{}", help_message);
                    continue;
                }

                // Call custom handler
                match handler(line.to_string()).await {
                    Ok(should_continue) => {
                        if !should_continue {
                            break;
                        }
                    }
                    Err(e) => {
                        eprintln!("{} {}", "Error:".bright_red().bold(), e);
                    }
                }
            }
            Err(ReadlineError::Interrupted) => {
                println!("^C");
                continue;
            }
            Err(ReadlineError::Eof) => {
                println!("exit");
                break;
            }
            Err(err) => {
                eprintln!("{} {}", "Error:".bright_red().bold(), err);
                break;
            }
        }
    }

    if let Some(ref history) = context.history_file {
        let _ = rl.save_history(history);
    }

    println!("{}", "Goodbye!".bright_green());

    Ok(())
}
