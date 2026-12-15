use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbiType {
    Uint256,
    Address,
    Bool,
    Bytes32,
}

impl AbiType {
    pub fn parse(name: &str) -> Result<Self, DecodeError> {
        match name {
            "uint256" => Ok(AbiType::Uint256),
            "address" => Ok(AbiType::Address),
            "bool" => Ok(AbiType::Bool),
            "bytes32" => Ok(AbiType::Bytes32),
            other => Err(DecodeError::UnknownType(other.to_string())),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum DecodeError {
    LengthMismatch { expected: usize, actual: usize },
    UnknownType(String),
    DirtyAddress(usize),
    InvalidBool(usize),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::LengthMismatch { expected, actual } => {
                write!(f, "expected {expected} words, received {actual}")
            }
            DecodeError::UnknownType(name) => write!(f, "unsupported ABI type: {name}"),
            DecodeError::DirtyAddress(index) => {
                write!(f, "address word {index} has non-zero high bytes")
            }
            DecodeError::InvalidBool(index) => {
                write!(f, "bool word {index} is not 0 or 1")
            }
        }
    }
}

impl std::error::Error for DecodeError {}

pub fn decode(types: &[AbiType], words: &[[u8; 32]]) -> Result<Vec<String>, DecodeError> {
    if types.len() != words.len() {
        return Err(DecodeError::LengthMismatch {
            expected: types.len(),
            actual: words.len(),
        });
    }

    types
        .iter()
        .zip(words)
        .enumerate()
        .map(|(index, (abi_type, word))| decode_word(index, abi_type, word))
        .collect()
}

fn decode_word(index: usize, abi_type: &AbiType, word: &[u8; 32]) -> Result<String, DecodeError> {
    match abi_type {
        AbiType::Uint256 => Ok(format_uint(word)),
        AbiType::Address => {
            if word[..12].iter().any(|byte| *byte != 0) {
                return Err(DecodeError::DirtyAddress(index));
            }
            Ok(format!("0x{}", hex(&word[12..])))
        }
        AbiType::Bool => {
            if word[..31].iter().any(|byte| *byte != 0) || word[31] > 1 {
                return Err(DecodeError::InvalidBool(index));
            }
            Ok(if word[31] == 1 { "true" } else { "false" }.to_string())
        }
        AbiType::Bytes32 => Ok(format!("0x{}", hex(word))),
    }
}

fn format_uint(word: &[u8; 32]) -> String {
    let mut value = *word;
    if value.iter().all(|byte| *byte == 0) {
        return "0".to_string();
    }

    let mut digits = Vec::new();
    while value.iter().any(|byte| *byte != 0) {
        let mut remainder = 0u16;
        for byte in value.iter_mut() {
            let current = (remainder << 8) | u16::from(*byte);
            *byte = (current / 10) as u8;
            remainder = current % 10;
        }
        digits.push(b'0' + remainder as u8);
    }
    digits.reverse();
    String::from_utf8(digits).expect("decimal digits are valid utf8")
}

fn hex(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(char::from_digit((byte >> 4) as u32, 16).expect("high nibble"));
        output.push(char::from_digit((byte & 0x0f) as u32, 16).expect("low nibble"));
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word_with_last(value: u8) -> [u8; 32] {
        let mut word = [0u8; 32];
        word[31] = value;
        word
    }

    #[test]
    fn decodes_uint_and_address() {
        let mut address = [0u8; 32];
        for byte in &mut address[12..] {
            *byte = 0x11;
        }
        let values = decode(&[AbiType::Uint256, AbiType::Address], &[word_with_last(42), address]).unwrap();
        assert_eq!(
            values,
            vec![
                "42".to_string(),
                "0x1111111111111111111111111111111111111111".to_string()
            ]
        );
    }

    #[test]
    fn accepts_zero_address() {
        let values = decode(&[AbiType::Address], &[[0u8; 32]]).unwrap();
        assert_eq!(values[0], "0x0000000000000000000000000000000000000000");
    }

    #[test]
    fn rejects_bool_above_one() {
        let mut word = [0u8; 32];
        word[31] = 2;
        assert_eq!(
            decode(&[AbiType::Bool], &[word]),
            Err(DecodeError::InvalidBool(0))
        );
    }

    #[test]
    fn rejects_dirty_address() {
        let mut word = [0u8; 32];
        word[0] = 1;
        assert_eq!(
            decode(&[AbiType::Address], &[word]),
            Err(DecodeError::DirtyAddress(0))
        );
    }

    #[test]
    fn formats_bytes32() {
        let word = [0xabu8; 32];
        let values = decode(&[AbiType::Bytes32], &[word]).unwrap();
        assert!(values[0].starts_with("0xabab"));
        assert_eq!(values[0].len(), 66);
    }

    #[test]
    fn rejects_word_count_mismatch() {
        assert_eq!(
            decode(&[AbiType::Uint256], &[]),
            Err(DecodeError::LengthMismatch { expected: 1, actual: 0 })
        );
    }
}
