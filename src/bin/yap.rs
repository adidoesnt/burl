use anyhow::Result;
use clap::Parser;
use std::fs::File;
use std::io::{BufRead, BufReader, stdin};

#[derive(Parser, Debug)]
#[command(name = "yap", version = "0.1.0")]
/// spill way too much tea. burl's implementation of 'cat'.
struct YapArgs {
    /// Number all lines
    #[arg(short = 'n', name = "number_all")]
    number_all_lines: bool,

    /// Number non-blank lines
    #[arg(short = 'b', name = "number_nonblank")]
    number_nonblank_lines: bool,

    /// File paths to read. Use '-' for stdin.
    #[arg(default_value = "-")]
    file_paths: Vec<String>,
}

enum Numbering {
    None,
    NonBlank,
    All,
}

/// Determine numbering method based on provided args.
/// If both flags are present, "-b" supersedes "-n".
fn get_numbering(args: &YapArgs) -> Numbering {
    let numbering = if args.number_nonblank_lines {
        Numbering::NonBlank
    } else if args.number_all_lines {
        Numbering::All
    } else {
        Numbering::None
    };

    numbering
}

/// Get a reader that corresponds to the input source.
/// Handles readers for both stdin and a file.
fn get_reader(file_path: &str) -> Result<Box<dyn BufRead>> {
    // dyn BufRead: some type that implements BufRead
    // Size is not known at compile time, hence "Box"
    // Box puts the reader on the heap and provides a fixed-size pointer to it
    let reader: Box<dyn BufRead> = match file_path {
        "-" => Box::new(BufReader::new(stdin())),
        _ => {
            let file = File::open(file_path)?;
            Box::new(BufReader::new(file))
        }
    };

    Ok(reader)
}

/// Use the provided reader to print the content of the file line by line
fn use_reader(reader: &mut dyn BufRead, numbering: &Numbering, i_start: &usize) -> Result<usize> {
    let mut buf = String::new();

    let mut i: usize = 0;
    loop {
        let len: usize = reader.read_line(&mut buf)?;
        if len == 0 {
            break;
        }

        match numbering {
            Numbering::NonBlank => {
                let trimmed = buf.trim_end_matches(['\n', '\r']);
                if trimmed.len() > 0 {
                    i += 1;
                    print!("{:>6}\t{}", i_start + i, buf)
                } else {
                    print!("{}", buf)
                }
            }
            Numbering::All => {
                i += 1;
                print!("{:>6}\t{}", i_start + i, buf);
            }
            Numbering::None => {
                print!("{}", buf);
            }
        }
        buf.clear();
    }

    Ok(i)
}

fn run(args: YapArgs) -> Result<()> {
    let numbering = get_numbering(&args);
    // In the GNU version, numbering continues across files
    let mut i: usize = 0;

    for file_path in &args.file_paths {
        let mut reader = get_reader(&file_path)?;
        i += use_reader(&mut reader, &numbering, &i)?;
    }

    Ok(())
}

/// Burl's implementation of "cat".
/// Reads from a list of inputs (either files or stdin or both).
/// Takes either "-n" (number lines) or "-b" (number non-blank).
/// Both flags are accepted but "-b" supersedes "-n".
fn main() {
    if let Err(e) = run(YapArgs::parse()) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
