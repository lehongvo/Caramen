# Problem 0616: HMAC-SHA256

- **Difficulty:** Medium
- **Topics:** HMAC construction, block size and key padding, XOR of byte slices, constant-time comparison, building on a hash function
- **Source:** Original · [RFC 2104, HMAC](https://www.rfc-editor.org/rfc/rfc2104), [RFC 4231, HMAC-SHA test vectors](https://www.rfc-editor.org/rfc/rfc4231)

## Real-world context

**From job descriptions:** an exchange trading-engine role that lists cryptography among its core
skills ([OKX: Rust Developer, Exchange OS Trading Engine](https://freehire.me/jobs/rust-developer-exchange-os-trading-engine-okx-a6tbmrqi)).

Exchange APIs authenticate a request with an HMAC-SHA256 tag over its timestamp, method, path and
body, computed under the account's secret key. The gateway recomputes the tag and compares it, and
both halves, computing and comparing safely, are in this problem.

## Problem

Implement HMAC with SHA-256 (RFC 2104) on top of the given `crate::hash::sha256`, and a safe tag
check:

```text
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32]
pub fn verify_hmac_sha256(key: &[u8], message: &[u8], tag: &[u8]) -> bool
```

SHA-256 works on blocks of 64 bytes, so the block size `B` is 64.

1. Build the block-sized key `K'`: if `key` is longer than 64 bytes, use `sha256(key)` (32
   bytes) instead of `key`. Then pad with zero bytes on the right to 64 bytes.
2. `ipad` is 64 bytes of `0x36` and `opad` is 64 bytes of `0x5c`.
3. `hmac_sha256(key, message) = sha256( (K' xor opad) || sha256( (K' xor ipad) || message ) )`,
   where `||` is concatenation and `xor` works byte by byte.

`verify_hmac_sha256` returns `true` exactly when `tag` is 32 bytes long and equals
`hmac_sha256(key, message)`. It must look at **all** 32 bytes whenever the length is right, so
the time it takes does not reveal how many leading bytes were correct: combine the byte-wise
differences with `xor` and `or`, and test the result against zero once at the end. Do not
compare the slices with `==` and do not return at the first different byte.

## Examples

The vectors come from RFC 4231.

```text
key = 0x0b repeated 20 times, message = "Hi There"
  -> b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7

key = "Jefe", message = "what do ya want for nothing?"
  -> 5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843

key = 0xaa repeated 131 times (longer than the block, so it is hashed first),
message = "Test Using Larger Than Block-Size Key - Hash Key First"
  -> 60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54
```

## Constraints

- `key` and `message` can be empty and can be any length.
- `tag` can be any length, including empty. A wrong length is just `false`.

## Hints

1. Make the 64-byte key first (`[0u8; 64]`, then `copy_from_slice` the key or its hash into the
   start). Everything else is two `sha256` calls on a `Vec<u8>` you fill with `extend`.
2. `Iterator::zip` and `fold` give a comparison with no early exit:
   `a.iter().zip(b).fold(0, |acc, (x, y)| acc | (x ^ y)) == 0`.
3. Test your function on the RFC vectors before you trust it. The long-key case catches a missing
   "hash the key first" branch.

## Starter code

Write your code in [`src/practice/p0616_hmac_sha256.rs`](../src/practice/p0616_hmac_sha256.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0616
```

```rust
use crate::hash::sha256;

const BLOCK_SIZE: usize = 64;

pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    todo!("Write your solution here")
}

pub fn verify_hmac_sha256(key: &[u8], message: &[u8], tag: &[u8]) -> bool {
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

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn rfc_4231_vectors() {
        let long_text = b"This is a test using a larger than block-size key and a larger than block-size data. The key needs to be hashed before being used by the HMAC algorithm.";
        let counting_key: Vec<u8> = (1..=25).collect();
        let cases: [(&[u8], &[u8], &str); 6] = [
            (
                &[0x0b; 20],
                b"Hi There",
                "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7",
            ),
            (
                b"Jefe",
                b"what do ya want for nothing?",
                "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843",
            ),
            (
                &[0xaa; 20],
                &[0xdd; 50],
                "773ea91e36800e46854db8ebd09181a72959098b3ef8c122d9635514ced565fe",
            ),
            (
                &counting_key,
                &[0xcd; 50],
                "82558a389a443c0ea4cc819899f2083a85f0faa3e578f8077a2e3ff46729665b",
            ),
            (
                &[0xaa; 131],
                b"Test Using Larger Than Block-Size Key - Hash Key First",
                "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54",
            ),
            (
                &[0xaa; 131],
                long_text,
                "9b09ffa71b942fcb27635fbcd5b0e944bfdc63644f0713938a7f51535c3a35e2",
            ),
        ];
        for (i, (key, message, expected)) in cases.iter().enumerate() {
            assert_eq!(hex(&hmac_sha256(key, message)), *expected, "vector {i}");
        }
    }

    #[test]
    fn empty_key_and_empty_message() {
        assert_eq!(
            hex(&hmac_sha256(b"", b"")),
            "b613679a0814d9ec772f95d778c35fc5ff1697c493715653c6c712144292c5ad"
        );
    }

    #[test]
    fn keys_around_the_block_size() {
        // Python's hmac module produced these for key = b"k" * n and message = b"msg".
        let expected = [
            (
                63,
                "ac14c28089a16fbb10c53caf1ec03ddf477041407b5eacc3f0478749c34e3dff",
            ),
            (
                64,
                "d62ad25bb128e96ab6ef43464aaf2bb91b5b85f013381e9ba6be747e8d0911b2",
            ),
            (
                65,
                "c65585780e821bd312cfaa440c33cb28d6af6b323d4977ae83934834ce589e38",
            ),
        ];
        for (len, hex_tag) in expected {
            let key = vec![b'k'; len];
            assert_eq!(hex(&hmac_sha256(&key, b"msg")), hex_tag, "key length {len}");
        }
    }

    #[test]
    fn a_long_key_acts_as_its_own_hash() {
        let long_key = vec![b'k'; 65];
        let hashed = sha256(&long_key);
        assert_eq!(hmac_sha256(&long_key, b"msg"), hmac_sha256(&hashed, b"msg"));
        assert_eq!(
            hex(&hashed),
            "f39cdc2584758c99cf81c1f41d2572f54e17066afffc9d187aeafe5f7cbe2122"
        );
    }

    #[test]
    fn exchange_style_request_signature() {
        let prehash = b"1700000000GET/api/v5/account/balance";
        let tag = hmac_sha256(b"secret-key", prehash);
        assert_eq!(
            hex(&tag),
            "e9718e6c371fb8dbf3fdd9d80b752ef43e5947bfc292add78ba863bd47f830aa"
        );
        assert!(verify_hmac_sha256(b"secret-key", prehash, &tag));
    }

    #[test]
    fn verify_rejects_a_change_in_any_byte_of_the_tag() {
        let tag = hmac_sha256(b"key", b"payload");
        assert!(verify_hmac_sha256(b"key", b"payload", &tag));
        for i in 0..tag.len() {
            let mut forged = tag;
            forged[i] ^= 0x01;
            assert!(!verify_hmac_sha256(b"key", b"payload", &forged), "byte {i}");
        }
    }

    #[test]
    fn verify_rejects_wrong_lengths_keys_and_messages() {
        let tag = hmac_sha256(b"key", b"payload");
        assert!(!verify_hmac_sha256(b"key", b"payload", &[]));
        assert!(!verify_hmac_sha256(b"key", b"payload", &tag[..31]));
        let mut longer = tag.to_vec();
        longer.push(0);
        assert!(!verify_hmac_sha256(b"key", b"payload", &longer));
        assert!(!verify_hmac_sha256(b"other", b"payload", &tag));
        assert!(!verify_hmac_sha256(b"key", b"payload!", &tag));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** HMAC hashes twice with two different keys derived from the secret, which closes the
length-extension attack that `sha256(key || message)` has. `verify` recomputes the tag and
compares all bytes in a way that does not stop early.

**Rust concepts:**
- A fixed-size `[u8; 64]` buffer with `copy_from_slice` pads the key with zeros without a loop.
- `Iterator::zip` + `fold` express "xor every pair and or the results together" in one pass; the
  loop never exits early, whatever the data is.
- `sha256(key)` is a `[u8; 32]`; borrowing it as `&[u8]` lets one code path handle both the
  original and the hashed key.
- Tag comparison with `==` on slices can return at the first different byte. Timing differences
  of that kind have been used to forge tags byte by byte, so use a constant-time comparison for
  secrets (the `subtle` crate in production code).

```rust
use crate::hash::sha256;

const BLOCK_SIZE: usize = 64;

pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let hashed_key;
    let key = if key.len() > BLOCK_SIZE {
        hashed_key = sha256(key);
        &hashed_key[..]
    } else {
        key
    };
    let mut block_key = [0u8; BLOCK_SIZE];
    block_key[..key.len()].copy_from_slice(key);

    let mut inner = block_key.iter().map(|b| b ^ 0x36).collect::<Vec<u8>>();
    inner.extend_from_slice(message);
    let inner_hash = sha256(&inner);

    let mut outer = block_key.iter().map(|b| b ^ 0x5c).collect::<Vec<u8>>();
    outer.extend_from_slice(&inner_hash);
    sha256(&outer)
}

pub fn verify_hmac_sha256(key: &[u8], message: &[u8], tag: &[u8]) -> bool {
    let expected = hmac_sha256(key, message);
    if tag.len() != expected.len() {
        return false;
    }
    expected
        .iter()
        .zip(tag)
        .fold(0u8, |diff, (x, y)| diff | (x ^ y))
        == 0
}
```

Full tested solution: [`src/solutions/p0616_hmac_sha256.rs`](../src/solutions/p0616_hmac_sha256.rs)

</details>
