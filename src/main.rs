mod cli;
mod launch;
mod storage;
mod workspace;

use std::io::{self, Write};

use anyhow::{Context, Result, ensure};
use clap::Parser;

use cli::Cli;
use storage::{config_dir, lock_writer, read_workspaces, save};
use workspace::{ensure_name_available, resolve_folders, without_folder, workspace};

fn main() -> Result<()> {
    let command = Cli::parse();
    let dir = config_dir()?;
    let path = dir.join("workspaces.json");
    let _lock = match command {
        Cli::List | Cli::Show { .. } | Cli::Open { .. } => None,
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
            if claude_app {
                return launch::claude_app(folders);
            }
            if codex_app {
                return launch::codex_app(folders);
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
            let updated = without_folder(workspace(&workspaces, &name)?, &folder, &name)?;
            workspaces.insert(name.clone(), updated);
            format!("Updated {name}")
        }
        Cli::Rename { old, new } => {
            ensure_name_available(&workspaces, &new)?;
            let folders = workspaces
                .remove(&old)
                .with_context(|| format!("Unknown workspace {old:?}"))?;
            let message = format!("Renamed {old} to {new}");
            workspaces.insert(new, folders);
            message
        }
        Cli::Delete { name } => {
            ensure!(
                workspaces.remove(&name).is_some(),
                "Unknown workspace {name:?}"
            );
            format!("Deleted workspace {name}")
        }
    };
    save(&dir, &path, &workspaces).with_context(|| format!("Cannot save {}", path.display()))?;
    writeln!(io::stdout(), "{message}")?;
    Ok(())
}
