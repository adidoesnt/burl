use std::process;

use anyhow::Result;

fn run() -> Result<()> {
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        process::exit(1)
    }
}
