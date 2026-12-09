//! Expand a command template over a TOML or JSON file, and inline lists, into commands.

mod cli;
mod error;
mod render;
mod style;

use std::process;

use axes_template::{Expander, Template, load_config};
use clap::Parser;
use cli::{Cli, Mode};
use error::Error;

fn main() {
    let cli = Cli::parse();

    if let Err(error) = run(&cli) {
        style::error(error);
        process::exit(1);
    }
}

fn run(cli: &Cli) -> Result<(), Error> {
    let value = cli.config.as_deref().map(load_config).transpose()?;
    let template = Template::parse(&cli.template).map_err(axes_template::Error::from)?;
    let expansions = Expander::new(&template)
        .source(value.as_ref())
        .order(cli.order.as_ref())
        .expand()?;
    let words = expansions.iter().map(|expansion| expansion.words());

    match cli.mode() {
        Mode::Check => {}
        Mode::Print => print_lines(words.map(render::shell).collect::<Result<_, _>>()?),
        Mode::Json => print_lines(words.map(render::json).collect()),
    }
    Ok(())
}

/// Takes every line already rendered, so a failure leaves stdout empty.
fn print_lines(lines: Vec<String>) {
    for line in lines {
        println!("{line}");
    }
}
