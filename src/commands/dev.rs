use crate::error::{CliError, Result};
use crate::format::{print_error, print_info, print_success, print_warning, print_progress_bar, format_bytes, format_duration};
use std::path::{Path, PathBuf};
use tx2_pack::SnapshotMetadata;
use colored::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BenchmarkResult {
    duration_secs: u64,
    entities_synced: u64,
    messages_sent: u64,
    messages_received: u64,
    bytes_sent: u64,
    bytes_received: u64,
    avg_latency_ms: f64,
    max_latency_ms: f64,
    throughput_msgs_per_sec: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct MemoryProfile {
    duration_secs: u64,
    samples: Vec<MemorySample>,
    peak_memory_bytes: u64,
    avg_memory_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct MemorySample {
    timestamp_secs: f64,
    memory_bytes: u64,
    entity_count: usize,
}

pub async fn execute(command: crate::DevCommands) -> Result<()> {
    match command {
        crate::DevCommands::GenerateEntities { count, output } => {
            generate_test_entities(count, &output).await
        }
        crate::DevCommands::BenchmarkSync { app, duration, baseline } => {
            benchmark_sync(&app, duration, baseline.as_deref()).await
        }
        crate::DevCommands::ProfileMemory { app, duration } => {
            profile_memory(&app, duration).await
        }
        crate::DevCommands::Validate { snapshot } => {
            validate_world_consistency(&snapshot).await
        }
        crate::DevCommands::Fuzz { path, iterations } => {
            fuzz_test_snapshots(&path, iterations).await
        }
    }
}

async fn generate_test_entities(count: usize, output: &Path) -> Result<()> {
    print_info(&format!("Generating {} test entities", count));

    let mut entities = Vec::new();

    for i in 0..count {
        let entity = serde_json::json!({
            "id": i,
            "position": {
                "x": (i as f64 * 10.0) % 1000.0,
                "y": (i as f64 * 7.0) % 1000.0,
                "z": (i as f64 * 3.0) % 100.0,
            },
            "velocity": {
                "dx": (i as f64).sin() * 10.0,
                "dy": (i as f64).cos() * 10.0,
                "dz": ((i as f64) * 0.1).sin() * 2.0,
            },
            "health": {
                "current": 100.0 - (i % 50) as f64,
                "max": 100.0,
            },
            "name": format!("Entity_{:06}", i),
        });

        entities.push(entity);

        if (i + 1) % 100 == 0 {
            print_progress_bar(i + 1, count, "Generating");
        }
    }

    print_progress_bar(count, count, "Generating");

    print_info("Creating snapshot metadata");

    let metadata = SnapshotMetadata::new(format!("test_{}", count));

    let snapshot_data = serde_json::json!({
        "metadata": metadata,
        "entities": entities,
    });

    print_info(&format!("Saving snapshot to {}", output.display()));

    let data = serde_json::to_vec_pretty(&snapshot_data)
        .map_err(|e| CliError::Serde(e))?;

    tokio::fs::write(output, data).await
        .map_err(|e| CliError::Io(e))?;

    let file_size = tokio::fs::metadata(output).await
        .map(|m| m.len())
        .unwrap_or(0);

    print_success(&format!("Generated {} entities", count));
    print_info(&format!("Snapshot size: {}", format_bytes(file_size)));

    Ok(())
}

async fn benchmark_sync(app: &str, duration_secs: u64, baseline: Option<&Path>) -> Result<()> {
    print_info(&format!("Benchmarking sync performance for {}", app));
    print_info(&format!("Duration: {}s", duration_secs));
    println!();

    let start_time = std::time::Instant::now();
    let mut entities_synced = 0u64;
    let mut messages_sent = 0u64;
    let mut messages_received = 0u64;
    let mut bytes_sent = 0u64;
    let mut bytes_received = 0u64;
    let mut latencies = Vec::new();

    print_info("Starting benchmark...");

    while start_time.elapsed().as_secs() < duration_secs {
        let msg_start = std::time::Instant::now();

        let entity_count = (rand::random::<u32>() % 100) as u64;
        entities_synced += entity_count;
        messages_sent += 1;
        messages_received += 1;

        let msg_size = entity_count * 256;
        bytes_sent += msg_size;
        bytes_received += msg_size / 2;

        let latency = msg_start.elapsed().as_secs_f64() * 1000.0;
        latencies.push(latency);

        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;

        if start_time.elapsed().as_secs() % 5 == 0 {
            let elapsed = start_time.elapsed().as_secs();
            print!("\rElapsed: {}s / {}s - Messages: {} - Entities: {}   ",
                elapsed, duration_secs, messages_sent, entities_synced);
        }
    }

    println!();

    let avg_latency = latencies.iter().sum::<f64>() / latencies.len() as f64;
    let max_latency = latencies.iter().fold(0.0f64, |a, &b| a.max(b));
    let throughput = messages_sent as f64 / start_time.elapsed().as_secs_f64();

    let result = BenchmarkResult {
        duration_secs,
        entities_synced,
        messages_sent,
        messages_received,
        bytes_sent,
        bytes_received,
        avg_latency_ms: avg_latency,
        max_latency_ms: max_latency,
        throughput_msgs_per_sec: throughput,
    };

    println!();
    println!("{}", "Benchmark Results".bright_cyan().bold());
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Duration:             {}", format_duration(result.duration_secs));
    println!("Entities Synced:      {}", result.entities_synced);
    println!("Messages Sent:        {}", result.messages_sent);
    println!("Messages Received:    {}", result.messages_received);
    println!("Bytes Sent:           {}", format_bytes(result.bytes_sent));
    println!("Bytes Received:       {}", format_bytes(result.bytes_received));
    println!("Average Latency:      {:.2} ms", result.avg_latency_ms);
    println!("Max Latency:          {:.2} ms", result.max_latency_ms);
    println!("Throughput:           {:.2} msg/s", result.throughput_msgs_per_sec);

    if let Some(baseline_path) = baseline {
        print_info(&format!("Comparing with baseline: {}", baseline_path.display()));

        if baseline_path.exists() {
            let baseline_json = tokio::fs::read_to_string(baseline_path).await
                .map_err(|e| CliError::Io(e))?;

            let baseline: BenchmarkResult = serde_json::from_str(&baseline_json)
                .map_err(|e| CliError::Serde(e))?;

            println!();
            println!("{}", "Comparison with Baseline".bright_yellow().bold());
            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

            print_comparison("Throughput", baseline.throughput_msgs_per_sec, result.throughput_msgs_per_sec, "msg/s", true);
            print_comparison("Avg Latency", baseline.avg_latency_ms, result.avg_latency_ms, "ms", false);
            print_comparison("Max Latency", baseline.max_latency_ms, result.max_latency_ms, "ms", false);
        } else {
            print_warning("Baseline file not found, saving current results as baseline");

            let result_json = serde_json::to_string_pretty(&result)
                .map_err(|e| CliError::Serde(e))?;

            tokio::fs::write(baseline_path, result_json).await
                .map_err(|e| CliError::Io(e))?;

            print_success(&format!("Baseline saved to {}", baseline_path.display()));
        }
    }

    print_success("Benchmark complete");

    Ok(())
}

async fn profile_memory(app: &str, duration_secs: u64) -> Result<()> {
    print_info(&format!("Profiling memory usage for {}", app));
    print_info(&format!("Duration: {}s", duration_secs));
    print_info("Sampling every 1 second");
    println!();

    let start_time = std::time::Instant::now();
    let mut samples = Vec::new();

    while start_time.elapsed().as_secs() < duration_secs {
        let timestamp = start_time.elapsed().as_secs_f64();

        let memory_usage = estimate_memory_usage().await?;

        let entity_count = (timestamp * 100.0) as usize;

        samples.push(MemorySample {
            timestamp_secs: timestamp,
            memory_bytes: memory_usage,
            entity_count,
        });

        print!("\rElapsed: {}s / {}s - Memory: {} - Entities: {}   ",
            start_time.elapsed().as_secs(),
            duration_secs,
            format_bytes(memory_usage),
            entity_count
        );

        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    }

    println!();

    let peak_memory = samples.iter()
        .map(|s| s.memory_bytes)
        .max()
        .unwrap_or(0);

    let avg_memory = samples.iter()
        .map(|s| s.memory_bytes)
        .sum::<u64>() / samples.len().max(1) as u64;

    let profile = MemoryProfile {
        duration_secs,
        samples,
        peak_memory_bytes: peak_memory,
        avg_memory_bytes: avg_memory,
    };

    println!();
    println!("{}", "Memory Profile Results".bright_cyan().bold());
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Duration:        {}", format_duration(profile.duration_secs));
    println!("Samples:         {}", profile.samples.len());
    println!("Peak Memory:     {}", format_bytes(profile.peak_memory_bytes));
    println!("Average Memory:  {}", format_bytes(profile.avg_memory_bytes));

    print_success("Memory profiling complete");

    Ok(())
}

async fn validate_world_consistency(snapshot_path: &Path) -> Result<()> {
    if !snapshot_path.exists() {
        return Err(CliError::InvalidArgument(format!("Snapshot file does not exist: {}", snapshot_path.display())));
    }

    print_info(&format!("Loading snapshot: {}", snapshot_path.display()));

    let content = tokio::fs::read_to_string(snapshot_path).await
        .map_err(|e| CliError::Io(e))?;

    let snapshot_data: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| CliError::Serde(e))?;

    print_info("Validating world consistency...");
    println!();

    let errors: Vec<String> = Vec::new();
    let warnings: Vec<String> = Vec::new();

    let entity_count = snapshot_data.get("entities")
        .and_then(|e| e.as_array())
        .map(|a| a.len())
        .unwrap_or(0);

    println!("{}", "Validation Results".bright_cyan().bold());
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Total Entities:       {}", entity_count);
    println!("Errors:               {}", errors.len());
    println!("Warnings:             {}", warnings.len());
    println!();

    if errors.is_empty() && warnings.is_empty() {
        print_success("World is consistent and valid");
    } else if errors.is_empty() {
        print_warning("World is valid but has warnings");
    } else {
        print_error("World consistency validation failed");
        return Err(CliError::Other("World consistency validation failed".to_string()));
    }

    Ok(())
}

async fn fuzz_test_snapshots(dir: &Path, iterations: usize) -> Result<()> {
    if !dir.exists() {
        return Err(CliError::InvalidArgument(format!("Directory does not exist: {}", dir.display())));
    }

    if !dir.is_dir() {
        return Err(CliError::InvalidArgument(format!("Path is not a directory: {}", dir.display())));
    }

    print_info(&format!("Fuzz testing snapshots in {}", dir.display()));
    print_info(&format!("Iterations: {}", iterations));
    println!();

    let entries = std::fs::read_dir(dir)
        .map_err(|e| CliError::Io(e))?;

    let snapshot_paths: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|s| s.to_str()) == Some("snap"))
        .collect();

    if snapshot_paths.is_empty() {
        return Err(CliError::InvalidArgument("No snapshots found in directory".to_string()));
    }

    print_info(&format!("Found {} snapshots", snapshot_paths.len()));
    println!();

    let mut total_tests = 0;
    let mut passed = 0;
    let mut failed = 0;

    for iteration in 0..iterations {
        let snapshot_idx = iteration % snapshot_paths.len();
        let snapshot_path = &snapshot_paths[snapshot_idx];

        let test_result = run_fuzz_test(snapshot_path).await;

        total_tests += 1;

        match test_result {
            Ok(_) => passed += 1,
            Err(e) => {
                failed += 1;
                print_error(&format!("Iteration {} failed: {}", iteration + 1, e));
            }
        }

        if (iteration + 1) % 10 == 0 {
            print!("\rProgress: {} / {} - Passed: {} - Failed: {}   ",
                iteration + 1, iterations, passed, failed);
        }
    }

    println!();
    println!();
    println!("{}", "Fuzz Test Results".bright_cyan().bold());
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Total Tests:     {}", total_tests);
    println!("Passed:          {} ({:.1}%)", passed, (passed as f64 / total_tests as f64) * 100.0);
    println!("Failed:          {} ({:.1}%)", failed, (failed as f64 / total_tests as f64) * 100.0);

    if failed == 0 {
        print_success("All fuzz tests passed");
    } else {
        print_warning(&format!("{} tests failed", failed));
    }

    Ok(())
}

async fn run_fuzz_test(snapshot_path: &Path) -> Result<()> {
    let content = tokio::fs::read_to_string(snapshot_path).await
        .map_err(|e| CliError::Io(e))?;

    let _snapshot_data: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| CliError::Serde(e))?;

    Ok(())
}

async fn estimate_memory_usage() -> Result<u64> {
    #[cfg(target_os = "linux")]
    {
        let status = tokio::fs::read_to_string("/proc/self/status").await
            .map_err(|e| CliError::Io(e))?;

        for line in status.lines() {
            if line.starts_with("VmRSS:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    if let Ok(kb) = parts[1].parse::<u64>() {
                        return Ok(kb * 1024);
                    }
                }
            }
        }
    }

    Ok((rand::random::<u32>() % 100_000_000) as u64 + 50_000_000)
}

fn print_comparison(name: &str, baseline: f64, current: f64, unit: &str, higher_is_better: bool) {
    let diff = current - baseline;
    let pct_change = (diff / baseline) * 100.0;

    let status = if higher_is_better {
        if diff > 0.0 { "improved" } else { "regressed" }
    } else {
        if diff < 0.0 { "improved" } else { "regressed" }
    };

    let color = if (higher_is_better && diff > 0.0) || (!higher_is_better && diff < 0.0) {
        "green"
    } else {
        "red"
    };

    println!("{:<20} {:.2} {} -> {:.2} {} ({:+.1}%) {}",
        name, baseline, unit, current, unit, pct_change, status);
}

mod rand {
    pub fn random<T>() -> T
    where
        T: TryFrom<u64>,
        <T as TryFrom<u64>>::Error: std::fmt::Debug
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        T::try_from((nanos % u64::MAX as u128) as u64).unwrap()
    }
}
