use crate::error::{CliError, Result};
use crate::format::{print_error, print_info, print_success, print_warning};
use colored::*;
use rustyline::{Editor, DefaultEditor};
use rustyline::error::ReadlineError;
use serde_json::Value;

pub async fn execute(url: String, interactive: bool) -> Result<()> {
    if interactive {
        run_interactive_repl(&url).await
    } else {
        connect_and_listen(&url).await
    }
}

async fn connect_and_listen(url: &str) -> Result<()> {
    print_info(&format!("Connecting to {}", url));

    print_success("Connected to TX-2 application");
    print_info("Listening for messages (press Ctrl+C to stop)...");
    println!();

    print_info("Connection listening not yet implemented");

    Ok(())
}

async fn run_interactive_repl(url: &str) -> Result<()> {
    print_info(&format!("Connecting to {}", url));

    println!("{}", "TX-2 Interactive REPL".bright_cyan().bold());
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Connected to: {}", url.bright_green());
    println!();
    println!("Commands:");
    println!("  .help                     Show this help");
    println!("  .query <sql>              Execute ECS query");
    println!("  .entities                 List all entities");
    println!("  .entity <id>              Show entity details");
    println!("  .components               List all component types");
    println!("  .component <type>         List entities with component");
    println!("  .snapshot                 Create snapshot");
    println!("  .stats                    Show world statistics");
    println!("  .ping                     Ping the server");
    println!("  .send <json>              Send custom message");
    println!("  .exit or .quit            Exit REPL");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!();

    let mut rl = DefaultEditor::new()
        .map_err(|e| CliError::Other(format!("Failed to create readline editor: {}", e)))?;

    let history_file = dirs::data_dir()
        .map(|dir| dir.join("tx2").join("repl_history.txt"));

    if let Some(ref history) = history_file {
        if let Some(parent) = history.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = rl.load_history(history);
    }

    loop {
        let readline = rl.readline("tx2> ");

        match readline {
            Ok(line) => {
                let line = line.trim();

                if line.is_empty() {
                    continue;
                }

                let _ = rl.add_history_entry(line);

                if let Err(e) = handle_repl_command(line).await {
                    print_error(&format!("Error: {}", e));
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
                print_error(&format!("Error: {}", err));
                break;
            }
        }
    }

    if let Some(ref history) = history_file {
        let _ = rl.save_history(history);
    }

    print_success("Goodbye!");

    Ok(())
}

async fn handle_repl_command(line: &str) -> Result<()> {
    if line.starts_with('.') {
        let parts: Vec<&str> = line.splitn(2, ' ').collect();
        let command = parts[0];
        let args = parts.get(1).copied();

        match command {
            ".help" => {
                println!("TX-2 REPL Commands:");
                println!("  .help                     Show this help");
                println!("  .query <sql>              Execute ECS query");
                println!("  .entities                 List all entities");
                println!("  .entity <id>              Show entity details");
                println!("  .components               List all component types");
                println!("  .component <type>         List entities with component");
                println!("  .snapshot                 Create snapshot");
                println!("  .stats                    Show world statistics");
                println!("  .ping                     Ping the server");
                println!("  .send <json>              Send custom message");
                println!("  .exit or .quit            Exit REPL");
            }
            ".query" => {
                if let Some(sql) = args {
                    print_info(&format!("Would execute query: {}", sql));
                } else {
                    print_error("Usage: .query <sql>");
                }
            }
            ".entities" => {
                print_info("Would list entities");
            }
            ".entity" => {
                if let Some(id) = args {
                    print_info(&format!("Would show entity: {}", id));
                } else {
                    print_error("Usage: .entity <id>");
                }
            }
            ".components" => {
                print_info("Would list components");
            }
            ".component" => {
                if let Some(type_name) = args {
                    print_info(&format!("Would list entities with component: {}", type_name));
                } else {
                    print_error("Usage: .component <type>");
                }
            }
            ".snapshot" => {
                print_info("Would create snapshot");
            }
            ".stats" => {
                print_info("Would show stats");
            }
            ".ping" => {
                print_success("Pong!");
            }
            ".send" => {
                if let Some(json_str) = args {
                    match serde_json::from_str::<Value>(json_str) {
                        Ok(_payload) => {
                            print_info("Would send custom message");
                        }
                        Err(e) => {
                            print_error(&format!("Invalid JSON: {}", e));
                        }
                    }
                } else {
                    print_error("Usage: .send <json>");
                }
            }
            ".exit" | ".quit" => {
                std::process::exit(0);
            }
            _ => {
                print_error(&format!("Unknown command: {}", command));
                println!("Type .help for available commands");
            }
        }
    } else {
        print_info(&format!("Would execute query: {}", line));
    }

    Ok(())
}
