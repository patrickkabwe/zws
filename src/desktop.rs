use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::fmt::Write;
use std::fs;
use std::io::ErrorKind;
#[cfg(unix)]
use std::os::unix::fs::symlink;
#[cfg(windows)]
use std::os::windows::fs::symlink_dir as symlink;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};

const MAX_COMPONENT_BYTES: usize = 255;

pub(crate) fn prepare(dir: &Path, name: &str, folders: &[PathBuf]) -> Result<PathBuf> {
    if let [folder] = folders {
        return Ok(folder.clone());
    }
    let parent = dir.join("desktop");
    let key = directory_name(name)?;
    ensure!(
        key.len() <= MAX_COMPONENT_BYTES,
        "Desktop folder name is too long. Rename workspace {name:?} to a shorter name"
    );
    let root = parent.join(key);
    let physical = dir.canonicalize()?.join("desktop");
    for folder in folders {
        ensure!(
            !physical.starts_with(folder) && !folder.starts_with(&physical),
            "Cannot link {} inside {} without nesting desktop workspaces",
            folder.display(),
            physical.display()
        );
    }
    for path in [&parent, &root] {
        if let Some(kind) = entry_type(path)? {
            ensure!(
                kind.is_dir(),
                "Expected a real directory at {}",
                path.display()
            );
        } else {
            fs::create_dir(path).with_context(|| format!("Cannot create {}", path.display()))?;
        }
    }
    for (link, target) in links(&root, folders) {
        if let Some(current) = link_target(&link)? {
            ensure!(
                current == target,
                "Refusing to replace {} pointing to {}",
                link.display(),
                current.display()
            );
        } else {
            symlink(target, &link).with_context(|| {
                format!("Cannot link {} to {}", link.display(), target.display())
            })?;
        }
    }
    Ok(root)
}

// Invalidate the old view under the workspace lock. Never recursively delete a desktop folder.
pub(crate) fn retire(dir: &Path, name: &str, folders: &[PathBuf]) -> Result<()> {
    let parent = dir.join("desktop");
    if folders.len() < 2 || !entry_type(&parent)?.is_some_and(|kind| kind.is_dir()) {
        return Ok(());
    }
    let key = directory_name(name)?;
    if key.len() > MAX_COMPONENT_BYTES {
        return Ok(());
    }
    let root = parent.join(key);
    if !entry_type(&root)?.is_some_and(|kind| kind.is_dir()) {
        return Ok(());
    }
    for (link, target) in links(&root, folders) {
        if entry_type(&link)?.is_some_and(|kind| kind.is_symlink())
            && fs::read_link(&link)? == target
        {
            #[cfg(unix)]
            let removed = fs::remove_file(&link);
            #[cfg(windows)]
            let removed = fs::remove_dir(&link);
            removed.with_context(|| format!("Cannot unlink {}", link.display()))?;
        }
    }
    if fs::read_dir(&root)?.next().transpose()?.is_none() {
        fs::remove_dir(&root).with_context(|| format!("Cannot remove {}", root.display()))?;
    }
    Ok(())
}

fn entry_type(path: &Path) -> Result<Option<fs::FileType>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => Ok(Some(meta.file_type())),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err).with_context(|| format!("Cannot inspect {}", path.display())),
    }
}

fn link_target(link: &Path) -> Result<Option<PathBuf>> {
    match fs::read_link(link) {
        Ok(path) => Ok(Some(path)),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err).with_context(|| format!("Expected a symlink at {}", link.display())),
    }
}

// Encode separators and case distinctions so workspace names stay distinct on macOS.
fn directory_name(name: &str) -> Result<String> {
    let mut key = String::with_capacity(name.len());
    for byte in name.bytes() {
        match byte {
            b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b' ' => key.push(char::from(byte)),
            _ => write!(key, "%{byte:02x}")?,
        }
    }
    ensure!(!key.is_empty(), "Empty desktop workspace name");
    Ok(key)
}

fn links<'a>(root: &'a Path, folders: &'a [PathBuf]) -> impl Iterator<Item = (PathBuf, &'a Path)> {
    let mut used = HashMap::with_capacity(folders.len());
    folders.iter().map(move |folder| {
        let mut base = folder.file_name().unwrap_or_default().to_string_lossy();
        if base.starts_with('.') {
            base.to_mut().insert_str(0, "folder-");
        }
        let key = base.to_lowercase();
        let mut index = used.get(&key).copied().unwrap_or(0usize) + 1;
        if index == 1 {
            used.insert(key, index);
            return (root.join(base.as_ref()), folder.as_path());
        }
        loop {
            let name = format!("{base}-{index}");
            if let Entry::Vacant(entry) = used.entry(name.to_lowercase()) {
                entry.insert(1);
                used.insert(key, index);
                return (root.join(name), folder.as_path());
            }
            index += 1;
        }
    })
}
