# Agent guidelines

axes reads one TOML or JSON document and expands a command template against it:
`%{file:builds/*/target}` and inline lists like `%{a,b,c}` become one command per
match. It prints the commands, as shell lines or as JSON Lines (`--json`); it never
runs them. The file is data: nothing in it is executed or interpreted. It works with
any generator through standard input and process substitution, and with any runner
through its output; do not add behavior specific to one tool. `README.md` is the
user-facing specification.

Two crates under `crates/`, each with its own `AGENTS.md`:

```text
axes (bin) ──▶ axes-template   Value + Template + Strategy ─▶ Vec<Expansion>
```

`axes-template` is free of `Command`, argv, processes and clap. Check with
`cargo tree -p axes-template`. Both share `version.workspace` and release together.

## Conventions

- Commit messages use conventional commits.
- Code comments should not enforce invariants. Those should be enforced by the code design.
- Keep the fields of public types private; public error types are `#[non_exhaustive]`.
- Nothing is executed. Printing is deliberately shell syntax, quoted with the
  `shlex::try_*` API only (the plain quoting APIs are deprecated for security).
- `--json` output is JSON Lines, the contract with the `vai` runner: keep it exactly
  as `README.md` specifies.
- Do not re-read raw CLI booleans in `main.rs`; resolve flag combinations in `Cli::mode`.

## Commands

```sh
mise run ci # format-check + lint + test + test-minimal + build + doc

cargo build --workspace
cargo test --workspace
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings

# single test / single file
cargo test -p axes --test cli prints_one_line_per_command
cargo test -p axes-template --test expand
cargo test -p axes-template --no-default-features

# run the CLI without installing
cargo run -p axes -- params.toml -- echo '%{file:name}'
```

## Testing

Tests are integration tests under each crate's `tests/`, not `#[cfg(test)]` modules
in `src/`. They go through public APIs and assert error paths. Per-crate details are
in each crate's `AGENTS.md`.

## Documentation

`README.md` is the user-facing file format and CLI specification;
`crates/axes-template/README.md` is checked as a doctest. Any placeholder, strategy,
argv-boundary, or output format change requires a matching README update.
