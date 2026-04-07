# Repository Guidelines

## Project Structure & Module Organization

`zed-toc` is a small Rust CLI crate. Core logic lives in `src/`: `main.rs` handles argument parsing and file I/O, `rewrite.rs` inserts or replaces managed TOC blocks, `toc.rs` parses headings and renders the Markdown list, and `anchor.rs` builds stable heading anchors. Shared exports are re-exported from `src/lib.rs`.

Integration coverage lives in `tests/cli.rs`. Inline unit tests sit next to the implementation in `src/anchor.rs`, `src/toc.rs`, and `src/rewrite.rs`. User-facing editor examples are in `docs/`, and `.zed/tasks.json` contains the local contributor task. Ignore `target/`; it is generated build output.

## Build, Test, and Development Commands

- `cargo run -- README.md` runs the CLI against a local Markdown file.
- `cargo test` runs unit and integration tests.
- `cargo fmt --check` verifies formatting exactly as CI does.
- `cargo fmt` applies standard Rust formatting before committing.
- `cargo install --path .` installs the binary locally for manual testing.

In Zed, the local task in `.zed/tasks.json` runs `cargo run --quiet -- "$ZED_FILE"` against the active Markdown file.

## Coding Style & Naming Conventions

Follow standard Rust style with `rustfmt`; use 4-space indentation and keep formatting tool-driven. Prefer small, focused functions and explicit error messages because this crate is mostly string rewriting and CLI diagnostics.

Use `snake_case` for functions and modules, `CamelCase` for types, and descriptive test names such as `cli_reports_missing_files` or `rejects_unbalanced_markers`.

## Testing Guidelines

Add unit tests beside the logic you change, and extend `tests/cli.rs` for end-to-end CLI behavior. Cover idempotence, malformed marker handling, and path edge cases when touching rewrite logic. Run `cargo test` locally before opening a PR.

## Commit & Pull Request Guidelines

Current history uses short, lowercase subjects (`init codebase`, `init commit`). Keep commit titles concise and imperative, ideally under 72 characters, for example `add duplicate heading test`.

PRs should include a brief summary, linked issue if applicable, and the commands you ran (`cargo fmt --check`, `cargo test`). Screenshots are usually unnecessary for this CLI, but include sample Markdown input/output when behavior changes.
