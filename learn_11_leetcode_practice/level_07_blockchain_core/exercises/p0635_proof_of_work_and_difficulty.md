# Problem 0635: Proof of Work and Difficulty Retargeting

- **Difficulty:** Medium
- **Topics:** hash puzzle, `RangeInclusive::find`, big-endian prefix, `u128` widening, `clamp`, `Option`
- **Source:** Original · [Bitcoin whitepaper, section 4 "Proof-of-Work"](https://bitcoin.org/bitcoin.pdf), [`u128`](https://doc.rust-lang.org/std/primitive.u128.html)

## Real-world context

**From job descriptions:** an exchange-engine role that lists consensus and cryptography next to the
trading engine ([OKX: Rust Developer, Exchange OS Trading Engine](https://freehire.me/jobs/rust-developer-exchange-os-trading-engine-okx-a6tbmrqi)).

A proof-of-work node verifies a block header with one hash, a miner searches for the nonce with
millions of hashes, and the retarget rule keeps the block time steady when hash power changes.
Private test chains use the same loop with a tiny difficulty.

## Problem

A toy proof-of-work chain (real Bitcoin double-hashes an 80-byte header and compares it with a
256-bit target). The rules:

- The **PoW hash** of a header with a nonce is `sha256(header || nonce.to_le_bytes())`. The
  function `pow_hash` is given.
- A hash **meets a target** when its first 8 bytes, read as a big-endian `u64`, are `<= target`.
  A **smaller target is harder**.

Implement:

```text
pub fn meets_target(hash: &[u8; 32], target: u64) -> bool
pub fn verify(header: &[u8], nonce: u64, target: u64) -> bool
pub fn mine(header: &[u8], target: u64, max_nonce: u64) -> Option<u64>
pub fn expected_attempts(target: u64) -> u128
pub fn retarget(old_target: u64, actual_timespan: u64, expected_timespan: u64) -> u64
```

- `verify` is true when the PoW hash of `header` and `nonce` meets `target`.
- `mine` tries the nonces `0, 1, 2, ..., max_nonce` (both ends included) in order and returns the
  **first** one that verifies, or `None` if none does.
- `expected_attempts` is the average number of hashes needed: the chance that one hash meets
  the target is `(target + 1) / 2^64`, so the answer is `2^64 / (target + 1)` rounded down.
- `retarget` is Bitcoin's difficulty adjustment. After a window of blocks, `actual_timespan` is
  how many seconds the window took and `expected_timespan` is how long it should have taken
  (Bitcoin: 2016 blocks at 600 s = 1_209_600 s). First clamp `actual_timespan` into
  `[expected_timespan / 4, expected_timespan * 4]` so one window cannot change the difficulty
  by more than 4x. The new target is `old_target * clamped / expected_timespan` (rounded down),
  but never below `1` and never above `u64::MAX`.

## Examples

```text
header = b"height=7;prev=00ab12;txs=3"
mine(header, u64::MAX >> 8, 1_000)   -> Some(8)      (hash starts with a zero byte)
mine(header, u64::MAX >> 8, 7)       -> None         (nonce 8 is out of range)
mine(header, u64::MAX >> 12, 10_000) -> Some(2197)

retarget(1 << 56, 604_800, 1_209_600)    -> 1 << 55   (blocks came twice as fast: twice as hard)
retarget(1 << 56, 12_096_000, 1_209_600) -> 1 << 58   (10x too slow, clamped to 4x easier)
expected_attempts(u64::MAX >> 8)         -> 256
```

## Constraints

- `expected_timespan > 0` and `old_target >= 1`.
- `max_nonce` is small in the tests (at most a few thousand). Do not call `mine` with a target
  that is unlikely to be met within `max_nonce`.
- Compute `old_target * clamped` as `u128`: the product of two `u64` values can overflow.

## Hints

1. `(0..=max_nonce).find(|&nonce| ...)` is the whole of `mine`: `find` returns the first match
   and stops hashing.
2. `expected_attempts(0)` is `2^64`, which does not fit in a `u64`. That is why it returns `u128`.
3. `x.clamp(low, high)` clamps a value, and `.max(1)` / `.min(u64::MAX as u128)` apply the
   other two limits.

## Starter code

Write your code in [`src/practice/p0635_proof_of_work_and_difficulty.rs`](../src/practice/p0635_proof_of_work_and_difficulty.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0635
```

```rust
use crate::hash::sha256;

/// `sha256(header || nonce.to_le_bytes())`.
pub fn pow_hash(header: &[u8], nonce: u64) -> [u8; 32] {
    let mut data = header.to_vec();
    data.extend_from_slice(&nonce.to_le_bytes());
    sha256(&data)
}

pub fn meets_target(hash: &[u8; 32], target: u64) -> bool {
    todo!("Write your solution here")
}

pub fn verify(header: &[u8], nonce: u64, target: u64) -> bool {
    todo!("Write your solution here")
}

pub fn mine(header: &[u8], target: u64, max_nonce: u64) -> Option<u64> {
    todo!("Write your solution here")
}

pub fn expected_attempts(target: u64) -> u128 {
    todo!("Write your solution here")
}

pub fn retarget(old_target: u64, actual_timespan: u64, expected_timespan: u64) -> u64 {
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

    const HEADER: &[u8] = b"height=7;prev=00ab12;txs=3";
    const OTHER_HEADER: &[u8] = b"height=8;prev=7f3a09;txs=12";
    const TWO_WEEKS: u64 = 1_209_600;

    fn hash_with_prefix(prefix: u64) -> [u8; 32] {
        let mut hash = [0xffu8; 32];
        hash[..8].copy_from_slice(&prefix.to_be_bytes());
        hash
    }

    #[test]
    fn target_comparison_includes_the_boundary() {
        assert!(meets_target(&hash_with_prefix(1_000), 1_000));
        assert!(meets_target(&hash_with_prefix(999), 1_000));
        assert!(!meets_target(&hash_with_prefix(1_001), 1_000));
        assert!(meets_target(&hash_with_prefix(0), 0));
        assert!(!meets_target(&hash_with_prefix(1), 0));
    }

    #[test]
    fn only_the_first_eight_bytes_count() {
        let mut hash = hash_with_prefix(5);
        hash[8..].fill(0xff);
        assert!(meets_target(&hash, 5));
        // Big-endian: the first byte is the most significant one.
        let mut high_first = [0u8; 32];
        high_first[0] = 1;
        assert!(!meets_target(&high_first, u64::MAX >> 8));
        assert!(meets_target(&high_first, u64::MAX >> 7));
    }

    #[test]
    fn mine_finds_the_smallest_valid_nonce() {
        assert_eq!(mine(HEADER, u64::MAX >> 8, 1_000), Some(8));
        assert_eq!(mine(OTHER_HEADER, u64::MAX >> 8, 1_000), Some(46));
        assert_eq!(mine(HEADER, u64::MAX >> 12, 10_000), Some(2197));
        assert_eq!(mine(OTHER_HEADER, u64::MAX >> 12, 10_000), Some(2933));
        assert_eq!(mine(HEADER, u64::MAX, 0), Some(0));
    }

    #[test]
    fn mine_gives_up_after_max_nonce() {
        assert_eq!(mine(HEADER, u64::MAX >> 8, 8), Some(8));
        assert_eq!(mine(HEADER, u64::MAX >> 8, 7), None);
    }

    #[test]
    fn verify_accepts_the_mined_nonce_only_for_its_header() {
        let target = u64::MAX >> 8;
        assert!(verify(HEADER, 8, target));
        assert!(!verify(HEADER, 9, target));
        assert!(!verify(OTHER_HEADER, 8, target));
        // The same nonce passes for an easier target.
        assert!(verify(OTHER_HEADER, 8, u64::MAX));
    }

    #[test]
    fn expected_attempts_grows_as_the_target_shrinks() {
        assert_eq!(expected_attempts(u64::MAX), 1);
        assert_eq!(expected_attempts(u64::MAX >> 8), 256);
        assert_eq!(expected_attempts(u64::MAX >> 16), 65_536);
        assert_eq!(expected_attempts(0), 1u128 << 64);
    }

    #[test]
    fn retarget_follows_the_ratio_of_actual_to_expected_time() {
        assert_eq!(retarget(1 << 56, TWO_WEEKS, TWO_WEEKS), 1 << 56);
        assert_eq!(retarget(1 << 56, TWO_WEEKS / 2, TWO_WEEKS), 1 << 55);
        assert_eq!(
            retarget(1 << 56, TWO_WEEKS * 3 / 2, TWO_WEEKS),
            108_086_391_056_891_904
        );
        assert_eq!(
            retarget(1 << 56, TWO_WEEKS + 1, TWO_WEEKS),
            72_057_653_609_351_578
        );
    }

    #[test]
    fn retarget_clamps_the_change_to_a_factor_of_four() {
        assert_eq!(retarget(1 << 56, 10 * TWO_WEEKS, TWO_WEEKS), 1 << 58);
        assert_eq!(retarget(1 << 56, 4 * TWO_WEEKS, TWO_WEEKS), 1 << 58);
        assert_eq!(retarget(1 << 56, 0, TWO_WEEKS), 1 << 54);
        assert_eq!(retarget(1 << 56, TWO_WEEKS / 4, TWO_WEEKS), 1 << 54);
        let mut target = 1 << 56;
        for _ in 0..3 {
            target = retarget(target, 0, TWO_WEEKS);
        }
        assert_eq!(target, 1 << 50);
    }

    #[test]
    fn retarget_stays_inside_the_valid_range() {
        // Easier than the easiest possible target: capped at u64::MAX.
        assert_eq!(retarget(u64::MAX, 2 * TWO_WEEKS, TWO_WEEKS), u64::MAX);
        assert_eq!(retarget(u64::MAX >> 1, 4 * TWO_WEEKS, TWO_WEEKS), u64::MAX);
        // Harder than the hardest possible target: at least 1.
        assert_eq!(retarget(1, TWO_WEEKS / 4, TWO_WEEKS), 1);
        assert_eq!(retarget(3, 2 * TWO_WEEKS, TWO_WEEKS), 6);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** verification is one hash and one comparison; mining is the same check in a loop over
nonces, so `mine` reuses `verify`. Retargeting scales the target by the ratio of actual to
expected time, with the ratio clamped to `[1/4, 4]`.

**Rust concepts:**
- `RangeInclusive<u64>` is an iterator, and `Iterator::find` short-circuits on the first
  success ([`find`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.find)).
  The inclusive range also works for `max_nonce == u64::MAX`, where `0..max_nonce + 1` would overflow.
- `u64::from_be_bytes` turns 8 bytes into a number. Building the array with
  `std::array::from_fn` copies the prefix without any `unwrap`
  ([`from_fn`](https://doc.rust-lang.org/std/array/fn.from_fn.html)).
- Widening to `u128` before multiplying, then narrowing with a checked clamp, is the usual way
  to do ratio arithmetic on `u64` values
  ([`u128`](https://doc.rust-lang.org/std/primitive.u128.html)).
- `Ord::clamp` replaces a `max(min(..))` pair
  ([`clamp`](https://doc.rust-lang.org/std/cmp/trait.Ord.html#method.clamp)).

```rust
use crate::hash::sha256;

/// `sha256(header || nonce.to_le_bytes())`.
pub fn pow_hash(header: &[u8], nonce: u64) -> [u8; 32] {
    let mut data = header.to_vec();
    data.extend_from_slice(&nonce.to_le_bytes());
    sha256(&data)
}

pub fn meets_target(hash: &[u8; 32], target: u64) -> bool {
    let prefix: [u8; 8] = std::array::from_fn(|i| hash[i]);
    u64::from_be_bytes(prefix) <= target
}

pub fn verify(header: &[u8], nonce: u64, target: u64) -> bool {
    meets_target(&pow_hash(header, nonce), target)
}

pub fn mine(header: &[u8], target: u64, max_nonce: u64) -> Option<u64> {
    (0..=max_nonce).find(|&nonce| verify(header, nonce, target))
}

pub fn expected_attempts(target: u64) -> u128 {
    (1u128 << 64) / (u128::from(target) + 1)
}

pub fn retarget(old_target: u64, actual_timespan: u64, expected_timespan: u64) -> u64 {
    let clamped = actual_timespan.clamp(expected_timespan / 4, expected_timespan.saturating_mul(4));
    let scaled = u128::from(old_target) * u128::from(clamped) / u128::from(expected_timespan);
    u64::try_from(scaled).unwrap_or(u64::MAX).max(1)
}
```

Full tested solution: [`src/solutions/p0635_proof_of_work_and_difficulty.rs`](../src/solutions/p0635_proof_of_work_and_difficulty.rs)

</details>
