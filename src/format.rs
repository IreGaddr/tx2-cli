use crate::error::Result;
use colored::*;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use tabled::{Table, Tabled, settings::Style};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Table,
    Json,
    JsonPretty,
    Csv,
    Yaml,
}

impl OutputFormat {
    pub fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "table" => Ok(Self::Table),
            "json" => Ok(Self::Json),
            "json-pretty" | "pretty" => Ok(Self::JsonPretty),
            "csv" => Ok(Self::Csv),
            "yaml" | "yml" => Ok(Self::Yaml),
            _ => Err(crate::error::CliError::Format(
                format!("Unknown format: {}", s)
            )),
        }
    }
}

pub fn format_value(value: &Value, format: &str) -> Result<String> {
    let fmt = OutputFormat::from_str(format)?;

    Ok(match fmt {
        OutputFormat::Json => serde_json::to_string(value)?,
        OutputFormat::JsonPretty => serde_json::to_string_pretty(value)?,
        OutputFormat::Yaml => serde_yaml::to_string(value)
            .map_err(|e| crate::error::CliError::Format(e.to_string()))?,
        OutputFormat::Table | OutputFormat::Csv => {
            // For simple values, just convert to string
            match value {
                Value::String(s) => s.clone(),
                Value::Number(n) => n.to_string(),
                Value::Bool(b) => b.to_string(),
                Value::Null => "null".to_string(),
                _ => serde_json::to_string_pretty(value)?,
            }
        }
    })
}

pub fn print_success(message: &str) {
    println!("{} {}", "✓".green().bold(), message);
}

pub fn print_error(message: &str) {
    eprintln!("{} {}", "✗".red().bold(), message);
}

pub fn print_warning(message: &str) {
    println!("{} {}", "⚠".yellow().bold(), message);
}

pub fn print_info(message: &str) {
    println!("{} {}", "ℹ".blue().bold(), message);
}

#[derive(Tabled)]
pub struct SimpleRow {
    #[tabled(rename = "Key")]
    pub key: String,
    #[tabled(rename = "Value")]
    pub value: String,
}

pub fn print_key_value(data: &HashMap<String, String>) {
    let rows: Vec<SimpleRow> = data
        .iter()
        .map(|(k, v)| SimpleRow {
            key: k.clone(),
            value: v.clone(),
        })
        .collect();

    let table = Table::new(rows).with(Style::rounded()).to_string();
    println!("{}", table);
}

pub fn print_table<T: Tabled>(items: &[T]) {
    if items.is_empty() {
        print_warning("No results found");
        return;
    }

    let table = Table::new(items).with(Style::rounded()).to_string();
    println!("{}", table);
}

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    format!("{:.2} {}", size, UNITS[unit_index])
}

pub fn format_duration(seconds: u64) -> String {
    if seconds < 60 {
        format!("{}s", seconds)
    } else if seconds < 3600 {
        format!("{}m {}s", seconds / 60, seconds % 60)
    } else {
        let hours = seconds / 3600;
        let minutes = (seconds % 3600) / 60;
        let secs = seconds % 60;
        format!("{}h {}m {}s", hours, minutes, secs)
    }
}

pub fn print_progress_bar(current: usize, total: usize, prefix: &str) {
    let percentage = (current as f64 / total as f64 * 100.0) as usize;
    let bar_width = 40;
    let filled = (current as f64 / total as f64 * bar_width as f64) as usize;
    let empty = bar_width - filled;

    print!("\r{} [{}{}] {}% ({}/{})",
        prefix,
        "=".repeat(filled).green(),
        " ".repeat(empty),
        percentage,
        current,
        total
    );

    if current == total {
        println!();
    }
}
