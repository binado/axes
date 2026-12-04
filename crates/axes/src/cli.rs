use std::path::PathBuf;

use axes_template::Order;
use clap::Parser;

/// Parsed `axes` command-line arguments.
#[derive(Debug, Parser)]
#[command(
    name = "axes",
    version,
    styles = crate::style::help(),
    about = "Expand a command template over a TOML or JSON file, and inline lists, into commands",
    override_usage = "axes [CONFIG] [--json | --check] [-o <INDICES>] [-- <TEMPLATE>...]"
)]
pub struct Cli {
    /// TOML or JSON parameter file for `%{file:...}`, or `-` for standard input.
    ///
    /// A .toml or .json extension names the format; otherwise it is read from the content.
    pub config: Option<PathBuf>,

    /// Index order of the commands, outermost first, e.g. `ji`.
    ///
    /// It must name every index of the template, as `i` in `%i{...}`, once.
    /// By default indices are ordered by first appearance; the last varies fastest.
    #[arg(short = 'o', long, value_name = "INDICES")]
    pub order: Option<Order>,

    /// Validate the template against the file, printing nothing.
    #[arg(long, short = 'c')]
    pub check: bool,

    /// Print each command as a JSON array of strings, one per line (JSON Lines).
    #[arg(long, conflicts_with = "check")]
    pub json: bool,

    /// Command template. The first `--` ends axes's options.
    #[arg(last = true, value_name = "TEMPLATE")]
    pub template: Vec<String>,
}

/// What a parsed invocation asks for, with the flag combinations already resolved.
#[derive(Clone, Copy, Debug)]
pub enum Mode {
    /// Validate expansion without producing output.
    Check,
    /// Render each command as one line of shell syntax.
    Print,
    /// Render each command as one line of JSON.
    Json,
}

impl Cli {
    /// Resolves parsed flags into one mutually exclusive operating mode.
    pub fn mode(&self) -> Mode {
        if self.check {
            Mode::Check
        } else if self.json {
            Mode::Json
        } else {
            Mode::Print
        }
    }
}
