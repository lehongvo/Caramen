# Problem 0933: Design an Ordered Stream

- **Difficulty:** Easy
- **Topics:** design, reorder buffer, `Vec<Option<String>>`, `Option::take`, amortised cost
- **Source:** [LeetCode 1656. Design an Ordered Stream](https://leetcode.com/problems/design-an-ordered-stream/)

## Real-world context

**From job descriptions:** a staff low-latency trading systems role covering order books, matching engines, deterministic replay, kill switches and risk checks ([OneBalance: Staff Low-Latency Trading Systems Engineer](https://freehire.me/jobs/staff-low-latency-trading-systems-engineer-hft-onebalance-nk6ai4at)).

A replay or recovery job must apply events in sequence order even when the transport delivers them shuffled, and it releases each contiguous run as soon as the run is complete. Problem 0932 does this for an open-ended session; here the id range is fixed.

## Problem

A feed sends `n` records, each one a pair `(id_key, value)`. The ids are exactly `1..=n`, each
used once, but the records arrive in any order. Build an `OrderedStream` that releases the
values in increasing id order:

```text
pub struct OrderedStream { .. }
impl OrderedStream {
    pub fn new(n: i32) -> Self
    pub fn insert(&mut self, id_key: i32, value: String) -> Vec<String>
}
```

- `new(n)` creates a stream for ids `1..=n`. The next id to release is 1.
- `insert(id_key, value)` stores the record and returns the **longest run** of values that can
  now be released: starting at the next id to release, take values while the following id has
  arrived. The returned values are in id order, and each value is returned exactly once. If the
  next id to release has not arrived, return an empty `Vec`.

## Examples

```text
new(5)
insert(3, "ccccc")  ->  []
insert(1, "aaaaa")  ->  ["aaaaa"]
insert(2, "bbbbb")  ->  ["bbbbb", "ccccc"]
insert(5, "eeeee")  ->  []
insert(4, "ddddd")  ->  ["ddddd", "eeeee"]
```

After the second call the next id to release is 2, so the third call releases 2 and then 3
(already stored) and stops at 4.

## Constraints

- `1 <= n <= 1000`
- `1 <= id_key <= n`; every `id_key` is inserted at most once.
- `value` has length 5 and contains lowercase English letters only.

## Hints

1. The ids are dense, so a `Vec` indexed by `id_key - 1` is enough: no map is needed.
2. Keep a pointer to the next id to release. It only moves forward.
3. `Option::take` moves a stored `String` out of its slot, so the output needs no clone.

## Starter code

Write your code in [`src/practice/p0933_design_an_ordered_stream.rs`](../src/practice/p0933_design_an_ordered_stream.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0933
```

```rust
pub struct OrderedStream {}

impl OrderedStream {
    pub fn new(n: i32) -> Self {
        todo!("Write your solution here")
    }

    pub fn insert(&mut self, id_key: i32, value: String) -> Vec<String> {
        todo!("Write your solution here")
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn word(c: char) -> String {
        c.to_string().repeat(5)
    }

    fn insert(stream: &mut OrderedStream, id: i32, c: char) -> Vec<String> {
        stream.insert(id, word(c))
    }

    #[test]
    fn leetcode_example() {
        let mut stream = OrderedStream::new(5);
        assert_eq!(insert(&mut stream, 3, 'c'), Vec::<String>::new());
        assert_eq!(insert(&mut stream, 1, 'a'), vec![word('a')]);
        assert_eq!(insert(&mut stream, 2, 'b'), vec![word('b'), word('c')]);
        assert_eq!(insert(&mut stream, 5, 'e'), Vec::<String>::new());
        assert_eq!(insert(&mut stream, 4, 'd'), vec![word('d'), word('e')]);
    }

    #[test]
    fn in_order_inserts_release_one_value_each() {
        let mut stream = OrderedStream::new(3);
        assert_eq!(insert(&mut stream, 1, 'a'), vec![word('a')]);
        assert_eq!(insert(&mut stream, 2, 'b'), vec![word('b')]);
        assert_eq!(insert(&mut stream, 3, 'c'), vec![word('c')]);
    }

    #[test]
    fn a_single_slot_stream() {
        let mut stream = OrderedStream::new(1);
        assert_eq!(insert(&mut stream, 1, 'z'), vec![word('z')]);
    }

    #[test]
    fn reverse_order_releases_everything_on_the_last_insert() {
        let mut stream = OrderedStream::new(4);
        for (id, c) in [(4, 'd'), (3, 'c'), (2, 'b')] {
            assert!(insert(&mut stream, id, c).is_empty());
        }
        assert_eq!(
            insert(&mut stream, 1, 'a'),
            vec![word('a'), word('b'), word('c'), word('d')]
        );
    }

    #[test]
    fn a_released_value_is_never_returned_again() {
        let mut stream = OrderedStream::new(4);
        assert_eq!(insert(&mut stream, 2, 'b'), Vec::<String>::new());
        assert_eq!(insert(&mut stream, 1, 'a'), vec![word('a'), word('b')]);
        assert_eq!(insert(&mut stream, 4, 'd'), Vec::<String>::new());
        assert_eq!(insert(&mut stream, 3, 'c'), vec![word('c'), word('d')]);
    }

    #[test]
    fn a_shuffled_thousand_records_come_out_in_order_exactly_once() {
        // 7919 is prime and coprime to 1000, so this visits every id once
        let n = 1000i32;
        // five lowercase letters per id: the digits 0-9 become a-j
        let name = |id: i32| -> String {
            format!("{id:05}")
                .bytes()
                .map(|digit| char::from(b'a' + (digit - b'0')))
                .collect()
        };
        let mut stream = OrderedStream::new(n);
        let mut out = Vec::new();
        for i in 0..n {
            let id = (i * 7919) % n + 1;
            out.extend(stream.insert(id, name(id)));
        }
        let expected: Vec<String> = (1..=n).map(name).collect();
        assert_eq!(out, expected);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** store each value in `slots[id - 1]`. After storing, walk the pointer forward while the
slot under it is filled, moving each value into the output with `take`.

**Complexity:** `O(n)` total time for all `insert` calls (the pointer visits each slot once, so
one call is amortised `O(1)`), `O(n)` space.

**Rust concepts:**
- `Vec<Option<String>>` models "not arrived yet" without a sentinel string.
- [`Option::take`](https://doc.rust-lang.org/std/option/enum.Option.html#method.take) moves the
  value out and leaves `None`, so no `String` is cloned.
- `while let Some(slot) = self.slots.get_mut(self.next)` ends cleanly at the end of the vector.

```rust
pub struct OrderedStream {
    slots: Vec<Option<String>>,
    next: usize,
}

impl OrderedStream {
    pub fn new(n: i32) -> Self {
        OrderedStream {
            slots: vec![None; n as usize],
            next: 0,
        }
    }

    pub fn insert(&mut self, id_key: i32, value: String) -> Vec<String> {
        self.slots[id_key as usize - 1] = Some(value);
        let mut released = Vec::new();
        while let Some(value) = self.slots.get_mut(self.next).and_then(Option::take) {
            released.push(value);
            self.next += 1;
        }
        released
    }
}
```

Full tested solution: [`src/solutions/p0933_design_an_ordered_stream.rs`](../src/solutions/p0933_design_an_ordered_stream.rs)

</details>
