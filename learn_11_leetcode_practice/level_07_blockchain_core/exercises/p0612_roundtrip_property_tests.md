# Problem 0612: Round-Trip Property Tests

- **Difficulty:** Medium
- **Topics:** property-based testing, seeded PRNG (SplitMix64), generics with closures, shrinking, `decode(encode(x)) == x`
- **Source:** Original · [`proptest`](https://docs.rs/proptest/latest/proptest/), [`u64::wrapping_mul`](https://doc.rust-lang.org/std/primitive.u64.html#method.wrapping_mul)

## Real-world context

**From job descriptions:** a core-protocol node role that asks for property-based testing and
fuzzing ([Matter Labs: Software Engineer, Node](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)).

Wire formats for blocks and transactions are tested with the property that decoding an encoded
value gives the value back. Crates such as `proptest` generate the inputs and shrink a failing
one to a small case; here you build the small version of both, so the idea is no longer magic.

## Problem

You write three things: a deterministic random number generator, a property-test runner that
shrinks failures, and the round-trip property built on it. The codec under test (`Entry`,
`encode_entry`, `decode_entry`) and the generator and shrinker for `Entry` are given.

**1. `SplitMix64`.** A tiny seeded PRNG.

```text
pub struct SplitMix64 { /* private */ }
impl SplitMix64 {
    pub fn new(seed: u64) -> SplitMix64
    pub fn next_u64(&mut self) -> u64
    pub fn below(&mut self, bound: u64) -> u64
}
```

`new` stores `state = seed`. `next_u64` does, with all arithmetic wrapping modulo 2^64:

```text
state = state + 0x9E3779B97F4A7C15
z = state
z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
z = (z ^ (z >> 27)) * 0x94D049BB133111EB
return z ^ (z >> 31)
```

`below(bound)` returns `next_u64() % bound`. `bound` is at least 1. (The small modulo bias is
irrelevant for tests.)

**2. `check_property`.** Runs a property on generated inputs.

```text
pub struct Failure<T> { pub case: u32, pub input: T, pub shrink_steps: u32 }

pub fn check_property<T>(
    seed: u64,
    cases: u32,
    generate: impl Fn(&mut SplitMix64) -> T,
    shrink: impl Fn(&T) -> Vec<T>,
    property: impl Fn(&T) -> bool,
) -> Result<(), Failure<T>>
```

- Create one `SplitMix64::new(seed)`. For `case` in `0..cases`: call `generate` with that
  generator, then call `property` on the result. A `true` result moves on to the next case.
  Stop at the **first** failing input; no further inputs are generated.
- **Shrinking.** The failing input becomes `current`. Ask `shrink(&current)` for candidates and
  test them in order. The first candidate for which `property` is `false` replaces `current`
  (that is one shrink step) and the search restarts from the new `current`. When no candidate
  fails, stop.
- Return `Err(Failure { case, input: current, shrink_steps })`, where `case` is the 0-based
  index of the first failing generated input and `shrink_steps` counts the accepted steps.
- If every case passes (including `cases == 0`), return `Ok(())`.
- `property` is called exactly once per generated input and once per shrink candidate that is
  tried. `generate` is never called while shrinking.

**3. `check_roundtrip`.** The property `decode(encode(x)) == x`.

```text
pub fn check_roundtrip<T: PartialEq, E>(
    seed: u64,
    cases: u32,
    generate: impl Fn(&mut SplitMix64) -> T,
    shrink: impl Fn(&T) -> Vec<T>,
    encode: impl Fn(&T) -> Vec<u8>,
    decode: impl Fn(&[u8]) -> Result<T, E>,
) -> Result<(), Failure<T>>
```

An input passes when `decode(&encode(&x))` is `Ok(y)` with `y == x`. A decode error, or a
different value, is a failure. Everything else is `check_property`.

## Examples

```text
SplitMix64::new(0): next_u64() gives
  0xe220a8397b1dcdaf, 0x6e789e6aa1b965f4, 0x06c45d188009454f, 0xf88bb8a8724c81ec
SplitMix64::new(0).below(1000) == 535      (0xe220a8397b1dcdaf % 1000)

check_property(1, 5, |_| 1000u64, shrink, |n| *n < 100)   where shrink(n) = [n / 2, n - 1]
  case 0 fails with 1000. Greedy shrinking: 1000 -> 500 -> 250 -> 125 -> 124 -> ... -> 100
  (50 and 99 both pass, so 100 is final).
  Err(Failure { case: 0, input: 100, shrink_steps: 28 })
```

## Constraints

- `shrink` returns only inputs that are strictly smaller than its argument, so shrinking ends.
- `cases` can be 0. A test may pass any seed, including 0.

## Hints

1. `u64::wrapping_add` and `u64::wrapping_mul` are the wrapping operations; `>>` on `u64` is a
   logical shift.
2. Write the shrink loop as `loop { find the first failing candidate; if none, break }`. A
   labelled `continue` or `Iterator::find` both work.
3. `check_roundtrip` is a one-liner: pass `check_property` a property closure that calls
   `decode(&encode(x))`. `Result::is_ok_and` is handy.

## Starter code

Write your code in [`src/practice/p0612_roundtrip_property_tests.rs`](../src/practice/p0612_roundtrip_property_tests.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0612
```

```rust
pub struct SplitMix64 {}

impl SplitMix64 {
    pub fn new(seed: u64) -> SplitMix64 {
        todo!("Write your solution here")
    }

    pub fn next_u64(&mut self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn below(&mut self, bound: u64) -> u64 {
        todo!("Write your solution here")
    }
}

#[derive(Debug, PartialEq)]
pub struct Failure<T> {
    pub case: u32,
    pub input: T,
    pub shrink_steps: u32,
}

pub fn check_property<T>(
    seed: u64,
    cases: u32,
    generate: impl Fn(&mut SplitMix64) -> T,
    shrink: impl Fn(&T) -> Vec<T>,
    property: impl Fn(&T) -> bool,
) -> Result<(), Failure<T>> {
    todo!("Write your solution here")
}

pub fn check_roundtrip<T: PartialEq, E>(
    seed: u64,
    cases: u32,
    generate: impl Fn(&mut SplitMix64) -> T,
    shrink: impl Fn(&T) -> Vec<T>,
    encode: impl Fn(&T) -> Vec<u8>,
    decode: impl Fn(&[u8]) -> Result<T, E>,
) -> Result<(), Failure<T>> {
    todo!("Write your solution here")
}

/// The codec under test (given): `slot` as 8 bytes little-endian, the payload length as 4 bytes
/// little-endian, then the payload bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub slot: u64,
    pub payload: Vec<u8>,
}

#[derive(Debug, PartialEq)]
pub enum EntryError {
    Truncated,
    TrailingBytes,
}

pub fn encode_entry(entry: &Entry) -> Vec<u8> {
    let mut out = entry.slot.to_le_bytes().to_vec();
    out.extend_from_slice(&(entry.payload.len() as u32).to_le_bytes());
    out.extend_from_slice(&entry.payload);
    out
}

pub fn decode_entry(data: &[u8]) -> Result<Entry, EntryError> {
    let (slot, rest) = data.split_first_chunk::<8>().ok_or(EntryError::Truncated)?;
    let (len, rest) = rest.split_first_chunk::<4>().ok_or(EntryError::Truncated)?;
    let len = u32::from_le_bytes(*len) as usize;
    if rest.len() < len {
        return Err(EntryError::Truncated);
    }
    if rest.len() > len {
        return Err(EntryError::TrailingBytes);
    }
    Ok(Entry {
        slot: u64::from_le_bytes(*slot),
        payload: rest.to_vec(),
    })
}

/// Generator (given): the slot is `0` or `u64::MAX` one time in four each way, otherwise random;
/// the payload has 0 to 599 random bytes.
pub fn arbitrary_entry(rng: &mut SplitMix64) -> Entry {
    let slot = match rng.below(4) {
        0 => 0,
        1 => u64::MAX,
        _ => rng.next_u64(),
    };
    let len = rng.below(600) as usize;
    let payload = (0..len).map(|_| rng.next_u64() as u8).collect();
    Entry { slot, payload }
}

/// Shrinker (given): first try slot 0, then half the payload, then the payload without its last byte.
pub fn shrink_entry(entry: &Entry) -> Vec<Entry> {
    let mut candidates = Vec::new();
    if entry.slot != 0 {
        candidates.push(Entry {
            slot: 0,
            payload: entry.payload.clone(),
        });
    }
    if !entry.payload.is_empty() {
        let len = entry.payload.len();
        for keep in [len / 2, len - 1] {
            candidates.push(Entry {
                slot: entry.slot,
                payload: entry.payload[..keep].to_vec(),
            });
        }
    }
    candidates
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    /// A realistic encoder bug: the length is cast to `u8` before it is written as 4 bytes.
    fn encode_with_u8_length(entry: &Entry) -> Vec<u8> {
        let mut out = entry.slot.to_le_bytes().to_vec();
        out.extend_from_slice(&u32::from(entry.payload.len() as u8).to_le_bytes());
        out.extend_from_slice(&entry.payload);
        out
    }

    #[test]
    fn splitmix64_matches_the_reference_sequence() {
        let mut rng = SplitMix64::new(0);
        let first: Vec<u64> = (0..4).map(|_| rng.next_u64()).collect();
        assert_eq!(
            first,
            [
                0xe220a8397b1dcdaf,
                0x6e789e6aa1b965f4,
                0x06c45d188009454f,
                0xf88bb8a8724c81ec
            ]
        );
        let mut rng = SplitMix64::new(1234567);
        let second: Vec<u64> = (0..3).map(|_| rng.next_u64()).collect();
        assert_eq!(
            second,
            [0x599ed017fb08fc85, 0x2c73f08458540fa5, 0x883ebce5a3f27c77]
        );
    }

    #[test]
    fn below_is_the_remainder_of_next_u64() {
        assert_eq!(SplitMix64::new(0).below(1000), 535);
        assert_eq!(SplitMix64::new(0).below(10), 5);
        assert_eq!(SplitMix64::new(0).below(1), 0);
        let mut rng = SplitMix64::new(0);
        rng.below(10);
        assert_eq!(rng.next_u64(), 0x6e789e6aa1b965f4);
    }

    #[test]
    fn every_case_runs_when_the_property_holds() {
        let generated = Cell::new(0u32);
        let result = check_property(
            7,
            250,
            |rng| {
                generated.set(generated.get() + 1);
                rng.below(1000)
            },
            |_| Vec::new(),
            |n| *n < 1000,
        );
        assert_eq!(result, Ok(()));
        assert_eq!(generated.get(), 250);

        let none = check_property(
            7,
            0,
            |_| -> u64 { unreachable!("no case may be generated") },
            |_| Vec::new(),
            |_| false,
        );
        assert_eq!(none, Ok(()));
    }

    #[test]
    fn the_first_failing_case_is_reported_and_the_run_stops() {
        let generated = Cell::new(0u32);
        let checked = Cell::new(0u32);
        let result = check_property(
            42,
            100,
            |rng| {
                generated.set(generated.get() + 1);
                rng.below(1000)
            },
            |_| Vec::new(),
            |n| {
                checked.set(checked.get() + 1);
                *n >= 20
            },
        );
        // With seed 42, the values below(1000) are 413, 291, ..., and case 8 is the first one under 20.
        assert_eq!(
            result,
            Err(Failure {
                case: 8,
                input: 5,
                shrink_steps: 0
            })
        );
        assert_eq!(generated.get(), 9);
        assert_eq!(checked.get(), 9);
    }

    #[test]
    fn shrinking_follows_the_first_failing_candidate() {
        let shrink = |n: &u64| {
            if *n == 0 {
                Vec::new()
            } else {
                vec![*n / 2, *n - 1]
            }
        };
        let result = check_property(1, 5, |_| 1000u64, shrink, |n| *n < 100);
        assert_eq!(
            result,
            Err(Failure {
                case: 0,
                input: 100,
                shrink_steps: 28
            })
        );
    }

    #[test]
    fn a_correct_codec_survives_random_entries() {
        let result = check_roundtrip(
            2024,
            500,
            arbitrary_entry,
            shrink_entry,
            encode_entry,
            decode_entry,
        );
        assert_eq!(result, Ok(()));
    }

    #[test]
    fn a_truncated_length_prefix_is_found_and_shrunk_to_256_bytes() {
        let failure = check_roundtrip(
            5,
            200,
            arbitrary_entry,
            shrink_entry,
            encode_with_u8_length,
            decode_entry,
        )
        .unwrap_err();
        assert!(failure.case < 20, "found only at case {}", failure.case);
        assert!(failure.shrink_steps > 0);
        assert_eq!(failure.input.slot, 0);
        assert_eq!(failure.input.payload.len(), 256);
        // The reported input really is a counterexample.
        let bytes = encode_with_u8_length(&failure.input);
        assert_ne!(decode_entry(&bytes), Ok(failure.input));
    }

    #[test]
    fn a_decoder_that_drops_the_high_slot_bits_is_found() {
        let decode_low_slot = |bytes: &[u8]| {
            decode_entry(bytes).map(|e| Entry {
                slot: e.slot & 0xFFFF_FFFF,
                ..e
            })
        };
        let failure = check_roundtrip(
            9,
            200,
            arbitrary_entry,
            shrink_entry,
            encode_entry,
            decode_low_slot,
        )
        .unwrap_err();
        assert!(failure.input.slot > u64::from(u32::MAX));
        assert!(failure.input.payload.is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** SplitMix64 is three xor-shift-multiply steps over a counter that advances by a
constant. The runner draws inputs from one generator, and on the first failure greedily
replaces the input by the first smaller input that still fails.

**Rust concepts:**
- [`u64::wrapping_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.wrapping_add)
  and [`u64::wrapping_mul`](https://doc.rust-lang.org/std/primitive.u64.html#method.wrapping_mul)
  do modular arithmetic without overflow panics, which is what a hash or PRNG needs.
- `impl Fn(&mut SplitMix64) -> T` as an argument type: the caller passes a closure and the
  function stays generic over the input type `T` without boxing.
- A seeded PRNG makes a test run reproducible: the same `seed` gives the same inputs, so a
  failure can be replayed. Real tools print the seed of a failing run for that reason.
- Shrinking turns "a random 400-byte payload fails" into "the smallest payload that fails has
  256 bytes", which points at the bug.
- `Result::is_ok_and` runs a predicate on the `Ok` value and treats `Err` as `false`.

```rust
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub fn new(seed: u64) -> SplitMix64 {
        SplitMix64 { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, bound: u64) -> u64 {
        self.next_u64() % bound
    }
}

#[derive(Debug, PartialEq)]
pub struct Failure<T> {
    pub case: u32,
    pub input: T,
    pub shrink_steps: u32,
}

pub fn check_property<T>(
    seed: u64,
    cases: u32,
    generate: impl Fn(&mut SplitMix64) -> T,
    shrink: impl Fn(&T) -> Vec<T>,
    property: impl Fn(&T) -> bool,
) -> Result<(), Failure<T>> {
    let mut rng = SplitMix64::new(seed);
    for case in 0..cases {
        let mut current = generate(&mut rng);
        if property(&current) {
            continue;
        }
        let mut shrink_steps = 0;
        while let Some(smaller) = shrink(&current).into_iter().find(|c| !property(c)) {
            current = smaller;
            shrink_steps += 1;
        }
        return Err(Failure {
            case,
            input: current,
            shrink_steps,
        });
    }
    Ok(())
}

pub fn check_roundtrip<T: PartialEq, E>(
    seed: u64,
    cases: u32,
    generate: impl Fn(&mut SplitMix64) -> T,
    shrink: impl Fn(&T) -> Vec<T>,
    encode: impl Fn(&T) -> Vec<u8>,
    decode: impl Fn(&[u8]) -> Result<T, E>,
) -> Result<(), Failure<T>> {
    check_property(seed, cases, generate, shrink, |x| {
        decode(&encode(x)).is_ok_and(|y| y == *x)
    })
}

/// The codec under test (given): `slot` as 8 bytes little-endian, the payload length as 4 bytes
/// little-endian, then the payload bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub slot: u64,
    pub payload: Vec<u8>,
}

#[derive(Debug, PartialEq)]
pub enum EntryError {
    Truncated,
    TrailingBytes,
}

pub fn encode_entry(entry: &Entry) -> Vec<u8> {
    let mut out = entry.slot.to_le_bytes().to_vec();
    out.extend_from_slice(&(entry.payload.len() as u32).to_le_bytes());
    out.extend_from_slice(&entry.payload);
    out
}

pub fn decode_entry(data: &[u8]) -> Result<Entry, EntryError> {
    let (slot, rest) = data.split_first_chunk::<8>().ok_or(EntryError::Truncated)?;
    let (len, rest) = rest.split_first_chunk::<4>().ok_or(EntryError::Truncated)?;
    let len = u32::from_le_bytes(*len) as usize;
    if rest.len() < len {
        return Err(EntryError::Truncated);
    }
    if rest.len() > len {
        return Err(EntryError::TrailingBytes);
    }
    Ok(Entry {
        slot: u64::from_le_bytes(*slot),
        payload: rest.to_vec(),
    })
}

/// Generator (given): the slot is `0` or `u64::MAX` one time in four each way, otherwise random;
/// the payload has 0 to 599 random bytes.
pub fn arbitrary_entry(rng: &mut SplitMix64) -> Entry {
    let slot = match rng.below(4) {
        0 => 0,
        1 => u64::MAX,
        _ => rng.next_u64(),
    };
    let len = rng.below(600) as usize;
    let payload = (0..len).map(|_| rng.next_u64() as u8).collect();
    Entry { slot, payload }
}

/// Shrinker (given): first try slot 0, then half the payload, then the payload without its last byte.
pub fn shrink_entry(entry: &Entry) -> Vec<Entry> {
    let mut candidates = Vec::new();
    if entry.slot != 0 {
        candidates.push(Entry {
            slot: 0,
            payload: entry.payload.clone(),
        });
    }
    if !entry.payload.is_empty() {
        let len = entry.payload.len();
        for keep in [len / 2, len - 1] {
            candidates.push(Entry {
                slot: entry.slot,
                payload: entry.payload[..keep].to_vec(),
            });
        }
    }
    candidates
}
```

Full tested solution: [`src/solutions/p0612_roundtrip_property_tests.rs`](../src/solutions/p0612_roundtrip_property_tests.rs)

</details>
