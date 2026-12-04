use std::path::PathBuf;

use clap::{Parser, ValueEnum};

/// Parsed `axes` command-line arguments.
#[derive(Debug, Parser)]
#[command(
    name = "axes",
    version,
    styles = crate::style::help(),
    about = "Expand a command template over a TOML or JSON file, and inline lists, into commands",
    override_usage = "axes [CONFIG] [--json | --check] [-s <STRATEGY>] [-- <TEMPLATE>...]"
)]
pub struct Cli {
    /// TOML or JSON parameter file for `%{file:...}`, or `-` for standard input.
    ///
    /// A .toml or .json extension names the format; otherwise it is read from the content.
    pub config: Option<PathBuf>,

    /// How to combine two or more varying patterns.
    #[arg(short = 's', long, value_enum, value_name = "STRATEGY")]
    pub strategy: Option<Strategy>,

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

/// How the command line asks to combine varying patterns.
#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Strategy {
    /// Pair patterns by object key or array index.
    Loop,
    /// Cross patterns, with the last one varying fastest.
    Matrix,
}

impl From<Strategy> for axes_template::Strategy {
    fn from(strategy: Strategy) -> Self {
        match strategy {
            Strategy::Loop => Self::Loop,
            Strategy::Matrix => Self::Matrix,
        }
    }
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
