mod decode;
mod hexutil;

use std::env;
use std::process;

const USAGE: &str = "usage: abidec <types> <0x-data>; types: uint256,address,bool,bytes32";

fn run(args: &[String]) -> Result<String, String> {
    if args.len() != 2 {
        return Err(USAGE.to_string());
    }

    let type_names: Vec<&str> = args[0].split(',').filter(|part| !part.is_empty()).collect();
    if type_names.is_empty() {
        return Err("no ABI types provided".to_string());
    }

    let types = type_names
        .iter()
        .map(|name| decode::AbiType::parse(name))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;
    let words = hexutil::decode_word_hex(&args[1]).map_err(|error| error.to_string())?;
    let values = decode::decode(&types, &words).map_err(|error| error.to_string())?;
    Ok(values.join("\n"))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => println!("{output}"),
        Err(message) => {
            eprintln!("{message}");
            process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_uint_and_address() {
        let uint = "00".repeat(31) + "2a";
        let address = format!("{}{}", "00".repeat(12), "11".repeat(20));
        let data = format!("0x{uint}{address}");
        let output = run(&["uint256,address".to_string(), data]).unwrap();
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines[0], "42");
        assert_eq!(lines[1], "0x1111111111111111111111111111111111111111");
    }

    #[test]
    fn rejects_missing_args() {
        assert!(run(&[]).is_err());
    }
}
