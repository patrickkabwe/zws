use std::env;
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use tempfile::NamedTempFile;

use crate::workspace::Workspaces;

pub(crate) fn config_dir() -> Result<PathBuf> {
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

pub(crate) fn read_workspaces(path: &Path) -> Result<Workspaces> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .with_context(|| format!("Invalid workspace data in {}", path.display())),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(Workspaces::new()),
        Err(err) => Err(err).with_context(|| format!("Cannot read {}", path.display())),
    }
}

pub(crate) fn lock_writer(dir: &Path) -> Result<File> {
    fs::create_dir_all(dir)?;
    let file = File::options()
        .create(true)
        .append(true)
        .open(dir.join("write.lock"))?;
    file.lock()?;
    Ok(file)
}

pub(crate) fn save(dir: &Path, path: &Path, workspaces: &Workspaces) -> Result<()> {
    let mut file = NamedTempFile::new_in(dir)?;
    file.write_all(&serde_json::to_vec_pretty(workspaces)?)?;
    file.persist(path)?;
    Ok(())
}
