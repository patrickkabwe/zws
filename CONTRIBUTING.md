# Contributing to zws

For a bug, [open an issue](https://github.com/patrickkabwe/zws/issues/new) with your operating system, the output of `zws --version` and `zed --version`, the commands you ran, and what you expected to happen. Replace private paths and repository names with examples. For a new command or a change to the workspace file format, describe the use case before starting a large patch.

## Run a local build

Fork the repository and clone your fork. From the repository root, use [rustup](https://rustup.rs/) to set up the stable toolchain and run the CLI.

```sh
rustup toolchain install stable --profile minimal --component rustfmt,clippy
cargo +stable run --locked -- --help
```

To try a change without editing your saved workspaces, run this example in a POSIX shell. The subshell keeps the temporary configuration local to the example.

```sh
(
  set -eu
  sandbox=$(mktemp -d)
  trap 'rm -rf "$sandbox"' EXIT
  export XDG_CONFIG_HOME="$sandbox"
  cargo +stable run --locked -- create demo ./src ./tests
  cargo +stable run --locked -- show demo
)
```

## Find the relevant code

| File | Responsibility |
| --- | --- |
| [src/cli.rs](src/cli.rs) | Command definitions, help text, and name validation |
| [src/main.rs](src/main.rs) | Command dispatch and terminal output |
| [src/workspace.rs](src/workspace.rs) | Folder validation, path resolution, and membership |
| [src/storage.rs](src/storage.rs) | Configuration paths, JSON, write locks, and atomic saves |
| [src/launch.rs](src/launch.rs) | Folder checks and launching Zed, Claude Code, and Codex |
| [src/desktop.rs](src/desktop.rs) | Creating and cleaning up symlinks for desktop apps |
| [tests/cli.rs](tests/cli.rs) | Integration tests that run the compiled CLI |

## Check your changes

```sh
cargo +stable fmt --all --check
cargo +stable clippy --locked --all-targets -- -D warnings
cargo +stable test --locked
```

The tests use temporary directories and stand-ins for the three CLIs. You can run them without installing Zed, Claude Code, or Codex. CI also tests the minimum Rust version declared in [Cargo.toml](Cargo.toml).

## Open a pull request

- Keep the change focused and target `main`.
- Add a regression test for a bug or cover the main behavior and error cases for a feature.
- Update the [command examples](README.md#commands) when the CLI changes.
- Explain the user-visible result and list the checks you ran. Mention any impact on existing workspace files.
