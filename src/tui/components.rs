/// Reusable TUI components and widgets
///
/// Placeholder for TUI component implementations.
/// These will be built using ratatui when fully implemented.

/// Table widget for displaying entity lists
pub struct EntityTable {
    /// Column headers
    pub headers: Vec<String>,
    /// Row data
    pub rows: Vec<Vec<String>>,
    /// Selected row index
    pub selected: usize,
}

impl EntityTable {
    pub fn new() -> Self {
        Self {
            headers: Vec::new(),
            rows: Vec::new(),
            selected: 0,
        }
    }

    pub fn with_headers(mut self, headers: Vec<String>) -> Self {
        self.headers = headers;
        self
    }

    pub fn add_row(&mut self, row: Vec<String>) {
        self.rows.push(row);
    }

    pub fn select_next(&mut self) {
        if !self.rows.is_empty() {
            self.selected = (self.selected + 1) % self.rows.len();
        }
    }

    pub fn select_previous(&mut self) {
        if !self.rows.is_empty() && self.selected > 0 {
            self.selected -= 1;
        }
    }
}

impl Default for EntityTable {
    fn default() -> Self {
        Self::new()
    }
}

/// Graph widget for displaying metrics over time
pub struct MetricsGraph {
    /// Data points
    pub data: Vec<f64>,
    /// Maximum value for scaling
    pub max_value: f64,
    /// Graph title
    pub title: String,
}

impl MetricsGraph {
    pub fn new(title: String) -> Self {
        Self {
            data: Vec::new(),
            max_value: 100.0,
            title,
        }
    }

    pub fn add_data_point(&mut self, value: f64) {
        self.data.push(value);
        if value > self.max_value {
            self.max_value = value;
        }
    }

    pub fn clear(&mut self) {
        self.data.clear();
        self.max_value = 100.0;
    }
}

/// Status bar widget
pub struct StatusBar {
    /// Left-aligned text
    pub left_text: String,
    /// Center-aligned text
    pub center_text: String,
    /// Right-aligned text
    pub right_text: String,
}

impl StatusBar {
    pub fn new() -> Self {
        Self {
            left_text: String::new(),
            center_text: String::new(),
            right_text: String::new(),
        }
    }

    pub fn set_left(&mut self, text: String) {
        self.left_text = text;
    }

    pub fn set_center(&mut self, text: String) {
        self.center_text = text;
    }

    pub fn set_right(&mut self, text: String) {
        self.right_text = text;
    }
}

impl Default for StatusBar {
    fn default() -> Self {
        Self::new()
    }
}
