use minixxd::print_hexdump;
use std::{env, error::Error, fs, process};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    if let Err(e) = run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let data: Vec<u8> = fs::read(config.file_path)?;
    print_hexdump(&data);
    Ok(())
}

struct Config {
    file_path: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() != 1 {
            return Err("only one argument needed");
        }

        let file_path = args[0].clone();

        Ok(Config { file_path })
    }
}
