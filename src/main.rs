use clap::Parser;
use minixxd::print_hexdump;
use std::{error::Error, fs, process};

fn main() {
    let config = Config::parse();

    if let Err(e) = run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let data: Vec<u8> = fs::read(config.path)?;
    print_hexdump(&data);
    Ok(())
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Config {
    /// Path of the file to read
    path: String,
}
