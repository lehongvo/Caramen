# Problem 0910: An Object Pool with a Free List

- **Difficulty:** Medium
- **Topics:** object pool, free list, generational handles, `Vec`, `enum` slots, allocation control
- **Source:** Original · [`Vec::with_capacity`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.with_capacity), [`std::mem::replace`](https://doc.rust-lang.org/std/mem/fn.replace.html)

## Real-world context

**From job descriptions:** a Rust/C++ trading-systems role that lists order books next to concurrency and async work ([Blockhouse: Quant Developer, Trading Systems (Rust/C++)](https://freehire.me/jobs/quant-developer-trading-systems-rust-and-c-blockhouse-ojvehhlf)).

A matching engine creates and cancels millions of resting orders per second. Calling the
allocator for each one adds latency spikes, so the book takes its order nodes from a pool that
was sized once at start-up and recycles the slots of cancelled orders.

## Problem

Implement a fixed-capacity `Pool<T>` that stores values in slots and hands out `Handle`s.
After `Pool::with_capacity` has run, `alloc` and `free` must never grow the underlying `Vec`
(no reallocation, no new allocator call for the slot storage). The handle and slot types are
given:

```text
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handle { pub index: usize, pub generation: u32 }

enum Slot<T> {
    Occupied { value: T, generation: u32 },
    Vacant { next_free: Option<usize>, generation: u32 },
}

impl<T> Pool<T> {
    pub fn with_capacity(capacity: usize) -> Self
    pub fn alloc(&mut self, value: T) -> Result<Handle, T>
    pub fn free(&mut self, handle: Handle) -> Option<T>
    pub fn get(&self, handle: Handle) -> Option<&T>
    pub fn get_mut(&mut self, handle: Handle) -> Option<&mut T>
    pub fn len(&self) -> usize          // occupied slots
    pub fn is_empty(&self) -> bool
    pub fn capacity(&self) -> usize     // total slots
}
```

The vacant slots form a singly linked **free list**: each `Vacant` slot stores the index of
the next vacant slot. The pool remembers the head of that list.

- `with_capacity(n)` creates `n` vacant slots, all with generation `0`. The free list starts
  as `0 -> 1 -> ... -> n-1`, so the first allocations get indexes `0, 1, 2, ...`.
- `alloc` takes the **head** of the free list, stores the value there and returns
  `Handle { index, generation }` with the slot's current generation. If the pool is full it
  returns `Err(value)`: the caller gets the value back and nothing changes.
- `free` accepts only a **live** handle: `index` is in range, the slot is occupied and its
  generation equals `handle.generation`. It moves the value out, bumps the slot's generation
  by one (`wrapping_add`) and pushes the slot onto the **front** of the free list, so the most
  recently freed slot is reused first (LIFO). Any other handle gives `None` and changes nothing.
- `get` and `get_mut` use the same liveness rule and return `None` for a stale or invalid handle.

The generation counter catches the classic pool bug: a handle to a cancelled order must not
reach the new order that now lives in the same slot.

## Examples

```text
pool = Pool::with_capacity(3)
alloc("a") -> Ok(Handle { index: 0, generation: 0 })
alloc("b") -> Ok(Handle { index: 1, generation: 0 })
free(handle 0) -> Some("a")
alloc("c") -> Ok(Handle { index: 0, generation: 1 })   (slot 0 was recycled)
get(Handle { index: 0, generation: 0 }) -> None         (stale handle)
get(Handle { index: 0, generation: 1 }) -> Some("c")

pool = Pool::with_capacity(1)
alloc("x") -> Ok(..), then alloc("y") -> Err("y")
```

## Constraints

- `capacity` can be `0`: every `alloc` then returns `Err`.
- A handle with an out-of-range `index` is invalid, not a panic.
- All operations are `O(1)` after construction. No `unsafe`.

## Hints

1. Besides `slots`, store `free_head: Option<usize>` and a `len` counter in the pool.
2. `std::mem::replace(&mut self.slots[i], Slot::Vacant { .. })` moves the old slot out while
   putting the new one in; then `match` on the old slot to get the value.
3. A stale or invalid handle must leave the pool untouched: the slot, the free list and the
   `len` counter stay as they were.

## Starter code

Write your code in [`src/practice/p0910_object_pool_free_list.rs`](../src/practice/p0910_object_pool_free_list.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0910
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handle {
    pub index: usize,
    pub generation: u32,
}

enum Slot<T> {
    Occupied {
        value: T,
        generation: u32,
    },
    Vacant {
        next_free: Option<usize>,
        generation: u32,
    },
}

pub struct Pool<T> {
    slots: Vec<Slot<T>>,
}

impl<T> Pool<T> {
    pub fn with_capacity(capacity: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn alloc(&mut self, value: T) -> Result<Handle, T> {
        todo!("Write your solution here")
    }

    pub fn free(&mut self, handle: Handle) -> Option<T> {
        todo!("Write your solution here")
    }

    pub fn get(&self, handle: Handle) -> Option<&T> {
        todo!("Write your solution here")
    }

    pub fn get_mut(&mut self, handle: Handle) -> Option<&mut T> {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn capacity(&self) -> usize {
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

    #[derive(Debug, PartialEq)]
    struct Order {
        id: u64,
        qty: u64,
    }

    fn order(id: u64, qty: u64) -> Order {
        Order { id, qty }
    }

    #[test]
    fn example_slots_fill_in_index_order_and_recycle() {
        let mut pool = Pool::with_capacity(3);
        let a = pool.alloc("a").unwrap();
        let b = pool.alloc("b").unwrap();
        assert_eq!(
            a,
            Handle {
                index: 0,
                generation: 0
            }
        );
        assert_eq!(
            b,
            Handle {
                index: 1,
                generation: 0
            }
        );
        assert_eq!(pool.free(a), Some("a"));
        let c = pool.alloc("c").unwrap();
        assert_eq!(
            c,
            Handle {
                index: 0,
                generation: 1
            }
        );
        assert_eq!(pool.get(a), None);
        assert_eq!(pool.get(c), Some(&"c"));
        assert_eq!(pool.get(b), Some(&"b"));
    }

    #[test]
    fn full_pool_hands_the_value_back() {
        let mut pool = Pool::with_capacity(1);
        assert_eq!(pool.capacity(), 1);
        pool.alloc(order(1, 10)).unwrap();
        assert_eq!(pool.alloc(order(2, 20)), Err(order(2, 20)));
        assert_eq!(pool.len(), 1);
        assert_eq!(pool.capacity(), 1);
    }

    #[test]
    fn zero_capacity_never_allocates_a_slot() {
        let mut pool = Pool::with_capacity(0);
        assert!(pool.is_empty());
        assert_eq!(pool.capacity(), 0);
        assert_eq!(pool.alloc(7u8), Err(7));
    }

    #[test]
    fn most_recently_freed_slot_is_reused_first() {
        let mut pool = Pool::with_capacity(3);
        let h0 = pool.alloc(order(1, 1)).unwrap();
        let h1 = pool.alloc(order(2, 2)).unwrap();
        let _h2 = pool.alloc(order(3, 3)).unwrap();
        assert_eq!(pool.free(h1), Some(order(2, 2)));
        assert_eq!(pool.free(h0), Some(order(1, 1)));
        assert_eq!(pool.len(), 1);
        let first = pool.alloc(order(4, 4)).unwrap();
        let second = pool.alloc(order(5, 5)).unwrap();
        assert_eq!((first.index, first.generation), (0, 1));
        assert_eq!((second.index, second.generation), (1, 1));
        assert!(pool.alloc(order(6, 6)).is_err());
    }

    #[test]
    fn stale_handle_cannot_reach_the_new_occupant() {
        let mut pool = Pool::with_capacity(2);
        let old = pool.alloc(order(1, 100)).unwrap();
        assert_eq!(pool.free(old), Some(order(1, 100)));
        assert_eq!(pool.free(old), None, "double free is rejected");
        let new = pool.alloc(order(2, 200)).unwrap();
        assert_eq!(new.index, old.index);
        assert_ne!(new.generation, old.generation);
        assert_eq!(pool.get(old), None);
        assert!(pool.get_mut(old).is_none());
        assert_eq!(pool.free(old), None);
        assert_eq!(pool.get(new), Some(&order(2, 200)));
        assert_eq!(pool.len(), 1);
    }

    #[test]
    fn invalid_handles_change_nothing() {
        let mut pool = Pool::with_capacity(2);
        let live = pool.alloc(order(1, 5)).unwrap();
        let out_of_range = Handle {
            index: 99,
            generation: 0,
        };
        let vacant_slot = Handle {
            index: 1,
            generation: 0,
        };
        assert_eq!(pool.get(out_of_range), None);
        assert_eq!(pool.free(out_of_range), None);
        assert_eq!(pool.free(vacant_slot), None);
        assert_eq!(pool.len(), 1);
        let next = pool.alloc(order(2, 6)).unwrap();
        assert_eq!(next.index, 1, "the free list was not disturbed");
        assert_eq!(pool.get(live), Some(&order(1, 5)));
    }

    #[test]
    fn get_mut_updates_the_order_in_place() {
        let mut pool = Pool::with_capacity(2);
        let h = pool.alloc(order(9, 50)).unwrap();
        pool.get_mut(h).unwrap().qty -= 20;
        assert_eq!(pool.get(h), Some(&order(9, 30)));
        assert_eq!(pool.free(h).map(|o| o.qty), Some(30));
        assert!(pool.is_empty());
    }

    #[test]
    fn many_allocate_free_cycles_keep_the_same_capacity() {
        let mut pool = Pool::with_capacity(4);
        let mut live = Vec::new();
        for round in 0..100u64 {
            while let Ok(h) = pool.alloc(order(round, round)) {
                live.push(h);
            }
            assert_eq!(live.len(), 4);
            assert_eq!(pool.len(), 4);
            for h in live.drain(..) {
                assert!(pool.free(h).is_some());
            }
            assert!(pool.is_empty());
            assert_eq!(pool.capacity(), 4);
        }
        let h = pool.alloc(order(0, 0)).unwrap();
        assert_eq!(h.generation, 100);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** keep all slots in one `Vec` that is filled once. A vacant slot stores the index of
the next vacant slot, so the free list costs no extra memory and no allocation. `alloc` pops
the head, `free` pushes the freed slot as the new head.

**Complexity:** `O(n)` time and `O(n)` space to build the pool, `O(1)` for every other call.

**Rust concepts:**
- `Vec::with_capacity` reserves the memory once. Pushing exactly `capacity` slots never
  reallocates.
- An `enum` slot makes the two states explicit: a slot cannot hold a value and a free-list link
  at once, so there is no `unsafe` and no uninitialized memory.
- [`std::mem::replace`](https://doc.rust-lang.org/std/mem/fn.replace.html) swaps a slot out
  through `&mut self` without cloning the value. If the handle turns out to be stale, the old
  slot is put back.
- A generation counter turns use-after-free of a handle into a clean `None` (the same idea as
  the generational indexes in game-engine libraries). A pool of raw pointers would have to
  trust the caller instead.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handle {
    pub index: usize,
    pub generation: u32,
}

enum Slot<T> {
    Occupied {
        value: T,
        generation: u32,
    },
    Vacant {
        next_free: Option<usize>,
        generation: u32,
    },
}

pub struct Pool<T> {
    slots: Vec<Slot<T>>,
    free_head: Option<usize>,
    len: usize,
}

impl<T> Pool<T> {
    pub fn with_capacity(capacity: usize) -> Self {
        let mut slots = Vec::with_capacity(capacity);
        for index in 0..capacity {
            let next_free = (index + 1 < capacity).then_some(index + 1);
            slots.push(Slot::Vacant {
                next_free,
                generation: 0,
            });
        }
        Pool {
            slots,
            free_head: (capacity > 0).then_some(0),
            len: 0,
        }
    }

    pub fn alloc(&mut self, value: T) -> Result<Handle, T> {
        let Some(index) = self.free_head else {
            return Err(value);
        };
        let Slot::Vacant {
            next_free,
            generation,
        } = self.slots[index]
        else {
            unreachable!("the free list only links vacant slots");
        };
        self.free_head = next_free;
        self.slots[index] = Slot::Occupied { value, generation };
        self.len += 1;
        Ok(Handle { index, generation })
    }

    pub fn free(&mut self, handle: Handle) -> Option<T> {
        let slot = self.slots.get_mut(handle.index)?;
        let vacated = Slot::Vacant {
            next_free: self.free_head,
            generation: handle.generation.wrapping_add(1),
        };
        match std::mem::replace(slot, vacated) {
            Slot::Occupied { value, generation } if generation == handle.generation => {
                self.free_head = Some(handle.index);
                self.len -= 1;
                Some(value)
            }
            untouched => {
                *slot = untouched;
                None
            }
        }
    }

    pub fn get(&self, handle: Handle) -> Option<&T> {
        match self.slots.get(handle.index)? {
            Slot::Occupied { value, generation } if *generation == handle.generation => Some(value),
            _ => None,
        }
    }

    pub fn get_mut(&mut self, handle: Handle) -> Option<&mut T> {
        match self.slots.get_mut(handle.index)? {
            Slot::Occupied { value, generation } if *generation == handle.generation => Some(value),
            _ => None,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn capacity(&self) -> usize {
        self.slots.len()
    }
}
```

Full tested solution: [`src/solutions/p0910_object_pool_free_list.rs`](../src/solutions/p0910_object_pool_free_list.rs)

</details>
