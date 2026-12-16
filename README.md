# zws

Save a group of folders under one name and open them together in [Zed](https://zed.dev/). Each folder appears as a separate root in the same project tree.

```sh
zws create shop ./api ./web
zws open shop
```

Run `create` once from the directory containing `api` and `web`. After that, `zws open shop` works from any directory. Each launch opens a new Zed window.

## Installation

You need Git, [Rust 1.89 or later with Cargo](https://rustup.rs/), and the [Zed CLI](https://zed.dev/docs/reference/cli). On macOS, press **Cmd+Shift+P** in Zed and run **cli: install cli binary** if your shell can't find `zed`.

```sh
zed --version
cargo install --locked --git https://github.com/patrickkabwe/zws.git
zws --version
```

If Git rewrites HTTPS URLs to SSH and Cargo reports an authentication error, [use your system Git client](https://doc.rust-lang.org/cargo/reference/config.html#netgit-fetch-with-cli) for this install.

```sh
CARGO_NET_GIT_FETCH_WITH_CLI=true cargo install --locked --git https://github.com/patrickkabwe/zws.git
```

If your shell can't find `zws`, check that [Cargo's installation directory](https://doc.rust-lang.org/cargo/commands/cargo-install.html) is on your `PATH`. With the default settings, add this line to `~/.zshrc` or `~/.bashrc` and open a new terminal.

```sh
export PATH="$HOME/.cargo/bin:$PATH"
```

To install from an existing checkout, run `cargo install --locked --path .` in the repository root.

## Commands

These examples use a workspace called `shop`. Replace the paths with existing folders on your machine. Quote any name or path that contains spaces.

| Command | Example | Result |
| --- | --- | --- |
| `create` | `zws create shop ./api ./web` | Saves a new workspace with one or more folders. |
| `list` | `zws list` | Prints all saved names in sorted order. |
| `show` | `zws show shop` | Prints each folder's absolute path in the order you added it. |
| `open` | `zws open shop` | Opens all saved folders together in a new Zed window. |
| `add` | `zws add shop ./docs "./mobile app"` | Appends one or more folders to the saved group. |
| `remove` | `zws remove shop ./docs` | Removes one folder from the group. |
| `rename` | `zws rename shop storefront` | Changes the saved name and preserves the folder paths and their order. |
| `delete` | `zws delete storefront` | Forgets the entire workspace. |
| `help` | `zws help add` | Shows usage for a command. Run `zws help` for the full list. |

Use `zws --help` or `zws -h` for a quick reference and `zws --version` or `zws -V` to check your installed version.

## Managing folders

`zws` saves folder paths locally in `~/.config/zws/workspaces.json`. If you set `XDG_CONFIG_HOME`, it must be an absolute path. The file then lives at `$XDG_CONFIG_HOME/zws/workspaces.json`.

- Each workspace needs a unique name and at least one folder. Paths that resolve to the same folder count as duplicates.
- `add` and `remove` change the saved group. Run `open` again to use the updated group.
- `remove` and `delete` leave your files and repositories untouched. Use `delete` to forget a workspace with only one folder.

### Rename a workspace

Run `zws rename <old> <new>` from any directory. The new name must be unused. If the old name is missing or the new name is taken, your saved workspaces stay unchanged.

```sh
zws rename shop storefront
zws open storefront
```

Renaming leaves the folders untouched and works even if a folder is temporarily unavailable. Opening the workspace still requires every folder to exist.

### If a folder moves

`zws open` checks every folder before launching Zed. If you moved `web` to `frontend`, use `show` to find the old absolute path. Add the new location first so the workspace always has at least one folder.

```sh
zws show shop
zws add shop ~/Projects/frontend
zws remove shop ~/Projects/web
zws open shop
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for local setup, tests, and pull requests.

## License

[MIT](LICENSE) © 2026 Patrick Kabwe
