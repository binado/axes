# axes

`axes` expands a command template over a TOML or JSON file, and inline lists, into one command per match. It prints the commands; it does not run them.

## Installation

```sh
cargo install axes
```

## Usage

Given `params.toml`:

```toml
[target]
wasm = "wasm32-unknown-unknown"
gnu = "x86_64-unknown-linux-gnu"

[profile]
wasm = "dev"
gnu = "release"
```

Print one command per target, or pair each target with the profile of the same name by giving both the index `i`:

```console
$ axes params.toml -- cargo build --target '%{file:target/*}'
cargo build --target wasm32-unknown-unknown
cargo build --target x86_64-unknown-linux-gnu
$ axes params.toml -- cargo build --target '%i{file:target/*}' --profile '%i{file:profile/*}'
cargo build --target wasm32-unknown-unknown --profile dev
cargo build --target x86_64-unknown-linux-gnu --profile release
```

```text
axes [CONFIG] [--json | --check] [-o INDICES] [-- TEMPLATE...]
```

Run `axes --help` for the options. `--check` (`-c`) expands the template against the file and prints nothing, so only errors and the exit status remain.

## JSON Lines output

`--json` prints the commands as [JSON Lines](https://jsonlines.org/). This is the format the [`vai`](https://github.com/binado/vai) runner reads:

- one line per command, in expansion order (the order the shell lines are printed in);
- each line is a JSON array of strings: the first element is the program, and each other element is one argument;
- each line ends with `\n`, including the last; the output is UTF-8;
- there is no outer array, and no other output on stdout;
- zero commands produce empty output, and an empty template (no program) produces the single line `[]`.

JSON escapes control characters, so a value containing a newline stays on its own line as `\n`, and a NUL byte, which shell lines cannot hold, is written as `\u0000`. No word is quoted for a shell or re-split.

```console
$ axes params.toml --json -- cargo build --target '%{file:target/*}'
["cargo","build","--target","wasm32-unknown-unknown"]
["cargo","build","--target","x86_64-unknown-linux-gnu"]
```

## Running the commands

`axes` only prints. Pipe its output to a runner:

```sh
axes params.toml -- cargo build --target '%{file:target/*}' | sh
axes params.toml --json -- cargo build --target '%{file:target/*}' | vai -j4
axes params.toml -- cargo build --target '%{file:target/*}' | parallel -j4
```

`vai` reads JSON Lines and spawns each argv directly, with no shell re-parsing, so it is the recommended runner. `sh` and GNU `parallel` re-parse the shell-quoted lines through a shell.

## Placeholders

`%{file:pattern}` selects values from the file. A pattern is a path of segments separated by `/`. Each segment matches one level of the document: an object key, or an array element by its zero-based decimal index. Matching is done by [globset](https://docs.rs/globset), the glob library behind ripgrep.

| Segment | Matches |
|---|---|
| `name`, `0` | the key `name`, or array element `0` |
| `*` | any key or index |
| `?` | one character |
| `[abc]`, `[a-z]`, `[!abc]`, `[^abc]`, `[[:alpha:]]` | one character in, or not in, the set |
| `{gnu,musl}` | either alternative; alternatives nest and stay inside one segment |
| `**` | zero or more levels of the document; it must be followed by another segment, and a pattern holds at most one |
| `\*` `\?` `\[` `\{` `\}` `\,` `\\` | the character itself |

No segment matches across a `/`, and every `/` separates segments, even inside `[...]` or `{...}`. `.` is an ordinary character, so `%{file:python3.11/path}` reads the key `python3.11`.

`%{file:builds/*/target}` reads `target` inside each child of `builds`. `%{file:builds/{gnu,musl}/target}` reads two named children. `%{file:**/target}` reads every `target` at any depth. A pattern can hold several wildcards. Paths that do not match are skipped, and a matched value must be a string, number, or boolean. When a pattern matches an array or object, the error says what it found and suggests `pattern/*` for each element or value, and the first element or key as an example of selecting one.

`%{file:pattern|key}` renders the object key or array index matched by the pattern's one non-literal segment. The pattern must have exactly one segment that is not a plain key name (`*`, `?`, a class, or an alternation) and cannot contain `**`. It must still end on a string, number, or boolean. For example, `echo '%{file:builds/*/target|key}' '%{file:builds/*/target}'` pairs each child key with its target value. A `|key` and a plain placeholder with the same pattern share one axis. A pattern that matches once gives a constant key, and `*` over an array gives the index.

`file:` is the only selector, and `|key` the only modifier. A `|` outside `[...]` and `{...}` starts it, so escape a literal one, as in `%{file:a\|b}`. A `:` outside `[...]` and `{...}` ends a selector, so escape a literal one too, as in `%{file:a\:b}`.

`%{file:hello/*}` matches every element of an array, so each element becomes its own command:

```toml
hello = ["World", "Brazil"]
```

```console
$ axes hello.toml -- echo Hello, '%{file:hello/*}'
echo 'Hello,' World
echo 'Hello,' Brazil
```

## Inline lists

A placeholder without `file:` is a list of values, read like the inside of a shell brace group. It needs no file:

```console
$ axes -- cargo '%{fmt,clippy,test}'
cargo fmt
cargo clippy
cargo test
$ axes -- echo '%{fmt,clippy}' '%{fmt,clippy}.log'
echo fmt fmt.log
echo clippy clippy.log
```

`,` separates values and groups nest: `%{a-{x,y},b}` is `a-x`, `a-y`, `b`, and `%{{a,b}-{x,y}}` is four values. `\` escapes the next character. Equal lists, with the same values in the same order, share one axis. A list combines with the file like any other axis.

A list needs two or more values, and `*`, `?` and `[` are errors, since there is nothing to match. Both usually mean a forgotten `file:`, so `%{name}` and `%{target/*}` fail instead of printing `name` or `target/*`. `|key` cannot be used on a list.

`%%{` is a literal `%{`. Everything else outside a placeholder, braces and backslashes included, is literal, so JSON arguments need no escaping.

## Indices

A placeholder can carry an index, one ASCII letter from `a` to `z` between `%` and `{`: `%i{a,b}`, `%j{file:target/*}`, `%k{file:builds/*/target|key}`. Indices say how varying placeholders combine, as in index notation: placeholders with the same index are one axis and vary together, and different indices multiply.

```console
$ axes -- echo '%i{Hi,Hello}' '%j{World,Brazil}'
echo Hi World
echo Hi Brazil
echo Hello World
echo Hello Brazil
$ axes -- echo '%i{Hi,Hello}' '%i{World,Brazil}'
echo Hi World
echo Hello Brazil
$ axes -o ji -- echo '%i{Hi,Hello}' '%j{World,Brazil}'
echo Hi World
echo Hello World
echo Hi Brazil
echo Hello Brazil
```

- Placeholders with the same index pair by what their wildcard segments matched: the same keys or indices, and for `**` the same levels it spanned. An array and an object keyed `"0"`, `"1"`, … pair by index. `%i{file:out/lib-*}` and `%i{file:out/bin-*}` do not pair, because `lib-a` and `bin-a` are different keys. The first `file:` placeholder of an index sets its order. Inline lists have no keys, so they pair by position with that order and must have the same length; with only lists, the first list sets the order.
- Different indices are crossed, and matches are combined regardless of their captured keys or indices. Indices are ordered by first appearance in the template, and the last one varies fastest. `-o`/`--order` names the order instead, outermost first: `-o ji` makes `j` the outer index and `i` the fastest. It must list every index of the template exactly once.
- An index is part of a placeholder's identity: `%i{a,b}` and `%j{a,b}` are two axes. Placeholders that are equal and share an index share one axis.
- One varying placeholder needs no index. With two or more varying placeholders, every one of them needs an index. A placeholder that matches once is a constant and never needs one.
- `%%i{` is a literal `%i{`. Only `%`, a lowercase letter and `{` open a placeholder, so `%I{` and `%1{` are literal text.

## Features

- The file is data. Each template word stays one argument.
- A pattern that matches once is repeated on every command. All placeholders with the same pattern share one axis. Patterns are the same when they compile to the same glob, so an escape that does not change the meaning is ignored: `%{file:a/*}` and `%{file:\a/*}` share one axis, but `%{file:a/\*}` (the key named `*`) does not. Different globs that happen to select the same keys, such as `{x,y}` and `{y,x}`, are different patterns.
- One varying axis produces one command per match, in file order. Two or more combine by their [indices](#indices).
- The first template word is the program. The first `--` ends axes's options; a later `--` is an ordinary template word.
- Nothing is run. Printed output is shell-quoted, one line per command, in expansion order; an empty template prints one blank line. A value that cannot be written as shell syntax, such as one containing a NUL byte, is an error when printing shell lines, and nothing is printed; `--json` writes it escaped. Every line is rendered before any is written, so an error leaves stdout empty.
- Errors and `--help` are colored when the stream is a terminal. Set `NO_COLOR` (or `CLICOLOR=0`) to turn the colors off; output that is piped or redirected is never colored.
- The file is optional; a `file:` placeholder without one is an error. `-` reads standard input. A `.toml` or `.json` extension names the format, and any other extension is an error. Standard input and paths without an extension, such as `<(generator)`, are read by content: a document starting with `{` is JSON, one starting with `[` is JSON if it parses as JSON and TOML otherwise, and anything else is TOML.

## Caveats

- Numbers are parsed and then printed, so `version = 1.10` becomes `1.1`. Quote values whose spelling matters.
- Paths that do not match are skipped. `%{file:items/*/name}` gives no command for an item without `name`, and a pattern fails only when it matches nothing. Null or a container at the end of a match is an error.
- A key that contains `/` (or `\` on Windows) cannot be told apart from two keys, so a match whose path goes through one is an error. Such keys elsewhere in the file are fine.
- Crossing indices fails when the product of their lengths does not fit in a `usize` or in memory, instead of wrapping or yielding none.
- Patterns hundreds of kilobytes long can be too large for the glob matcher to compile; axes then stops with an error instead of matching.
- Quoting is the caller's job. `*`, `?`, `[`, and `{a,b}` also mean something to the invoking shell, so single-quote a placeholder that contains them. Under zsh an unquoted `%{file:target/*}` stops with `no matches found`. Unquoted, bash and zsh turn `%{a,b}` into the two words `%a` and `%b`, and `%i{a,b}` into `%ia` and `%ib`.
- Printed output contains every selected value. Keep secrets out of it.

## Library

The placeholder expansion is published separately as [`axes-template`](crates/axes-template). This crate is the command line over it.

## License

Licensed under the MIT License. See [LICENSE](LICENSE) for details.
