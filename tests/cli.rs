use std::fs;
#[cfg(unix)]
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::Result;
use tempfile::tempdir;

fn zws(dir: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_zws"));
    command
        .current_dir(dir)
        .env("XDG_CONFIG_HOME", dir)
        .env("PATH", dir);
    command
}

fn run(dir: &Path, args: &[&str]) -> Result<String> {
    let output = zws(dir).args(args).output()?;
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(String::from_utf8(output.stdout)?)
}

fn fails(dir: &Path, args: &[&str], expected: &str) -> Result<()> {
    let output = zws(dir).args(args).output()?;
    let error = String::from_utf8(output.stderr)?;
    assert!(
        !output.status.success() && error.contains(expected),
        "{args:?}: {error}"
    );
    Ok(())
}

#[test]
fn manages_named_groups_and_leaves_files_alone() -> Result<()> {
    let dir = tempdir()?;
    let root = dir.path();
    fs::create_dir(root.join("api"))?;
    fs::create_dir(root.join("web"))?;
    assert_eq!(run(root, &["list"])?, "");
    assert!(!root.join("zws").exists());
    run(root, &["create", "test app", "api"])?;
    run(root, &["create", "alpha", "web"])?;
    run(root, &["add", "test app", "./web"])?;
    assert_eq!(run(root, &["list"])?, "alpha\ntest app\n");
    run(root, &["remove", "test app", "api"])?;
    assert_eq!(
        run(root, &["show", "test app"])?,
        format!("{}\n", root.join("web").canonicalize()?.display())
    );
    fails(root, &["remove", "test app", "web"], "Last folder")?;
    run(root, &["delete", "test app"])?;
    assert_eq!(run(root, &["list"])?, "alpha\n");
    assert!(root.join("api").is_dir() && root.join("web").is_dir());
    Ok(())
}

#[test]
fn rename_preserves_paths_and_order_even_if_a_folder_moved() -> Result<()> {
    let dir = tempdir()?;
    let root = dir.path();
    fs::create_dir(root.join("web"))?;
    fs::create_dir(root.join("api"))?;
    run(root, &["create", "old name", "web", "api"])?;
    let saved = run(root, &["show", "old name"])?;
    fs::remove_dir(root.join("api"))?;

    run(root, &["rename", "old name", "new π"])?;
    assert_eq!(run(root, &["list"])?, "new π\n");
    assert_eq!(run(root, &["show", "new π"])?, saved);
    fails(root, &["show", "old name"], "Unknown workspace")?;
    assert!(root.join("web").is_dir());
    Ok(())
}

#[test]
fn rejected_renames_leave_the_workspace_file_unchanged() -> Result<()> {
    let dir = tempdir()?;
    let root = dir.path();
    fs::create_dir(root.join("web"))?;
    run(root, &["create", "app", "."])?;
    run(root, &["create", "site", "web"])?;
    let file = root.join("zws/workspaces.json");
    let saved = fs::read(&file)?;
    for (old, new, error) in [
        ("missing", "new", "Unknown workspace"),
        ("app", "site", "already exists"),
        ("app", "app", "already exists"),
        ("app", " ", "nonempty"),
        ("app", "new ", "surrounding spaces"),
        ("app", "new\nname", "control characters"),
    ] {
        fails(root, &["rename", old, new], error)?;
        assert_eq!(fs::read(&file)?, saved);
    }
    Ok(())
}

#[test]
fn invalid_changes_preserve_saved_data() -> Result<()> {
    let dir = tempdir()?;
    let root = dir.path();
    fs::create_dir(root.join("api"))?;
    fs::create_dir(root.join("web"))?;
    fs::write(root.join("file"), "")?;
    fails(root, &["create", "  ", "api"], "nonempty")?;
    fails(root, &["create", "app"], "required")?;
    fails(root, &["create", "app", "file"], "Not a directory")?;
    fails(root, &["open", "unknown"], "Unknown workspace")?;
    run(root, &["create", "app", "api"])?;
    let saved = run(root, &["show", "app"])?;
    fails(root, &["create", "app", "web"], "already exists")?;
    fails(root, &["add", "app", "web", "missing"], "Cannot resolve")?;
    fails(root, &["add", "app", "web", "api/."], "already included")?;
    fails(root, &["add", "app", "web", "./web"], "already included")?;
    assert_eq!(run(root, &["show", "app"])?, saved);
    Ok(())
}

#[test]
fn stale_paths_can_be_removed_before_launch() -> Result<()> {
    let dir = tempdir()?;
    let root = dir.path();
    fs::create_dir(root.join("moved"))?;
    run(root, &["create", "app", ".", "moved"])?;
    fs::remove_dir(root.join("moved"))?;
    fails(root, &["open", "app"], "Cannot access")?;
    run(root, &["remove", "app", "moved"])?;
    fails(root, &["open", "app"], "Cannot launch Zed")?;
    Ok(())
}

#[test]
fn invalid_json_is_never_overwritten() -> Result<()> {
    let dir = tempdir()?;
    let root = dir.path();
    fs::create_dir(root.join("zws"))?;
    let file = root.join("zws/workspaces.json");
    fs::write(&file, "{")?;
    fails(root, &["create", "app", "."], "Invalid workspace data")?;
    assert_eq!(fs::read_to_string(file)?, "{");
    Ok(())
}

#[test]
fn concurrent_writers_keep_every_workspace() -> Result<()> {
    let dir = tempdir()?;
    let root = dir.path();
    let mut children = Vec::new();
    for id in 0..12 {
        children.push(
            zws(root)
                .args(["create", &id.to_string(), "."])
                .stdout(Stdio::null())
                .spawn()?,
        );
    }
    for mut child in children {
        assert!(child.wait()?.success());
    }
    assert_eq!(run(root, &["list"])?.lines().count(), 12);
    Ok(())
}

#[cfg(unix)]
fn install_stub(root: &Path, name: &str, script: &str) -> Result<()> {
    let executable = root.join(name);
    fs::write(&executable, format!("#!/bin/sh\n{script}\n"))?;
    fs::set_permissions(executable, fs::Permissions::from_mode(0o700))?;
    Ok(())
}

#[cfg(unix)]
#[test]
fn opens_agents_in_the_first_folder_with_the_remaining_paths_in_order() -> Result<()> {
    let dir = tempdir()?;
    let root = dir.path();
    for folder in ["web app", "api & π", "mobile app"] {
        fs::create_dir(root.join(folder))?;
    }
    for tool in ["claude", "codex"] {
        install_stub(
            root,
            tool,
            r#"pwd -P
for arg do printf '%s\n' "$arg"; done"#,
        )?;
    }
    run(root, &["create", "shop", "web app"])?;
    let base = root.canonicalize()?;
    let primary = format!("{}/web app\n", base.display());
    for flag in ["--claude", "--codex"] {
        assert_eq!(run(root, &["open", "shop", flag])?, primary);
    }
    run(root, &["add", "shop", "api & π", "mobile app"])?;
    let api = base.join("api & π");
    let mobile = base.join("mobile app");
    assert_eq!(
        run(root, &["open", "shop", "--claude"])?,
        format!(
            "{primary}--add-dir\n{}\n{}\n",
            api.display(),
            mobile.display()
        )
    );
    assert_eq!(
        run(root, &["open", "shop", "--codex"])?,
        format!(
            "{primary}--add-dir\n{}\n--add-dir\n{}\n",
            api.display(),
            mobile.display()
        )
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn desktop_apps_open_once_in_the_primary_folder_and_list_only_extra_paths() -> Result<()> {
    let dir = tempdir()?;
    let root = dir.path();
    let base = root.canonicalize()?;
    for folder in ["web app", "api & π", "mobile app"] {
        fs::create_dir(root.join(folder))?;
    }
    let apps = [
        ("claude", "--claude-app", "--desktop", "+ → Add folder"),
        ("codex", "--codex-app", "app", "Edit project → Add folder"),
    ];
    run(root, &["create", "shop", "web app"])?;
    run(
        root,
        &["create", "group", "web app", "api & π", "mobile app"],
    )?;
    for (tool, flag, arg, action) in apps {
        install_stub(
            root,
            tool,
            r#"pwd -P
printf '%s\n' "$@""#,
        )?;
        let expected = format!("{}/web app\n{arg}\n", base.display());
        let single = zws(root).args(["open", "shop", flag]).output()?;
        assert!(single.status.success());
        assert_eq!(String::from_utf8(single.stdout)?, expected);
        assert!(single.stderr.is_empty());

        let group = zws(root).args(["open", "group", flag]).output()?;
        assert!(group.status.success());
        assert_eq!(String::from_utf8(group.stdout)?, expected);
        let notice = String::from_utf8(group.stderr)?;
        assert!(notice.contains(action));
        assert!(notice.ends_with(&format!(
            "\n  {0}/api & π\n  {0}/mobile app\n",
            base.display()
        )));
    }
    Ok(())
}

#[test]
fn rejects_conflicting_launchers_and_checks_all_folders_before_launch() -> Result<()> {
    let dir = tempdir()?;
    let root = dir.path();
    fs::create_dir(root.join("missing"))?;
    run(root, &["create", "shop", ".", "missing"])?;
    let launchers = [
        ("--claude", "Claude Code"),
        ("--codex", "Codex"),
        ("--claude-app", "Claude Desktop"),
        ("--codex-app", "Codex desktop"),
    ];
    for (index, (flag, name)) in launchers.iter().enumerate() {
        for (other, _) in &launchers[..index] {
            fails(root, &["open", "shop", flag, other], "cannot be used with")?;
        }
        fails(
            root,
            &["open", "shop", flag],
            &format!("Cannot launch {name}"),
        )?;
    }
    fs::remove_dir(root.join("missing"))?;
    for (flag, _) in launchers {
        fails(root, &["open", "shop", flag], "Cannot access")?;
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn reports_agent_exit_failures() -> Result<()> {
    let dir = tempdir()?;
    let root = dir.path();
    run(root, &["create", "shop", "."])?;
    install_stub(root, "claude", "exit 7")?;
    install_stub(root, "codex", "exit 8")?;
    fails(
        root,
        &["open", "shop", "--claude"],
        "Claude Code failed with exit status: 7",
    )?;
    fails(
        root,
        &["open", "shop", "--codex"],
        "Codex failed with exit status: 8",
    )?;
    fails(
        root,
        &["open", "shop", "--claude-app"],
        "Claude Desktop failed with exit status: 7",
    )?;
    fails(
        root,
        &["open", "shop", "--codex-app"],
        "Codex desktop failed with exit status: 8",
    )?;
    Ok(())
}

#[cfg(unix)]
#[test]
fn opens_one_window_preserving_argument_boundaries_and_reports_failure() -> Result<()> {
    let dir = tempdir()?;
    let root = dir.path();
    install_stub(root, "zed", r#"printf '%s\n' "$@""#)?;
    fs::create_dir(root.join("web app"))?;
    fs::create_dir(root.join("api & π"))?;
    symlink("web app", root.join("alias"))?;
    run(root, &["create", "app", "web app", "api & π"])?;
    fails(root, &["add", "app", "alias"], "already included")?;
    let base = root.canonicalize()?;
    let output = zws(root)
        .current_dir(base.join("web app"))
        .args(["open", "app"])
        .output()?;
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout)?,
        format!("-n\n{0}/web app\n{0}/api & π\n", base.display())
    );
    run(root, &["remove", "app", "alias"])?;
    assert_eq!(
        run(root, &["show", "app"])?,
        format!("{}/api & π\n", base.display())
    );
    install_stub(root, "zed", "exit 9")?;
    fails(root, &["open", "app"], "Zed failed")?;
    Ok(())
}
