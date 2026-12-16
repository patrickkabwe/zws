use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result, ensure};

use crate::workspace::check_folder;

pub(crate) fn open(folders: &[PathBuf]) -> Result<()> {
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
