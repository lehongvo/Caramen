# Problem 0613: SHA-256 from Scratch

- **Difficulty:** Hard
- **Topics:** FIPS 180-4, padding, message schedule, compression function, `rotate_right`, wrapping arithmetic, big-endian words
- **Source:** Original · [FIPS 180-4, Secure Hash Standard](https://csrc.nist.gov/pubs/fips/180-4/upd1/final), [`u32::rotate_right`](https://doc.rust-lang.org/std/primitive.u32.html#method.rotate_right)

## Real-world context

**From job descriptions:** an exchange engine role that lists cryptography next to consensus and
P2P networking ([OKX: Rust Developer, Exchange OS Trading Engine](https://freehire.me/jobs/rust-developer-exchange-os-trading-engine-okx-a6tbmrqi)).

Block hashes, Merkle roots and Solana's proof of history are all built on SHA-256. Production code
calls an audited crate; writing the function once, with the padding rules and the 64 rounds, is
how you learn to read and review code that depends on it.

## Problem

Implement SHA-256 as specified in FIPS 180-4, without any crate and without `crate::hash`:

```text
pub fn sha256(data: &[u8]) -> [u8; 32]
```

The 64 round constants `K` and the 8 initial hash words `H0` are given below (FIPS 180-4
sections 4.2.2 and 5.3.3). All `+` below are wrapping additions modulo 2^32 on `u32`.
`ROTR(x, n)` is `x.rotate_right(n)` and `SHR(x, n)` is `x >> n`.

**1. Padding.** Append the byte `0x80`, then zero bytes until the length is 56 modulo 64, then
the length of the original message **in bits** as 8 bytes big-endian. The padded message is a
multiple of 64 bytes.

**2. For each 64-byte block**, starting from `state = H0` for the first block and from the
previous block's result afterwards:

```text
w[0..16]  = the block as 16 big-endian u32 words
w[t]      = s1(w[t-2]) + w[t-7] + s0(w[t-15]) + w[t-16]      for t in 16..64
  s0(x) = ROTR(x, 7)  ^ ROTR(x, 18) ^ SHR(x, 3)
  s1(x) = ROTR(x, 17) ^ ROTR(x, 19) ^ SHR(x, 10)

(a, b, c, d, e, f, g, h) = state
for t in 0..64:
  T1 = h + S1(e) + Ch(e, f, g) + K[t] + w[t]
  T2 = S0(a) + Maj(a, b, c)
  (h, g, f, e, d, c, b, a) = (g, f, e, d + T1, c, b, a, T1 + T2)
  S0(x) = ROTR(x, 2) ^ ROTR(x, 13) ^ ROTR(x, 22)
  S1(x) = ROTR(x, 6) ^ ROTR(x, 11) ^ ROTR(x, 25)
  Ch(x, y, z)  = (x & y) ^ (!x & z)
  Maj(x, y, z) = (x & y) ^ (x & z) ^ (y & z)
state[i] = state[i] + (a, b, c, d, e, f, g, h)[i]            for i in 0..8
```

**3. Digest.** The 8 final state words, each as 4 bytes big-endian, in order: 32 bytes.

## Examples

The first three are the examples of FIPS 180-4 and NIST's SHA-256 example document.

```text
""     -> e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
"abc"  -> ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
       -> 248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1
one million times "a"
       -> cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0
```

## Constraints

- `data` can be empty and can be any length; the length in bits fits in a `u64`.
- Every message length from 0 to 128 is a boundary worth testing: lengths 55, 56, 63, 64 and 65
  decide whether the padding needs one block or two.

## Hints

1. Build the padded message in a `Vec<u8>` first: `push(0x80)`, `push(0)` in a loop while
   `len() % 64 != 56`, then `extend_from_slice(&bit_len.to_be_bytes())`.
2. Write one function that takes `&mut [u32; 8]` and one 64-byte block and runs step 2 (the
   schedule and the 64 rounds). `"abc"` fits in a single block, so it tests that function alone.
3. Use `wrapping_add` for every `+`: a debug build panics on plain `+` overflow, and the
   algorithm needs the wrapped result.

## Starter code

Write your code in [`src/practice/p0613_sha256_from_scratch.rs`](../src/practice/p0613_sha256_from_scratch.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0613
```

```rust
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

const H0: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

pub fn sha256(data: &[u8]) -> [u8; 32] {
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

    fn hex_digest(data: &[u8]) -> String {
        sha256(data).iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn empty_message() {
        assert_eq!(
            hex_digest(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn fips_abc_one_block() {
        assert_eq!(
            hex_digest(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn fips_448_bit_message_needs_two_blocks() {
        let message = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        assert_eq!(message.len() * 8, 448);
        assert_eq!(
            hex_digest(message),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn fips_one_million_a() {
        let message = vec![b'a'; 1_000_000];
        assert_eq!(
            hex_digest(&message),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn padding_boundaries() {
        // (length, SHA-256 of that many 'a' bytes), computed with Python's hashlib.
        let cases = [
            (
                1,
                "ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb",
            ),
            (
                55,
                "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318",
            ),
            (
                56,
                "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a",
            ),
            (
                57,
                "f13b2d724659eb3bf47f2dd6af1accc87b81f09f59f2b75e5c0bed6589dfe8c6",
            ),
            (
                63,
                "7d3e74a05d7db15bce4ad9ec0658ea98e3f06eeecf16b4c6fff2da457ddc2f34",
            ),
            (
                64,
                "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb",
            ),
            (
                65,
                "635361c48bb9eab14198e76ea8ab7f1a41685d6ad62aa9146d301d4f17eb0ae0",
            ),
            (
                119,
                "31eba51c313a5c08226adf18d4a359cfdfd8d2e816b13f4af952f7ea6584dcfb",
            ),
            (
                120,
                "2f3d335432c70b580af0e8e1b3674a7c020d683aa5f73aaaedfdc55af904c21c",
            ),
            (
                128,
                "6836cf13bac400e9105071cd6af47084dfacad4e5e302c94bfed24e013afb73e",
            ),
        ];
        for (len, expected) in cases {
            assert_eq!(hex_digest(&vec![b'a'; len]), expected, "length {len}");
        }
    }

    #[test]
    fn many_blocks_of_non_constant_data() {
        let data: Vec<u8> = (0..1000).map(|i| (i % 251) as u8).collect();
        assert_eq!(
            hex_digest(&data),
            "4e4c294b331f7a2099a379bec34b9f9fc03dc46ab465d998f4d683da53487e6d"
        );
    }

    #[test]
    fn one_changed_byte_changes_the_digest() {
        assert_eq!(
            hex_digest(b"The quick brown fox jumps over the lazy dog"),
            "d7a8fbb307d7809469ca9abcb0082e4f8d5651e46d3cdb762d02d0bf37c9e592"
        );
        assert_eq!(
            hex_digest(b"The quick brown fox jumps over the lazy dog."),
            "ef537f25c895bfa782526529a9b63d97aa631564d5d789c2b765448c8635fb6c"
        );
    }

    #[test]
    fn zero_bytes_are_not_the_same_as_padding() {
        assert_ne!(sha256(b"a"), sha256(b"a\0"));
        assert_ne!(sha256(b""), sha256(b"\0"));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** pad the message, then feed every 64-byte block through the compression function, which
expands the block into a 64-word schedule and mixes it into the eight state words in 64 rounds.

**Rust concepts:**
- [`u32::rotate_right`](https://doc.rust-lang.org/std/primitive.u32.html#method.rotate_right)
  is the `ROTR` of the standard, and `>>` on an unsigned type is the logical shift `SHR`.
- [`u32::wrapping_add`](https://doc.rust-lang.org/std/primitive.u32.html#method.wrapping_add)
  gives addition modulo 2^32; plain `+` would panic on overflow in debug builds.
- [`u32::from_be_bytes`](https://doc.rust-lang.org/std/primitive.u32.html#method.from_be_bytes)
  and `to_be_bytes` convert between bytes and words in the big-endian order SHA-256 uses.
- [`slice::as_chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.as_chunks)
  splits the padded message into `[u8; 64]` blocks with no length checks left to do.
- The padding includes the message length, so `"a"` and `"a\0"` hash differently even though
  zero bytes are used as filler.

```rust
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

const H0: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut w = [0u32; 64];
    for (word, bytes) in w.iter_mut().zip(block.as_chunks::<4>().0) {
        *word = u32::from_be_bytes(*bytes);
    }
    for t in 16..64 {
        let s0 = w[t - 15].rotate_right(7) ^ w[t - 15].rotate_right(18) ^ (w[t - 15] >> 3);
        let s1 = w[t - 2].rotate_right(17) ^ w[t - 2].rotate_right(19) ^ (w[t - 2] >> 10);
        w[t] = s1
            .wrapping_add(w[t - 7])
            .wrapping_add(s0)
            .wrapping_add(w[t - 16]);
    }

    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for t in 0..64 {
        let big_s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ (!e & g);
        let t1 = h
            .wrapping_add(big_s1)
            .wrapping_add(ch)
            .wrapping_add(K[t])
            .wrapping_add(w[t]);
        let big_s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let t2 = big_s0.wrapping_add(maj);
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(t1);
        d = c;
        c = b;
        b = a;
        a = t1.wrapping_add(t2);
    }
    for (word, added) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *word = word.wrapping_add(added);
    }
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&(data.len() as u64).wrapping_mul(8).to_be_bytes());

    let mut state = H0;
    for block in message.as_chunks::<64>().0 {
        compress(&mut state, block);
    }

    let mut digest = [0u8; 32];
    for (bytes, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(state) {
        *bytes = word.to_be_bytes();
    }
    digest
}
```

Full tested solution: [`src/solutions/p0613_sha256_from_scratch.rs`](../src/solutions/p0613_sha256_from_scratch.rs)

</details>
