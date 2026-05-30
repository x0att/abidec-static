use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum HexError {
    Empty,
    OddLength,
    WordAlignment(usize),
    InvalidChar(char),
}

impl fmt::Display for HexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HexError::Empty => write!(f, "hex payload is empty"),
            HexError::OddLength => write!(f, "hex payload has an odd number of digits"),
            HexError::WordAlignment(n) => write!(f, "payload is {n} bytes, expected a multiple of 32"),
            HexError::InvalidChar(c) => write!(f, "invalid hex character: {c}"),
        }
    }
}

impl std::error::Error for HexError {}

pub fn strip_0x(input: &str) -> &str {
    input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .unwrap_or(input)
}

pub fn decode_word_hex(input: &str) -> Result<Vec<[u8; 32]>, HexError> {
    let body = strip_0x(input.trim());
    if body.is_empty() {
        return Err(HexError::Empty);
    }
    if body.len() % 2 != 0 {
        return Err(HexError::OddLength);
    }

    let mut bytes = Vec::with_capacity(body.len() / 2);
    let chars: Vec<char> = body.chars().collect();
    for pair in chars.chunks(2) {
        let high = nibble(pair[0])?;
        let low = nibble(pair[1])?;
        bytes.push((high << 4) | low);
    }

    if bytes.len() % 32 != 0 {
        return Err(HexError::WordAlignment(bytes.len()));
    }

    let words = bytes
        .chunks(32)
        .map(|chunk| {
            let mut word = [0u8; 32];
            word.copy_from_slice(chunk);
            word
        })
        .collect();
    Ok(words)
}

fn nibble(c: char) -> Result<u8, HexError> {
    match c {
        '0'..='9' => Ok(c as u8 - b'0'),
        'a'..='f' => Ok(c as u8 - b'a' + 10),
        'A'..='F' => Ok(c as u8 - b'A' + 10),
        _ => Err(HexError::InvalidChar(c)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_two_words() {
        let payload = format!("0x{}{}", "00".repeat(31) + "2a", "11".repeat(32));
        let words = decode_word_hex(&payload).unwrap();
        assert_eq!(words.len(), 2);
        assert_eq!(words[0][31], 42);
        assert_eq!(words[1][0], 17);
    }

    #[test]
    fn strips_upper_prefix() {
        let payload = format!("0X{}", "00".repeat(32));
        let words = decode_word_hex(&payload).unwrap();
        assert_eq!(words, vec![[0u8; 32]]);
    }

    #[test]
    fn rejects_misaligned_payload() {
        assert_eq!(decode_word_hex("0x12"), Err(HexError::WordAlignment(1)));
    }
}
