use clap::Parser;
use minixxd::{Hexdump, HexdumpOpts};
use std::{
    error::Error,
    fs::{self, File},
    io::{self, Read, Write},
    process,
};

fn main() {
    let config = Config::parse();

    if let Err(e) = run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let data = match &config.path {
        Some(path) if path != "-" => fs::read(path)?,
        _ => {
            let mut data = Vec::new();
            io::stdin().read_to_end(&mut data)?;
            data
        }
    };

    let opts = HexdumpOpts {
        len: config.len,
        uppercase: config.uppercase,
        groupsize: config.groupsize,
        show_decimal_offset: config.show_decimal_offset,
        cols: config.cols,
        plain: config.plain,
    };

    let dump = Hexdump::new(opts);

    let out = dump.format(&data);

    match &config.out_path {
        Some(out_path) if out_path != "-" => {
            let mut file = File::create(out_path)?;
            file.write_all(out.as_bytes())?;
        }
        _ => {
            print!("{out}")
        }
    }

    Ok(())
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Config {
    /// Path of the file to read
    path: Option<String>,

    /// Output path
    out_path: Option<String>,

    /// Stop after writing <len> bytes
    #[arg(short, long)]
    len: Option<usize>,

    /// Show offset in decimal
    #[arg(short = 'd', default_value_t = false)]
    show_decimal_offset: bool,

    /// Display letters in uppercase
    #[arg(short, default_value_t = false)]
    uppercase: bool,

    /// Number of bytes per column
    #[arg(short, long, default_value_t = 2)]
    groupsize: usize,

    /// Format <cols> bytes per line
    #[arg(short, long, default_value_t = 16)]
    cols: u8,

    /// Omit offset and ASCII
    #[arg(short, long, default_value_t = false)]
    plain: bool,
}
