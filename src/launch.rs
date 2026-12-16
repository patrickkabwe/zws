use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};

use crate::workspace::check_folder;

pub(crate) fn validate_folders(folders: &[PathBuf]) -> Result<()> {
    for folder in folders {
        ensure!(
            folder.is_absolute(),
            "Expected absolute path: {}",
            folder.display()
        );
        check_folder(folder)?;
    }
    Ok(())
}

pub(crate) fn zed(folders: &[PathBuf]) -> Result<()> {
    let mut command = Command::new("zed");
    command.arg("-n").args(folders);
    run(
        command,
        "Zed",
        "Run `cli: install cli binary` in Zed and check PATH",
    )
}

fn agent_command<'a>(program: &str, folders: &'a [PathBuf]) -> Result<(Command, &'a [PathBuf])> {
    let (primary, additional) = folders.split_first().context("Workspace has no folders")?;
    let mut command = Command::new(program);
    command.current_dir(primary);
    Ok((command, additional))
}

pub(crate) fn claude(folders: &[PathBuf]) -> Result<()> {
    let (mut command, additional) = agent_command("claude", folders)?;
    if !additional.is_empty() {
        command.arg("--add-dir").args(additional);
    }
    run(command, "Claude Code", "Check that `claude` is on PATH")
}

pub(crate) fn codex(folders: &[PathBuf]) -> Result<()> {
    let (mut command, additional) = agent_command("codex", folders)?;
    for folder in additional {
        command.arg("--add-dir").arg(folder);
    }
    run(command, "Codex", "Check that `codex` is on PATH")
}

pub(crate) fn claude_app(root: &Path) -> Result<()> {
    let mut command = Command::new("claude");
    command.current_dir(root).arg("--desktop");
    run(command, "Claude Desktop", "Check that `claude` is on PATH")
}

pub(crate) fn codex_app(root: &Path) -> Result<()> {
    let mut command = Command::new("codex");
    command.current_dir(root).arg("app");
    run(command, "Codex desktop", "Check that `codex` is on PATH")
}

fn run(mut command: Command, name: &str, hint: &str) -> Result<()> {
    let status = command
        .status()
        .with_context(|| format!("Cannot launch {name}. {hint}"))?;
    ensure!(status.success(), "{name} failed with {status}");
    Ok(())
}
