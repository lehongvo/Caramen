# Problem 0701: Keccak-256 from Scratch

- **Difficulty:** Medium
- **Topics:** sponge construction, Keccak-f[1600], `u64::rotate_left`, little-endian lanes, padding
- **Source:** Original · [NIST FIPS 202](https://csrc.nist.gov/pubs/fips/202/final), [`u64::rotate_left`](https://doc.rust-lang.org/std/primitive.u64.html#method.rotate_left)

## Real-world context

**From job descriptions:** a core protocol and payments role that lists signatures among its topics ([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

Every signature check on Ethereum starts from a Keccak-256 digest, and the same function derives
addresses, function selectors and storage slots. Interviewers like to ask why Ethereum's
`keccak256` is not the NIST SHA3-256: the answer is one padding byte, which you write below.

## Problem

Implement Keccak-256 as Ethereum uses it, in two functions:

```text
pub fn keccak_f1600(state: &mut [u64; 25])
pub fn keccak256(data: &[u8]) -> [u8; 32]
```

The constants `RATE`, `ROUND_CONSTANTS` and `ROTATIONS` are given. Do not call `crate::hash`:
it holds a finished copy for later problems.

**The state** is 25 lanes of 64 bits. Lane `(x, y)` with `x, y` in `0..5` is stored at index
`x + 5 * y`. `rotl` means `u64::rotate_left`.

**`keccak_f1600`** runs 24 rounds, one per entry of `ROUND_CONSTANTS`, in order. A round is
four steps applied one after the other (all indices of `x` are taken modulo 5):

1. theta: for every `x`, `C[x] = A[x,0] ^ A[x,1] ^ A[x,2] ^ A[x,3] ^ A[x,4]` and
   `D[x] = C[x-1] ^ rotl(C[x+1], 1)`. Then `A[x,y] ^= D[x]` for every lane.
2. rho and pi: fill a fresh array `B` with `B[y, 2x+3y] = rotl(A[x,y], ROTATIONS[x + 5y])`
   for all 25 lanes `(x, y)`. The second index `2x+3y` is taken modulo 5.
3. chi: `A[x,y] = B[x,y] ^ (!B[x+1,y] & B[x+2,y])`.
4. iota: `A[0,0] ^= round_constant`.

**`keccak256`** is a sponge with a rate of 136 bytes:

- Pad the message: append the byte `0x01`, then `0x00` bytes until the length is a multiple of
  136, then OR the very last byte with `0x80`. At least one byte is always appended, so a
  message whose length is already a multiple of 136 gets a whole extra block. (NIST SHA3-256
  appends `0x06` instead of `0x01`; that is the only difference.)
- For every 136-byte block: XOR it into lanes `0..17`, where lane `i` takes bytes
  `8i..8i+8` as a **little-endian** `u64`, then call `keccak_f1600`.
- The digest is the first 32 bytes of the state: lanes `0..4`, each written little-endian.

## Examples

```text
keccak256(b"")    = c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470
keccak256(b"abc") = 4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45
keccak256(b"transfer(address,uint256)") starts with a9059cbb (the ERC-20 transfer selector)

keccak_f1600 on an all-zero state: lane 0 = 0xf1258f7940e1dde7, lane 1 = 0x84d5ccf933c0478a
```

## Constraints

- `data` can have any length, including 0 and exact multiples of 136.
- No panics, no `unsafe`, no crates.

## Hints

1. Rho and pi read every lane of `A` after theta, so write them into a second array instead of
   updating `A` in place.
2. `data.as_chunks::<RATE>()` returns the full blocks and the remainder. Copy the remainder into
   a zeroed `[u8; RATE]` block, then XOR `0x01` after the last message byte and `0x80` into the
   last byte of the block. If the remainder is 135 bytes long, only one free byte is left, so both land in the same byte (`0x81`).
3. `u64::from_le_bytes` reads a lane and `u64::to_le_bytes` writes one.

## Starter code

Write your code in [`src/practice/p0701_keccak256_from_scratch.rs`](../src/practice/p0701_keccak256_from_scratch.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0701
```

```rust
/// Bytes absorbed per block: (1600 - 2 * 256) / 8.
pub const RATE: usize = 136;

#[rustfmt::skip]
pub const ROUND_CONSTANTS: [u64; 24] = [
    0x0000000000000001, 0x0000000000008082, 0x800000000000808a, 0x8000000080008000,
    0x000000000000808b, 0x0000000080000001, 0x8000000080008081, 0x8000000000008009,
    0x000000000000008a, 0x0000000000000088, 0x0000000080008009, 0x000000008000000a,
    0x000000008000808b, 0x800000000000008b, 0x8000000000008089, 0x8000000000008003,
    0x8000000000008002, 0x8000000000000080, 0x000000000000800a, 0x800000008000000a,
    0x8000000080008081, 0x8000000000008080, 0x0000000080000001, 0x8000000080008008,
];

/// Rotation offsets for rho, indexed like the state: `ROTATIONS[x + 5 * y]`.
#[rustfmt::skip]
pub const ROTATIONS: [u32; 25] = [
     0,  1, 62, 28, 27,
    36, 44,  6, 55, 20,
     3, 10, 43, 25, 39,
    41, 45, 15, 21,  8,
    18,  2, 61, 56, 14,
];

pub fn keccak_f1600(state: &mut [u64; 25]) {
    todo!("Write your solution here")
}

pub fn keccak256(data: &[u8]) -> [u8; 32] {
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
    fn empty_input_gives_the_ethereum_empty_hash() {
        assert_eq!(
            hex(&keccak256(b"")),
            "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
        );
    }

    #[test]
    fn short_messages() {
        assert_eq!(
            hex(&keccak256(b"abc")),
            "4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45"
        );
        assert_eq!(
            hex(&keccak256(b"a")),
            "3ac225168df54212a25c1c01fd35bebfea408fdac2e31ddd6f80a4bbf9a5f1cb"
        );
        assert_eq!(
            hex(&keccak256(b"The quick brown fox jumps over the lazy dog")),
            "4d741b6f1eb29cb2a9b9911c82f56fa8d73b04959d3d9d222895df6c0b28aa15"
        );
    }

    #[test]
    fn erc20_transfer_signature() {
        let digest = keccak256(b"transfer(address,uint256)");
        assert_eq!(hex(&digest[..4]), "a9059cbb");
        assert_eq!(
            hex(&digest),
            "a9059cbb2ab09eb219583f4a59a5d0623ade346d962bcd4e46b11da047c9049b"
        );
    }

    #[test]
    fn thirty_two_zero_bytes() {
        // The "zero hash" used for empty Merkle leaves.
        assert_eq!(
            hex(&keccak256(&[0u8; 32])),
            "290decd9548b62a8d60345a988386fc84ba6bc95484008f6362f93160ef3e563"
        );
    }

    #[test]
    fn padding_boundaries_around_one_block() {
        // 135 bytes: 0x01 and 0x80 share the last byte (0x81). 136 bytes: a whole padding block.
        assert_eq!(
            hex(&keccak256(&[b'a'; 135])),
            "34367dc248bbd832f4e3e69dfaac2f92638bd0bbd18f2912ba4ef454919cf446"
        );
        assert_eq!(
            hex(&keccak256(&[b'a'; 136])),
            "a6c4d403279fe3e0af03729caada8374b5ca54d8065329a3ebcaeb4b60aa386e"
        );
        assert_eq!(
            hex(&keccak256(&[b'a'; 137])),
            "d869f639c7046b4929fc92a4d988a8b22c55fbadb802c0c66ebcd484f1915f39"
        );
    }

    #[test]
    fn padding_boundaries_around_two_blocks() {
        assert_eq!(
            hex(&keccak256(&[b'a'; 271])),
            "132f47effd6c8b1b299efa53fe68aece77ec8ae4eb2e294f668eec94f76001e1"
        );
        assert_eq!(
            hex(&keccak256(&[b'a'; 272])),
            "cf7fcd4f705ee749930d19ca84561a9bf62516bd90a471545fa2f49fdc7e63c8"
        );
        assert_eq!(
            hex(&keccak256(&[b'a'; 273])),
            "5a7b8187d2778e614097fac3097573de1fee4d972304d3360796a857029bb176"
        );
    }

    #[test]
    fn non_ascii_bytes_over_several_blocks() {
        let ramp: Vec<u8> = (0..300).map(|i| (i % 256) as u8).collect();
        assert_eq!(
            hex(&keccak256(&ramp)),
            "a679e749a6af300c36e7ff2255d220864eab27b382f9cfdc5aa4d13563ba36ff"
        );
        assert_eq!(
            hex(&keccak256(&[0xff; 200])),
            "3e04329b5f5c0f493dd965957722717ef46ed487733d5f9da932de72d9ac4a51"
        );
    }

    #[test]
    fn is_not_nist_sha3_256() {
        // SHA3-256("") is a7ffc6f8bf1ed76651c14756a061d662f580ff4de43b49fa82d80a4b80f8434a
        assert_ne!(
            hex(&keccak256(b"")),
            "a7ffc6f8bf1ed76651c14756a061d662f580ff4de43b49fa82d80a4b80f8434a"
        );
    }

    #[test]
    fn permutation_of_the_zero_state() {
        let mut state = [0u64; 25];
        keccak_f1600(&mut state);
        assert_eq!(state[0], 0xf1258f7940e1dde7);
        assert_eq!(state[1], 0x84d5ccf933c0478a);
        assert_eq!(state[2], 0xd598261ea65aa9ee);
        assert_eq!(state[3], 0xbd1547306f80494d);
        assert_eq!(state[24], 0xeaf1ff7b5ceca249);
        keccak_f1600(&mut state);
        assert_eq!(state[0], 0x2d5c954df96ecb3c);
        assert_eq!(state[1], 0x6a332cd07057b56d);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the permutation is 24 rounds of theta, rho, pi, chi and iota on 25 `u64` lanes. The
sponge XORs each padded 136-byte block into the first 17 lanes and permutes after every block.

**Complexity:** `O(n)` time for `n` input bytes (one permutation per 136 bytes), `O(1)` space.

**Rust concepts:**
- `u64::rotate_left` is the 64-bit rotation Keccak needs and cannot lose bits.
- `slice::as_chunks::<N>()` splits a slice into `&[[u8; N]]` plus a remainder without any
  bounds arithmetic, and `u64::from_le_bytes` takes the resulting `[u8; 8]` chunks directly.
- `std::array::from_fn` builds the five column parities.

```rust
/// Bytes absorbed per block: (1600 - 2 * 256) / 8.
pub const RATE: usize = 136;

#[rustfmt::skip]
pub const ROUND_CONSTANTS: [u64; 24] = [
    0x0000000000000001, 0x0000000000008082, 0x800000000000808a, 0x8000000080008000,
    0x000000000000808b, 0x0000000080000001, 0x8000000080008081, 0x8000000000008009,
    0x000000000000008a, 0x0000000000000088, 0x0000000080008009, 0x000000008000000a,
    0x000000008000808b, 0x800000000000008b, 0x8000000000008089, 0x8000000000008003,
    0x8000000000008002, 0x8000000000000080, 0x000000000000800a, 0x800000008000000a,
    0x8000000080008081, 0x8000000000008080, 0x0000000080000001, 0x8000000080008008,
];

/// Rotation offsets for rho, indexed like the state: `ROTATIONS[x + 5 * y]`.
#[rustfmt::skip]
pub const ROTATIONS: [u32; 25] = [
     0,  1, 62, 28, 27,
    36, 44,  6, 55, 20,
     3, 10, 43, 25, 39,
    41, 45, 15, 21,  8,
    18,  2, 61, 56, 14,
];

pub fn keccak_f1600(state: &mut [u64; 25]) {
    for round_constant in ROUND_CONSTANTS {
        // theta
        let parity: [u64; 5] =
            std::array::from_fn(|x| (0..5).fold(0, |acc, y| acc ^ state[x + 5 * y]));
        for (index, lane) in state.iter_mut().enumerate() {
            let x = index % 5;
            *lane ^= parity[(x + 4) % 5] ^ parity[(x + 1) % 5].rotate_left(1);
        }
        // rho and pi
        let mut moved = [0u64; 25];
        for y in 0..5 {
            for x in 0..5 {
                moved[y + 5 * ((2 * x + 3 * y) % 5)] =
                    state[x + 5 * y].rotate_left(ROTATIONS[x + 5 * y]);
            }
        }
        // chi
        for y in 0..5 {
            for x in 0..5 {
                state[x + 5 * y] =
                    moved[x + 5 * y] ^ (!moved[(x + 1) % 5 + 5 * y] & moved[(x + 2) % 5 + 5 * y]);
            }
        }
        // iota
        state[0] ^= round_constant;
    }
}

pub fn keccak256(data: &[u8]) -> [u8; 32] {
    let mut state = [0u64; 25];
    let (blocks, rest) = data.as_chunks::<RATE>();
    for block in blocks {
        absorb_block(&mut state, block);
    }
    let mut last = [0u8; RATE];
    last[..rest.len()].copy_from_slice(rest);
    last[rest.len()] ^= 0x01;
    last[RATE - 1] ^= 0x80;
    absorb_block(&mut state, &last);

    let mut digest = [0u8; 32];
    for (out, lane) in digest.as_chunks_mut::<8>().0.iter_mut().zip(state) {
        *out = lane.to_le_bytes();
    }
    digest
}

fn absorb_block(state: &mut [u64; 25], block: &[u8; RATE]) {
    for (lane, bytes) in state.iter_mut().zip(block.as_chunks::<8>().0) {
        *lane ^= u64::from_le_bytes(*bytes);
    }
    keccak_f1600(state);
}
```

Full tested solution: [`src/solutions/p0701_keccak256_from_scratch.rs`](../src/solutions/p0701_keccak256_from_scratch.rs)

</details>
