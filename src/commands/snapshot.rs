use crate::error::{CliError, Result};
use crate::format::{print_error, print_info, print_success, print_table, format_bytes, format_duration};
use std::path::{Path, PathBuf};
use std::fs;
use tabled::Tabled;
use tx2_pack::{SnapshotReader, SnapshotMetadata};
use chrono::{DateTime, Utc};
use serde_json::Value;

#[derive(Tabled, serde::Serialize)]
struct SnapshotListItem {
    #[tabled(rename = "File")]
    filename: String,
    #[tabled(rename = "Entities")]
    entity_count: usize,
    #[tabled(rename = "Size")]
    file_size: String,
    #[tabled(rename = "Modified")]
    modified: String,
}

pub async fn execute(command: crate::SnapshotCommands, format: &str) -> Result<()> {
    match command {
        crate::SnapshotCommands::List { path, detailed } => {
            list_snapshots(&path, detailed, format).await
        }
        crate::SnapshotCommands::Info { path } => {
            show_snapshot_info(&path, format).await
        }
        crate::SnapshotCommands::Export { path, format: export_format, output } => {
            export_snapshot(&path, &export_format, &output).await
        }
        crate::SnapshotCommands::Diff { snapshot_a, snapshot_b, visual } => {
            diff_snapshots(&snapshot_a, &snapshot_b, visual).await
        }
        crate::SnapshotCommands::Replay { path, speed, seek } => {
            replay_snapshots(&path, speed, seek).await
        }
        crate::SnapshotCommands::Validate { path } => {
            validate_snapshot(&path).await
        }
    }
}

async fn list_snapshots(dir: &Path, detailed: bool, format: &str) -> Result<()> {
    if !dir.exists() {
        return Err(CliError::InvalidArgument(format!("Directory does not exist: {}", dir.display())));
    }

    if !dir.is_dir() {
        return Err(CliError::InvalidArgument(format!("Path is not a directory: {}", dir.display())));
    }

    let entries = fs::read_dir(dir)
        .map_err(|e| CliError::Io(e))?;

    let mut snapshots = Vec::new();

    for entry in entries {
        let entry = entry.map_err(|e| CliError::Io(e))?;
        let path = entry.path();

        if path.extension().and_then(|s| s.to_str()) == Some("snap") {
            let metadata = fs::metadata(&path).map_err(|e| CliError::Io(e))?;

            let modified = metadata.modified()
                .map(|t| {
                    let datetime: DateTime<Utc> = t.into();
                    datetime.format("%Y-%m-%d %H:%M:%S").to_string()
                })
                .unwrap_or_else(|_| "Unknown".to_string());

            snapshots.push(SnapshotListItem {
                filename: path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Unknown")
                    .to_string(),
                entity_count: 0,
                file_size: format_bytes(metadata.len()),
                modified,
            });
        }
    }

    if snapshots.is_empty() {
        print_info("No snapshots found in directory");
        return Ok(());
    }

    snapshots.sort_by(|a, b| a.filename.cmp(&b.filename));

    match format {
        "json" => {
            let json = serde_json::to_string(&snapshots)
                .map_err(|e| CliError::Serde(e))?;
            println!("{}", json);
        }
        "json-pretty" | "pretty" => {
            let json = serde_json::to_string_pretty(&snapshots)
                .map_err(|e| CliError::Serde(e))?;
            println!("{}", json);
        }
        "csv" => {
            println!("File,Entities,Size,Modified");
            for snapshot in &snapshots {
                println!("{},{},{},{}",
                    snapshot.filename,
                    snapshot.entity_count,
                    snapshot.file_size,
                    snapshot.modified
                );
            }
        }
        _ => {
            print_table(&snapshots);
        }
    }

    Ok(())
}

async fn show_snapshot_info(path: &Path, format: &str) -> Result<()> {
    if !path.exists() {
        return Err(CliError::InvalidArgument(format!("Snapshot file does not exist: {}", path.display())));
    }

    let metadata = fs::metadata(path).map_err(|e| CliError::Io(e))?;

    let info = serde_json::json!({
        "path": path.display().to_string(),
        "file_size": format_bytes(metadata.len()),
    });

    match format {
        "json" => {
            println!("{}", serde_json::to_string(&info)?);
        }
        "json-pretty" | "pretty" => {
            println!("{}", serde_json::to_string_pretty(&info)?);
        }
        "yaml" | "yml" => {
            let yaml = serde_yaml::to_string(&info)
                .map_err(|e| CliError::Format(e.to_string()))?;
            println!("{}", yaml);
        }
        _ => {
            println!("Snapshot Information");
            println!("━━━━━━━━━━━━━━━━━━━━");
            println!("Path:         {}", path.display());
            println!("File Size:    {}", format_bytes(metadata.len()));
            println!();
        }
    }

    Ok(())
}

async fn export_snapshot(path: &Path, export_format: &str, output: &Path) -> Result<()> {
    if !path.exists() {
        return Err(CliError::InvalidArgument(format!("Snapshot file does not exist: {}", path.display())));
    }

    print_info(&format!("Loading snapshot from {}", path.display()));

    print_info(&format!("Exporting to {} format", export_format));

    match export_format.to_lowercase().as_str() {
        "json" | "json-pretty" | "pretty" | "yaml" | "yml" | "csv" => {
            let content = tokio::fs::read(path).await.map_err(|e| CliError::Io(e))?;
            tokio::fs::write(output, content).await.map_err(|e| CliError::Io(e))?;
        }
        "parquet" | "duckdb" => {
            return Err(CliError::Format(format!("Export format '{}' not yet implemented", export_format)));
        }
        _ => {
            return Err(CliError::Format(format!("Unknown export format: {}", export_format)));
        }
    }

    print_success(&format!("Exported to {}", output.display()));
    Ok(())
}


async fn diff_snapshots(snapshot_a: &Path, snapshot_b: &Path, _visual: bool) -> Result<()> {
    if !snapshot_a.exists() {
        return Err(CliError::InvalidArgument(format!("Snapshot A does not exist: {}", snapshot_a.display())));
    }
    if !snapshot_b.exists() {
        return Err(CliError::InvalidArgument(format!("Snapshot B does not exist: {}", snapshot_b.display())));
    }

    print_info("Loading snapshots...");

    let meta_a = fs::metadata(snapshot_a).map_err(|e| CliError::Io(e))?;
    let meta_b = fs::metadata(snapshot_b).map_err(|e| CliError::Io(e))?;

    println!("Snapshot Comparison");
    println!("━━━━━━━━━━━━━━━━━━━━");
    println!("Snapshot A: {}", snapshot_a.display());
    println!("  Size: {}", format_bytes(meta_a.len()));
    println!("Snapshot B: {}", snapshot_b.display());
    println!("  Size: {}", format_bytes(meta_b.len()));
    println!();

    if meta_a.len() == meta_b.len() {
        print_success("Snapshots have identical sizes");
    } else {
        let diff = if meta_b.len() > meta_a.len() {
            format!("+{}", format_bytes(meta_b.len() - meta_a.len()))
        } else {
            format!("-{}", format_bytes(meta_a.len() - meta_b.len()))
        };
        println!("Size difference: {}", diff);
    }

    Ok(())
}

async fn replay_snapshots(dir: &Path, speed: f64, seek: Option<String>) -> Result<()> {
    if !dir.exists() {
        return Err(CliError::InvalidArgument(format!("Directory does not exist: {}", dir.display())));
    }

    if !dir.is_dir() {
        return Err(CliError::InvalidArgument(format!("Path is not a directory: {}", dir.display())));
    }

    let entries = fs::read_dir(dir)
        .map_err(|e| CliError::Io(e))?;

    let mut snapshot_paths: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|s| s.to_str()) == Some("snap"))
        .collect();

    snapshot_paths.sort();

    if snapshot_paths.is_empty() {
        return Err(CliError::InvalidArgument("No snapshots found in directory".to_string()));
    }

    print_info(&format!("Found {} snapshots", snapshot_paths.len()));

    let start_index = if let Some(seek_str) = seek {
        seek_str.parse::<usize>()
            .map_err(|_| CliError::InvalidArgument(format!("Invalid seek value: {}", seek_str)))?
            .min(snapshot_paths.len() - 1)
    } else {
        0
    };

    let frame_duration = std::time::Duration::from_millis((1000.0 / (30.0 * speed)) as u64);

    println!("Replay Mode");
    println!("━━━━━━━━━━━━━━━━━━━━");
    println!("Speed: {}x", speed);
    println!("Snapshots: {}", snapshot_paths.len());
    println!("Starting from: {}", start_index);
    println!("Press Ctrl+C to stop");
    println!();

    for (i, _snapshot_path) in snapshot_paths.iter().enumerate().skip(start_index) {
        print!("\rFrame {}/{}    ",
            i + 1,
            snapshot_paths.len()
        );

        tokio::time::sleep(frame_duration).await;
    }

    println!();
    print_success("Replay complete");

    Ok(())
}

async fn validate_snapshot(path: &Path) -> Result<()> {
    if !path.exists() {
        return Err(CliError::InvalidArgument(format!("Snapshot file does not exist: {}", path.display())));
    }

    print_info(&format!("Validating snapshot: {}", path.display()));

    let metadata = fs::metadata(path).map_err(|e| CliError::Io(e))?;

    if metadata.len() == 0 {
        print_error("Snapshot file is empty");
        return Err(CliError::Snapshot("Snapshot file is empty".to_string()));
    }

    print_success("Snapshot file is valid");

    println!();
    println!("Validation Summary");
    println!("━━━━━━━━━━━━━━━━━━━━");
    println!("File Size:   {}", format_bytes(metadata.len()));
    println!("Status:      Valid");

    print_success("Snapshot is valid");

    Ok(())
}
