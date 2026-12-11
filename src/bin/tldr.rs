use anyhow::Result;
use clap::Parser;
use std::process;

#[derive(Parser, Debug)]
#[command(name = "tldr", version = "0.1.0")]
/// where got time? burl's implementation of 'wc'.
struct TldrArgs {
    /// File paths to read. Use '-' for stdin.
    #[arg(default_value = "-")]
    file_paths: Vec<String>,

    /// Whether to count lines.
    #[arg(short = 'l', name = "count_lines")]
    count_lines: bool,

    /// Whether to count words.
    #[arg(short = 'w', name = "count_words")]
    count_words: bool,

    /// Whether to count bytes.
    #[arg(short = 'c', name = "count_bytes")]
    count_bytes: bool,

    /// Whether to count characters.
    #[arg(short = 'm', name = "count_chars")]
    count_chars: bool,
}

fn run() -> Result<()> {
    let args = TldrArgs::parse();
    println!("{:?}", args);

    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        process::exit(1);
    }
}
