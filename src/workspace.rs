use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};

pub(crate) type Workspaces = BTreeMap<String, Vec<PathBuf>>;

pub(crate) fn ensure_name_available(workspaces: &Workspaces, name: &str) -> Result<()> {
    ensure!(
        !workspaces.contains_key(name),
        "Workspace {name:?} already exists"
    );
    Ok(())
}

pub(crate) fn workspace<'a>(workspaces: &'a Workspaces, name: &str) -> Result<&'a [PathBuf]> {
    let folders = workspaces.get(name).with_context(|| {
        format!("Unknown workspace {name:?}. Run `zws list` to see saved names")
    })?;
    ensure!(!folders.is_empty(), "Workspace {name:?} has no folders");
    Ok(folders)
}

pub(crate) fn check_folder(path: &Path) -> Result<()> {
    let metadata = path
        .metadata()
        .with_context(|| format!("Cannot access {}", path.display()))?;
    ensure!(metadata.is_dir(), "Not a directory: {}", path.display());
    Ok(())
}

pub(crate) fn resolve_folders(existing: &[PathBuf], inputs: &[PathBuf]) -> Result<Vec<PathBuf>> {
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

pub(crate) fn without_folder(
    stored: &[PathBuf],
    folder: &Path,
    name: &str,
) -> Result<Vec<PathBuf>> {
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
