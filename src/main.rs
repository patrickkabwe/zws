use std::collections::{BTreeMap, HashSet};
use std::env;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use clap::Parser;
use tempfile::NamedTempFile;

type Workspaces = BTreeMap<String, Vec<PathBuf>>;

#[derive(Parser)]
#[command(
    version,
    about,
    after_help = "Example: zws create app ./api ./web\n         zws open app"
)]
enum Cli {
    /// Save one or more folders under a new name
    Create {
        #[arg(value_parser = parse_name)]
        name: String,
        #[arg(required = true)]
        folders: Vec<PathBuf>,
    },
    /// Open the folders together in a new Zed window
    Open { name: String },
    /// List saved workspace names
    List,
    /// Print the absolute paths in a workspace
    Show { name: String },
    /// Append one or more folders to a workspace
    Add {
        name: String,
        #[arg(required = true)]
        folders: Vec<PathBuf>,
    },
    /// Remove a folder from a workspace without touching its files
    Remove { name: String, folder: PathBuf },
    /// Forget a workspace without touching its folders
    Delete { name: String },
}

fn parse_name(name: &str) -> Result<String, String> {
    if name.trim().is_empty() || name.trim() != name || name.chars().any(char::is_control) {
        return Err("use a nonempty name without surrounding spaces or control characters".into());
    }
    Ok(name.to_owned())
}

fn config_dir() -> Result<PathBuf> {
    match env::var_os("XDG_CONFIG_HOME") {
        Some(path) if !path.is_empty() => {
            let root = PathBuf::from(path);
            ensure!(root.is_absolute(), "XDG_CONFIG_HOME must be absolute");
            Ok(root.join("zws"))
        }
        _ => Ok(env::home_dir()
            .context("Cannot locate home directory")?
            .join(".config/zws")),
    }
}

fn read_workspaces(path: &Path) -> Result<Workspaces> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .with_context(|| format!("Invalid workspace data in {}", path.display())),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(Workspaces::new()),
        Err(err) => Err(err).with_context(|| format!("Cannot read {}", path.display())),
    }
}

fn lock_writer(dir: &Path) -> Result<File> {
    fs::create_dir_all(dir)?;
    let file = File::options()
        .create(true)
        .append(true)
        .open(dir.join("write.lock"))?;
    file.lock()?;
    Ok(file)
}

fn save(dir: &Path, path: &Path, workspaces: &Workspaces) -> Result<()> {
    let mut file = NamedTempFile::new_in(dir)?;
    file.write_all(&serde_json::to_vec_pretty(workspaces)?)?;
    file.persist(path)?;
    Ok(())
}

fn workspace<'a>(workspaces: &'a Workspaces, name: &str) -> Result<&'a [PathBuf]> {
    let folders = workspaces.get(name).with_context(|| {
        format!("Unknown workspace {name:?}. Run `zws list` to see saved names")
    })?;
    ensure!(!folders.is_empty(), "Workspace {name:?} has no folders");
    Ok(folders)
}

fn check_folder(path: &Path) -> Result<()> {
    let metadata = path
        .metadata()
        .with_context(|| format!("Cannot access {}", path.display()))?;
    ensure!(metadata.is_dir(), "Not a directory: {}", path.display());
    Ok(())
}

fn resolve_folders(existing: &[PathBuf], inputs: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut folders = Vec::with_capacity(existing.len() + inputs.len());
    folders.extend_from_slice(existing);
    for input in inputs {
        let path = input
            .canonicalize()
            .with_context(|| format!("Cannot resolve {}", input.display()))?;
        check_folder(&path)?;
        folders.push(path);
    }
    let mut seen = HashSet::with_capacity(folders.len());
    for path in &folders {
        ensure!(
            seen.insert(path),
            "Folder already included: {}",
            path.display()
        );
    }
    Ok(folders)
}

fn without_folder(stored: &[PathBuf], folder: &Path, name: &str) -> Result<Vec<PathBuf>> {
    // Match the saved path first so a moved or deleted folder can still be removed.
    let absolute = std::path::absolute(folder)?;
    let index = match stored.iter().position(|path| path == &absolute) {
        Some(index) => index,
        None => {
            let target = folder.canonicalize().with_context(|| {
                format!(
                    "Cannot resolve {}. Check `zws show {name}`",
                    folder.display()
                )
            })?;
            stored
                .iter()
                .position(|path| path == &target)
                .with_context(|| format!("{} is not in {name:?}", target.display()))?
        }
    };
    ensure!(
        stored.len() > 1,
        "Last folder in {name:?}. Use `zws delete {name}` to forget the workspace"
    );
    let mut updated = stored.to_vec();
    updated.remove(index);
    Ok(updated)
}

fn open(folders: &[PathBuf]) -> Result<()> {
    for folder in folders {
        ensure!(
            folder.is_absolute(),
            "Expected absolute path: {}",
            folder.display()
        );
        check_folder(folder)?;
    }
    let status = Command::new("zed")
        .arg("-n")
        .args(folders)
        .status()
        .context("Cannot launch Zed. Run `cli: install cli binary` in Zed and check PATH")?;
    ensure!(status.success(), "Zed failed with {status}");
    Ok(())
}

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
        Cli::Open { name } => return open(workspace(&workspaces, &name)?),
        Cli::Create { name, folders } => {
            ensure!(
                !workspaces.contains_key(&name),
                "Workspace {name:?} already exists"
            );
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
