use std::env;
use std::process::ExitCode;

use weifmt::format_wei;

const USAGE: &str = "usage: weifmt <wei>\n\nFormat an unsigned 256-bit wei amount as an ether decimal string.\n";

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(first) = args.next() else {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    };
    if first == "-h" || first == "--help" {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if first == "--version" {
        println!("weifmt {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if args.next().is_some() {
        eprintln!("weifmt: expected exactly one argument");
        eprint!("{USAGE}");
        return ExitCode::from(2);
    }
    match format_wei(&first) {
        Ok(value) => {
            println!("{value}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("weifmt: {err}");
            ExitCode::from(2)
        }
    }
}
