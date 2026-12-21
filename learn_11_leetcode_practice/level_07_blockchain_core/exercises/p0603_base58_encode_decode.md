# Problem 0603: Base58 and Base58Check

- **Difficulty:** Medium
- **Topics:** big-number base conversion, carry arithmetic, leading-zero rule, checksums, `split_at`, custom error enums
- **Source:** Original · [Solana Docs: Accounts](https://solana.com/docs/core/accounts), [`Vec`](https://doc.rust-lang.org/std/vec/struct.Vec.html)

## Real-world context

**From job descriptions:** a Solana developer role that works with PDAs and the account model
([Solstice Labs: Solana Developer](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

Every account address and program id in Solana logs and explorers is the base58 text of a 32-byte
public key. Bitcoin addresses use the same alphabet plus a 4-byte double SHA-256 checksum
(Base58Check), and wallet backends and indexers decode both strictly.

## Problem

Implement base58 with the Bitcoin alphabet, which is also the one Solana uses, and the
Base58Check variant. The error type and the alphabet are already written:

```text
const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

pub enum Base58Error {
    InvalidChar { index: usize, ch: char },
    TooShort,
    BadChecksum,
}

pub fn encode(bytes: &[u8]) -> String
pub fn decode(s: &str) -> Result<Vec<u8>, Base58Error>
pub fn encode_check(payload: &[u8]) -> String
pub fn decode_check(s: &str) -> Result<Vec<u8>, Base58Error>
```

The alphabet has no `0`, `O`, `I` or `l`, because they look alike. A digit's value is its
position in `ALPHABET` (`1` is 0, `2` is 1, ..., `z` is 57).

- `encode` reads `bytes` as one big-endian unsigned integer and writes it in base 58, most
  significant digit first. **Leading zero bytes are special:** each leading `0x00` byte becomes
  one leading `'1'` (the zero digit), and the remaining bytes are converted as a number. The
  empty slice encodes to the empty string.
- `decode` is the inverse. Each leading `'1'` becomes one `0x00` byte, and the digits after them
  give a number that is written as big-endian bytes **without leading zeros**. The empty string
  decodes to an empty vector. A character that is not in the alphabet gives
  `Err(InvalidChar { index, ch })`, where `index` counts **characters** (not bytes) from 0 and
  `ch` is that character. The first bad character, from the left, wins.
- `encode_check(payload)` appends a 4-byte checksum to `payload` and encodes the result with
  `encode`. The checksum is the first 4 bytes of `sha256(sha256(payload))`. Use the given
  `crate::hash::sha256`.
- `decode_check(s)` decodes `s` (propagating `InvalidChar`), then needs at least 4 bytes, otherwise
  `Err(TooShort)`. It splits off the last 4 bytes as the checksum, recomputes it from the rest
  and returns `Err(BadChecksum)` on a mismatch. On success it returns the payload without the
  checksum.

## Examples

The first four are the classic Bitcoin test vectors; the all-zero key is the Solana System
Program address.

```text
encode(b"Hello World!")        ->  "2NEpo7TZRRrLZSi2U"
encode(&[0x61])                ->  "2g"
encode(&[0x62, 0x62, 0x62])    ->  "a3gV"
encode(&[0x00, 0x00, 0x00, 0x00, 0x28, 0x7f, 0xb4, 0xcd])  ->  "1111233QC4"
encode(&[0u8; 32])             ->  "11111111111111111111111111111111"   (32 ones)
encode(&[0, 0, 1])             ->  "112"

decode("2g")   ->  Ok(vec![0x61])
decode("1")    ->  Ok(vec![0x00])
decode("0abc") ->  Err(InvalidChar { index: 0, ch: '0' })

encode_check(payload)          ->  "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa"
  where payload = 0x00 then 62e907b15cbf27d5425399ebf6f0fb50ebb88f18 (the first Bitcoin address)
```

## Constraints

- Inputs of up to a few hundred bytes; an `O(n^2)` algorithm is expected.
- Never panic on malformed text, including non-ASCII characters.

## Hints

1. Count the leading zero bytes (or leading `'1'` characters) first and set them aside. They
   carry no value in an integer, which is why they need their own rule.
2. Convert in place with a digit vector, least significant digit first. For each input byte,
   multiply the number so far by 256 and add the byte: walk the vector with a `carry`, keep
   `carry % 58` in each slot, and push the leftover carry as new digits.
3. Decoding is the same loop the other way round: multiply a byte vector by 58 and add the
   digit value, with the carry in base 256.

## Starter code

Write your code in [`src/practice/p0603_base58_encode_decode.rs`](../src/practice/p0603_base58_encode_decode.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0603
```

```rust
use crate::hash::sha256;

const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

#[derive(Debug, PartialEq, Eq)]
pub enum Base58Error {
    InvalidChar { index: usize, ch: char },
    TooShort,
    BadChecksum,
}

pub fn encode(bytes: &[u8]) -> String {
    todo!("Write your solution here")
}

pub fn decode(s: &str) -> Result<Vec<u8>, Base58Error> {
    todo!("Write your solution here")
}

pub fn encode_check(payload: &[u8]) -> String {
    todo!("Write your solution here")
}

pub fn decode_check(s: &str) -> Result<Vec<u8>, Base58Error> {
    todo!("Write your solution here")
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    const TOKEN_PROGRAM: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
    const TOKEN_PROGRAM_HEX: &str =
        "06ddf6e1d765a193d9cbe146ceeb79ac1cb485ed5f5b37913a8cf5857eff00a9";
    const GENESIS_PAYLOAD_HEX: &str = "0062e907b15cbf27d5425399ebf6f0fb50ebb88f18";
    const GENESIS_ADDRESS: &str = "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa";

    #[test]
    fn encodes_the_classic_bitcoin_vectors() {
        assert_eq!(encode(b"Hello World!"), "2NEpo7TZRRrLZSi2U");
        assert_eq!(encode(b"a"), "2g");
        assert_eq!(encode(b"bbb"), "a3gV");
        assert_eq!(encode(b"ccc"), "aPEr");
        assert_eq!(
            encode(b"simply a long string"),
            "2cFupjhnEsSn59qHXstmK2ffpLv2"
        );
        assert_eq!(encode(&hex("00000000287fb4cd")), "1111233QC4");
        assert_eq!(encode(&[]), "");
    }

    #[test]
    fn leading_zero_bytes_become_leading_ones() {
        assert_eq!(encode(&[0, 0, 1]), "112");
        assert_eq!(encode(&[0, 1]), "12");
        assert_eq!(encode(&[0, 0, 0, 0]), "1111");
        assert_eq!(decode("112"), Ok(vec![0, 0, 1]));
        assert_eq!(decode("1111"), Ok(vec![0, 0, 0, 0]));
        assert_eq!(decode("1"), Ok(vec![0]));
        assert_eq!(decode(""), Ok(vec![]));
    }

    #[test]
    fn the_all_zero_key_is_the_system_program_address() {
        let system_program = "1".repeat(32);
        assert_eq!(encode(&[0u8; 32]), system_program);
        assert_eq!(decode(&system_program), Ok(vec![0u8; 32]));
    }

    #[test]
    fn decodes_a_real_program_id_to_32_bytes_and_back() {
        let key = decode(TOKEN_PROGRAM).unwrap();
        assert_eq!(key, hex(TOKEN_PROGRAM_HEX));
        assert_eq!(encode(&key), TOKEN_PROGRAM);
    }

    #[test]
    fn extreme_keys_round_trip() {
        let max = [0xffu8; 32];
        assert_eq!(encode(&max), "JEKNVnkbo3jma5nREBBJCDoXFVeKkD56V3xKrvRmWxFG");
        assert_eq!(
            decode("JEKNVnkbo3jma5nREBBJCDoXFVeKkD56V3xKrvRmWxFG"),
            Ok(max.to_vec())
        );
        let mut one = [0u8; 32];
        one[0] = 1;
        assert_eq!(encode(&one), "4uQeVj5tqViQh7yWWGStvkEG1Zmhx6uasJtWCJziofM");
        assert_eq!(decode(&encode(&one)), Ok(one.to_vec()));
    }

    #[test]
    fn rejects_characters_outside_the_alphabet() {
        assert_eq!(
            decode("0abc"),
            Err(Base58Error::InvalidChar { index: 0, ch: '0' })
        );
        assert_eq!(
            decode("abcO"),
            Err(Base58Error::InvalidChar { index: 3, ch: 'O' })
        );
        assert_eq!(
            decode("11Il"),
            Err(Base58Error::InvalidChar { index: 2, ch: 'I' })
        );
        assert_eq!(
            decode("2g\u{e9}x"),
            Err(Base58Error::InvalidChar {
                index: 2,
                ch: '\u{e9}'
            })
        );
    }

    #[test]
    fn check_encoding_reproduces_the_first_bitcoin_address() {
        let payload = hex(GENESIS_PAYLOAD_HEX);
        assert_eq!(encode_check(&payload), GENESIS_ADDRESS);
        assert_eq!(decode_check(GENESIS_ADDRESS), Ok(payload));
    }

    #[test]
    fn check_encoding_of_edge_payloads() {
        assert_eq!(encode_check(&[]), "3QJmnh");
        assert_eq!(decode_check("3QJmnh"), Ok(vec![]));
        // 21 zero bytes (version 0 and a zero hash) is the well-known Bitcoin burn address.
        assert_eq!(encode_check(&[0u8; 21]), "1111111111111111111114oLvT2");
        assert_eq!(
            decode_check("1111111111111111111114oLvT2"),
            Ok(vec![0u8; 21])
        );
    }

    #[test]
    fn decode_check_rejects_short_and_corrupted_input() {
        assert_eq!(decode_check(""), Err(Base58Error::TooShort));
        assert_eq!(decode_check("2g"), Err(Base58Error::TooShort));
        // Last character changed: still valid base58, but the checksum no longer matches.
        assert_eq!(
            decode_check("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNb"),
            Err(Base58Error::BadChecksum)
        );
        // Plain base58 of a key has no checksum, so the check variant rejects it.
        assert_eq!(decode_check(TOKEN_PROGRAM), Err(Base58Error::BadChecksum));
        assert_eq!(
            decode_check("0A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa"),
            Err(Base58Error::InvalidChar { index: 0, ch: '0' })
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** treat the text or bytes as a big number stored in a vector of small digits. Encoding
repeatedly does `number = number * 256 + byte` with the digits in base 58; decoding does
`number = number * 58 + digit` with the digits in base 256. Leading zeros are counted
separately and put back at the front. The check variant adds or verifies four bytes of a
double SHA-256.

**Complexity:** `O(n^2)` time, `O(n)` space (each input symbol walks the digits produced so far).

**Rust concepts:**
- A `u32` carry is enough: a base-58 digit (at most 57) times 256, plus a carry of at most a few
  hundred, stays far below `u32::MAX`, so no overflow is possible.
- `Iterator::position` gives the digit value of a character, and `ok_or` turns the `None`
  into the typed error with the character index from `chars().enumerate()`.
- [`slice::split_at`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_at)
  after a `checked_sub` splits payload and checksum without any index that could panic.

```rust
use crate::hash::sha256;

const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

#[derive(Debug, PartialEq, Eq)]
pub enum Base58Error {
    InvalidChar { index: usize, ch: char },
    TooShort,
    BadChecksum,
}

pub fn encode(bytes: &[u8]) -> String {
    let zeros = bytes.iter().take_while(|&&b| b == 0).count();
    // Base-58 digits of the number, least significant first.
    let mut digits: Vec<u8> = Vec::new();
    for &byte in &bytes[zeros..] {
        let mut carry = u32::from(byte);
        for digit in digits.iter_mut() {
            carry += u32::from(*digit) << 8;
            *digit = (carry % 58) as u8;
            carry /= 58;
        }
        while carry > 0 {
            digits.push((carry % 58) as u8);
            carry /= 58;
        }
    }
    let mut out = String::with_capacity(zeros + digits.len());
    out.extend(std::iter::repeat_n('1', zeros));
    out.extend(
        digits
            .iter()
            .rev()
            .map(|&d| char::from(ALPHABET[usize::from(d)])),
    );
    out
}

pub fn decode(s: &str) -> Result<Vec<u8>, Base58Error> {
    let zeros = s.chars().take_while(|&c| c == '1').count();
    // Bytes of the number, least significant first.
    let mut bytes: Vec<u8> = Vec::new();
    for (index, ch) in s.chars().enumerate().skip(zeros) {
        let value = ALPHABET
            .iter()
            .position(|&a| char::from(a) == ch)
            .ok_or(Base58Error::InvalidChar { index, ch })?;
        let mut carry = value as u32;
        for byte in bytes.iter_mut() {
            carry += u32::from(*byte) * 58;
            *byte = (carry & 0xff) as u8;
            carry >>= 8;
        }
        while carry > 0 {
            bytes.push((carry & 0xff) as u8);
            carry >>= 8;
        }
    }
    let mut out = vec![0u8; zeros];
    out.extend(bytes.iter().rev());
    Ok(out)
}

fn checksum(payload: &[u8]) -> [u8; 4] {
    let [a, b, c, d, ..] = sha256(&sha256(payload));
    [a, b, c, d]
}

pub fn encode_check(payload: &[u8]) -> String {
    let mut data = payload.to_vec();
    data.extend_from_slice(&checksum(payload));
    encode(&data)
}

pub fn decode_check(s: &str) -> Result<Vec<u8>, Base58Error> {
    let data = decode(s)?;
    let split = data.len().checked_sub(4).ok_or(Base58Error::TooShort)?;
    let (payload, check) = data.split_at(split);
    if check != checksum(payload) {
        return Err(Base58Error::BadChecksum);
    }
    Ok(payload.to_vec())
}
```

Full tested solution: [`src/solutions/p0603_base58_encode_decode.rs`](../src/solutions/p0603_base58_encode_decode.rs)

</details>
