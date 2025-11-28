use crate::error::{CliError, Result};
use crate::format::{print_error, print_info, print_success, print_warning};
use std::path::{Path, PathBuf};
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use colored::*;
use tx2_query::DatabaseBackend;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schema {
    pub version: String,
    pub tables: Vec<Table>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Table {
    pub name: String,
    pub columns: Vec<Column>,
    pub indexes: Vec<Index>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Column {
    pub name: String,
    pub type_name: String,
    pub nullable: bool,
    pub primary_key: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Index {
    pub name: String,
    pub columns: Vec<String>,
    pub unique: bool,
}

pub async fn execute(command: crate::SchemaCommands) -> Result<()> {
    match command {
        crate::SchemaCommands::Generate { path, output } => {
            generate_schema(&path, &output).await
        }
        crate::SchemaCommands::Validate { schema, db } => {
            validate_schema(&schema, &db).await
        }
        crate::SchemaCommands::Diff { old, new, output } => {
            diff_schemas(&old, &new, output.as_deref()).await
        }
        crate::SchemaCommands::Migrate { db, migration } => {
            apply_migration(&db, &migration).await
        }
    }
}

async fn generate_schema(source_dir: &Path, output: &Path) -> Result<()> {
    if !source_dir.exists() {
        return Err(CliError::InvalidArgument(format!("Source directory does not exist: {}", source_dir.display())));
    }

    print_info(&format!("Scanning Rust source files in {}", source_dir.display()));

    let rust_files = find_rust_files(source_dir)?;

    if rust_files.is_empty() {
        print_warning("No Rust files found");
        return Ok(());
    }

    print_info(&format!("Found {} Rust files", rust_files.len()));

    let mut schema = Schema {
        version: "1.0.0".to_string(),
        tables: Vec::new(),
    };

    for rust_file in &rust_files {
        print_info(&format!("Analyzing {}", rust_file.display()));

        let content = tokio::fs::read_to_string(rust_file).await
            .map_err(|e| CliError::Io(e))?;

        if let Some(table) = extract_table_from_rust(&content) {
            schema.tables.push(table);
        }
    }

    if schema.tables.is_empty() {
        print_warning("No schema definitions found in source files");
        print_info("Make sure your components derive from tx2::Component or are annotated with #[derive(Component)]");
        return Ok(());
    }

    print_info(&format!("Generated schema with {} tables", schema.tables.len()));

    let schema_json = serde_json::to_string_pretty(&schema)
        .map_err(|e| CliError::Serde(e))?;

    tokio::fs::write(output, schema_json).await
        .map_err(|e| CliError::Io(e))?;

    print_success(&format!("Schema written to {}", output.display()));

    Ok(())
}

async fn validate_schema(schema_path: &Path, db_url: &str) -> Result<()> {
    if !schema_path.exists() {
        return Err(CliError::InvalidArgument(format!("Schema file does not exist: {}", schema_path.display())));
    }

    print_info(&format!("Loading schema from {}", schema_path.display()));

    let schema_json = tokio::fs::read_to_string(schema_path).await
        .map_err(|e| CliError::Io(e))?;

    let schema: Schema = serde_json::from_str(&schema_json)
        .map_err(|e| CliError::Serde(e))?;

    print_info(&format!("Connecting to database: {}", db_url));

    use tx2_query::prelude::*;

    let mut backend: Box<dyn DatabaseBackend> = if db_url.starts_with("sqlite://") {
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
    print_info("Validating schema...");

    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    for table in &schema.tables {
        let table_exists = check_table_exists(&mut *backend, &table.name).await?;

        if !table_exists {
            errors.push(format!("Table '{}' does not exist in database", table.name));
            continue;
        }

        let db_columns = get_table_columns(&mut *backend, &table.name).await?;

        for column in &table.columns {
            if !db_columns.contains(&column.name) {
                errors.push(format!("Column '{}.{}' does not exist in database", table.name, column.name));
            }
        }

        for db_column in &db_columns {
            if !table.columns.iter().any(|c| &c.name == db_column) {
                warnings.push(format!("Column '{}.{}' exists in database but not in schema", table.name, db_column));
            }
        }
    }

    println!();
    println!("Validation Results");
    println!("━━━━━━━━━━━━━━━━━━━━");
    println!("Tables validated: {}", schema.tables.len());
    println!("Errors: {}", errors.len());
    println!("Warnings: {}", warnings.len());
    println!();

    if !errors.is_empty() {
        println!("{}", "Errors:".bright_red().bold());
        for error in &errors {
            println!("  ✗ {}", error.bright_red());
        }
        println!();
    }

    if !warnings.is_empty() {
        println!("{}", "Warnings:".bright_yellow().bold());
        for warning in &warnings {
            println!("  ⚠ {}", warning.bright_yellow());
        }
        println!();
    }

    if errors.is_empty() && warnings.is_empty() {
        print_success("Schema is valid and matches database");
    } else if errors.is_empty() {
        print_warning("Schema is valid but has warnings");
    } else {
        print_error("Schema validation failed");
        return Err(CliError::Other("Schema validation failed".to_string()));
    }

    Ok(())
}

async fn diff_schemas(old_path: &Path, new_path: &Path, output: Option<&Path>) -> Result<()> {
    if !old_path.exists() {
        return Err(CliError::InvalidArgument(format!("Old schema does not exist: {}", old_path.display())));
    }
    if !new_path.exists() {
        return Err(CliError::InvalidArgument(format!("New schema does not exist: {}", new_path.display())));
    }

    print_info("Loading schemas...");

    let old_json = tokio::fs::read_to_string(old_path).await
        .map_err(|e| CliError::Io(e))?;
    let new_json = tokio::fs::read_to_string(new_path).await
        .map_err(|e| CliError::Io(e))?;

    let old_schema: Schema = serde_json::from_str(&old_json)
        .map_err(|e| CliError::Serde(e))?;
    let new_schema: Schema = serde_json::from_str(&new_json)
        .map_err(|e| CliError::Serde(e))?;

    print_info("Generating migration...");

    let migration = generate_migration(&old_schema, &new_schema);

    println!();
    println!("Migration SQL");
    println!("━━━━━━━━━━━━━━━━━━━━");
    println!("{}", migration);
    println!();

    if let Some(output_path) = output {
        tokio::fs::write(output_path, &migration).await
            .map_err(|e| CliError::Io(e))?;
        print_success(&format!("Migration written to {}", output_path.display()));
    }

    Ok(())
}

async fn apply_migration(db_url: &str, migration_path: &Path) -> Result<()> {
    if !migration_path.exists() {
        return Err(CliError::InvalidArgument(format!("Migration file does not exist: {}", migration_path.display())));
    }

    print_info(&format!("Loading migration from {}", migration_path.display()));

    let migration_sql = tokio::fs::read_to_string(migration_path).await
        .map_err(|e| CliError::Io(e))?;

    print_info(&format!("Connecting to database: {}", db_url));

    use tx2_query::prelude::*;

    let mut backend: Box<dyn DatabaseBackend> = if db_url.starts_with("sqlite://") {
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
    print_info("Applying migration...");

    backend.begin_transaction().await?;

    let statements: Vec<&str> = migration_sql
        .split(';')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();

    for (i, statement) in statements.iter().enumerate() {
        print_info(&format!("Executing statement {}/{}", i + 1, statements.len()));

        match backend.execute(statement).await {
            Ok(_) => {}
            Err(e) => {
                print_error(&format!("Migration failed at statement {}: {}", i + 1, e));
                backend.rollback().await?;
                return Err(CliError::Database(format!("Migration failed: {}", e)));
            }
        }
    }

    backend.commit().await?;

    print_success("Migration applied successfully");

    Ok(())
}

fn find_rust_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut rust_files = Vec::new();

    fn scan_dir(dir: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
        if !dir.is_dir() {
            return Ok(());
        }

        let entries = std::fs::read_dir(dir)
            .map_err(|e| CliError::Io(e))?;

        for entry in entries {
            let entry = entry.map_err(|e| CliError::Io(e))?;
            let path = entry.path();

            if path.is_dir() {
                let dirname = path.file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("");

                if dirname != "target" && dirname != "node_modules" && !dirname.starts_with('.') {
                    scan_dir(&path, files)?;
                }
            } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
                files.push(path);
            }
        }

        Ok(())
    }

    scan_dir(dir, &mut rust_files)?;

    Ok(rust_files)
}

fn extract_table_from_rust(content: &str) -> Option<Table> {
    let mut in_struct = false;
    let mut struct_name = String::new();
    let mut columns = Vec::new();
    let mut has_component_derive = false;

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed.contains("#[derive(") && (trimmed.contains("Component") || trimmed.contains("Serialize")) {
            has_component_derive = true;
        }

        if trimmed.starts_with("pub struct ") || trimmed.starts_with("struct ") {
            if has_component_derive {
                in_struct = true;

                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 2 {
                    struct_name = parts[2].trim_end_matches('{').to_string();
                }
            }
        }

        if in_struct && trimmed.contains(':') && !trimmed.starts_with("//") {
            if let Some((name, type_str)) = parse_field(trimmed) {
                columns.push(Column {
                    name: name.to_string(),
                    type_name: map_rust_type_to_sql(&type_str),
                    nullable: type_str.starts_with("Option<"),
                    primary_key: name == "id",
                });
            }
        }

        if in_struct && trimmed == "}" {
            break;
        }
    }

    if !struct_name.is_empty() && !columns.is_empty() {
        Some(Table {
            name: to_snake_case(&struct_name),
            columns,
            indexes: vec![
                Index {
                    name: format!("idx_{}_id", to_snake_case(&struct_name)),
                    columns: vec!["id".to_string()],
                    unique: true,
                }
            ],
        })
    } else {
        None
    }
}

fn parse_field(line: &str) -> Option<(String, String)> {
    let parts: Vec<&str> = line.split(':').collect();
    if parts.len() != 2 {
        return None;
    }

    let name = parts[0]
        .trim()
        .trim_start_matches("pub")
        .trim()
        .to_string();

    let type_str = parts[1]
        .trim()
        .trim_end_matches(',')
        .trim()
        .to_string();

    Some((name, type_str))
}

fn map_rust_type_to_sql(rust_type: &str) -> String {
    let base_type = rust_type
        .trim_start_matches("Option<")
        .trim_end_matches('>');

    match base_type {
        "i8" | "i16" | "i32" => "INTEGER".to_string(),
        "i64" => "BIGINT".to_string(),
        "u8" | "u16" | "u32" => "INTEGER".to_string(),
        "u64" => "BIGINT".to_string(),
        "f32" => "REAL".to_string(),
        "f64" => "DOUBLE PRECISION".to_string(),
        "bool" => "BOOLEAN".to_string(),
        "String" | "&str" => "TEXT".to_string(),
        t if t.starts_with("Vec<") => "BLOB".to_string(),
        _ => "TEXT".to_string(),
    }
}

fn to_snake_case(s: &str) -> String {
    let mut result = String::new();
    let mut prev_is_upper = false;

    for (i, ch) in s.chars().enumerate() {
        if ch.is_uppercase() {
            if i > 0 && !prev_is_upper {
                result.push('_');
            }
            result.push(ch.to_ascii_lowercase());
            prev_is_upper = true;
        } else {
            result.push(ch);
            prev_is_upper = false;
        }
    }

    result
}

fn generate_migration(old_schema: &Schema, new_schema: &Schema) -> String {
    let mut migration = String::new();

    migration.push_str("-- Auto-generated migration\n");
    migration.push_str("-- WARNING: Review this migration before applying\n\n");

    let old_tables: HashMap<_, _> = old_schema.tables.iter()
        .map(|t| (t.name.clone(), t))
        .collect();

    let new_tables: HashMap<_, _> = new_schema.tables.iter()
        .map(|t| (t.name.clone(), t))
        .collect();

    for table in &new_schema.tables {
        if !old_tables.contains_key(&table.name) {
            migration.push_str(&format!("-- Create new table: {}\n", table.name));
            migration.push_str(&generate_create_table(table));
            migration.push_str("\n\n");
        } else {
            let old_table = old_tables[&table.name];
            let table_migration = generate_alter_table(old_table, table);

            if !table_migration.is_empty() {
                migration.push_str(&format!("-- Modify table: {}\n", table.name));
                migration.push_str(&table_migration);
                migration.push_str("\n\n");
            }
        }
    }

    for table in &old_schema.tables {
        if !new_tables.contains_key(&table.name) {
            migration.push_str(&format!("-- Drop table: {}\n", table.name));
            migration.push_str(&format!("DROP TABLE IF EXISTS {};\n\n", table.name));
        }
    }

    migration
}

fn generate_create_table(table: &Table) -> String {
    let mut sql = format!("CREATE TABLE {} (\n", table.name);

    for (i, column) in table.columns.iter().enumerate() {
        sql.push_str("  ");
        sql.push_str(&column.name);
        sql.push(' ');
        sql.push_str(&column.type_name);

        if column.primary_key {
            sql.push_str(" PRIMARY KEY");
        }

        if !column.nullable && !column.primary_key {
            sql.push_str(" NOT NULL");
        }

        if i < table.columns.len() - 1 {
            sql.push(',');
        }

        sql.push('\n');
    }

    sql.push_str(");");

    for index in &table.indexes {
        if index.columns.len() == 1 && index.columns[0] == "id" {
            continue;
        }

        sql.push('\n');
        if index.unique {
            sql.push_str(&format!("CREATE UNIQUE INDEX {} ON {} ({});",
                index.name,
                table.name,
                index.columns.join(", ")
            ));
        } else {
            sql.push_str(&format!("CREATE INDEX {} ON {} ({});",
                index.name,
                table.name,
                index.columns.join(", ")
            ));
        }
    }

    sql
}

fn generate_alter_table(old_table: &Table, new_table: &Table) -> String {
    let mut sql = String::new();

    let old_columns: HashMap<_, _> = old_table.columns.iter()
        .map(|c| (c.name.clone(), c))
        .collect();

    let new_columns: HashMap<_, _> = new_table.columns.iter()
        .map(|c| (c.name.clone(), c))
        .collect();

    for column in &new_table.columns {
        if !old_columns.contains_key(&column.name) {
            sql.push_str(&format!("ALTER TABLE {} ADD COLUMN {} {}",
                new_table.name,
                column.name,
                column.type_name
            ));

            if !column.nullable {
                sql.push_str(" NOT NULL DEFAULT ''");
            }

            sql.push_str(";\n");
        }
    }

    for column in &old_table.columns {
        if !new_columns.contains_key(&column.name) {
            sql.push_str(&format!("ALTER TABLE {} DROP COLUMN {};\n",
                new_table.name,
                column.name
            ));
        }
    }

    sql
}

async fn check_table_exists(backend: &mut dyn DatabaseBackend, table_name: &str) -> Result<bool> {
    let sql = format!("SELECT name FROM sqlite_master WHERE type='table' AND name='{}'", table_name);

    let results = backend.query(&sql).await?;
    Ok(!results.is_empty())
}

async fn get_table_columns(backend: &mut dyn DatabaseBackend, table_name: &str) -> Result<Vec<String>> {
    let sql = format!("PRAGMA table_info({})", table_name);

    let results = backend.query(&sql).await?;

    let columns = results.iter()
        .filter_map(|row| row.get_string("name"))
        .collect();

    Ok(columns)
}
