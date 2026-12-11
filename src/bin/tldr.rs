use anyhow::Result;
use std::process;

fn run() -> Result<()> {
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        process::exit(1);
    }
}
