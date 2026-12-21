# Problem 0315: Entry API Counters

- **Difficulty:** Medium
- **Topics:** `HashMap::entry`, `or_insert`, `and_modify`, counters, keep-first vs keep-last, borrowed keys
- **Source:** Original · [The Rust Book 8.3: Updating a Value Based on the Old Value](https://doc.rust-lang.org/book/ch08-03-hash-maps.html#updating-a-value-based-on-the-old-value) · [`Entry`](https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html)

## Real-world context

**From interviews:** a collection of scratch-building interview problems that includes a rate limiter and rolling metrics ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

A rate limiter counts requests per client and rolling metrics track a maximum or a count per
endpoint. Both are written as one line with the `entry` API, which looks the key up once
instead of calling `contains_key`, `get` and `insert` in turn.

## Problem

An RPC node writes one record per call (given):

```text
pub struct RpcCall { pub method: String, pub status: u16, pub latency_ms: u64 }
```

Implement three functions that scan `calls` once and fill a `HashMap` keyed by method name.
The keys borrow from `calls` (no cloned `String`s). Use the `entry` API for each.

- `count_by_method(calls: &[RpcCall]) -> HashMap<&str, usize>`: how many calls each method
  received.
- `slowest_by_method(calls: &[RpcCall]) -> HashMap<&str, u64>`: the greatest `latency_ms` seen
  for each method.
- `first_error_index(calls: &[RpcCall]) -> HashMap<&str, usize>`: for each method, the index in
  `calls` of its **first** failing call. A call fails when `status >= 500`. Methods that never
  failed have no entry, and a later failure must not overwrite the first one.

## Examples

```text
calls = [
  0  getBalance       200   12 ms
  1  getBalance       200   30 ms
  2  sendTransaction  503  900 ms
  3  getBalance       500    7 ms
  4  sendTransaction  200  120 ms
  5  getSlot          200    3 ms
]

count_by_method      = { getBalance: 3, sendTransaction: 2, getSlot: 1 }
slowest_by_method    = { getBalance: 30, sendTransaction: 900, getSlot: 3 }
first_error_index    = { sendTransaction: 2, getBalance: 3 }      (getSlot never failed)
```

A `HashMap` has no order; compare it as a set of pairs.

## Constraints

- `calls` may be empty, which gives an empty map.
- Method names are compared exactly (case-sensitive).

## Hints

1. A counter is `*map.entry(key).or_insert(0) += 1;`.
2. For a maximum, `or_insert(latency)` handles the first sighting; `and_modify(|m| ...)` placed
   before it handles later ones (if the compiler cannot infer the closure's type, write
   `|m: &mut u64|`). Or write `let m = map.entry(key).or_insert(latency);` and update `*m`
   yourself.
3. `or_insert` does nothing when the key already exists, which is exactly keep-first. Plain
   `insert` would keep the last value instead.

## Starter code

Write your code in [`src/practice/p0315_entry_api_counters.rs`](../src/practice/p0315_entry_api_counters.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0315
```

```rust
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcCall {
    pub method: String,
    pub status: u16,
    pub latency_ms: u64,
}

pub fn count_by_method(calls: &[RpcCall]) -> HashMap<&str, usize> {
    todo!("Write your solution here")
}

pub fn slowest_by_method(calls: &[RpcCall]) -> HashMap<&str, u64> {
    todo!("Write your solution here")
}

pub fn first_error_index(calls: &[RpcCall]) -> HashMap<&str, usize> {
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

    fn call(method: &str, status: u16, latency_ms: u64) -> RpcCall {
        RpcCall {
            method: method.into(),
            status,
            latency_ms,
        }
    }

    fn sample() -> Vec<RpcCall> {
        vec![
            call("getBalance", 200, 12),
            call("getBalance", 200, 30),
            call("sendTransaction", 503, 900),
            call("getBalance", 500, 7),
            call("sendTransaction", 200, 120),
            call("getSlot", 200, 3),
        ]
    }

    fn pairs<V: Copy + Ord>(map: &HashMap<&str, V>) -> Vec<(String, V)> {
        let mut v: Vec<(String, V)> = map.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        v.sort();
        v
    }

    fn expected<V: Copy>(items: &[(&str, V)]) -> Vec<(String, V)> {
        items.iter().map(|&(k, v)| (k.to_string(), v)).collect()
    }

    #[test]
    fn example_counts() {
        let calls = sample();
        assert_eq!(
            pairs(&count_by_method(&calls)),
            expected(&[("getBalance", 3), ("getSlot", 1), ("sendTransaction", 2)])
        );
    }

    #[test]
    fn example_slowest() {
        let calls = sample();
        assert_eq!(
            pairs(&slowest_by_method(&calls)),
            expected(&[("getBalance", 30), ("getSlot", 3), ("sendTransaction", 900)])
        );
    }

    #[test]
    fn example_first_errors() {
        let calls = sample();
        assert_eq!(
            pairs(&first_error_index(&calls)),
            expected(&[("getBalance", 3), ("sendTransaction", 2)])
        );
    }

    #[test]
    fn empty_input_gives_empty_maps() {
        assert!(count_by_method(&[]).is_empty());
        assert!(slowest_by_method(&[]).is_empty());
        assert!(first_error_index(&[]).is_empty());
    }

    #[test]
    fn slowest_keeps_the_maximum_not_the_last_value() {
        let calls = vec![
            call("getSlot", 200, 50),
            call("getSlot", 200, 10),
            call("getSlot", 200, 20),
        ];
        assert_eq!(
            pairs(&slowest_by_method(&calls)),
            expected(&[("getSlot", 50)])
        );
    }

    #[test]
    fn slowest_handles_a_zero_latency_first_call() {
        let calls = vec![call("getSlot", 200, 0), call("getSlot", 200, 4)];
        assert_eq!(
            pairs(&slowest_by_method(&calls)),
            expected(&[("getSlot", 4)])
        );
    }

    #[test]
    fn first_error_is_not_overwritten_by_later_errors() {
        let calls = vec![
            call("getSlot", 200, 1),
            call("getSlot", 500, 1),
            call("getSlot", 502, 1),
            call("getSlot", 503, 1),
        ];
        assert_eq!(
            pairs(&first_error_index(&calls)),
            expected(&[("getSlot", 1)])
        );
    }

    #[test]
    fn only_status_500_and_above_is_an_error() {
        let calls = vec![
            call("a", 404, 1),
            call("a", 499, 1),
            call("b", 500, 1),
            call("c", 599, 1),
        ];
        assert_eq!(
            pairs(&first_error_index(&calls)),
            expected(&[("b", 2), ("c", 3)])
        );
    }

    #[test]
    fn method_names_are_case_sensitive() {
        let calls = vec![call("getslot", 200, 1), call("getSlot", 200, 1)];
        assert_eq!(count_by_method(&calls).len(), 2);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `entry(key)` finds the slot for a key once. `or_insert(default)` returns a `&mut`
reference to the value, inserting the default only when the key is new, so a counter, a running
maximum and a keep-first map are each a single expression.

**Rust concepts:**
- [`HashMap::entry`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.entry)
  returns an `Entry` that is either `Occupied` or `Vacant`. `or_insert` returns `&mut V` in
  both cases, so `*... += 1` updates a counter without a second lookup.
- [`Entry::and_modify`](https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html#method.and_modify)
  runs a closure only for an existing value; chained with `or_insert` it expresses "update or
  initialise".
- `or_insert(i)` on an existing key leaves the old value untouched: keep-first. `insert` would
  overwrite it: keep-last.
- Using `call.method.as_str()` as the key borrows from the input. Cloning the `String` on every
  call would allocate once per call, even for methods already in the map, because `entry` takes
  its key by value.

```rust
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcCall {
    pub method: String,
    pub status: u16,
    pub latency_ms: u64,
}

pub fn count_by_method(calls: &[RpcCall]) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();
    for call in calls {
        *counts.entry(call.method.as_str()).or_insert(0) += 1;
    }
    counts
}

pub fn slowest_by_method(calls: &[RpcCall]) -> HashMap<&str, u64> {
    let mut slowest = HashMap::new();
    for call in calls {
        slowest
            .entry(call.method.as_str())
            .and_modify(|max: &mut u64| *max = (*max).max(call.latency_ms))
            .or_insert(call.latency_ms);
    }
    slowest
}

pub fn first_error_index(calls: &[RpcCall]) -> HashMap<&str, usize> {
    let mut first = HashMap::new();
    for (index, call) in calls.iter().enumerate() {
        if call.status >= 500 {
            first.entry(call.method.as_str()).or_insert(index);
        }
    }
    first
}
```

Full tested solution: [`src/solutions/p0315_entry_api_counters.rs`](../src/solutions/p0315_entry_api_counters.rs)

</details>
