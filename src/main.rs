mod cli;
mod desktop;
mod launch;
mod storage;
mod workspace;

use std::io::{self, Write};

use anyhow::{Context, Result};
use clap::Parser;

use cli::Cli;
use storage::{config_dir, lock_writer, read_workspaces, save};
use workspace::{ensure_name_available, resolve_folders, without_folder, workspace};

fn main() -> Result<()> {
    let command = Cli::parse();
    let dir = config_dir()?;
    let path = dir.join("workspaces.json");
    let lock = match command {
        Cli::List
        | Cli::Show { .. }
        | Cli::Open {
            claude_app: false,
            codex_app: false,
            ..
        } => None,
        _ => Some(lock_writer(&dir).with_context(|| format!("Cannot lock {}", dir.display()))?),
    };
    let mut workspaces = read_workspaces(&path)?;
    let message = match command {
        Cli::List => {
            let mut output = io::stdout().lock();
            for name in workspaces.keys() {
                writeln!(output, "{name}")?;
            }
            return Ok(());
        }
        Cli::Show { name } => {
            let mut output = io::stdout().lock();
            for folder in workspace(&workspaces, &name)? {
                writeln!(output, "{}", folder.display())?;
            }
            return Ok(());
        }
        Cli::Open {
            name,
            claude,
            codex,
            claude_app,
            codex_app,
        } => {
            let folders = workspace(&workspaces, &name)?;
            launch::validate_folders(folders)?;
            if claude {
                return launch::claude(folders);
            }
            if codex {
                return launch::codex(folders);
            }
            if claude_app || codex_app {
                let root = desktop::prepare(&dir, &name, folders)?;
                drop(lock);
                return if claude_app {
                    launch::claude_app(&root)
                } else {
                    launch::codex_app(&root)
                };
            }
            return launch::zed(folders);
        }
        Cli::Create { name, folders } => {
            ensure_name_available(&workspaces, &name)?;
            workspaces.insert(name.clone(), resolve_folders(&[], &folders)?);
            format!("Created {name}")
        }
        Cli::Add { name, folders } => {
            let updated = resolve_folders(workspace(&workspaces, &name)?, &folders)?;
            workspaces.insert(name.clone(), updated);
            format!("Updated {name}")
        }
        Cli::Remove { name, folder } => {
            let folders = workspace(&workspaces, &name)?;
            let updated = without_folder(folders, &folder, &name)?;
            desktop::retire(&dir, &name, folders)?;
            workspaces.insert(name.clone(), updated);
            format!("Updated {name}")
        }
        Cli::Rename { old, new } => {
            ensure_name_available(&workspaces, &new)?;
            let folders = workspaces
                .remove(&old)
                .with_context(|| format!("Unknown workspace {old:?}"))?;
            let message = format!("Renamed {old} to {new}");
            desktop::retire(&dir, &old, &folders)?;
            workspaces.insert(new, folders);
            message
        }
        Cli::Delete { name } => {
            let folders = workspaces
                .remove(&name)
                .with_context(|| format!("Unknown workspace {name:?}"))?;
            desktop::retire(&dir, &name, &folders)?;
            format!("Deleted workspace {name}")
        }
    };
    save(&dir, &path, &workspaces).with_context(|| format!("Cannot save {}", path.display()))?;
    writeln!(io::stdout(), "{message}")?;
    Ok(())
}
