use crate::error::{CliError, Result};
use crate::format::{print_error, print_info, print_success, print_table};
use std::path::PathBuf;
use tx2_query::prelude::*;
use rustyline::{Editor, DefaultEditor};
use rustyline::error::ReadlineError;
use tabled::Tabled;
use colored::*;

#[derive(Tabled)]
struct QueryResultRow {
    #[tabled(rename = "#")]
    row_num: usize,
    #[tabled(rename = "Data")]
    data: String,
}

pub async fn execute(
    db: String,
    query: Option<String>,
    interactive: bool,
    output: Option<PathBuf>,
    format: &str,
) -> Result<()> {
    if interactive {
        run_interactive_mode(&db).await
    } else if let Some(sql) = query {
        run_single_query(&db, &sql, output.as_deref(), format).await
    } else {
        Err(CliError::InvalidArgument(
            "Either provide a query or use --interactive mode".to_string()
        ))
    }
}

async fn run_single_query(
    db_url: &str,
    sql: &str,
    output: Option<&std::path::Path>,
    format: &str,
) -> Result<()> {
    let mut backend = connect_to_database(db_url).await?;

    print_info(&format!("Executing query on {}", db_url));

    let start = std::time::Instant::now();
    let results = backend.query(sql).await?;
    let elapsed = start.elapsed();

    let output_str = format_query_results(&results, format)?;

    if let Some(output_path) = output {
        tokio::fs::write(output_path, &output_str).await
            .map_err(|e| CliError::Io(e))?;
        print_success(&format!("Results written to {}", output_path.display()));
    } else {
        println!("{}", output_str);
    }

    print_info(&format!("Query executed in {:.2}ms ({} rows)", elapsed.as_secs_f64() * 1000.0, results.len()));

    Ok(())
}

async fn run_interactive_mode(db_url: &str) -> Result<()> {
    let backend = connect_to_database(db_url).await?;

    println!("{}", "TX-2 Query REPL".bright_cyan().bold());
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Connected to: {}", db_url.bright_green());
    println!();
    println!("Commands:");
    println!("  .help                 Show this help");
    println!("  .tables               List all tables");
    println!("  .schema <table>       Show table schema");
    println!("  .exit or .quit        Exit REPL");
    println!("  Any SQL query         Execute SQL");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!();

    let mut rl = DefaultEditor::new()
        .map_err(|e| CliError::Other(format!("Failed to create readline editor: {}", e)))?;

    let history_file = dirs::data_dir()
        .map(|dir| dir.join("tx2").join("query_history.txt"));

    if let Some(ref history) = history_file {
        if let Some(parent) = history.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = rl.load_history(history);
    }

    let mut backend = backend;

    loop {
        let readline = rl.readline("tx2> ");

        match readline {
            Ok(line) => {
                let line = line.trim();

                if line.is_empty() {
                    continue;
                }

                let _ = rl.add_history_entry(line);

                if let Err(e) = handle_repl_command(&mut backend, line).await {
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

async fn handle_repl_command(backend: &mut Box<dyn DatabaseBackend>, line: &str) -> Result<()> {
    if line.starts_with('.') {
        let parts: Vec<&str> = line.splitn(2, ' ').collect();
        let command = parts[0];
        let args = parts.get(1).copied();

        match command {
            ".help" => {
                println!("TX-2 Query REPL Commands:");
                println!("  .help                 Show this help");
                println!("  .tables               List all tables");
                println!("  .schema <table>       Show table schema");
                println!("  .explain <query>      Explain query plan");
                println!("  .analyze <table>      Analyze table statistics");
                println!("  .exit or .quit        Exit REPL");
                println!();
                println!("Any other input is treated as SQL and executed directly.");
            }
            ".tables" => {
                let sql = "SELECT name FROM sqlite_master WHERE type='table' ORDER BY name";

                let results = backend.query(sql).await?;
                if results.is_empty() {
                    print_info("No tables found");
                } else {
                    println!("{} Tables:", "Available".bright_green());
                    for row in results {
                        if let Some(name) = row.get_string("name") {
                            println!("  • {}", name);
                        }
                    }
                }
            }
            ".schema" => {
                if let Some(table) = args {
                    let sql = format!("PRAGMA table_info({})", table);

                    let results = backend.query(&sql).await?;
                    if results.is_empty() {
                        print_error(&format!("Table '{}' not found", table));
                    } else {
                        println!("{} Schema for {}:", "Table".bright_green(), table.bright_yellow());
                        for row in results {
                            if let (Some(name), Some(type_)) = (row.get_string("name"), row.get_string("type")) {
                                println!("  • {} ({})", name.bright_cyan(), type_);
                            }
                        }
                    }
                } else {
                    print_error("Usage: .schema <table_name>");
                }
            }
            ".explain" => {
                if let Some(query) = args {
                    let explain_sql = format!("EXPLAIN QUERY PLAN {}", query);
                    let results = backend.query(&explain_sql).await?;
                    println!("{} Query Plan:", "Explain".bright_green());
                    for row in results {
                        println!("  {}", format!("{:?}", row).dimmed());
                    }
                } else {
                    print_error("Usage: .explain <query>");
                }
            }
            ".analyze" => {
                if let Some(table) = args {
                    let analyze_sql = format!("ANALYZE {}", table);
                    backend.execute(&analyze_sql).await?;
                    print_success(&format!("Analyzed table '{}'", table));
                } else {
                    print_error("Usage: .analyze <table_name>");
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
        let start = std::time::Instant::now();

        if line.trim_start().to_uppercase().starts_with("SELECT") ||
           line.trim_start().to_uppercase().starts_with("WITH") ||
           line.trim_start().to_uppercase().starts_with("SHOW") ||
           line.trim_start().to_uppercase().starts_with("PRAGMA") {
            let results = backend.query(line).await?;
            let elapsed = start.elapsed();

            if results.is_empty() {
                print_info("No results");
            } else {
                display_query_results(&results);
                println!();
                print_info(&format!("{} rows in {:.2}ms", results.len(), elapsed.as_secs_f64() * 1000.0));
            }
        } else {
            let affected = backend.execute(line).await?;
            let elapsed = start.elapsed();
            print_success(&format!("{} rows affected in {:.2}ms", affected, elapsed.as_secs_f64() * 1000.0));
        }
    }

    Ok(())
}

async fn connect_to_database(db_url: &str) -> Result<Box<dyn DatabaseBackend>> {
    print_info(&format!("Connecting to {}", db_url));

    let backend: Box<dyn DatabaseBackend> = if db_url.starts_with("sqlite://") {
        let path = db_url.strip_prefix("sqlite://").unwrap_or(":memory:");
        Box::new(SqliteBackend::connect(path).await?)
    } else if db_url.starts_with("postgresql://") || db_url.starts_with("postgres://") {
        Box::new(PostgresBackend::connect(db_url).await?)
    } else if db_url.starts_with("duckdb://") {
        let path = db_url.strip_prefix("duckdb://").unwrap_or(":memory:");
        Box::new(DuckDBBackend::connect(path).await?)
    } else {
        return Err(CliError::InvalidArgument(format!(
            "Unknown database URL scheme. Supported: sqlite://, postgresql://, duckdb://"
        )));
    };

    print_success("Connected to database");

    Ok(backend)
}

fn format_query_results(results: &[QueryRow], format: &str) -> Result<String> {
    if results.is_empty() {
        return Ok("No results".to_string());
    }

    match format {
        "json" => {
            let json_results: Vec<serde_json::Value> = results.iter()
                .map(|row| serde_json::Value::Object(
                    row.columns.iter()
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect()
                ))
                .collect();

            Ok(serde_json::to_string(&json_results)?)
        }
        "json-pretty" | "pretty" => {
            let json_results: Vec<serde_json::Value> = results.iter()
                .map(|row| serde_json::Value::Object(
                    row.columns.iter()
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect()
                ))
                .collect();

            Ok(serde_json::to_string_pretty(&json_results)?)
        }
        "csv" => {
            let mut csv = String::new();

            if let Some(first_row) = results.first() {
                let headers: Vec<_> = first_row.columns.keys().cloned().collect();
                csv.push_str(&headers.join(","));
                csv.push('\n');

                for row in results {
                    let values: Vec<String> = headers.iter()
                        .map(|k| row.get_string(k).unwrap_or_default())
                        .collect();
                    csv.push_str(&values.join(","));
                    csv.push('\n');
                }
            }

            Ok(csv)
        }
        "yaml" | "yml" => {
            let yaml_results: Vec<serde_json::Value> = results.iter()
                .map(|row| serde_json::Value::Object(
                    row.columns.iter()
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect()
                ))
                .collect();

            let yaml = serde_yaml::to_string(&yaml_results)
                .map_err(|e| CliError::Format(e.to_string()))?;
            Ok(yaml)
        }
        _ => {
            let mut output = String::new();

            let rows: Vec<QueryResultRow> = results.iter()
                .enumerate()
                .map(|(i, row)| {
                    let data = row.columns.iter()
                        .map(|(col, val)| format!("{}: {}", col, val))
                        .collect::<Vec<_>>()
                        .join(", ");

                    QueryResultRow {
                        row_num: i + 1,
                        data,
                    }
                })
                .collect();

            let table = tabled::Table::new(rows)
                .with(tabled::settings::Style::rounded())
                .to_string();

            output.push_str(&table);
            Ok(output)
        }
    }
}

fn display_query_results(results: &[QueryRow]) {
    if results.is_empty() {
        print_info("No results");
        return;
    }

    let first_row = &results[0];
    let columns: Vec<_> = first_row.columns.keys().cloned().collect();

    let mut column_widths: Vec<usize> = columns.iter()
        .map(|col| col.len())
        .collect();

    for row in results {
        for (i, col) in columns.iter().enumerate() {
            if let Some(value) = row.get_string(col) {
                column_widths[i] = column_widths[i].max(value.len());
            }
        }
    }

    print!("┌");
    for (i, width) in column_widths.iter().enumerate() {
        print!("{}", "─".repeat(width + 2));
        if i < column_widths.len() - 1 {
            print!("┬");
        }
    }
    println!("┐");

    print!("│");
    for (i, col) in columns.iter().enumerate() {
        print!(" {:<width$} ", col.bright_cyan().bold(), width = column_widths[i]);
        print!("│");
    }
    println!();

    print!("├");
    for (i, width) in column_widths.iter().enumerate() {
        print!("{}", "─".repeat(width + 2));
        if i < column_widths.len() - 1 {
            print!("┼");
        }
    }
    println!("┤");

    for row in results {
        print!("│");
        for (i, col) in columns.iter().enumerate() {
            let value = row.get_string(col).unwrap_or_else(|| "NULL".to_string());
            print!(" {:<width$} ", value, width = column_widths[i]);
            print!("│");
        }
        println!();
    }

    print!("└");
    for (i, width) in column_widths.iter().enumerate() {
        print!("{}", "─".repeat(width + 2));
        if i < column_widths.len() - 1 {
            print!("┴");
        }
    }
    println!("┘");
}
