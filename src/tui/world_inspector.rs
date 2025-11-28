use crate::error::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Frame, Terminal,
};
use std::io;

/// World Inspector App State
struct WorldInspectorApp {
    /// List of entities
    entities: Vec<Entity>,
    /// Selected entity index
    entity_list_state: ListState,
    /// Connection URL
    connection_url: String,
    /// Should quit
    should_quit: bool,
}

/// Entity representation
struct Entity {
    id: String,
    components: Vec<Component>,
}

/// Component representation
struct Component {
    type_name: String,
    data: String,
}

impl WorldInspectorApp {
    fn new(connection_url: String) -> Self {
        let mut app = Self {
            entities: Vec::new(),
            entity_list_state: ListState::default(),
            connection_url,
            should_quit: false,
        };

        // Generate sample data
        for i in 0..20 {
            app.entities.push(Entity {
                id: format!("Entity_{}", i),
                components: vec![
                    Component {
                        type_name: "Position".to_string(),
                        data: format!("x: {:.1}, y: {:.1}", i as f64 * 10.0, i as f64 * 5.0),
                    },
                    Component {
                        type_name: "Velocity".to_string(),
                        data: format!("dx: {:.2}, dy: {:.2}", (i as f64).sin(), (i as f64).cos()),
                    },
                    Component {
                        type_name: "Health".to_string(),
                        data: format!("current: {}, max: 100", 100 - (i % 50)),
                    },
                ],
            });
        }

        // Select first entity
        if !app.entities.is_empty() {
            app.entity_list_state.select(Some(0));
        }

        app
    }

    fn next_entity(&mut self) {
        let i = match self.entity_list_state.selected() {
            Some(i) => {
                if i >= self.entities.len() - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.entity_list_state.select(Some(i));
    }

    fn previous_entity(&mut self) {
        let i = match self.entity_list_state.selected() {
            Some(i) => {
                if i == 0 {
                    self.entities.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.entity_list_state.select(Some(i));
    }

    fn selected_entity(&self) -> Option<&Entity> {
        self.entity_list_state
            .selected()
            .and_then(|i| self.entities.get(i))
    }
}

/// Start the world inspector TUI
pub async fn start(connection_url: &str) -> Result<()> {
    // Setup terminal
    enable_raw_mode().map_err(|e| crate::error::CliError::Other(e.to_string()))?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)
        .map_err(|e| crate::error::CliError::Other(e.to_string()))?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)
        .map_err(|e| crate::error::CliError::Other(e.to_string()))?;

    // Create app
    let app = WorldInspectorApp::new(connection_url.to_string());

    // Run app
    let res = run_app(&mut terminal, app);

    // Restore terminal
    disable_raw_mode().map_err(|e| crate::error::CliError::Other(e.to_string()))?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )
    .map_err(|e| crate::error::CliError::Other(e.to_string()))?;
    terminal
        .show_cursor()
        .map_err(|e| crate::error::CliError::Other(e.to_string()))?;

    res
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, mut app: WorldInspectorApp) -> Result<()> {
    loop {
        terminal
            .draw(|f| ui(f, &mut app))
            .map_err(|e| crate::error::CliError::Other(e.to_string()))?;

        if event::poll(std::time::Duration::from_millis(100))
            .map_err(|e| crate::error::CliError::Other(e.to_string()))?
        {
            if let Event::Key(key) = event::read()
                .map_err(|e| crate::error::CliError::Other(e.to_string()))?
            {
                match key.code {
                    KeyCode::Char('q') => {
                        app.should_quit = true;
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        app.next_entity();
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        app.previous_entity();
                    }
                    _ => {}
                }
            }
        }

        if app.should_quit {
            break;
        }
    }

    Ok(())
}

fn ui(f: &mut Frame, app: &mut WorldInspectorApp) {
    // Create layout
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Title
            Constraint::Min(0),      // Main content
            Constraint::Length(3),   // Help
        ])
        .split(f.size());

    // Title
    let title = Paragraph::new(Line::from(vec![
        Span::styled("TX-2 World Inspector", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(" - "),
        Span::styled(&app.connection_url, Style::default().fg(Color::Green)),
    ]))
    .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    // Main content
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(chunks[1]);

    // Entity list
    render_entity_list(f, app, main_chunks[0]);

    // Component inspector
    render_component_inspector(f, app, main_chunks[1]);

    // Help bar
    let help = Paragraph::new("[q] Quit  [↑↓/jk] Navigate  [r] Refresh")
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(help, chunks[2]);
}

fn render_entity_list(f: &mut Frame, app: &mut WorldInspectorApp, area: Rect) {
    let items: Vec<ListItem> = app
        .entities
        .iter()
        .map(|entity| {
            let line = Line::from(vec![
                Span::raw("• "),
                Span::styled(&entity.id, Style::default().fg(Color::Yellow)),
            ]);
            ListItem::new(line)
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .title(" Entities ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::White)),
        )
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");

    f.render_stateful_widget(list, area, &mut app.entity_list_state);
}

fn render_component_inspector(f: &mut Frame, app: &WorldInspectorApp, area: Rect) {
    let content = if let Some(entity) = app.selected_entity() {
        let mut lines = vec![
            Line::from(vec![
                Span::styled("Entity: ", Style::default().add_modifier(Modifier::BOLD)),
                Span::styled(&entity.id, Style::default().fg(Color::Yellow)),
            ]),
            Line::from(""),
            Line::from(Span::styled("Components:", Style::default().add_modifier(Modifier::BOLD))),
            Line::from(""),
        ];

        for component in &entity.components {
            lines.push(Line::from(vec![
                Span::styled(&component.type_name, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                Span::raw(":"),
            ]));
            lines.push(Line::from(vec![
                Span::raw("  "),
                Span::raw(&component.data),
            ]));
            lines.push(Line::from(""));
        }

        lines
    } else {
        vec![Line::from("No entity selected")]
    };

    let paragraph = Paragraph::new(content).block(
        Block::default()
            .title(" Component Inspector ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::White)),
    );

    f.render_widget(paragraph, area);
}
