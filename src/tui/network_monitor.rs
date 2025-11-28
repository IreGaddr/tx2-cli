use super::components::{MetricsGraph, StatusBar};

/// Network traffic monitor TUI
///
/// Displays real-time network metrics and message flow.
///
/// Layout:
/// ```
/// ┌─────────────────────────────────────────────────────────────┐
/// │ TX-2 Network Monitor                     [Monitoring: ws://]│
/// ├─────────────────────────────────────────────────────────────┤
/// │                                                             │
/// │  Throughput (msg/s)                                         │
/// │  ▃▅▇█▇▅▃▁                                                   │
/// │                                                             │
/// │  Compression Ratio                                          │
/// │  ▁▂▃▅▇█▇▅▃▂▁                                                │
/// │                                                             │
/// ├─────────────────────────────────────────────────────────────┤
/// │  Recent Messages:                                           │
/// │  [14:32:10] → Delta (234 bytes, 1171× compression)          │
/// │  [14:32:11] ← Snapshot Request                              │
/// │  [14:32:11] → Full Snapshot (1.2 MB)                        │
/// │  [14:32:12] → Delta (189 bytes, 892× compression)           │
/// ├─────────────────────────────────────────────────────────────┤
/// │ [q] Quit  [p] Pause  [c] Clear  [s] Save                   │
/// └─────────────────────────────────────────────────────────────┘
/// ```
pub struct NetworkMonitor {
    /// Throughput graph
    pub throughput_graph: MetricsGraph,
    /// Compression ratio graph
    pub compression_graph: MetricsGraph,
    /// Status bar
    pub status_bar: StatusBar,
    /// Recent messages
    pub recent_messages: Vec<String>,
    /// Connection URL
    pub connection_url: String,
    /// Is paused
    pub paused: bool,
}

impl NetworkMonitor {
    pub fn new(connection_url: String) -> Self {
        let mut status_bar = StatusBar::new();
        status_bar.set_left("TX-2 Network Monitor".to_string());
        status_bar.set_right(format!("Monitoring: {}", connection_url));

        Self {
            throughput_graph: MetricsGraph::new("Throughput (msg/s)".to_string()),
            compression_graph: MetricsGraph::new("Compression Ratio".to_string()),
            status_bar,
            recent_messages: Vec::new(),
            connection_url,
            paused: false,
        }
    }

    pub fn add_message(&mut self, message: String) {
        if !self.paused {
            self.recent_messages.push(message);
            if self.recent_messages.len() > 10 {
                self.recent_messages.remove(0);
            }
        }
    }

    pub fn update_throughput(&mut self, value: f64) {
        if !self.paused {
            self.throughput_graph.add_data_point(value);
        }
    }

    pub fn update_compression(&mut self, value: f64) {
        if !self.paused {
            self.compression_graph.add_data_point(value);
        }
    }

    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
        let status = if self.paused { "PAUSED" } else { "MONITORING" };
        self.status_bar.set_center(status.to_string());
    }

    pub fn clear(&mut self) {
        self.recent_messages.clear();
        self.throughput_graph.clear();
        self.compression_graph.clear();
    }
}

/// Start the network monitor TUI
pub async fn start(_connection_url: &str) -> crate::error::Result<()> {
    println!("Network Monitor TUI not yet implemented.");
    println!("Requires ratatui integration.");
    println!();
    println!("Planned features:");
    println!("  • Real-time throughput graphs");
    println!("  • Compression ratio visualization");
    println!("  • Message log with filtering");
    println!("  • Pause/resume monitoring");
    println!("  • Export to file");
    println!();
    println!("Add ratatui to Cargo.toml to enable this feature:");
    println!("  ratatui = \"0.26\"");
    println!("  crossterm = \"0.27\"");

    Ok(())
}
