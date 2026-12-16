use std::io::{self, Write};
use std::path::PathBuf;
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

pub(crate) fn claude_app(folders: &[PathBuf]) -> Result<()> {
    let (mut command, additional) = agent_command("claude", folders)?;
    command.arg("--desktop");
    run(command, "Claude Desktop", "Check that `claude` is on PATH")?;
    list_additional(additional, "Claude Desktop", "+ → Add folder")
}

pub(crate) fn codex_app(folders: &[PathBuf]) -> Result<()> {
    let (mut command, additional) = agent_command("codex", folders)?;
    command.arg("app");
    run(command, "Codex desktop", "Check that `codex` is on PATH")?;
    list_additional(additional, "Codex", "Edit project → Add folder")
}

fn list_additional(folders: &[PathBuf], app: &str, action: &str) -> Result<()> {
    if folders.is_empty() {
        return Ok(());
    }
    let mut output = io::stderr().lock();
    writeln!(
        output,
        "zws passed only the first folder. In {app}, use {action} for any missing folders."
    )?;
    for folder in folders {
        writeln!(output, "  {}", folder.display())?;
    }
    Ok(())
}

fn run(mut command: Command, name: &str, hint: &str) -> Result<()> {
    let status = command
        .status()
        .with_context(|| format!("Cannot launch {name}. {hint}"))?;
    ensure!(status.success(), "{name} failed with {status}");
    Ok(())
}
