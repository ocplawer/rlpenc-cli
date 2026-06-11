use std::env;
use std::process::ExitCode;

use rlpenc::{encode, encode_input, presets, to_hex};

const USAGE: &str = "\
rlpenc - encode nested byte arrays into RLP hex

usage:
  rlpenc <items>             encode items, e.g. rlpenc 0x01,0x02,0x03
  rlpenc [0x01,[0x02,0x03]]  encode a nested list
  rlpenc --preset <name>     encode a built in vector (cat, dog, empty, true, pair)
  rlpenc --presets           list the built in vector names
  rlpenc --help              show this message

exit codes: 0 ok, 1 bad input, 2 usage error";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "--help" | "-h" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        "--presets" => {
            let mut names: Vec<&str> = presets().keys().copied().collect();
            names.sort_unstable();
            for name in names {
                println!("{name}");
            }
            ExitCode::SUCCESS
        }
        "--preset" => match args.get(1) {
            Some(name) => match presets().remove(name.as_str()) {
                Some(item) => {
                    println!("{}", to_hex(&encode(&item)));
                    ExitCode::SUCCESS
                }
                None => {
                    eprintln!("unknown preset: {name}");
                    ExitCode::from(1)
                }
            },
            None => {
                eprintln!("--preset needs a name");
                ExitCode::from(2)
            }
        },
        expression => {
            if expression.starts_with('-') {
                eprintln!("unknown flag: {expression}");
                return ExitCode::from(2);
            }
            match encode_input(expression) {
                Ok(hex) => {
                    println!("{hex}");
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("error: {err}");
                    ExitCode::from(1)
                }
            }
        }
    }
}
