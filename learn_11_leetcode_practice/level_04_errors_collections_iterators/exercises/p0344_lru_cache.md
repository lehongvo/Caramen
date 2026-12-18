# Problem 0344: LRU Cache

- **Difficulty:** Medium
- **Topics:** `HashMap`, doubly linked list in a `Vec` (arena indices), sentinel node, eviction policy, design
- **Source:** [LeetCode 146. LRU Cache](https://leetcode.com/problems/lru-cache/)

## Real-world context

**From interviews:** a LinkedIn coding question asks for an LRU cache first and then for a
thread-safe version of it ([LRU -> LRU thread-safe (LinkedIn)](https://www.1point3acres.com/interview/problems/company/linkedin/coding-lru-cache-multithread)).

An RPC gateway keeps the balances of the hottest accounts in memory and evicts the account that
has been idle the longest when the cache is full. The interview asks for `O(1)` operations, so
the layout of the data decides the grade.

## Problem

Implement `LRUCache`, a fixed-size cache from account id (`i32`) to balance (`i32`):

```text
LRUCache::new(capacity: i32) -> Self
get(&mut self, key: i32) -> i32
put(&mut self, key: i32, value: i32)
```

- `get` returns the value stored for `key`, or `-1` if the key is not cached. A hit makes `key`
  the **most recently used** key. A miss changes nothing.
- `put` stores `value` for `key` and makes `key` the most recently used key. If the key was
  already cached, only its value changes and nothing is evicted.
- When a `put` adds a new key and the cache then holds more than `capacity` keys, remove the
  **least recently used** key.
- Both methods must run in `O(1)` average time.

## Examples

```text
new(2)
put(1, 10)
put(2, 20)
get(1)      -> 10      (key 1 is now the most recently used)
put(3, 30)  -> evicts key 2
get(2)      -> -1
put(4, 40)  -> evicts key 1
get(1)      -> -1
get(3)      -> 30
get(4)      -> 40
```

## Constraints

- `1 <= capacity <= 3000`.
- `0 <= key <= 10^4` and `0 <= value <= 10^5`.
- At most `2 * 10^5` calls in total.

## Hints

1. A `HashMap` finds a key in `O(1)` but knows nothing about recency. A list ordered by recency
   knows the order but cannot find a key quickly. Use both.
2. Moving an entry to the front of the list in `O(1)` needs a doubly linked list. In safe Rust,
   store the nodes in a `Vec` and let `prev` and `next` be indices into it.
3. A sentinel node at slot 0, whose `next` is the most recent entry and whose `prev` is the
   least recent one, removes every "is the list empty" special case. When the cache is full,
   reuse the evicted node's slot for the new entry.

## Starter code

Write your code in [`src/practice/p0344_lru_cache.rs`](../src/practice/p0344_lru_cache.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0344
```

```rust
pub struct LRUCache {}

impl LRUCache {
    pub fn new(capacity: i32) -> Self {
        todo!("Write your solution here")
    }

    pub fn get(&mut self, key: i32) -> i32 {
        todo!("Write your solution here")
    }

    pub fn put(&mut self, key: i32, value: i32) {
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

    #[test]
    fn example_sequence() {
        let mut cache = LRUCache::new(2);
        cache.put(1, 10);
        cache.put(2, 20);
        assert_eq!(cache.get(1), 10);
        cache.put(3, 30);
        assert_eq!(cache.get(2), -1);
        cache.put(4, 40);
        assert_eq!(cache.get(1), -1);
        assert_eq!(cache.get(3), 30);
        assert_eq!(cache.get(4), 40);
    }

    #[test]
    fn get_refreshes_recency() {
        let mut cache = LRUCache::new(2);
        cache.put(1, 10);
        cache.put(2, 20);
        assert_eq!(cache.get(1), 10);
        cache.put(3, 30);
        assert_eq!(cache.get(1), 10);
        assert_eq!(cache.get(2), -1);
    }

    #[test]
    fn overwrite_refreshes_recency_and_never_evicts() {
        let mut cache = LRUCache::new(2);
        cache.put(1, 10);
        cache.put(2, 20);
        cache.put(1, 11);
        cache.put(3, 30);
        assert_eq!(cache.get(2), -1);
        assert_eq!(cache.get(1), 11);
        assert_eq!(cache.get(3), 30);
    }

    #[test]
    fn miss_does_not_change_the_order() {
        let mut cache = LRUCache::new(2);
        cache.put(1, 10);
        cache.put(2, 20);
        assert_eq!(cache.get(99), -1);
        cache.put(3, 30);
        assert_eq!(cache.get(1), -1);
        assert_eq!(cache.get(2), 20);
    }

    #[test]
    fn capacity_one_keeps_only_the_latest_key() {
        let mut cache = LRUCache::new(1);
        cache.put(1, 10);
        cache.put(2, 20);
        assert_eq!(cache.get(1), -1);
        assert_eq!(cache.get(2), 20);
        cache.put(2, 21);
        assert_eq!(cache.get(2), 21);
    }

    #[test]
    fn five_thousand_puts_keep_the_last_thousand() {
        let mut cache = LRUCache::new(1000);
        for key in 0..5000 {
            cache.put(key, key * 2);
        }
        for key in 0..4000 {
            assert_eq!(cache.get(key), -1);
        }
        for key in 4000..5000 {
            assert_eq!(cache.get(key), key * 2);
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a `HashMap` from key to slot, plus a circular doubly linked list stored in a
`Vec<Node>`. Slot 0 is a sentinel: `nodes[0].next` is the most recently used entry and
`nodes[0].prev` the least recently used one. `get` and `put` unlink the node and relink it
right after the sentinel. A `put` into a full cache unlinks the node before the sentinel,
removes its key from the map and reuses its slot for the new entry, so the `Vec` never grows
beyond `capacity + 1`.

**Complexity:** `O(1)` average time per call, `O(capacity)` space.

**Rust concepts:**
- A linked list with `Box` or `Rc<RefCell<..>>` nodes fights the borrow checker. Indices into a
  `Vec` give the same `O(1)` splicing with plain `&mut self`.
- `let ... else` returns early on a miss and keeps the hit path unindented. See
  [let-else](https://doc.rust-lang.org/rust-by-example/flow_control/let_else.html).
- [`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html) `get` returns an
  `Option<&usize>`. Copying the slot out with `Some(&slot)` ends the borrow of the map before
  the list is modified.

```rust
use std::collections::HashMap;

/// Slot of the sentinel node.
const SENTINEL: usize = 0;

struct Node {
    key: i32,
    value: i32,
    prev: usize,
    next: usize,
}

pub struct LRUCache {
    capacity: usize,
    index: HashMap<i32, usize>,
    nodes: Vec<Node>,
}

impl LRUCache {
    pub fn new(capacity: i32) -> Self {
        Self {
            capacity: capacity as usize,
            index: HashMap::new(),
            nodes: vec![Node {
                key: 0,
                value: 0,
                prev: SENTINEL,
                next: SENTINEL,
            }],
        }
    }

    pub fn get(&mut self, key: i32) -> i32 {
        let Some(&slot) = self.index.get(&key) else {
            return -1;
        };
        self.unlink(slot);
        self.link_front(slot);
        self.nodes[slot].value
    }

    pub fn put(&mut self, key: i32, value: i32) {
        if let Some(&slot) = self.index.get(&key) {
            self.nodes[slot].value = value;
            self.unlink(slot);
            self.link_front(slot);
            return;
        }
        let slot = if self.index.len() < self.capacity {
            self.nodes.push(Node {
                key,
                value,
                prev: SENTINEL,
                next: SENTINEL,
            });
            self.nodes.len() - 1
        } else {
            let oldest = self.nodes[SENTINEL].prev;
            self.unlink(oldest);
            self.index.remove(&self.nodes[oldest].key);
            self.nodes[oldest] = Node {
                key,
                value,
                prev: SENTINEL,
                next: SENTINEL,
            };
            oldest
        };
        self.index.insert(key, slot);
        self.link_front(slot);
    }

    /// Cuts `slot` out of the list.
    fn unlink(&mut self, slot: usize) {
        let (prev, next) = (self.nodes[slot].prev, self.nodes[slot].next);
        self.nodes[prev].next = next;
        self.nodes[next].prev = prev;
    }

    /// Inserts `slot` right after the sentinel, which makes it the most recently used entry.
    fn link_front(&mut self, slot: usize) {
        let first = self.nodes[SENTINEL].next;
        self.nodes[slot].prev = SENTINEL;
        self.nodes[slot].next = first;
        self.nodes[first].prev = slot;
        self.nodes[SENTINEL].next = slot;
    }
}
```

Full tested solution: [`src/solutions/p0344_lru_cache.rs`](../src/solutions/p0344_lru_cache.rs)

</details>
