/// Parse REPL command input
#[derive(Debug, Clone)]
pub enum ReplCommand {
    /// Help command
    Help,
    /// Exit command
    Exit,
    /// Custom command with arguments
    Custom { command: String, args: Vec<String> },
    /// Raw SQL query or other input
    Raw(String),
}

impl ReplCommand {
    pub fn parse(input: &str) -> Self {
        let trimmed = input.trim();

        if trimmed.is_empty() {
            return Self::Raw(String::new());
        }

        // Check for dot commands
        if trimmed.starts_with('.') {
            let parts: Vec<&str> = trimmed.splitn(2, ' ').collect();
            let command = parts[0];
            let args = parts.get(1)
                .map(|s| s.split_whitespace().map(String::from).collect())
                .unwrap_or_default();

            match command {
                ".help" => Self::Help,
                ".exit" | ".quit" => Self::Exit,
                _ => Self::Custom {
                    command: command[1..].to_string(), // Remove leading dot
                    args,
                },
            }
        } else {
            Self::Raw(trimmed.to_string())
        }
    }

    pub fn is_exit(&self) -> bool {
        matches!(self, Self::Exit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_help() {
        let cmd = ReplCommand::parse(".help");
        assert!(matches!(cmd, ReplCommand::Help));
    }

    #[test]
    fn test_parse_exit() {
        let cmd = ReplCommand::parse(".exit");
        assert!(matches!(cmd, ReplCommand::Exit));

        let cmd = ReplCommand::parse(".quit");
        assert!(matches!(cmd, ReplCommand::Exit));
    }

    #[test]
    fn test_parse_custom() {
        let cmd = ReplCommand::parse(".entities");
        if let ReplCommand::Custom { command, args } = cmd {
            assert_eq!(command, "entities");
            assert!(args.is_empty());
        } else {
            panic!("Expected Custom command");
        }

        let cmd = ReplCommand::parse(".query Position Velocity");
        if let ReplCommand::Custom { command, args } = cmd {
            assert_eq!(command, "query");
            assert_eq!(args, vec!["Position", "Velocity"]);
        } else {
            panic!("Expected Custom command");
        }
    }

    #[test]
    fn test_parse_raw() {
        let cmd = ReplCommand::parse("SELECT * FROM entities");
        if let ReplCommand::Raw(sql) = cmd {
            assert_eq!(sql, "SELECT * FROM entities");
        } else {
            panic!("Expected Raw command");
        }
    }
}
