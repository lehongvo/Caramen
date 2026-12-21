# Problem 1021: Ordered Parallel Block Fetch

- **Difficulty:** Medium
- **Topics:** `JoinSet`, bounded concurrency, reorder buffer (`BTreeMap`), `mpsc` backpressure, error ordering, paused test clock
- **Source:** Original · [`tokio::task::JoinSet`](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html), [`tokio::sync::mpsc`](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html)

## Real-world context

**From job descriptions:** a Solana data-engineering posting lists slot and transaction datasets,
Geyser ingestion and indexers among the work
([Anza: Software Engineer, Onchain Data](https://jobs.solana.com/companies/anza-2/jobs/62469938-software-engineer-onchain-data)).

An indexer that backfills history asks the RPC node for thousands of blocks. It wants many requests
in flight, but it must write the blocks to its database in block order, because every block's
parent hash is checked against the block before it. The reorder buffer between the fetchers and
the writer is the part that interview rounds ask you to design.

## Problem

**Time box:** 50 minutes.

These types are given:

```text
struct Block { number: u64, hash: [u8; 32], parent_hash: [u8; 32] }
trait BlockSource: Send + Sync + 'static {
    async fn get_block(&self, number: u64) -> Result<Block, String>;   // written with `impl Future + Send`
}
enum BackfillError {
    Source { block: u64, message: String },   // the source failed to return `block`
    ReceiverDropped,                          // nobody is reading `out` any more
}
```

Implement:

```text
pub async fn fetch_ordered<S: BlockSource>(
    source: Arc<S>,
    range: Range<u64>,        // start..end, end excluded
    window: usize,
    out: mpsc::Sender<Block>,
) -> Result<(), BackfillError>
```

1. **Order.** Send the blocks `range.start`, `range.start + 1`, ..., `range.end - 1` to `out`,
   in this order, each exactly once, even though the fetches finish in any order. An empty range
   (`start >= end`) returns `Ok(())` at once and never calls the source.
2. **Window.** Block `n` may be requested only while `n < next_unsent + window`, where
   `next_unsent` is the lowest block that has not been sent to `out` yet. So at most `window`
   blocks are being fetched or are waiting in the reorder buffer at any time, and one slow block
   cannot make the buffer grow without limit. All blocks inside the window are fetched
   concurrently (use `tokio::spawn` through a `JoinSet`). `window == 0` behaves like `1`.
3. **Backpressure.** Sending is `out.send(block).await`. While the consumer is slow and the channel
   is full, the function waits there, and no block outside the window is requested.
4. **Errors.** If `get_block(n)` returns `Err(message)`, every block below `n` is still sent, in
   order, then the function returns `Err(BackfillError::Source { block: n, message })` without
   sending `n` or anything above it. When several blocks fail, the lowest-numbered one is
   reported. Fetches that are still running are cancelled (dropping the `JoinSet` does it).
5. If `out.send` fails because the receiver was dropped, return `Err(BackfillError::ReceiverDropped)`.
6. If a fetch task panics, the panic is passed on to the caller of `fetch_ordered`.

## Examples

```text
range 10..14, window 4; the fetch of block 10 takes 80 ms, 11 takes 60 ms, 12 takes 40 ms, 13 takes 20 ms
  13 arrives first, 10 arrives last; the receiver gets 10, 11, 12, 13 (in this order) and Ok(())

range 100..120, window 4; block 100 takes 500 ms, every other block takes 10 ms
  at t = 0 blocks 100..=103 are requested; nothing above 103 is requested before 500 ms

range 100..110, window 6; block 105 fails at once with "pruned", blocks 100..=104 take 50 ms
  the receiver gets 100, 101, 102, 103, 104; the result is Err(Source { block: 105, message: "pruned" })

range 5..5 -> Ok(()), no request.   range 9..3 -> Ok(()), no request.
```

## Constraints

- `S: 'static`, so `Arc<S>` can move into a spawned task. A `JoinSet<(u64, Result<Block, String>)>`
  keeps the block number with its result.
- The tests use a paused Tokio clock; fetch times in the examples are exact.
- Do not use a lock around the reorder buffer: only the `fetch_ordered` task touches it.

## Follow-ups

1. Why bound the buffer with a window instead of bounding only the number of fetches in flight?
   What happens to memory when one early block is very slow?
2. A block fails because the node returned a transient error. Retry it inside `fetch_ordered`
   (problem 1019 has a client for that). How does a retry in the middle of the window change the
   throughput, and what is head-of-line blocking?
3. After a crash the indexer restarts. Which number do you persist as the checkpoint, and why is
   it safe to fetch and send some blocks twice?
4. How would you hedge the slowest request (ask a second provider after a delay), and what must
   you do with the answer that arrives second?

## Hints

1. Keep two counters, `next_request` and `next_send`, and a `BTreeMap<u64, Result<Block, String>>`
   of results that arrived early.
2. One loop that does one of two things per round works well: if the result for `next_send` is in
   the map, send it; otherwise wait for one more fetch with `JoinSet::join_next`. Start new
   requests at the top of each round while `next_request < next_send + window`.
3. A panic in a task shows up as `Err(JoinError)` from `join_next`; `JoinError::into_panic` and
   `std::panic::resume_unwind` pass it on.

## Starter code

Write your code in [`src/practice/p1021_ordered_parallel_block_fetch.rs`](../src/practice/p1021_ordered_parallel_block_fetch.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1021
```

```rust
use std::collections::BTreeMap;
use std::future::Future;
use std::ops::Range;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::task::JoinSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub number: u64,
    pub hash: [u8; 32],
    pub parent_hash: [u8; 32],
}

pub trait BlockSource: Send + Sync + 'static {
    fn get_block(&self, number: u64) -> impl Future<Output = Result<Block, String>> + Send;
}

#[derive(Debug, PartialEq, Eq)]
pub enum BackfillError {
    Source { block: u64, message: String },
    ReceiverDropped,
}

pub async fn fetch_ordered<S: BlockSource>(
    source: Arc<S>,
    range: Range<u64>,
    window: usize,
    out: mpsc::Sender<Block>,
) -> Result<(), BackfillError> {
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
    use crate::hash::sha256;
    use std::collections::HashMap;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;
    use tokio::time::{Instant, sleep, timeout};

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn hash_of(number: u64) -> [u8; 32] {
        sha256(format!("block-{number}").as_bytes())
    }

    fn block(number: u64) -> Block {
        Block {
            number,
            hash: hash_of(number),
            parent_hash: hash_of(number.wrapping_sub(1)),
        }
    }

    /// Decrements the in-flight counter when the fetch finishes or is dropped.
    struct Flight<'a>(&'a AtomicUsize);

    impl Drop for Flight<'_> {
        fn drop(&mut self) {
            self.0.fetch_sub(1, Ordering::SeqCst);
        }
    }

    struct FakeSource {
        t0: Instant,
        delay: Box<dyn Fn(u64) -> Duration + Send + Sync>,
        failing: HashMap<u64, String>,
        requested: Mutex<Vec<(u64, Duration)>>,
        in_flight: AtomicUsize,
        peak: AtomicUsize,
    }

    impl FakeSource {
        fn new(delay: impl Fn(u64) -> Duration + Send + Sync + 'static) -> Self {
            FakeSource {
                t0: Instant::now(),
                delay: Box::new(delay),
                failing: HashMap::new(),
                requested: Mutex::new(Vec::new()),
                in_flight: AtomicUsize::new(0),
                peak: AtomicUsize::new(0),
            }
        }

        fn failing(mut self, number: u64, message: &str) -> Self {
            self.failing.insert(number, message.to_string());
            self
        }

        fn requested(&self) -> Vec<(u64, Duration)> {
            self.requested.lock().unwrap().clone()
        }

        fn peak(&self) -> usize {
            self.peak.load(Ordering::SeqCst)
        }
    }

    impl BlockSource for FakeSource {
        async fn get_block(&self, number: u64) -> Result<Block, String> {
            self.requested
                .lock()
                .unwrap()
                .push((number, self.t0.elapsed()));
            let now = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
            self.peak.fetch_max(now, Ordering::SeqCst);
            let _flight = Flight(&self.in_flight);
            sleep((self.delay)(number)).await;
            match self.failing.get(&number) {
                Some(message) => Err(message.clone()),
                None => Ok(block(number)),
            }
        }
    }

    async fn collect(mut rx: mpsc::Receiver<Block>) -> Vec<Block> {
        let mut blocks = Vec::new();
        while let Some(block) = rx.recv().await {
            blocks.push(block);
        }
        blocks
    }

    /// Runs the backfill next to a consumer that collects every block. The timeout turns a
    /// deadlock (for example a sender that is never dropped) into a failure.
    async fn backfill(
        source: Arc<FakeSource>,
        range: Range<u64>,
        window: usize,
        capacity: usize,
    ) -> (Result<(), BackfillError>, Vec<Block>) {
        let (tx, rx) = mpsc::channel(capacity);
        timeout(Duration::from_secs(60), async {
            tokio::join!(fetch_ordered(source, range, window, tx), collect(rx))
        })
        .await
        .expect("the backfill did not finish")
    }

    fn numbers(blocks: &[Block]) -> Vec<u64> {
        blocks.iter().map(|b| b.number).collect()
    }

    /// The indexer's own check: every block must link to the one before it.
    fn assert_linked(blocks: &[Block]) {
        for pair in blocks.windows(2) {
            assert_eq!(
                pair[1].parent_hash, pair[0].hash,
                "block {}",
                pair[1].number
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn blocks_arrive_in_order_when_fetches_finish_in_reverse() {
        let source = Arc::new(FakeSource::new(|n| ms((14 - n) * 20)));
        let (result, blocks) = backfill(source, 10..14, 4, 4).await;
        assert_eq!(result, Ok(()));
        assert_eq!(numbers(&blocks), [10, 11, 12, 13]);
        assert_linked(&blocks);
    }

    #[tokio::test(start_paused = true)]
    async fn empty_and_reversed_ranges_do_nothing() {
        let source = Arc::new(FakeSource::new(|_| ms(10)));
        for (start, end) in [(5, 5), (9, 3)] {
            let (result, blocks) = backfill(Arc::clone(&source), start..end, 4, 4).await;
            assert_eq!(result, Ok(()));
            assert!(blocks.is_empty());
        }
        assert!(source.requested().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn nothing_beyond_the_window_is_requested_while_the_first_block_is_slow() {
        let source = Arc::new(FakeSource::new(|n| if n == 100 { ms(500) } else { ms(10) }));
        let (result, blocks) = backfill(Arc::clone(&source), 100..120, 4, 4).await;
        assert_eq!(result, Ok(()));
        assert_eq!(numbers(&blocks), (100..120).collect::<Vec<u64>>());
        let mut early: Vec<u64> = source
            .requested()
            .into_iter()
            .filter(|(_, at)| *at < ms(500))
            .map(|(n, _)| n)
            .collect();
        early.sort_unstable();
        assert_eq!(early, [100, 101, 102, 103]);
    }

    #[tokio::test(start_paused = true)]
    async fn fetches_run_in_parallel_up_to_the_window() {
        let source = Arc::new(FakeSource::new(|_| ms(10)));
        let start = Instant::now();
        let (result, blocks) = backfill(Arc::clone(&source), 0..20, 5, 8).await;
        assert_eq!(result, Ok(()));
        assert_eq!(blocks.len(), 20);
        assert_eq!(source.peak(), 5);
        // Four waves of five parallel fetches.
        assert_eq!(start.elapsed(), ms(40));
    }

    #[tokio::test(start_paused = true)]
    async fn a_failed_block_is_reported_after_the_blocks_before_it() {
        let source = Arc::new(
            FakeSource::new(|n| if n < 105 { ms(50) } else { Duration::ZERO })
                .failing(105, "pruned"),
        );
        let (result, blocks) = backfill(source, 100..110, 6, 4).await;
        assert_eq!(numbers(&blocks), [100, 101, 102, 103, 104]);
        assert_eq!(
            result,
            Err(BackfillError::Source {
                block: 105,
                message: "pruned".to_string()
            })
        );
    }

    #[tokio::test(start_paused = true)]
    async fn the_lowest_failing_block_wins() {
        let source = Arc::new(
            FakeSource::new(|n| if n == 103 { ms(80) } else { ms(5) })
                .failing(103, "timeout")
                .failing(106, "pruned"),
        );
        let (result, blocks) = backfill(source, 100..110, 8, 4).await;
        assert_eq!(numbers(&blocks), [100, 101, 102]);
        assert_eq!(
            result,
            Err(BackfillError::Source {
                block: 103,
                message: "timeout".to_string()
            })
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_dropped_receiver_stops_the_backfill() {
        let source = Arc::new(FakeSource::new(|_| ms(10)));
        let (tx, rx) = mpsc::channel(4);
        drop(rx);
        let result = timeout(Duration::from_secs(60), fetch_ordered(source, 0..10, 3, tx))
            .await
            .expect("fetch_ordered kept waiting although nobody reads");
        assert_eq!(result, Err(BackfillError::ReceiverDropped));
    }

    #[tokio::test(start_paused = true)]
    async fn a_consumer_that_stops_reading_stalls_the_backfill() {
        let source = Arc::new(FakeSource::new(|_| ms(1)));
        let (tx, rx) = mpsc::channel(2);
        let mut fetch = Box::pin(fetch_ordered(Arc::clone(&source), 0..10, 3, tx));
        // Nobody reads: the backfill must wait at `send`, not buffer the whole range.
        assert!(timeout(Duration::from_secs(1), &mut fetch).await.is_err());
        assert!(source.requested().len() <= 2 + 3 + 1);
        let (result, blocks) = timeout(Duration::from_secs(60), async {
            tokio::join!(fetch, collect(rx))
        })
        .await
        .expect("the backfill did not finish");
        assert_eq!(result, Ok(()));
        assert_eq!(numbers(&blocks), (0..10).collect::<Vec<u64>>());
    }

    #[tokio::test(start_paused = true)]
    async fn a_long_uneven_backfill_stays_ordered_and_linked() {
        let source = Arc::new(FakeSource::new(|n| ms((n * 7) % 13)));
        let (result, blocks) = backfill(Arc::clone(&source), 1_000..1_060, 8, 3).await;
        assert_eq!(result, Ok(()));
        assert_eq!(numbers(&blocks), (1_000..1_060).collect::<Vec<u64>>());
        assert_linked(&blocks);
        assert!(source.peak() <= 8);
        assert_eq!(source.requested().len(), 60);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the window is the invariant that does all the work: requested blocks are always in
`next_send..next_send + window`, so the number of running fetches plus buffered results is at
most `window`. Every round of the loop either sends the block the consumer is waiting for or
waits for one more fetch, so the buffer drains in order and a slow consumer (a full channel)
pauses the loop at `send`, which in turn stops new requests.

**Rust concepts:**
- `JoinSet` runs the fetches concurrently and cancels the unfinished ones when it is dropped,
  which is how an early `return Err(..)` cleans up
  ([`JoinSet`](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html)).
- `BTreeMap::remove(&next_send)` is the whole reorder buffer: results wait under their block
  number until their turn.
- A bounded `mpsc::Sender::send` is the backpressure mechanism; no extra code is needed
  ([`tokio::sync::mpsc`](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html)).
- Moving an `Arc<S>` clone into each spawned task satisfies the `'static` bound of `spawn`.

```rust
use std::collections::BTreeMap;
use std::future::Future;
use std::ops::Range;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::task::JoinSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub number: u64,
    pub hash: [u8; 32],
    pub parent_hash: [u8; 32],
}

pub trait BlockSource: Send + Sync + 'static {
    fn get_block(&self, number: u64) -> impl Future<Output = Result<Block, String>> + Send;
}

#[derive(Debug, PartialEq, Eq)]
pub enum BackfillError {
    Source { block: u64, message: String },
    ReceiverDropped,
}

pub async fn fetch_ordered<S: BlockSource>(
    source: Arc<S>,
    range: Range<u64>,
    window: usize,
    out: mpsc::Sender<Block>,
) -> Result<(), BackfillError> {
    let window = window.max(1) as u64;
    let mut tasks = JoinSet::new();
    let mut arrived: BTreeMap<u64, Result<Block, String>> = BTreeMap::new();
    let mut next_request = range.start;
    let mut next_send = range.start;
    while next_send < range.end {
        while next_request < range.end && next_request - next_send < window {
            let source = Arc::clone(&source);
            let number = next_request;
            tasks.spawn(async move { (number, source.get_block(number).await) });
            next_request += 1;
        }
        match arrived.remove(&next_send) {
            Some(Ok(block)) => {
                out.send(block)
                    .await
                    .map_err(|_| BackfillError::ReceiverDropped)?;
                next_send += 1;
            }
            Some(Err(message)) => {
                return Err(BackfillError::Source {
                    block: next_send,
                    message,
                });
            }
            None => match tasks.join_next().await {
                Some(Ok((number, result))) => {
                    arrived.insert(number, result);
                }
                // A fetch task can only fail by panicking: hand the panic to the caller.
                Some(Err(err)) => std::panic::resume_unwind(err.into_panic()),
                None => unreachable!("block {next_send} was requested, so a fetch is running"),
            },
        }
    }
    Ok(())
}
```

Full tested solution: [`src/solutions/p1021_ordered_parallel_block_fetch.rs`](../src/solutions/p1021_ordered_parallel_block_fetch.rs)

</details>
