# axes (binary)

The CLI over `axes-template`. All modules are private. It reads at most one complete
document; merging and overrides are out of scope. It never runs the commands.

## Modules

- **`cli`** — clap and `Mode`; `Cli::mode` resolves the flags. It does not walk
  paths. `-o/--order` is parsed by clap through `axes_template::Order`'s `FromStr`.
- **`render`** — one line per expansion: `shell` quotes each word with
  `shlex::try_quote` (`Unquotable` for a word containing NUL), and `json` writes the
  words as one JSON array of strings.
- **`style`** — colors of error messages on stderr and of `--help`. Every style goes
  through `console` with `for_stderr`, so `NO_COLOR` and non-terminals get plain text.
- **`error`** — the CLI `Error`: `Template`, `Unquotable`.
- **`main`** — load once, parse once, expand once, then print. It contains no
  parsing rules.

## CLI surface

One flat command, no subcommands:

```text
axes [CONFIG] [--json | --check] [-o INDICES] [-- TEMPLATE...]
```

`last = true` is the clap boundary. The first `--` ends axes's options; a later `--` is
an ordinary template word. Placeholders are not parsed by a clap value parser: value
parsers run per word, before the file is loaded and before the other words exist.
`-o` is expansion input, not a mode: clap checks its letters, and the expander checks
that it names exactly the template's indices.

All modes load once and expand once, then use `Cli::mode`:

- default prints one shell-quoted line per command;
- `--json` prints one JSON array of strings per command (JSON Lines), and conflicts
  with `--check`;
- `--check` expands and discards the result.

## Output modes

- Every line is rendered before any is written, so a later unquotable argument leaves
  stdout empty.
- **Printing** renders `Expansion::words` as shell syntax, including a blank line when
  the template is empty.
- **`--json`** is JSON Lines, the input of the `vai` runner: per command, in expansion
  order, `serde_json::to_string` of the words followed by `\n`. JSON escapes control
  characters, so a value containing a newline stays on its line. An empty template is
  the line `[]`; zero commands is empty output. NUL is valid here (`\u0000`).

## Testing

CLI tests spawn the real binary with `env!("CARGO_BIN_EXE_axes")` and tempfile configs,
covering argv boundaries, output, errors, exit statuses, and clap separation.
