mod error;
mod wrap;

use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use error::WrapError;
use wrap::wrap_text;

const DEFAULT_WIDTH: usize = 72;

struct Args {
    path: PathBuf,
    width: usize,
}

fn main() {
    match run() {
        Ok(()) => {}
        Err(error) => {
            eprintln!("lwrap: {error}");
            std::process::exit(1);
        }
    }
}

fn run() -> Result<(), WrapError> {
    let args = parse_args(env::args().skip(1))?;
    let input = read_input(&args.path)?;
    let wrapped = wrap_text(&input, args.width)?;
    print!("{wrapped}");
    Ok(())
}

fn parse_args<I>(mut arguments: I) -> Result<Args, WrapError>
where
    I: Iterator<Item = String>,
{
    let mut path: Option<PathBuf> = None;
    let mut width = DEFAULT_WIDTH;
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--help" | "-h" => {
                print_help();
                std::process::exit(0);
            }
            "--version" | "-V" => {
                println!("lwrap 0.1.0");
                std::process::exit(0);
            }
            "--width" | "-w" => {
                let value = arguments.next().ok_or(WrapError::MissingWidthValue)?;
                width = parse_width(&value)?;
            }
            "-" => {
                set_path(&mut path, PathBuf::from("-"))?;
            }
            _ if argument.starts_with("--width=") => {
                let value = &argument["--width=".len()..];
                width = parse_width(value)?;
            }
            _ if argument.starts_with('-') => {
                return Err(WrapError::UnknownFlag(argument));
            }
            _ => {
                set_path(&mut path, PathBuf::from(argument))?;
            }
        }
    }
    let path = path.ok_or(WrapError::MissingInput)?;
    Ok(Args { path, width })
}

fn set_path(slot: &mut Option<PathBuf>, value: PathBuf) -> Result<(), WrapError> {
    if slot.is_some() {
        return Err(WrapError::MultipleInputs);
    }
    *slot = Some(value);
    Ok(())
}

fn parse_width(value: &str) -> Result<usize, WrapError> {
    value
        .parse::<usize>()
        .map_err(|_| WrapError::InvalidWidth(value.to_string()))
}

fn read_input(path: &Path) -> Result<String, WrapError> {
    if path == Path::new("-") {
        let mut input = String::new();
        io::stdin()
            .read_to_string(&mut input)
            .map_err(WrapError::Stdin)?;
        return Ok(input);
    }
    fs::read_to_string(path).map_err(|source| WrapError::Read {
        path: path.display().to_string(),
        source,
    })
}

fn print_help() {
    println!("lwrap 0.1.0");
    println!("Wrap fixed-width text without splitting words.");
    println!();
    println!("Usage: lwrap <FILE|-> [--width N]");
    println!();
    println!("Options:");
    println!("  -w, --width N  target column width (default: 72)");
    println!("  -h, --help     show this help");
    println!("  -V, --version  show the version");
}
