use minixxd::print_hexdump;
use std::{env, process};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.len() != 1 {
        eprintln!("Only one argument needed");
        process::exit(1);
    }

    let path = &args[0];
    print_hexdump(path);
}
