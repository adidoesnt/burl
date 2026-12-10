use anyhow::Result;
use clap::{Parser, builder::ArgPredicate};
use std::{
    fs::File,
    io::{BufRead, BufReader, Read, stdin, stdout},
    process,
};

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
        // Headers should only be shown if:
        //  1. The "verbose" flag was present, or
        //  2. The "quiet" flag is not present and there is more than one file.
        self.show_headers = self.verbose || (!self.quiet && self.file_paths.len() > 1)
    }
}

fn open(file_path: &str) -> Result<Box<dyn BufRead>> {
    let reader: Box<dyn BufRead> = match file_path {
        "-" => Box::new(BufReader::new(stdin())),
        _ => {
            let file = File::open(file_path)?;
            Box::new(BufReader::new(file))
        }
    };

    Ok(reader)
}

fn read(reader: &mut dyn BufRead, n: usize, is_lines_mode: bool) -> Result<()> {
    if is_lines_mode {
        let mut buf = String::new();
        
        for _ in 0..n {
            let len = reader.read_line(&mut buf)?;
            print!("{}", &buf);
            buf.clear();

            if len <= 0 {
                break;
            }
        }
    } else {
        let mut limited = reader.take(n as u64);
        // Write straight to stdout so that invalid bytes are not checked for
        // which is what happened when we used read_to_string earlier.
        std::io::copy(&mut limited, &mut stdout())?;
    }

    Ok(())
}

fn run() -> Result<()> {
    let mut args = SneakArgs::parse();
    args.process();

    let mut had_error = false;
    for (i, file_path) in args.file_paths.iter().enumerate() {
        match open(&file_path) {
            Ok(mut reader) => {
                let file_name = match file_path.as_str() {
                    "-" => "'standard input'",
                    _ => file_path,
                };

                if args.show_headers && i > 0 {
                    println!("\n==> {} <==", file_name)
                } else if args.show_headers {
                    println!("==> {} <==", file_name)
                }

                if args.num_lines.is_some() {
                    read(&mut reader, args.num_lines.unwrap(), true)?
                } else {
                    read(&mut reader, args.num_bytes.unwrap(), false)?
                }
            }
            Err(e) => {
                eprintln!("sneak: cannot open '{}' for reading: {}", file_path, e);
                had_error = true;
            }
        }
    }

    if had_error {
        process::exit(1);
    }

    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        process::exit(1)
    }
}
