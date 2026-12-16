use std::path::PathBuf;

use clap::Parser;

#[derive(Parser)]
#[command(
    version,
    about,
    after_help = "Example: zws create app ./api ./web\n         zws open app"
)]
pub(crate) enum Cli {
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
    /// Change a workspace name without moving its folders
    Rename {
        old: String,
        #[arg(value_parser = parse_name)]
        new: String,
    },
    /// Forget a workspace without touching its folders
    Delete { name: String },
}

fn parse_name(name: &str) -> Result<String, String> {
    if name.trim().is_empty() || name.trim() != name || name.chars().any(char::is_control) {
        return Err("use a nonempty name without surrounding spaces or control characters".into());
    }
    Ok(name.to_owned())
}
