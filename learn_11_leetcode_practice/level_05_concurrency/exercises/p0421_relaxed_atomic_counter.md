# Problem 0421: Request Metrics with Relaxed Atomics

- **Difficulty:** Medium
- **Topics:** `AtomicU64`, `fetch_add`, `fetch_max`, `swap`, `Ordering::Relaxed`, lost updates
- **Source:** Original · [`std::sync::atomic`](https://doc.rust-lang.org/std/sync/atomic/index.html), [The Rustonomicon: Atomics](https://doc.rust-lang.org/nomicon/atomics.html)

## Real-world context

**From interviews:** a Rust interview that covers atomics next to Send/Sync and an SPSC ring
buffer ([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

The standard first atomics question is a shared counter. The follow-up is which `Ordering` it
needs. Request counters, byte counters and highest-latency-seen gauges in an RPC gateway are
the textbook case where `Relaxed` is correct and anything stronger is wasted work.

## Problem

`Metrics` collects statistics about HTTP requests from many threads without any lock. Every
counter is an `AtomicU64`, and every operation uses `Ordering::Relaxed`. Implement:

```text
pub fn new() -> Self
pub fn record(&self, status: u16, bytes: u64, latency_ms: u64)
pub fn snapshot(&self) -> Snapshot
pub fn take(&self) -> Snapshot

pub struct Snapshot {
    pub requests: u64,        // number of record calls
    pub client_errors: u64,   // status 400..=499
    pub server_errors: u64,   // status 500 and above
    pub bytes: u64,           // sum of bytes
    pub max_latency_ms: u64,  // largest latency_ms
}
```

- `record` counts the request, classifies `status` (anything below 400 is neither a client nor
  a server error), adds `bytes` and raises the maximum latency if `latency_ms` is larger.
- `snapshot` reads the five counters and leaves them unchanged.
- `take` reads each counter and resets it to zero in one atomic step per counter. A metrics
  exporter calls it every few seconds. No recorded request may be lost or counted in two
  snapshots, even when `take` runs while other threads call `record`.
- A new `Metrics` is all zeros.

Why `Relaxed` is enough: the counters do not publish any other data. Nobody reads
`requests > 0` and then expects some other memory to be ready. Atomicity of each read-modify-write
is all that is needed, and `Relaxed` still gives that. Totals read after `join` are exact
because `join` itself orders everything the thread did before it.

## Examples

```text
record(200, 512, 12);  record(404, 90, 30);  record(503, 0, 250);  record(302, 10, 5)
snapshot() -> Snapshot { requests: 4, client_errors: 1, server_errors: 1,
                         bytes: 612, max_latency_ms: 250 }

take() -> the same snapshot as above, and then
take() -> Snapshot { requests: 0, client_errors: 0, server_errors: 0, bytes: 0, max_latency_ms: 0 }
```

## Constraints

- No `Mutex`, no `RwLock`, no `SeqCst`: use `Ordering::Relaxed`.
- Do not write `counter.store(counter.load(..) + 1, ..)`. Two threads can both read the old
  value, and one of the increments is lost.
- The five counters are not one consistent cut: while other threads record, a `snapshot` can
  show a request in `requests` whose bytes are not in `bytes` yet. Each counter on its own is
  exact, and that is the contract.

## Hints

1. `AtomicU64::fetch_add(n, Ordering::Relaxed)` adds and returns the previous value in one
   indivisible step.
2. `fetch_max` is the same idea for "keep the largest value".
3. `swap(0, Ordering::Relaxed)` reads the old value and writes zero in one indivisible step.

## Starter code

Write your code in [`src/practice/p0421_relaxed_atomic_counter.rs`](../src/practice/p0421_relaxed_atomic_counter.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0421
```

```rust
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub requests: u64,
    pub client_errors: u64,
    pub server_errors: u64,
    pub bytes: u64,
    pub max_latency_ms: u64,
}

pub struct Metrics {}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}

impl Metrics {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn record(&self, status: u16, bytes: u64, latency_ms: u64) {
        todo!("Write your solution here")
    }

    pub fn snapshot(&self) -> Snapshot {
        todo!("Write your solution here")
    }

    pub fn take(&self) -> Snapshot {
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

    fn merge(a: Snapshot, b: Snapshot) -> Snapshot {
        Snapshot {
            requests: a.requests + b.requests,
            client_errors: a.client_errors + b.client_errors,
            server_errors: a.server_errors + b.server_errors,
            bytes: a.bytes + b.bytes,
            max_latency_ms: a.max_latency_ms.max(b.max_latency_ms),
        }
    }

    /// Request number `i` of a synthetic workload: a status, a size and a latency.
    fn request(i: u64) -> (u16, u64, u64) {
        let status = match i % 4 {
            0 => 200,
            1 => 404,
            2 => 503,
            _ => 302,
        };
        (status, 100 + i % 7, i % 997)
    }

    #[test]
    fn a_new_metrics_is_all_zeros() {
        assert_eq!(Metrics::new().snapshot(), Snapshot::default());
    }

    #[test]
    fn example_four_requests() {
        let metrics = Metrics::new();
        metrics.record(200, 512, 12);
        metrics.record(404, 90, 30);
        metrics.record(503, 0, 250);
        metrics.record(302, 10, 5);
        let expected = Snapshot {
            requests: 4,
            client_errors: 1,
            server_errors: 1,
            bytes: 612,
            max_latency_ms: 250,
        };
        assert_eq!(metrics.snapshot(), expected);
        assert_eq!(metrics.snapshot(), expected);
    }

    #[test]
    fn status_boundaries_are_classified_correctly() {
        let metrics = Metrics::default();
        for status in [399, 400, 499, 500, 599, 600] {
            metrics.record(status, 0, 0);
        }
        let snap = metrics.snapshot();
        assert_eq!(snap.requests, 6);
        assert_eq!(snap.client_errors, 2);
        assert_eq!(snap.server_errors, 3);
    }

    #[test]
    fn take_returns_the_counts_and_resets_them() {
        let metrics = Metrics::new();
        metrics.record(500, 64, 80);
        metrics.record(200, 36, 20);
        let first = metrics.take();
        assert_eq!(first.requests, 2);
        assert_eq!(first.bytes, 100);
        assert_eq!(first.max_latency_ms, 80);
        assert_eq!(metrics.take(), Snapshot::default());
        metrics.record(200, 1, 5);
        assert_eq!(metrics.snapshot().max_latency_ms, 5);
    }

    #[test]
    fn eight_threads_lose_no_updates() {
        const THREADS: u64 = 8;
        const PER_THREAD: u64 = 10_000;
        let metrics = Metrics::new();
        thread::scope(|s| {
            for t in 0..THREADS {
                let metrics = &metrics;
                s.spawn(move || {
                    for i in 0..PER_THREAD {
                        let (status, bytes, latency) = request(t * PER_THREAD + i);
                        metrics.record(status, bytes, latency);
                    }
                });
            }
        });
        let mut expected = Snapshot::default();
        for i in 0..THREADS * PER_THREAD {
            let (status, bytes, latency) = request(i);
            expected.requests += 1;
            expected.client_errors += u64::from((400..500).contains(&status));
            expected.server_errors += u64::from(status >= 500);
            expected.bytes += bytes;
            expected.max_latency_ms = expected.max_latency_ms.max(latency);
        }
        assert_eq!(metrics.snapshot(), expected);
    }

    #[test]
    fn take_while_threads_record_loses_and_duplicates_nothing() {
        const THREADS: u64 = 4;
        const PER_THREAD: u64 = 20_000;
        let metrics = Metrics::new();
        let done = AtomicBool::new(false);
        let drained = thread::scope(|s| {
            let exporter = s.spawn(|| {
                let mut total = Snapshot::default();
                while !done.load(Ordering::Acquire) {
                    total = merge(total, metrics.take());
                    thread::yield_now();
                }
                total
            });
            let recorders: Vec<_> = (0..THREADS)
                .map(|t| {
                    let metrics = &metrics;
                    s.spawn(move || {
                        for i in 0..PER_THREAD {
                            let (status, bytes, latency) = request(t * PER_THREAD + i);
                            metrics.record(status, bytes, latency);
                        }
                    })
                })
                .collect();
            for recorder in recorders {
                recorder.join().unwrap();
            }
            done.store(true, Ordering::Release);
            exporter.join().unwrap()
        });
        let total = merge(drained, metrics.take());
        let mut expected_bytes = 0;
        let mut expected_max = 0;
        for i in 0..THREADS * PER_THREAD {
            let (_, bytes, latency) = request(i);
            expected_bytes += bytes;
            expected_max = expected_max.max(latency);
        }
        assert_eq!(total.requests, THREADS * PER_THREAD);
        assert_eq!(total.client_errors, THREADS * PER_THREAD / 4);
        assert_eq!(total.server_errors, THREADS * PER_THREAD / 4);
        assert_eq!(total.bytes, expected_bytes);
        assert_eq!(total.max_latency_ms, expected_max);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one `AtomicU64` per field. `record` uses `fetch_add` and `fetch_max`, `snapshot` uses
`load`, `take` uses `swap(0)`, all with `Ordering::Relaxed`.

**Rust concepts:**
- An atomic read-modify-write (`fetch_add`, `fetch_max`, `swap`) is indivisible: two threads
  cannot both observe the old value and both write back. Every thread agrees on the order of
  the modifications of one atomic variable, even with `Relaxed`.
- `Relaxed` says nothing about the order of operations on different variables, and that costs
  nothing here: no counter guards another piece of data. Stronger orderings (`Acquire`,
  `Release`, `SeqCst`) exist to build happens-before edges between threads that hand over data.
- `thread::scope` and `JoinHandle::join` create those edges, so a reader that runs after the
  joins sees every increment.
- `take` with `swap(0)` is lossless per counter: each increment lands either before the swap
  (and is returned by it) or after it (and is returned by the next `take`).

```rust
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub requests: u64,
    pub client_errors: u64,
    pub server_errors: u64,
    pub bytes: u64,
    pub max_latency_ms: u64,
}

pub struct Metrics {
    requests: AtomicU64,
    client_errors: AtomicU64,
    server_errors: AtomicU64,
    bytes: AtomicU64,
    max_latency_ms: AtomicU64,
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}

impl Metrics {
    pub fn new() -> Self {
        Self {
            requests: AtomicU64::new(0),
            client_errors: AtomicU64::new(0),
            server_errors: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            max_latency_ms: AtomicU64::new(0),
        }
    }

    pub fn record(&self, status: u16, bytes: u64, latency_ms: u64) {
        self.requests.fetch_add(1, Ordering::Relaxed);
        if (400..500).contains(&status) {
            self.client_errors.fetch_add(1, Ordering::Relaxed);
        } else if status >= 500 {
            self.server_errors.fetch_add(1, Ordering::Relaxed);
        }
        self.bytes.fetch_add(bytes, Ordering::Relaxed);
        self.max_latency_ms.fetch_max(latency_ms, Ordering::Relaxed);
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            requests: self.requests.load(Ordering::Relaxed),
            client_errors: self.client_errors.load(Ordering::Relaxed),
            server_errors: self.server_errors.load(Ordering::Relaxed),
            bytes: self.bytes.load(Ordering::Relaxed),
            max_latency_ms: self.max_latency_ms.load(Ordering::Relaxed),
        }
    }

    pub fn take(&self) -> Snapshot {
        Snapshot {
            requests: self.requests.swap(0, Ordering::Relaxed),
            client_errors: self.client_errors.swap(0, Ordering::Relaxed),
            server_errors: self.server_errors.swap(0, Ordering::Relaxed),
            bytes: self.bytes.swap(0, Ordering::Relaxed),
            max_latency_ms: self.max_latency_ms.swap(0, Ordering::Relaxed),
        }
    }
}
```

Full tested solution: [`src/solutions/p0421_relaxed_atomic_counter.rs`](../src/solutions/p0421_relaxed_atomic_counter.rs)

</details>
