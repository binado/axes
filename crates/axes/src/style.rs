//! Colors for the messages axes writes to standard error.
//!
//! Every style is built with `for_stderr`, so `console` drops the escape codes
//! when stderr is not a terminal, when `NO_COLOR` is set, or when `CLICOLOR=0`.

use clap::builder::styling::{AnsiColor, Effects, Styles};
use console::Style;

/// Prints `error: <message>`, with a red label.
pub fn error(message: impl std::fmt::Display) {
    labelled(Style::new().red().bold(), "error", message);
}

/// The colors of `--help` and of usage errors. clap applies its own color
/// choice, which also honors `NO_COLOR`.
pub fn help() -> Styles {
    Styles::styled()
        .header(AnsiColor::Yellow.on_default() | Effects::BOLD)
        .usage(AnsiColor::Yellow.on_default() | Effects::BOLD)
        .literal(AnsiColor::Green.on_default() | Effects::BOLD)
        .placeholder(AnsiColor::Cyan.on_default())
        .error(AnsiColor::Red.on_default() | Effects::BOLD)
        .valid(AnsiColor::Green.on_default())
        .invalid(AnsiColor::Yellow.on_default())
}

fn labelled(style: Style, label: &str, message: impl std::fmt::Display) {
    eprintln!("{}: {message}", style.for_stderr().apply_to(label));
}
