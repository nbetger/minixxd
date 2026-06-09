use clap::Parser;
use minixxd::{Hexdump, HexdumpOpts};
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

    let opts = HexdumpOpts {
        len: config.len,
        uppercase: config.uppercase,
        groupsize: config.groupsize,
    };
    let dump = Hexdump::new(opts);

    let out = dump.format(&data);
    print!("{out}");
    Ok(())
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Config {
    /// Stop after writing <len> bytes
    #[arg(short, long)]
    len: Option<usize>,

    /// Path of the file to read
    path: String,

    /// Display letters in uppercase
    #[arg(short, default_value_t = false)]
    uppercase: bool,

    #[arg(short, long, default_value_t = 2)]
    groupsize: usize,
}
