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

    /// Number of bytes to read.
    #[arg(short = 'c', name = "num_bytes", overrides_with = "num_lines")]
    num_bytes: Option<usize>,

    /// Print file headers
    #[arg(short = 'v', name = "verbose", overrides_with = "quiet")]
    verbose: bool,

    /// Do not print file headers.
    #[arg(short = 'q', name = "quiet", overrides_with = "verbose")]
    quiet: bool,

    #[arg(skip)]
    show_headers: bool,

    /// Lines or bytes.
    #[arg(skip)]
    mode: Mode,

    /// Number of lines or butes, set depending on mode
    #[arg(skip)]
    n: usize,
}

#[derive(Debug)]
enum Mode {
    LINES,
    BYTES,
}

impl Default for Mode {
    fn default() -> Self {
        Mode::LINES
    }
}

impl SneakArgs {
    fn process(&mut self) {
        // Headers should only be shown if:
        //  1. The "verbose" flag was present, or
        //  2. The "quiet" flag is not present and there is more than one file.
        self.show_headers = self.verbose || (!self.quiet && self.file_paths.len() > 1);

        if self.num_lines.is_some() {
            self.mode = Mode::LINES;
            // We can safely call unwrap here since we guarded this arm with "is_some"
            self.n = self.num_lines.unwrap();
        } else {
            self.mode = Mode::BYTES;
            // We can safely call unwrap here
            // because if num_bytes is ont present, num_lines will default to 10
            // thus not entering this arm.
            self.n = self.num_bytes.unwrap();
        };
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

fn print_header(file_path: &String, file_index: usize) {
    let file_name = match file_path.as_str() {
        "-" => "'standard input'",
        _ => file_path,
    };

    if file_index > 0 {
        println!("\n==> {} <==", file_name)
    } else {
        println!("==> {} <==", file_name)
    }
}

fn print_content(reader: &mut dyn BufRead, n: usize, mode: &Mode) -> Result<()> {
    match mode {
        Mode::LINES => {
            let mut buf = String::new();

            for _ in 0..n {
                let len = reader.read_line(&mut buf)?;
                print!("{}", &buf);
                buf.clear();

                if len <= 0 {
                    break;
                }
            }
        }
        Mode::BYTES => {
            let mut limited = reader.take(n as u64);
            // Write straight to stdout so that invalid bytes are not checked for
            // which is what happened when we used read_to_string earlier.
            std::io::copy(&mut limited, &mut stdout())?;
        }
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
                if args.show_headers {
                    print_header(file_path, i);
                }

                print_content(&mut reader, args.n, &args.mode)?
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
