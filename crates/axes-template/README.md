# axes-template

Expand `%{...}` glob placeholders over a JSON value and inline lists into rows of words.

## Installation

```sh
cargo add axes-template
```

Disable the default `load` feature to drop the TOML dependency and `load_config`.

## Usage

```rust
use serde_json::json;
use axes_template::{Expander, Template};

let value = json!({"target": {"zz": "wasm32", "aa": "x86_64"}});
let template = Template::parse(["cargo", "%i{build,test}", "--target", "%j{file:target/*}"])?;
let rows = Expander::new(&template).source(&value).expand()?;

assert_eq!(rows[0].words(), ["cargo", "build", "--target", "wasm32"]);
assert_eq!(rows[3].words(), ["cargo", "test", "--target", "x86_64"]);
# Ok::<(), axes_template::Error>(())
```

## Features

- `%{file:pattern}` selects scalars from a document with a glob, in file order
- `%{a,b}` is an inline list, with nested brace groups
- `|key` renders the captured key or index instead of the value
- an index, as in `%i{...}`, labels a placeholder: the same index pairs placeholders by captured keys (inline lists by position), different indices cross, in first-appearance order or an `Order` such as `ji`
- `load_config` reads TOML or JSON into one ordered `serde_json::Value`

## Caveats

The crate knows nothing about processes: it returns words, not commands. The [`axes`](https://github.com/binado/axes) command line prints them as shell lines or JSON Lines for a runner such as [`vai`](https://github.com/binado/vai). The placeholder syntax is specified in the [axes README](https://github.com/binado/axes#readme).

## License

MIT, see [LICENSE](LICENSE).
