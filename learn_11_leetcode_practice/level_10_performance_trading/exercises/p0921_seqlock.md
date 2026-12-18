# Problem 0921: A Seqlock for Fast Readers

- **Difficulty:** Hard
- **Topics:** seqlock, `AtomicU64`, `fence`, `Ordering::{Acquire, Release, Relaxed}`, single writer, const generics
- **Source:** Original · [`std::sync::atomic::fence`](https://doc.rust-lang.org/std/sync/atomic/fn.fence.html), [The Rustonomicon: Atomics](https://doc.rust-lang.org/nomicon/atomics.html), [`std::sync::atomic::Ordering`](https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html)

## Real-world context

**From interviews:** a write-up of how Rust interviews go lists atomics and an SPSC ring buffer among the topics
([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

A pricing thread publishes the best bid and offer many times a second while dozens of
strategy threads read it. A seqlock lets every reader copy the quote without taking a lock or
writing to shared memory, and it never blocks the writer.

## Problem

Build a seqlock for a payload of `N` `u64` words, such as `[bid_ticks, bid_size, ask_ticks,
ask_size]`. `seqlock` returns one `Writer` and a `Reader` that can be cloned for more
reader threads:

```text
pub fn seqlock<const N: usize>(initial: [u64; N]) -> (Writer<N>, Reader<N>)
Writer::write(&mut self, data: [u64; N])
Reader::try_read(&self) -> Option<[u64; N]>
Reader::read(&self) -> [u64; N]
Reader::version(&self) -> u64
```

The shared state is a sequence counter `seq: AtomicU64` and `words: [AtomicU64; N]`. The
protocol:

- `write` makes `seq` odd, stores the words, then makes `seq` even again (each write adds 2 in
  total). An odd `seq` means "a write is in progress".
- `try_read` makes one attempt. It returns `None` if `seq` was odd before the copy or changed
  during it, and `Some(words)` otherwise. A `Some` is always a snapshot of one single `write`
  (or of `initial`), never a mix of two.
- `read` calls `try_read` in a loop until it succeeds.
- `version` returns the number of completed writes, which is `seq / 2`.

The words are atomics (not a plain array behind an `UnsafeCell`) because a reader may load
them while the writer stores them. With non-atomic memory that overlap is a data race, which
is undefined behaviour even when the reader throws the result away. With relaxed atomics it is
well defined, and the sequence counter plus two fences decide whether the copy is usable. The
`&mut self` on `write` keeps the writer unique, so no `unsafe` is needed at all.

Choose the orderings and fences yourself and explain them in comments.

## Examples

```text
let (mut writer, reader) = seqlock([7, 8, 9]);
reader.read()         -> [7, 8, 9]      reader.version() -> 0
writer.write([1, 2, 3]);
reader.read()         -> [1, 2, 3]      reader.version() -> 1
reader.try_read()     -> Some([1, 2, 3])        (no write is running)

writer thread: write([i; 4]) for i in 1..=20_000
reader thread: every read() is [x, x, x, x] for one x, and x never decreases
```

## Constraints

- `N` may be 0.
- One writer thread and any number of reader threads. A reader never writes to shared memory.
- Readers may spin while a write is in progress. Writes never wait for readers.
- `seq` is a `u64`, so it cannot wrap in practice.

## Hints

1. Writer: store `seq + 1` (relaxed), `fence(Release)`, store the words (relaxed), store
   `seq + 2` with `Release`. Only the writer changes `seq`, so it can load it relaxed.
2. Reader: load `seq` with `Acquire`, load the words (relaxed), `fence(Acquire)`, load `seq`
   again (relaxed). The copy is good only if both loads gave the same even number.
3. `[AtomicU64; N]::each_ref().map(|w| w.load(Ordering::Relaxed))` copies all words in one
   expression.

## Starter code

Write your code in [`src/practice/p0921_seqlock.rs`](../src/practice/p0921_seqlock.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0921
```

```rust
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering, fence};

struct SeqLock<const N: usize> {}

pub struct Writer<const N: usize> {
    shared: Arc<SeqLock<N>>,
}

#[derive(Clone)]
pub struct Reader<const N: usize> {
    shared: Arc<SeqLock<N>>,
}

pub fn seqlock<const N: usize>(initial: [u64; N]) -> (Writer<N>, Reader<N>) {
    todo!("Write your solution here")
}

impl<const N: usize> Writer<N> {
    pub fn write(&mut self, data: [u64; N]) {
        todo!("Write your solution here")
    }
}

impl<const N: usize> Reader<N> {
    pub fn try_read(&self) -> Option<[u64; N]> {
        todo!("Write your solution here")
    }

    pub fn read(&self) -> [u64; N] {
        todo!("Write your solution here")
    }

    pub fn version(&self) -> u64 {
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
    use std::sync::atomic::AtomicBool;
    use std::thread;

    /// Sets the flag if the thread that owns the guard panics, so the other threads stop waiting.
    struct AbortOnPanic<'a>(&'a AtomicBool);

    impl Drop for AbortOnPanic<'_> {
        fn drop(&mut self) {
            if thread::panicking() {
                self.0.store(true, Ordering::SeqCst);
            }
        }
    }

    #[test]
    fn example_initial_and_updated_values() {
        let (mut writer, reader) = seqlock([7, 8, 9]);
        assert_eq!(reader.read(), [7, 8, 9]);
        assert_eq!(reader.version(), 0);
        writer.write([1, 2, 3]);
        assert_eq!(reader.read(), [1, 2, 3]);
        assert_eq!(reader.version(), 1);
        assert_eq!(reader.try_read(), Some([1, 2, 3]));
    }

    #[test]
    fn version_counts_completed_writes() {
        let (mut writer, reader) = seqlock([0; 2]);
        for i in 1..=10 {
            writer.write([i, i * 2]);
            assert_eq!(reader.version(), i);
            assert_eq!(reader.read(), [i, i * 2]);
        }
    }

    #[test]
    fn try_read_succeeds_when_no_write_is_running() {
        let (_writer, reader) = seqlock([5, 6]);
        assert_eq!(reader.try_read(), Some([5, 6]));
        assert_eq!(reader.try_read(), Some([5, 6]));
    }

    #[test]
    fn cloned_readers_see_the_same_value() {
        let (mut writer, reader) = seqlock([0u64; 4]);
        let second = reader.clone();
        writer.write([10, 20, 30, 40]);
        assert_eq!(reader.read(), second.read());
        assert_eq!(second.version(), 1);
    }

    #[test]
    fn empty_payload_still_counts_writes() {
        let (mut writer, reader) = seqlock::<0>([]);
        assert_eq!(reader.read(), []);
        writer.write([]);
        assert_eq!((reader.read(), reader.version()), ([], 1));
    }

    #[test]
    fn readers_never_see_a_torn_quote() {
        const WRITES: u64 = 20_000;
        const READERS: usize = 3;
        let (mut writer, reader) = seqlock([0u64; 8]);
        let aborted = AtomicBool::new(false);
        thread::scope(|s| {
            for _ in 0..READERS {
                let reader = reader.clone();
                let aborted = &aborted;
                s.spawn(move || {
                    let _guard = AbortOnPanic(aborted);
                    let mut last = 0;
                    while last < WRITES && !aborted.load(Ordering::SeqCst) {
                        let words = reader.read();
                        assert!(words.iter().all(|&w| w == words[0]), "torn read: {words:?}");
                        assert!(words[0] >= last, "went back from {last} to {}", words[0]);
                        last = words[0];
                    }
                });
            }
            s.spawn(|| {
                let _guard = AbortOnPanic(&aborted);
                for i in 1..=WRITES {
                    writer.write([i; 8]);
                }
            });
        });
        assert_eq!(reader.read(), [WRITES; 8]);
        assert_eq!(reader.version(), WRITES);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a reader accepts a copy only if the counter was even and unchanged around it, which
proves that no write overlapped the copy. The orderings make that proof valid.

**Rust concepts:**
- The final `Release` store of `seq + 2` pairs with the reader's first `Acquire` load: a reader
  that sees the even number also sees every word stored before it.
- The `fence(Release)` after the odd store makes sure that the new words cannot become visible
  to a reader before the odd counter does. The reader's `fence(Acquire)` before the second
  load of `seq` makes sure the word loads cannot be moved after it. Together they guarantee: if
  a reader saw any word of a write, the second `seq` load sees that the counter has changed.
- [`fence`](https://doc.rust-lang.org/std/sync/atomic/fn.fence.html) is a standalone
  synchronization point that orders the relaxed loads and stores around it.
- Why not `Ordering::SeqCst` everywhere? It would be correct and slower. The point of a seqlock
  is that the read path needs no read-modify-write and no store, so the reader's cache lines
  stay shared.
- `&mut self` on `write` is the single-writer rule written as a type. Cloning `Reader` is
  fine because readers only load.

```rust
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering, fence};

struct SeqLock<const N: usize> {
    seq: AtomicU64,
    words: [AtomicU64; N],
}

pub struct Writer<const N: usize> {
    shared: Arc<SeqLock<N>>,
}

#[derive(Clone)]
pub struct Reader<const N: usize> {
    shared: Arc<SeqLock<N>>,
}

pub fn seqlock<const N: usize>(initial: [u64; N]) -> (Writer<N>, Reader<N>) {
    let shared = Arc::new(SeqLock {
        seq: AtomicU64::new(0),
        words: initial.map(AtomicU64::new),
    });
    (
        Writer {
            shared: Arc::clone(&shared),
        },
        Reader { shared },
    )
}

impl<const N: usize> Writer<N> {
    pub fn write(&mut self, data: [u64; N]) {
        let lock = &*self.shared;
        // Only this thread ever stores to `seq`, so a relaxed load sees our own last store.
        let seq = lock.seq.load(Ordering::Relaxed);
        // Odd: a write is in progress.
        lock.seq.store(seq + 1, Ordering::Relaxed);
        // Keeps the word stores below from becoming visible before the odd counter.
        fence(Ordering::Release);
        for (word, value) in lock.words.iter().zip(data) {
            word.store(value, Ordering::Relaxed);
        }
        // Even again. Release publishes the words to a reader that loads this value with Acquire.
        lock.seq.store(seq + 2, Ordering::Release);
    }
}

impl<const N: usize> Reader<N> {
    pub fn try_read(&self) -> Option<[u64; N]> {
        let lock = &*self.shared;
        let before = lock.seq.load(Ordering::Acquire);
        if before & 1 == 1 {
            return None;
        }
        let data = lock
            .words
            .each_ref()
            .map(|word| word.load(Ordering::Relaxed));
        // Keeps the word loads above from being reordered after the check below.
        fence(Ordering::Acquire);
        let after = lock.seq.load(Ordering::Relaxed);
        (before == after).then_some(data)
    }

    pub fn read(&self) -> [u64; N] {
        loop {
            if let Some(data) = self.try_read() {
                return data;
            }
            std::hint::spin_loop();
        }
    }

    pub fn version(&self) -> u64 {
        self.shared.seq.load(Ordering::Acquire) / 2
    }
}
```

Full tested solution: [`src/solutions/p0921_seqlock.rs`](../src/solutions/p0921_seqlock.rs)

</details>
