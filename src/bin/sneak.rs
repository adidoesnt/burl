use anyhow::Result;
use clap::{Parser, builder::ArgPredicate};
use std::process;

#[derive(Parser, Debug)]
#[command(name = "sneak", version = "0.1.0")]
/// sneak a peek. burl's implementation of 'head'.
struct SneakArgs {
    /// File paths to read. Use '-' for stdin.
    #[arg(default_value = "-")]
    file_paths: Vec<String>,

    /// Number of lines to read.
    #[arg(
        short = 'n',
        name = "num_lines",
        overrides_with = "num_bytes",
        default_value = "10",
        default_value_if("num_bytes", ArgPredicate::IsPresent, None)
    )]
    num_lines: Option<usize>,

    /// Number of bytes to read
    #[arg(short = 'c', name = "num_bytes", overrides_with = "num_lines")]
    num_bytes: Option<usize>,

    /// Print file headers
    #[arg(short = 'v', name = "verbose", overrides_with = "quiet")]
    verbose: bool,

    /// Do not print file headers
    #[arg(short = 'q', name = "quiet", overrides_with = "verbose")]
    quiet: bool,

    #[arg(skip)]
    show_headers: bool,
}

impl SneakArgs {
    fn process(&mut self) {
        self.show_headers = self.verbose || (!self.quiet && self.file_paths.len() > 1)
    }
}

fn run() -> Result<()> {
    let mut args = SneakArgs::parse();
    args.process();

    println!("{:?}", args);

    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        process::exit(1)
    }
}
