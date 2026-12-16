# zws

Save a group of folders under one name. Open them together in [Zed](https://zed.dev/) or launch [Claude Code](https://code.claude.com/docs/en/cli-reference) or [Codex](https://learn.chatgpt.com/docs/cli/reference) in your terminal or desktop app.

```sh
zws create shop ./api ./web
zws open shop
```

Run `create` once from the directory containing `api` and `web`. After that, `zws open shop` works from any directory. By default, Zed opens a new window with each folder as a root in the project tree.

## Installation

You need Git and [Rust 1.89 or later with Cargo](https://rustup.rs/). Install the command-line tool you want to launch and make sure it is on your `PATH`. On macOS, press **Cmd+Shift+P** in Zed and run **cli: install cli binary** if your shell can't find the [Zed CLI](https://zed.dev/docs/reference/cli).

```sh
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
| `open` | `zws open shop` | Opens Zed by default. Choose a [terminal](#terminal) or [desktop app](#desktop-apps) flag for Claude Code or Codex. |
| `add` | `zws add shop ./docs "./mobile app"` | Appends one or more folders to the saved group. |
| `remove` | `zws remove shop ./docs` | Removes one folder from the group. |
| `rename` | `zws rename shop storefront` | Changes the saved name and preserves the folder paths and their order. |
| `delete` | `zws delete storefront` | Forgets the entire workspace. |
| `help` | `zws help add` | Shows usage for a command. Run `zws help` for the full list. |

Use `zws --help` or `zws -h` for a quick reference and `zws --version` or `zws -V` to check your installed version.

## Open in Claude Code or Codex

Choose one flag per launch. Run `zws show shop` to check the folder order.

### Desktop apps

```sh
zws open shop --claude-app
zws open shop --codex-app
```

Both desktop launchers open the **first saved folder** (`api` in this example). They accept one starting folder, so `zws` prints the remaining paths after a successful launch. Attach any missing folders in the app.

- `--claude-app` runs `claude --desktop` in an interactive terminal. Install [Claude Desktop](https://code.claude.com/docs/en/desktop) and sign in to the Claude Code CLI with `claude auth login`. In a running Code session, choose [**+ → Add folder**](https://code.claude.com/docs/en/desktop#add-folders-to-a-session) to add `web`. You can also save both folders in a local Claude environment.
- `--codex-app` runs `codex app`. In the desktop app, open the project menu and choose [**Edit project → Add folder**](https://learn.chatgpt.com/docs/projects?surface=app) to attach `web`.

The desktop apps manage their own folder lists. Changes to a saved `zws` group do not update those lists. To pass every folder automatically, use a terminal flag.

### Terminal

```sh
zws open shop --claude
zws open shop --codex
```

The first folder in `zws show shop` is the working directory. For the example above, the session starts in `api` and receives `web` as an additional working directory. Each tool runs in the current terminal until you exit it.

- `--claude` runs `claude` with all remaining paths after one `--add-dir`.
- `--codex` runs `codex` with a separate `--add-dir` for each remaining path.

For a single folder, `zws` starts the selected CLI directly in that folder. Use `zws open --help` to see the available options.

#### If Codex rejects additional folders

Codex needs permission to write to the extra folders. If it reports that additional writable roots are disabled, start `codex` in the first folder and review its project trust prompt. Only trust projects you recognize. Exit Codex and retry `zws open shop --codex` with a profile that allows workspace writes. `zws` leaves your Codex permissions unchanged.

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

`zws open` checks every folder before launching any tool. If you moved `web` to `frontend`, use `show` to find the old absolute path. Add the new location first so the workspace always has at least one folder.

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
