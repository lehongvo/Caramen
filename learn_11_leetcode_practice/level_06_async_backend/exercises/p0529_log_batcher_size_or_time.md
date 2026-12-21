# Problem 0529: A Log Batcher That Flushes on Size or Time

- **Difficulty:** Medium
- **Topics:** `tokio::select!`, `mpsc::Receiver`, `sleep_until`, batching, `std::mem::take`, paused test clock
- **Source:** Original · [`tokio::select!`](https://docs.rs/tokio/latest/tokio/macro.select.html), [`tokio::sync::mpsc`](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html)

## Real-world context

**From interviews:** a log batcher is one of the scratch-building problems in a list of
interview notes ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

A gateway writes one log line per request. Shipping each line to the log store on its own costs
far more than shipping 500 at a time, but a quiet service must not keep its last few lines in
memory for minutes. Batchers in logging agents and database writers flush on size or on time.

## Problem

Implement the task body of a log batcher:

```text
pub async fn batch_logs<F, Fut>(
    mut lines: mpsc::Receiver<String>,
    max_size: usize,
    max_wait: Duration,
    mut flush: F,
) where
    F: FnMut(Vec<String>) -> Fut,
    Fut: Future<Output = ()>,
```

It reads lines from `lines`, collects them into a batch and hands each batch to `flush(batch).await`.

- A batch holds lines in arrival order.
- **Size.** As soon as a batch holds `max_size` lines, flush it.
- **Time.** Otherwise flush the batch `max_wait` after the **first** line of that batch arrived.
  Later lines do not move the deadline: the oldest line waits at most `max_wait`.
- **Close.** When the channel is closed (every sender dropped) and its buffered lines are read,
  flush the lines that are left, if any, and return.
- Never call `flush` with an empty batch, and flush every line exactly once.
- `flush` is awaited before the next line is read. After a flush the next line starts a new batch
  with a new deadline.

## Examples

```text
max_size = 3, max_wait = 5 s
req1, req2, req3 arrive at 0 s   -> flush [req1, req2, req3] at 0 s   (size)
req4 at 1 s, req5 at 3 s         -> flush [req4, req5] at 6 s          (1 s + 5 s)
req6 at 20 s, channel closed 21 s -> flush [req6] at 21 s              (close)

max_size = 2, max_wait = 5 s
req1 at 0 s, req2 at 1 s         -> flush [req1, req2] at 1 s          (size; the 5 s timer is gone)
req3 at 7 s                      -> flush [req3] at 12 s               (7 s + 5 s)
```

## Constraints

- `max_size >= 1` and `max_wait > 0`.
- In the tests no line arrives at exactly the instant a deadline expires.
- The tests run on Tokio's paused clock, so the times above are exact.

## Hints

1. Wait for two things at once with `tokio::select!`: the next line from `lines.recv()` and the
   deadline `sleep_until(deadline)`.
2. A `select!` branch can have a precondition, `if <bool>`: use it to switch the timer off while
   the batch is empty, because there is nothing to flush then.
3. Set the deadline when the first line of a batch arrives. `std::mem::take(&mut batch)` moves
   the batch out and leaves an empty `Vec` behind.

## Starter code

Write your code in [`src/practice/p0529_log_batcher_size_or_time.rs`](../src/practice/p0529_log_batcher_size_or_time.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0529
```

```rust
use std::future::Future;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep_until};

pub async fn batch_logs<F, Fut>(
    mut lines: mpsc::Receiver<String>,
    max_size: usize,
    max_wait: Duration,
    mut flush: F,
) where
    F: FnMut(Vec<String>) -> Fut,
    Fut: Future<Output = ()>,
{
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
    use std::sync::{Arc, Mutex};
    use tokio::time::sleep;

    /// Runs a test body on a single-threaded runtime with a paused clock. This is what
    /// `#[tokio::test(start_paused = true)]` expands to, written out as a plain `#[test]`, plus a
    /// time limit: a body that waits forever fails (the paused clock makes the limit free)
    /// instead of hanging the test run.
    fn run_paused<F: std::future::Future>(body: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .start_paused(true)
            .build()
            .expect("failed to build the test runtime")
            .block_on(async {
                tokio::time::timeout(std::time::Duration::from_secs(86_400), body)
                    .await
                    .expect("the test body never finished: is something waiting forever?")
            })
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// One expected flush: the time in ms after the start and the lines.
    fn flush_at(at_ms: u64, lines: &[&str]) -> (Duration, Vec<String>) {
        (ms(at_ms), lines.iter().map(|l| l.to_string()).collect())
    }

    /// Sends `script` (send time in ms, line) into `batch_logs`, drops the sender at `close_at_ms`
    /// and returns every flush with the time at which it happened.
    async fn run(
        max_size: usize,
        max_wait_ms: u64,
        script: &[(u64, &str)],
        close_at_ms: u64,
    ) -> Vec<(Duration, Vec<String>)> {
        let (tx, rx) = mpsc::channel(64);
        let start = Instant::now();
        let flushed = Arc::new(Mutex::new(Vec::new()));
        let sink = {
            let flushed = Arc::clone(&flushed);
            move |batch: Vec<String>| {
                let flushed = Arc::clone(&flushed);
                async move {
                    flushed.lock().unwrap().push((start.elapsed(), batch));
                }
            }
        };
        let batcher = tokio::spawn(batch_logs(rx, max_size, ms(max_wait_ms), sink));
        for &(at_ms, line) in script {
            sleep_until(start + ms(at_ms)).await;
            tx.send(line.to_string()).await.unwrap();
        }
        sleep_until(start + ms(close_at_ms)).await;
        drop(tx);
        batcher.await.unwrap();
        flushed.lock().unwrap().clone()
    }

    #[test]
    fn a_full_batch_is_flushed_at_once() {
        run_paused(async {
            let script = [
                (0, "req1"),
                (0, "req2"),
                (0, "req3"),
                (0, "req4"),
                (0, "req5"),
                (0, "req6"),
                (0, "req7"),
            ];
            let flushes = run(3, 10_000, &script, 100).await;
            assert_eq!(
                flushes,
                [
                    flush_at(0, &["req1", "req2", "req3"]),
                    flush_at(0, &["req4", "req5", "req6"]),
                    flush_at(100, &["req7"]), // the rest goes out when the channel closes
                ]
            );
        })
    }

    #[test]
    fn the_deadline_counts_from_the_first_line_of_the_batch() {
        run_paused(async {
            let script = [
                (0, "req1"),
                (0, "req2"),
                (0, "req3"),
                (1000, "req4"),
                (3000, "req5"),
                (20_000, "req6"),
            ];
            let flushes = run(3, 5000, &script, 21_000).await;
            assert_eq!(
                flushes,
                [
                    flush_at(0, &["req1", "req2", "req3"]),
                    flush_at(6000, &["req4", "req5"]), // 1 s + 5 s, req5 did not postpone it
                    flush_at(21_000, &["req6"]),
                ]
            );
        })
    }

    #[test]
    fn an_idle_batcher_flushes_nothing() {
        run_paused(async {
            assert!(run(10, 1000, &[], 60_000).await.is_empty());
        })
    }

    #[test]
    fn every_batch_gets_its_own_deadline() {
        run_paused(async {
            let script = [(0, "req1"), (6000, "req2")];
            let flushes = run(10, 5000, &script, 30_000).await;
            assert_eq!(
                flushes,
                [flush_at(5000, &["req1"]), flush_at(11_000, &["req2"])]
            );
        })
    }

    #[test]
    fn closing_the_channel_flushes_the_remaining_lines_at_once() {
        run_paused(async {
            let script = [(0, "req1"), (100, "req2")];
            let flushes = run(10, 10_000, &script, 1000).await;
            assert_eq!(flushes, [flush_at(1000, &["req1", "req2"])]);
        })
    }

    #[test]
    fn a_size_flush_cancels_the_pending_deadline() {
        run_paused(async {
            let script = [(0, "req1"), (1000, "req2"), (7000, "req3")];
            let flushes = run(2, 5000, &script, 30_000).await;
            assert_eq!(
                flushes,
                [
                    flush_at(1000, &["req1", "req2"]),
                    // The old deadline (5 s) has passed, but req3 starts a new batch with its own.
                    flush_at(12_000, &["req3"]),
                ]
            );
        })
    }

    #[test]
    fn a_batch_size_of_one_flushes_every_line_immediately() {
        run_paused(async {
            let script = [(0, "req1"), (10, "req2"), (20, "req3")];
            let flushes = run(1, 5000, &script, 100).await;
            assert_eq!(
                flushes,
                [
                    flush_at(0, &["req1"]),
                    flush_at(10, &["req2"]),
                    flush_at(20, &["req3"]),
                ]
            );
        })
    }

    #[test]
    fn lines_buffered_in_the_channel_are_not_lost_on_close() {
        run_paused(async {
            let (tx, rx) = mpsc::channel(8);
            for i in 1..=5 {
                tx.send(format!("req{i}")).await.unwrap();
            }
            drop(tx); // closed before the batcher has read anything
            let flushed = Arc::new(Mutex::new(Vec::new()));
            let sink = {
                let flushed = Arc::clone(&flushed);
                move |batch: Vec<String>| {
                    let flushed = Arc::clone(&flushed);
                    async move {
                        flushed.lock().unwrap().push(batch);
                    }
                }
            };
            batch_logs(rx, 2, ms(1000), sink).await;
            sleep(ms(1)).await;
            let flushed = flushed.lock().unwrap().clone();
            assert_eq!(
                flushed,
                [vec!["req1", "req2"], vec!["req3", "req4"], vec!["req5"]]
            );
        })
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one loop with two events: a new line, or the deadline of the current batch. The
deadline is set when the batch gets its first line and is only armed while the batch is not
empty, so a size flush cancels it implicitly and an empty batch never flushes.

**Rust concepts:**
- [`tokio::select!`](https://docs.rs/tokio/latest/tokio/macro.select.html) with a branch
  precondition (`, if cond`) and `biased;`, which checks the timer branch first, so a batch that
  is overdue is flushed before newer lines are added to it.
- `lines.recv()` is cancel safe: when the timer branch wins, no line is lost.
- [`std::mem::take`](https://doc.rust-lang.org/std/mem/fn.take.html) hands the full batch to
  `flush` without cloning.
- The generic `F: FnMut(Vec<String>) -> Fut` lets the caller pass an async sink without boxing.

```rust
use std::future::Future;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep_until};

pub async fn batch_logs<F, Fut>(
    mut lines: mpsc::Receiver<String>,
    max_size: usize,
    max_wait: Duration,
    mut flush: F,
) where
    F: FnMut(Vec<String>) -> Fut,
    Fut: Future<Output = ()>,
{
    let mut batch: Vec<String> = Vec::new();
    // Only meaningful while `batch` is not empty.
    let mut deadline = Instant::now();
    loop {
        tokio::select! {
            biased;
            () = sleep_until(deadline), if !batch.is_empty() => {
                flush(std::mem::take(&mut batch)).await;
            }
            next = lines.recv() => match next {
                Some(line) => {
                    if batch.is_empty() {
                        deadline = Instant::now() + max_wait;
                    }
                    batch.push(line);
                    if batch.len() >= max_size {
                        flush(std::mem::take(&mut batch)).await;
                    }
                }
                None => break,
            },
        }
    }
    if !batch.is_empty() {
        flush(batch).await;
    }
}
```

Full tested solution: [`src/solutions/p0529_log_batcher_size_or_time.rs`](../src/solutions/p0529_log_batcher_size_or_time.rs)

</details>
