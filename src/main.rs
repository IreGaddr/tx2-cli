use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod commands;
mod format;
mod error;
mod repl;
mod tui;

use error::Result;

#[derive(Parser)]
#[command(name = "tx2")]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Output format (table, json, csv, yaml)
    #[arg(short, long, global = true, default_value = "table")]
    format: String,

    /// Disable colored output
    #[arg(long, global = true)]
    no_color: bool,

    /// Verbose output
    #[arg(short, long, global = true)]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Manage snapshots and checkpoints
    Snapshot {
        #[command(subcommand)]
        command: SnapshotCommands,
    },

    /// Execute SQL queries against analytics databases
    Query {
        /// Database URL (sqlite://, postgresql://, duckdb://)
        #[arg(short, long)]
        db: String,

        /// SQL query to execute
        query: Option<String>,

        /// Interactive SQL mode
        #[arg(short, long)]
        interactive: bool,

        /// Output file (default: stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Connect to running TX-2 application
    Connect {
        /// Connection URL (ws://, stdio://, ipc://)
        url: String,

        /// Interactive REPL mode
        #[arg(short, long)]
        interactive: bool,

        /// Launch TUI (terminal UI) mode
        #[arg(short, long)]
        tui: bool,
    },

    /// Inspect schema and generate migrations
    Schema {
        #[command(subcommand)]
        command: SchemaCommands,
    },

    /// Development and debugging tools
    Dev {
        #[command(subcommand)]
        command: DevCommands,
    },

    /// Create a new TX-2 project
    New {
        /// Project name
        name: String,

        /// Project template (game, app, multiplayer)
        #[arg(short, long, default_value = "app")]
        template: String,
    },

    /// Network debugging and traffic analysis
    Network {
        #[command(subcommand)]
        command: NetworkCommands,
    },
}

#[derive(Subcommand)]
enum SnapshotCommands {
    /// List all snapshots in a directory
    List {
        /// Directory containing snapshots
        path: PathBuf,

        /// Show detailed information
        #[arg(short, long)]
        detailed: bool,
    },

    /// Show detailed information about a snapshot
    Info {
        /// Snapshot file path
        path: PathBuf,
    },

    /// Export snapshot to different format
    Export {
        /// Snapshot file path
        path: PathBuf,

        /// Export format (json, yaml, csv, parquet, duckdb)
        #[arg(short, long, default_value = "json")]
        format: String,

        /// Output file
        #[arg(short, long)]
        output: PathBuf,
    },

    /// Compare two snapshots
    Diff {
        /// First snapshot
        snapshot_a: PathBuf,

        /// Second snapshot
        snapshot_b: PathBuf,

        /// Show visual diff
        #[arg(short, long)]
        visual: bool,
    },

    /// Replay snapshots as animation
    Replay {
        /// Directory containing snapshots
        path: PathBuf,

        /// Playback speed multiplier
        #[arg(short, long, default_value = "1.0")]
        speed: f64,

        /// Seek to specific timestamp
        #[arg(long)]
        seek: Option<String>,
    },

    /// Validate snapshot integrity
    Validate {
        /// Snapshot file path
        path: PathBuf,
    },
}

#[derive(Subcommand)]
enum SchemaCommands {
    /// Generate schema from Rust types
    Generate {
        /// Source directory
        path: PathBuf,

        /// Output file
        #[arg(short, long)]
        output: PathBuf,
    },

    /// Validate schema against database
    Validate {
        /// Schema file
        schema: PathBuf,

        /// Database URL
        #[arg(short, long)]
        db: String,
    },

    /// Generate diff between schemas
    Diff {
        /// Old schema
        old: PathBuf,

        /// New schema
        new: PathBuf,

        /// Output migration SQL
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Apply migration to database
    Migrate {
        /// Database URL
        #[arg(short, long)]
        db: String,

        /// Migration SQL file
        migration: PathBuf,
    },
}

#[derive(Subcommand)]
enum DevCommands {
    /// Generate test entities
    GenerateEntities {
        /// Number of entities to generate
        #[arg(short, long, default_value = "1000")]
        count: usize,

        /// Output snapshot file
        #[arg(short, long)]
        output: PathBuf,
    },

    /// Benchmark sync performance
    BenchmarkSync {
        /// Application to benchmark
        app: String,

        /// Duration in seconds
        #[arg(short, long, default_value = "60")]
        duration: u64,

        /// Baseline file for comparison
        #[arg(short, long)]
        baseline: Option<PathBuf>,
    },

    /// Profile memory usage
    ProfileMemory {
        /// Application to profile
        app: String,

        /// Duration in seconds
        #[arg(short, long, default_value = "30")]
        duration: u64,
    },

    /// Validate world consistency
    Validate {
        /// Snapshot file
        snapshot: PathBuf,
    },

    /// Fuzz test snapshots
    Fuzz {
        /// Directory containing snapshots
        path: PathBuf,

        /// Number of iterations
        #[arg(short, long, default_value = "1000")]
        iterations: usize,
    },
}

#[derive(Subcommand)]
enum NetworkCommands {
    /// Monitor network traffic in real-time
    Monitor {
        /// Connection URL (ws://, wss://)
        url: String,
    },

    /// Dump network messages to file
    Dump {
        /// Connection URL
        url: String,

        /// Output file
        #[arg(short, long)]
        output: PathBuf,
    },

    /// Replay network dump
    Replay {
        /// Dump file path
        path: PathBuf,

        /// Playback speed multiplier
        #[arg(short, long, default_value = "1.0")]
        speed: f64,
    },

    /// Analyze network dump statistics
    Analyze {
        /// Dump file path
        path: PathBuf,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Set up colored output
    if cli.no_color {
        colored::control::set_override(false);
    }

    // Execute command
    match cli.command {
        Commands::Snapshot { command } => {
            commands::snapshot::execute(command, &cli.format).await?;
        }
        Commands::Query { db, query, interactive, output } => {
            commands::query::execute(db, query, interactive, output, &cli.format).await?;
        }
        Commands::Connect { url, interactive, tui } => {
            if tui {
                crate::tui::world_inspector::start(&url).await?;
            } else {
                commands::connect::execute(url, interactive).await?;
            }
        }
        Commands::Schema { command } => {
            commands::schema::execute(command).await?;
        }
        Commands::Dev { command } => {
            commands::dev::execute(command).await?;
        }
        Commands::New { name, template } => {
            commands::new::execute(name, template).await?;
        }
        Commands::Network { command } => {
            match command {
                NetworkCommands::Monitor { url } => {
                    commands::network::monitor(url).await?;
                }
                NetworkCommands::Dump { url, output } => {
                    commands::network::dump(url, &output).await?;
                }
                NetworkCommands::Replay { path, speed } => {
                    commands::network::replay(&path, speed).await?;
                }
                NetworkCommands::Analyze { path } => {
                    commands::network::analyze(&path).await?;
                }
            }
        }
    }

    Ok(())
}
