use crate::error::{CliError, Result};
use crate::format::{print_error, print_info, print_success, print_warning};
use std::path::Path;
use colored::*;

pub async fn execute(name: String, template: String) -> Result<()> {
    print_info(&format!("Creating new TX-2 project: {}", name.bright_cyan()));
    print_info(&format!("Template: {}", template.bright_yellow()));
    println!();

    if !is_valid_project_name(&name) {
        return Err(CliError::InvalidArgument(
            "Project name must contain only alphanumeric characters, hyphens, and underscores".to_string()
        ));
    }

    let project_dir = std::env::current_dir()
        .map_err(|e| CliError::Io(e))?
        .join(&name);

    if project_dir.exists() {
        return Err(CliError::InvalidArgument(
            format!("Directory '{}' already exists", name)
        ));
    }

    match template.as_str() {
        "app" => create_app_template(&name, &project_dir).await?,
        "game" => create_game_template(&name, &project_dir).await?,
        "multiplayer" => create_multiplayer_template(&name, &project_dir).await?,
        _ => {
            return Err(CliError::InvalidArgument(
                format!("Unknown template: {}. Available templates: app, game, multiplayer", template)
            ));
        }
    }

    println!();
    print_success(&format!("Project '{}' created successfully!", name.bright_green()));
    println!();
    println!("Next steps:");
    println!("  cd {}", name);
    println!("  cargo build");
    println!("  cargo run");

    Ok(())
}

async fn create_app_template(name: &str, project_dir: &Path) -> Result<()> {
    print_info("Creating application template...");

    tokio::fs::create_dir_all(project_dir).await
        .map_err(|e| CliError::Io(e))?;

    let src_dir = project_dir.join("src");
    tokio::fs::create_dir(&src_dir).await
        .map_err(|e| CliError::Io(e))?;

    let cargo_toml = format!(r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[dependencies]
tx2-core = "0.1.0"
tx2-pack = "0.1.0"
tx2-query = {{ version = "0.1.0", features = ["sqlite"] }}
tx2-link = "0.1.0"

tokio = {{ version = "1.0", features = ["full"] }}
serde = {{ version = "1.0", features = ["derive"] }}
serde_json = "1.0"
anyhow = "1.0"
"#, name);

    tokio::fs::write(project_dir.join("Cargo.toml"), cargo_toml).await
        .map_err(|e| CliError::Io(e))?;

    let main_rs = r#"use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Position {
    x: f64,
    y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Velocity {
    dx: f64,
    dy: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Name {
    value: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("TX-2 Application Starting...");
    println!("This is a template application.");
    println!("Implement your ECS logic here.");

    Ok(())
}
"#;

    tokio::fs::write(src_dir.join("main.rs"), main_rs).await
        .map_err(|e| CliError::Io(e))?;

    let readme = format!(r#"# {}

A TX-2 application.

## Getting Started

```bash
cargo build
cargo run
```

## Features

- Entity-Component-System (ECS) architecture
- Snapshot serialization with tx2-pack
- SQL analytics with tx2-query
- Network synchronization with tx2-link

## Project Structure

- `src/main.rs` - Main application entry point
- `Cargo.toml` - Project dependencies

## Documentation

For more information about TX-2, visit the documentation.
"#, name);

    tokio::fs::write(project_dir.join("README.md"), readme).await
        .map_err(|e| CliError::Io(e))?;

    let gitignore = r#"/target
Cargo.lock
*.snap
*.db
"#;

    tokio::fs::write(project_dir.join(".gitignore"), gitignore).await
        .map_err(|e| CliError::Io(e))?;

    print_success("Application template created");

    Ok(())
}

async fn create_game_template(name: &str, project_dir: &Path) -> Result<()> {
    print_info("Creating game template...");

    tokio::fs::create_dir_all(project_dir).await
        .map_err(|e| CliError::Io(e))?;

    let src_dir = project_dir.join("src");
    tokio::fs::create_dir(&src_dir).await
        .map_err(|e| CliError::Io(e))?;

    let cargo_toml = format!(r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[dependencies]
tx2-core = "0.1.0"
tx2-pack = "0.1.0"
tx2-query = {{ version = "0.1.0", features = ["sqlite"] }}
tx2-link = "0.1.0"

tokio = {{ version = "1.0", features = ["full"] }}
serde = {{ version = "1.0", features = ["derive"] }}
serde_json = "1.0"
anyhow = "1.0"
rand = "0.8"
"#, name);

    tokio::fs::write(project_dir.join("Cargo.toml"), cargo_toml).await
        .map_err(|e| CliError::Io(e))?;

    let main_rs = r#"use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Position {
    x: f64,
    y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Velocity {
    dx: f64,
    dy: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Health {
    current: f64,
    max: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Player {
    name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Enemy {
    aggro_range: f64,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("TX-2 Game Starting...");
    println!();
    println!("This is a game template.");
    println!("Implement your game logic here using the TX-2 ECS framework.");

    Ok(())
}
"#;

    tokio::fs::write(src_dir.join("main.rs"), main_rs).await
        .map_err(|e| CliError::Io(e))?;

    let readme = format!(r#"# {}

A TX-2 game with ECS architecture.

## Getting Started

```bash
cargo build
cargo run
```

## Features

- Entity-Component-System for game logic
- Automatic snapshot creation for time-travel debugging
- Simple movement and combat systems
- Player and enemy entities

## Project Structure

- `src/main.rs` - Game logic and systems

## Snapshots

The game automatically creates snapshots every few ticks in `.snap` files.
Use `tx2 snapshot list .` to view them.
"#, name);

    tokio::fs::write(project_dir.join("README.md"), readme).await
        .map_err(|e| CliError::Io(e))?;

    let gitignore = r#"/target
Cargo.lock
*.snap
*.db
"#;

    tokio::fs::write(project_dir.join(".gitignore"), gitignore).await
        .map_err(|e| CliError::Io(e))?;

    print_success("Game template created");

    Ok(())
}

async fn create_multiplayer_template(name: &str, project_dir: &Path) -> Result<()> {
    print_info("Creating multiplayer template...");

    tokio::fs::create_dir_all(project_dir).await
        .map_err(|e| CliError::Io(e))?;

    let src_dir = project_dir.join("src");
    tokio::fs::create_dir(&src_dir).await
        .map_err(|e| CliError::Io(e))?;

    let cargo_toml = format!(r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "server"
path = "src/server.rs"

[[bin]]
name = "client"
path = "src/client.rs"

[dependencies]
tx2-core = "0.1.0"
tx2-pack = "0.1.0"
tx2-query = {{ version = "0.1.0", features = ["sqlite"] }}
tx2-link = "0.1.0"

tokio = {{ version = "1.0", features = ["full"] }}
serde = {{ version = "1.0", features = ["derive"] }}
serde_json = "1.0"
anyhow = "1.0"
"#, name);

    tokio::fs::write(project_dir.join("Cargo.toml"), cargo_toml).await
        .map_err(|e| CliError::Io(e))?;

    let server_rs = r#"use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Position {
    x: f64,
    y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Player {
    id: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("TX-2 Multiplayer Server Starting...");
    println!("This is a server template.");
    println!("Implement your multiplayer game server here using TX-2.");

    Ok(())
}
"#;

    tokio::fs::write(src_dir.join("server.rs"), server_rs).await
        .map_err(|e| CliError::Io(e))?;

    let client_rs = r#"#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("TX-2 Multiplayer Client Starting...");
    println!("This is a client template.");
    println!("Implement your multiplayer game client here using TX-2.");

    Ok(())
}
"#;

    tokio::fs::write(src_dir.join("client.rs"), client_rs).await
        .map_err(|e| CliError::Io(e))?;

    let readme = format!(r#"# {}

A TX-2 multiplayer game with client-server architecture.

## Getting Started

Start the server:

```bash
cargo run --bin server
```

In another terminal, start a client:

```bash
cargo run --bin client
```

## Architecture

- `src/server.rs` - Game server with ECS world
- `src/client.rs` - Game client connecting via WebSocket

## Features

- WebSocket-based networking with tx2-link
- Server-authoritative game state
- Client-server synchronization
- ECS architecture on the server
"#, name);

    tokio::fs::write(project_dir.join("README.md"), readme).await
        .map_err(|e| CliError::Io(e))?;

    let gitignore = r#"/target
Cargo.lock
*.snap
*.db
"#;

    tokio::fs::write(project_dir.join(".gitignore"), gitignore).await
        .map_err(|e| CliError::Io(e))?;

    print_success("Multiplayer template created");

    Ok(())
}

fn is_valid_project_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_')
}
