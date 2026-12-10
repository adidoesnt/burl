use anyhow::Result;
use clap::{Parser, builder::ArgPredicate};
use std::{
    fs::File,
    io::{BufRead, BufReader, Read, stdin},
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
    let mut buf = String::new();

    if is_lines_mode {
        for _ in 0..n {
            let len = reader.read_line(&mut buf)?;
            print!("{}", &buf);
            buf.clear();

            if len <= 0 {
                break;
            }
        }
    } else {
        reader.take(n as u64).read_to_string(&mut buf)?;
        print!("{}", &buf);
        buf.clear();
    }

    Ok(())
}

fn run() -> Result<()> {
    let mut args = SneakArgs::parse();
    args.process();

    for (i, file_path) in args.file_paths.iter().enumerate() {
        match open(&file_path) {
            Ok(mut reader) => {
                if args.show_headers && i > 0 {
                    println!("\n==> {} <==", &file_path)
                } else if args.show_headers {
                    println!("==> {} <==", &file_path)
                }

                if args.num_lines.is_some() {
                    read(&mut reader, args.num_lines.unwrap(), true)?
                } else {
                    read(&mut reader, args.num_bytes.unwrap(), false)?
                }
            }
            Err(e) => {
                eprintln!("{e}");
            }
        }
    }

    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        process::exit(1)
    }
}
