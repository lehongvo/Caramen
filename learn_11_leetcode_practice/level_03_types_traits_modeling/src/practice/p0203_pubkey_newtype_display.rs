// ==================================================================
// PRACTICE 0203: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0203_pubkey_newtype_display.md
// Run the tests:          cargo test practice::p0203
// ==================================================================

//! # Problem 0203: Pubkey Newtype With Display and FromStr
//!
//! - **Difficulty:** Medium
//! - **Topics:** newtype over `[u8; 32]`, `Display`, `FromStr`, base58, base conversion, `Vec` to array
//! - **Source:** Original · [`std::fmt::Display`](https://doc.rust-lang.org/std/fmt/trait.Display.html), [`std::str::FromStr`](https://doc.rust-lang.org/std/str/trait.FromStr.html)
//!
//! ## Real-world context
//!
//! **From job descriptions:** a Solana developer role built around the account model, PDAs and `spl-token` ([Solstice Labs: Solana Developer](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).
//!
//! Every account address, program id and token mint in an RPC response or a block explorer is a
//! 32-byte key shown as base58 text. Client and indexer code wraps those bytes in a `Pubkey`
//! newtype so that an address is never a bare `[u8; 32]` or an unchecked `String`, and `FromStr` is
//! the place where a mistyped address is rejected.
//!
//! ## Problem
//!
//! A `Pubkey` is 32 bytes. Its text form is **base58** with the Bitcoin alphabet:
//!
//! ```text
//! 123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz     (58 symbols, no 0 O I l)
//! ```
//!
//! The bytes are read as one big-endian number, which is written in base 58 using the alphabet
//! (the symbol at index 0 is `1`). Every leading `0x00` byte is written as one leading `1`,
//! because the leading zeros of a number would otherwise be lost. The type, the error and the
//! alphabet are already written:
//!
//! ```text
//! pub struct Pubkey([u8; 32]);            // Pubkey::new(bytes), key.to_bytes()
//! pub enum ParsePubkeyError { InvalidChar(char), WrongLength(usize) }
//! const ALPHABET: &[u8; 58]
//! ```
//!
//! Implement `impl fmt::Display for Pubkey` and `impl FromStr for Pubkey` (with
//! `type Err = ParsePubkeyError`):
//!
//! - `Display` writes the base58 text of the 32 bytes. The text has 32 to 44 characters.
//! - `from_str` decodes base58 text. A character that is not in the alphabet gives
//!   `Err(InvalidChar(c))` for the **first** such character, scanning from the left.
//! - If every character is valid but the decoded number is not exactly 32 bytes (counting the
//!   bytes produced by leading `1`s), the result is `Err(WrongLength(n))`, where `n` is the
//!   decoded length. The empty string decodes to 0 bytes.
//! - An invalid character is reported before a wrong length.
//! - `from_str(&key.to_string())` gives back the same key for every key.
//!
//! ## Examples
//!
//! ```text
//! [0; 32]                               <->  "11111111111111111111111111111111"
//! 32 bytes, all 0xFF                    <->  "JEKNVnkbo3jma5nREBBJCDoXFVeKkD56V3xKrvRmWxFG"
//! bytes 0, 1, 2, ..., 31                <->  "1thX6LZfHDZZKUs92febYZhYRcXddmzfzF2NvTkPNE"
//! "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"  ->  Ok(the SPL Token program id, 06 dd f6 e1 ... a9)
//!
//! "0OIl"                                ->  Err(InvalidChar('0'))
//! "1111111111111111111111111111111"     ->  Err(WrongLength(31))     (31 ones = 31 zero bytes)
//! ```
//!
//! ## Constraints
//!
//! - The input of `from_str` can be any string, including an empty one or one with non-ASCII
//!   characters. It must never panic.
//! - Do not use external crates. Implement the base conversion yourself.
//!
//! ## Hints
//!
//! 1. Count the leading zero bytes first and set them aside. For the rest, keep the number as a
//!    `Vec<u8>` of digits in the target base, least significant digit first. For each input
//!    value, multiply the whole number by the source base and add the value, propagating a
//!    `carry` through the digits.
//! 2. Decoding is the same loop with the roles swapped: base 58 digits in, base 256 digits
//!    (bytes) out. Leading `1`s become zero bytes.
//! 3. `Vec<u8>` converts into `[u8; 32]` with `try_into()`, and the error gives the `Vec` back,
//!    so its length is available for `WrongLength`.
use std::fmt;
use std::str::FromStr;

const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pubkey([u8; 32]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParsePubkeyError {
    InvalidChar(char),
    WrongLength(usize),
}

impl Pubkey {
    pub fn new(bytes: [u8; 32]) -> Self {
        Pubkey(bytes)
    }

    pub fn to_bytes(self) -> [u8; 32] {
        self.0
    }
}
fn convert(input: &[u8], from: u32, to: u32) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    for &value in input {
        let mut carry = value as u32;
        for digit in out.iter_mut() {
            carry += *digit as u32 * from;
            *digit = (carry % to) as u8;
            carry /= to;
        }
        while carry > 0 {
            out.push((carry % to) as u8);
            carry /= to;
        }
    }
    out
}

// 32 byte → chữ
impl fmt::Display for Pubkey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Mỗi byte 0 ở đầu → một chữ '1'
        let zeros = self.0.iter().take_while(|&&b| b == 0).count();
        let mut text = "1".repeat(zeros);

        // Đổi sang hệ 58, tra bảng ra chữ
        for digit in convert(&self.0, 256, 58).iter().rev() {
            text.push(ALPHABET[*digit as usize] as char);
        }
        write!(f, "{text}")
    }
}

impl FromStr for Pubkey {
    type Err = ParsePubkeyError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // 1. Mỗi chữ → vị trí trong bảng
        let mut digits = Vec::new();
        for c in s.chars() {
            match ALPHABET.iter().position(|&a| a as char == c) {
                Some(i) => digits.push(i as u8),
                None => return Err(ParsePubkeyError::InvalidChar(c)),
            }
        }

        // 2. Đổi về byte
        let zeros = digits.iter().take_while(|&&d| d == 0).count();
        let mut bytes = vec![0u8; zeros];
        bytes.extend(convert(&digits, 58, 256).iter().rev());

        // 3. Phải đúng 32 byte
        let len = bytes.len();
        let array: [u8; 32] = bytes
            .try_into()
            .map_err(|_| ParsePubkeyError::WrongLength(len))?;
        Ok(Pubkey(array))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a key from 64 hex digits.
    fn key(hex: &str) -> Pubkey {
        assert_eq!(hex.len(), 64);
        let mut bytes = [0u8; 32];
        for (i, byte) in bytes.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap();
        }
        Pubkey::new(bytes)
    }

    const TOKEN_PROGRAM: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
    const TOKEN_PROGRAM_HEX: &str =
        "06ddf6e1d765a193d9cbe146ceeb79ac1cb485ed5f5b37913a8cf5857eff00a9";
    const WRAPPED_SOL: &str = "So11111111111111111111111111111111111111112";
    const WRAPPED_SOL_HEX: &str =
        "069b8857feab8184fb687f634618c035dac439dc1aeb3b5598a0f00000000001";

    #[test]
    fn all_zero_key_is_32_ones() {
        let zero = Pubkey::new([0; 32]);
        assert_eq!(zero.to_string(), "1".repeat(32));
        assert_eq!("1".repeat(32).parse::<Pubkey>(), Ok(zero));
    }

    #[test]
    fn well_known_program_ids() {
        assert_eq!(key(TOKEN_PROGRAM_HEX).to_string(), TOKEN_PROGRAM);
        assert_eq!(TOKEN_PROGRAM.parse::<Pubkey>(), Ok(key(TOKEN_PROGRAM_HEX)));
        assert_eq!(key(WRAPPED_SOL_HEX).to_string(), WRAPPED_SOL);
        assert_eq!(WRAPPED_SOL.parse::<Pubkey>(), Ok(key(WRAPPED_SOL_HEX)));
    }

    #[test]
    fn a_wallet_address_generated_by_solana_keygen() {
        let hex = "4b59255e6a91db84a85c96001b8914c84e1d13bfaa96bea0805dd8d15cb52540";
        let text = "658RGmn9TQUNErU4W7ctk6LXBuCZAHUiovSEG5pzy6du";
        assert_eq!(format!("{}", key(hex)), text);
        assert_eq!(text.parse::<Pubkey>(), Ok(key(hex)));
    }

    #[test]
    fn display_of_other_byte_patterns() {
        let mut counting = [0u8; 32];
        for (i, byte) in counting.iter_mut().enumerate() {
            *byte = i as u8;
        }
        assert_eq!(
            Pubkey::new(counting).to_string(),
            "1thX6LZfHDZZKUs92febYZhYRcXddmzfzF2NvTkPNE"
        );
        assert_eq!(
            Pubkey::new([0xff; 32]).to_string(),
            "JEKNVnkbo3jma5nREBBJCDoXFVeKkD56V3xKrvRmWxFG"
        );
    }

    #[test]
    fn each_leading_zero_byte_is_one_leading_one() {
        let mut bytes = [0xff; 32];
        bytes[..3].fill(0);
        let text = "111Cd4BX7vopdUjCBe56dfR9Mw86iDpdcAZbJ2yE8jQ";
        assert_eq!(Pubkey::new(bytes).to_string(), text);
        assert_eq!(text.parse::<Pubkey>(), Ok(Pubkey::new(bytes)));

        let mut last_byte_one = [0u8; 32];
        last_byte_one[31] = 1;
        assert_eq!(
            Pubkey::new(last_byte_one).to_string(),
            "11111111111111111111111111111112"
        );
    }

    #[test]
    fn rejects_characters_outside_the_alphabet() {
        for bad in ['0', 'O', 'I', 'l', '+', ' ', '\u{e9}'] {
            let text = format!("{TOKEN_PROGRAM}{bad}");
            assert_eq!(
                text.parse::<Pubkey>(),
                Err(ParsePubkeyError::InvalidChar(bad))
            );
        }
        assert_eq!(
            "0OIl".parse::<Pubkey>(),
            Err(ParsePubkeyError::InvalidChar('0'))
        );
    }

    #[test]
    fn rejects_text_that_does_not_decode_to_32_bytes() {
        let cases = [
            ("", 0),
            ("abc", 3),
            ("1111111111111111111111111111111", 31),
            ("111111111111111111111111111111111", 33),
            ("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz", 33),
        ];
        for (text, decoded_len) in cases {
            assert_eq!(
                text.parse::<Pubkey>(),
                Err(ParsePubkeyError::WrongLength(decoded_len)),
                "text {text:?}"
            );
        }
    }

    #[test]
    fn an_invalid_character_is_reported_before_a_wrong_length() {
        assert_eq!(
            "0".parse::<Pubkey>(),
            Err(ParsePubkeyError::InvalidChar('0'))
        );
        let text = format!("{}l", "1".repeat(40));
        assert_eq!(
            text.parse::<Pubkey>(),
            Err(ParsePubkeyError::InvalidChar('l'))
        );
    }

    #[test]
    fn parse_inverts_display_for_many_keys() {
        // xorshift64: deterministic pseudo-random bytes.
        let mut state: u64 = 0x2545_f491_4f6c_dd1d;
        for i in 0..200usize {
            let mut bytes = [0u8; 32];
            for chunk in bytes.chunks_mut(8) {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                chunk.copy_from_slice(&state.to_le_bytes());
            }
            bytes[..i % 5].fill(0); // some keys start with zero bytes
            let original = Pubkey::new(bytes);
            let text = original.to_string();
            assert!((32..=44).contains(&text.len()), "length of {text}");
            assert_eq!(text.parse::<Pubkey>(), Ok(original), "text {text}");
        }
    }
}
