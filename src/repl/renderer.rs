use colored::*;
use serde_json::Value;
use std::collections::HashMap;

/// Render REPL output in various formats
pub struct ReplRenderer {
    pub use_colors: bool,
}

impl ReplRenderer {
    pub fn new(use_colors: bool) -> Self {
        Self { use_colors }
    }

    /// Render a success message
    pub fn success(&self, message: &str) {
        if self.use_colors {
            println!("{} {}", "✓".green().bold(), message);
        } else {
            println!("✓ {}", message);
        }
    }

    /// Render an error message
    pub fn error(&self, message: &str) {
        if self.use_colors {
            eprintln!("{} {}", "✗".red().bold(), message.red());
        } else {
            eprintln!("✗ {}", message);
        }
    }

    /// Render an info message
    pub fn info(&self, message: &str) {
        if self.use_colors {
            println!("{} {}", "ℹ".blue().bold(), message);
        } else {
            println!("ℹ {}", message);
        }
    }

    /// Render a warning message
    pub fn warning(&self, message: &str) {
        if self.use_colors {
            println!("{} {}", "⚠".yellow().bold(), message.yellow());
        } else {
            println!("⚠ {}", message);
        }
    }

    /// Render a key-value pair
    pub fn key_value(&self, key: &str, value: &str) {
        if self.use_colors {
            println!("  {}: {}", key.bright_cyan(), value);
        } else {
            println!("  {}: {}", key, value);
        }
    }

    /// Render JSON data
    pub fn json(&self, data: &Value) {
        let formatted = serde_json::to_string_pretty(data)
            .unwrap_or_else(|_| "{}".to_string());
        println!("{}", formatted);
    }

    /// Render a table header
    pub fn table_header(&self, headers: &[&str]) {
        if self.use_colors {
            println!("┌{}┐", "─".repeat(80));
            print!("│");
            for header in headers {
                print!(" {:<15} │", header.bright_cyan().bold());
            }
            println!();
            println!("├{}┤", "─".repeat(80));
        } else {
            println!("+{}+", "-".repeat(80));
            print!("|");
            for header in headers {
                print!(" {:<15} |", header);
            }
            println!();
            println!("+{}+", "-".repeat(80));
        }
    }

    /// Render a table row
    pub fn table_row(&self, values: &[&str]) {
        print!("│");
        for value in values {
            print!(" {:<15} │", value);
        }
        println!();
    }

    /// Render a table footer
    pub fn table_footer(&self) {
        if self.use_colors {
            println!("└{}┘", "─".repeat(80));
        } else {
            println!("+{}+", "-".repeat(80));
        }
    }

    /// Render a section header
    pub fn section(&self, title: &str) {
        if self.use_colors {
            println!();
            println!("{}", title.bright_cyan().bold());
            println!("{}", "━".repeat(title.len()));
        } else {
            println!();
            println!("{}", title);
            println!("{}", "=".repeat(title.len()));
        }
    }

    /// Render a list of items
    pub fn list(&self, items: &[String]) {
        for item in items {
            if self.use_colors {
                println!("  • {}", item.bright_white());
            } else {
                println!("  • {}", item);
            }
        }
    }

    /// Render a map as key-value pairs
    pub fn map(&self, data: &HashMap<String, String>) {
        for (key, value) in data {
            self.key_value(key, value);
        }
    }
}

impl Default for ReplRenderer {
    fn default() -> Self {
        Self::new(true)
    }
}
