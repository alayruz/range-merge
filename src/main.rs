mod rmerge;

use std::env;
use std::fs::File;
use std::io::{self, BufReader, Write};
use std::process::ExitCode;

use rmerge::{merge_ranges, read_ranges, render_ranges};

const USAGE: &str = "Usage: rmerge [--in FILE]\n\nReads ranges from FILE or standard input, merges overlaps,\nand writes normalized START..END lines to standard output.\n\nOptions:\n  --in FILE   Read ranges from FILE instead of stdin\n  -h, --help  Show this help\n\nExamples:\n  rmerge --in ranges.txt\n  cat ranges.txt | rmerge\n";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rmerge: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let mut input_path: Option<String> = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--in" => {
                let value = args.next().ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidInput, "--in requires a file path")
                })?;
                input_path = Some(value);
            }
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(());
            }
            other => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("unknown argument {other:?}; try --help"),
                )
                .into());
            }
        }
    }

    let ranges = if let Some(path) = input_path {
        let file = File::open(&path).map_err(|error| {
            io::Error::new(error.kind(), format!("cannot open {path}: {error}"))
        })?;
        read_ranges(BufReader::new(file))?
    } else {
        read_ranges(BufReader::new(io::stdin().lock()))?
    };

    let merged = merge_ranges(ranges);
    let mut stdout = io::stdout().lock();
    stdout.write_all(render_ranges(&merged).as_bytes())?;
    Ok(())
}
