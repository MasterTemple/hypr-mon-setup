use cel::{Context, Program, Value};
use inquire::{InquireError, Select};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use subprocess::Exec;

use std::fmt::Display;
use std::fs;

use crate::{hypr::Monitors, setup::Setup};

pub type AnyResult<T> = Result<T, Box<dyn std::error::Error>>;

pub mod hypr;
pub mod setup;

const APP: &str = "hypr-mon-setup";
fn main() -> AnyResult<()> {
    let mut dir = dirs::config_dir().unwrap();
    dir.push(APP);
    dir.push("setups");

    let mut setups: Vec<Setup> = Vec::new();

    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();

        // Only interested in files that end with ".toml"
        if path.extension().and_then(|s| s.to_str()) != Some("toml") {
            continue;
        }

        // Read the whole file
        let content = fs::read_to_string(&path)?;
        // Parse the TOML into our `Setup` struct
        let setup: Setup = toml::from_str(&content).map_err(|e| {
            panic!(
                "Failed to parse TOML in '{}': {}",
                path.to_string_lossy(),
                e
            )
        })?;

        setups.push(setup);
    }

    // No setups found → nothing to do.
    if setups.is_empty() {
        panic!(
            "No *.toml setup files were found in {}",
            dir.to_string_lossy()
        );
    }

    let labels: Vec<String> = setups.iter().map(Setup::menu_label).collect();

    let choice = Select::new("Select a Hyprland Monitor Setup:", labels.clone())
        .with_page_size(10) // nice paging for many entries
        .prompt();

    match choice {
        Ok(label) => {
            // Find the `Setup` that produced this label.
            // (If you have duplicate names/descriptions you might want a more robust key.)
            let idx = labels
                .iter()
                .position(|l| l == &label)
                .expect("Label must exist because it came from the same vector");
            let setup = &setups[idx];
            setup.apply()?;
        }
        Err(InquireError::OperationCanceled) => {
            // User pressed Esc / Ctrl‑C – we just exit gracefully.
            println!("Operation cancelled by the user.");
        }
        Err(e) => {
            // Anything else is an actual error.
            return Err(panic!("Failed to read user input: {}", e));
        }
    }

    Ok(())
}
