# Problem 0504: Join vs Sequential Await

- **Difficulty:** Medium
- **Topics:** concurrency without threads, `join_all`, `Poll`, `Pin<Box<F>>`, lazy `async fn`, virtual time
- **Source:** Original · [Rust Book 17.2](https://doc.rust-lang.org/book/ch17-02-concurrency-with-async.html), [Rust Book 17.3](https://doc.rust-lang.org/book/ch17-03-more-futures.html)

## Real-world context

**From job descriptions:** a quant trading-systems role that lists concurrency, async code and
reconnect/heartbeat handling among its requirements
([Blockhouse: Quant Developer, Trading Systems](https://freehire.me/jobs/quant-developer-trading-systems-rust-and-c-blockhouse-ojvehhlf)).

Two `.await`s in a row run one after the other, so asking five RPC nodes for a balance one by
one costs the sum of their latencies. Joining the futures costs only the slowest one. Spotting
this in a code review is one of the cheapest latency wins in an async backend.

## Problem

Time here is **virtual**, so nothing sleeps and no thread is involved. A `Clock` holds a tick
counter. `clock.delay(n)` returns a `Delay` future that is ready once the clock has advanced `n`
ticks from now. The driver `run_virtual(&clock, future)` polls a future and, whenever it is
`Pending`, advances the clock by one tick and polls again. After it returns, `clock.now()` is
the number of ticks the whole job took. All of this is given, together with:

```text
pub struct Endpoint { pub latency: u64, pub balance: u64 }
pub async fn fetch_balance(clock: &Clock, endpoint: &Endpoint) -> u64   // waits `latency` ticks, then returns `balance`
```

Implement three things:

1. `pub fn join_all<F: Future>(futures: impl IntoIterator<Item = F>) -> JoinAll<F>`, a future
   with `Output = Vec<F::Output>`.
   - Every poll of `JoinAll` polls each **unfinished** future once, in input order. All futures
     therefore start in the first poll and make progress side by side.
   - A finished future is never polled again (polling a finished `async fn` panics).
   - `JoinAll` is `Ready` once every future is finished. The output is in **input order**, not
     in completion order. An empty input is `Ready(vec![])` on the first poll.
2. `pub async fn query_sequential(clock: &Clock, endpoints: &[Endpoint]) -> Vec<u64>`: awaits
   `fetch_balance` for each endpoint, one after the other, and returns the balances in order.
3. `pub async fn query_concurrent(clock: &Clock, endpoints: &[Endpoint]) -> Vec<u64>`: same
   result, but all endpoints are queried at the same time with your `join_all`.

## Examples

```text
endpoints (latency, balance): (3, 100), (5, 250), (2, 40)

run_virtual(&clock, query_sequential(&clock, &endpoints)) -> [100, 250, 40], clock.now() == 10
run_virtual(&clock, query_concurrent(&clock, &endpoints)) -> [100, 250, 40], clock.now() == 5

run_virtual(&clock, join_all(Vec::<Delay>::new()))        -> [],  clock.now() == 0
```

## Constraints

- Standard library only, no `unsafe`, no threads. The futures and `Clock` are not `Send`.
- At most 1,000 futures per `join_all`, each finishing within 1,000 ticks.
- `JoinAll` implements `Unpin` (given), so `Pin::get_mut` works inside `poll`.

## Hints

1. `async fn` bodies are lazy: nothing runs until the first poll. The futures you collect in
   `query_concurrent` do not start before `join_all` is polled.
2. Keep two vectors of equal length: the unfinished futures as `Option<Pin<Box<F>>>` (set to
   `None` when done) and the outputs as `Option<F::Output>`. `Box::pin(future)` pins each
   future on the heap, so `JoinAll` can store them without any `unsafe`.
3. In `poll`, loop over the slots, poll the ones that are still `Some`, move ready values into
   the output vector, and return `Ready` only when no future is left.

## Starter code

Write your code in [`src/practice/p0504_join_vs_sequential_await.rs`](../src/practice/p0504_join_vs_sequential_await.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0504
```

```rust
use std::cell::Cell;
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

/// A virtual clock that counts ticks. Cloning it shares the same counter.
#[derive(Clone, Default)]
pub struct Clock(Rc<Cell<u64>>);

impl Clock {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn now(&self) -> u64 {
        self.0.get()
    }

    /// A future that is ready once `ticks` ticks have passed from now.
    pub fn delay(&self, ticks: u64) -> Delay {
        Delay {
            clock: self.clone(),
            deadline: self.now() + ticks,
        }
    }

    fn advance(&self, ticks: u64) {
        self.0.set(self.0.get() + ticks);
    }
}

pub struct Delay {
    clock: Clock,
    deadline: u64,
}

impl Future for Delay {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.clock.now() >= self.deadline {
            return Poll::Ready(());
        }
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

/// Polls `future`; whenever it is `Pending`, advances the clock by one tick and polls again.
pub fn run_virtual<F: Future>(clock: &Clock, future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
            return output;
        }
        assert!(
            clock.now() < 100_000,
            "the virtual clock ran past 100000 ticks: a future is stuck"
        );
        clock.advance(1);
    }
}

pub struct Endpoint {
    pub latency: u64,
    pub balance: u64,
}

pub async fn fetch_balance(clock: &Clock, endpoint: &Endpoint) -> u64 {
    clock.delay(endpoint.latency).await;
    endpoint.balance
}

pub struct JoinAll<F: Future> {
    futures: Vec<Option<Pin<Box<F>>>>,
}

// The outputs are never pinned, only the boxed futures are, so the container can always be moved.
impl<F: Future> Unpin for JoinAll<F> {}

pub fn join_all<F: Future>(futures: impl IntoIterator<Item = F>) -> JoinAll<F> {
    todo!("Write your solution here")
}

impl<F: Future> Future for JoinAll<F> {
    type Output = Vec<F::Output>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Vec<F::Output>> {
        todo!("Write your solution here")
    }
}

pub async fn query_sequential(clock: &Clock, endpoints: &[Endpoint]) -> Vec<u64> {
    todo!("Write your solution here")
}

pub async fn query_concurrent(clock: &Clock, endpoints: &[Endpoint]) -> Vec<u64> {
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
    use std::cell::RefCell;

    fn endpoints(pairs: &[(u64, u64)]) -> Vec<Endpoint> {
        pairs
            .iter()
            .map(|&(latency, balance)| Endpoint { latency, balance })
            .collect()
    }

    fn example() -> Vec<Endpoint> {
        endpoints(&[(3, 100), (5, 250), (2, 40)])
    }

    /// Pushes `start <id>` and `end <id>` around a delay, so tests can see the interleaving.
    async fn traced(clock: &Clock, log: &RefCell<Vec<String>>, id: u64, latency: u64) -> u64 {
        log.borrow_mut().push(format!("start {id}"));
        clock.delay(latency).await;
        log.borrow_mut().push(format!("end {id}"));
        id
    }

    #[test]
    fn sequential_takes_the_sum_of_the_latencies() {
        let clock = Clock::new();
        let balances = run_virtual(&clock, query_sequential(&clock, &example()));
        assert_eq!(balances, [100, 250, 40]);
        assert_eq!(clock.now(), 10);
    }

    #[test]
    fn concurrent_takes_only_the_slowest_latency() {
        let clock = Clock::new();
        let balances = run_virtual(&clock, query_concurrent(&clock, &example()));
        assert_eq!(balances, [100, 250, 40]);
        assert_eq!(clock.now(), 5);
    }

    #[test]
    fn output_is_in_input_order_not_completion_order() {
        let clock = Clock::new();
        let log = RefCell::new(Vec::new());
        let futures =
            [(0, 4), (1, 1), (2, 3)].map(|(id, latency)| traced(&clock, &log, id, latency));
        let ids = run_virtual(&clock, join_all(futures));
        assert_eq!(ids, [0, 1, 2]);
        assert_eq!(
            *log.borrow(),
            ["start 0", "start 1", "start 2", "end 1", "end 2", "end 0"]
        );
    }

    #[test]
    fn running_both_versions_on_one_clock_adds_up_the_ticks() {
        let clock = Clock::new();
        let endpoints = example();
        run_virtual(&clock, query_sequential(&clock, &endpoints));
        assert_eq!(clock.now(), 10);
        run_virtual(&clock, query_concurrent(&clock, &endpoints));
        assert_eq!(clock.now(), 15);
    }

    #[test]
    fn futures_that_finish_in_the_same_poll_finish_in_input_order() {
        let clock = Clock::new();
        let log = RefCell::new(Vec::new());
        let futures = (0..3).map(|id| traced(&clock, &log, id, 2));
        run_virtual(&clock, join_all(futures));
        assert_eq!(
            *log.borrow(),
            ["start 0", "start 1", "start 2", "end 0", "end 1", "end 2"]
        );
        assert_eq!(clock.now(), 2);
    }

    #[test]
    fn empty_input_is_ready_at_once() {
        let clock = Clock::new();
        let outputs = run_virtual(&clock, join_all(Vec::<Delay>::new()));
        assert!(outputs.is_empty());
        assert_eq!(clock.now(), 0);
    }

    #[test]
    fn zero_latency_endpoints_need_no_ticks() {
        let clock = Clock::new();
        let balances = run_virtual(
            &clock,
            query_concurrent(&clock, &endpoints(&[(0, 7), (0, 8)])),
        );
        assert_eq!(balances, [7, 8]);
        assert_eq!(clock.now(), 0);
    }

    #[test]
    fn finished_futures_are_not_polled_again() {
        // An `async fn` panics when it is polled after it returned. The slow future keeps
        // `join_all` pending for many polls while the fast one is already finished.
        let clock = Clock::new();
        let balances = run_virtual(
            &clock,
            query_concurrent(&clock, &endpoints(&[(1, 11), (50, 22), (1, 33)])),
        );
        assert_eq!(balances, [11, 22, 33]);
        assert_eq!(clock.now(), 50);
    }

    #[test]
    fn many_endpoints_cost_only_the_slowest() {
        let clock = Clock::new();
        let pairs: Vec<(u64, u64)> = (0..200).map(|i| (i % 7 + 1, i * 10)).collect();
        let balances = run_virtual(&clock, query_concurrent(&clock, &endpoints(&pairs)));
        let expected: Vec<u64> = (0..200).map(|i| i * 10).collect();
        assert_eq!(balances, expected);
        assert_eq!(clock.now(), 7);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `join_all` is a future that owns many futures and polls all of them on every poll.
Because the first poll polls every future, every `Delay` is created in the same tick, so the
waiting overlaps and the total time is the maximum instead of the sum.

**Rust concepts:**
- Concurrency is not parallelism: one thread is enough to overlap waiting, because a future
  that returns `Pending` hands control back to whoever polls it.
- `a.await; b.await;` starts `b` only after `a` is finished. A join starts both first.
- Storing futures needs pinning. [`Box::pin`](https://doc.rust-lang.org/std/boxed/struct.Box.html#method.pin)
  puts each future on the heap, and `Pin<Box<F>>` is `Unpin` itself, so the container does not
  need `unsafe` projections.
- The explicit `impl<F: Future> Unpin for JoinAll<F> {}` is sound because the outputs are
  never pinned: only the boxed futures are, and they stay in their own allocations.
- Setting a finished slot to `None` is how the "never poll a finished future" rule is enforced.
  `Option::flatten` on the output vector then collects the values in input order.

```rust
use std::cell::Cell;
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

/// A virtual clock that counts ticks. Cloning it shares the same counter.
#[derive(Clone, Default)]
pub struct Clock(Rc<Cell<u64>>);

impl Clock {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn now(&self) -> u64 {
        self.0.get()
    }

    /// A future that is ready once `ticks` ticks have passed from now.
    pub fn delay(&self, ticks: u64) -> Delay {
        Delay {
            clock: self.clone(),
            deadline: self.now() + ticks,
        }
    }

    fn advance(&self, ticks: u64) {
        self.0.set(self.0.get() + ticks);
    }
}

pub struct Delay {
    clock: Clock,
    deadline: u64,
}

impl Future for Delay {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.clock.now() >= self.deadline {
            return Poll::Ready(());
        }
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

/// Polls `future`; whenever it is `Pending`, advances the clock by one tick and polls again.
pub fn run_virtual<F: Future>(clock: &Clock, future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
            return output;
        }
        assert!(
            clock.now() < 100_000,
            "the virtual clock ran past 100000 ticks: a future is stuck"
        );
        clock.advance(1);
    }
}

pub struct Endpoint {
    pub latency: u64,
    pub balance: u64,
}

pub async fn fetch_balance(clock: &Clock, endpoint: &Endpoint) -> u64 {
    clock.delay(endpoint.latency).await;
    endpoint.balance
}

pub struct JoinAll<F: Future> {
    futures: Vec<Option<Pin<Box<F>>>>,
    outputs: Vec<Option<F::Output>>,
}

// The outputs are never pinned, only the boxed futures are, so the container can always be moved.
impl<F: Future> Unpin for JoinAll<F> {}

pub fn join_all<F: Future>(futures: impl IntoIterator<Item = F>) -> JoinAll<F> {
    let futures: Vec<_> = futures.into_iter().map(|f| Some(Box::pin(f))).collect();
    let outputs = futures.iter().map(|_| None).collect();
    JoinAll { futures, outputs }
}

impl<F: Future> Future for JoinAll<F> {
    type Output = Vec<F::Output>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Vec<F::Output>> {
        let this = self.get_mut();
        let mut all_done = true;
        for (slot, output) in this.futures.iter_mut().zip(this.outputs.iter_mut()) {
            let Some(future) = slot.as_mut() else {
                continue;
            };
            match future.as_mut().poll(cx) {
                Poll::Ready(value) => {
                    *output = Some(value);
                    *slot = None;
                }
                Poll::Pending => all_done = false,
            }
        }
        if all_done {
            Poll::Ready(
                std::mem::take(&mut this.outputs)
                    .into_iter()
                    .flatten()
                    .collect(),
            )
        } else {
            Poll::Pending
        }
    }
}

pub async fn query_sequential(clock: &Clock, endpoints: &[Endpoint]) -> Vec<u64> {
    let mut balances = Vec::with_capacity(endpoints.len());
    for endpoint in endpoints {
        balances.push(fetch_balance(clock, endpoint).await);
    }
    balances
}

pub async fn query_concurrent(clock: &Clock, endpoints: &[Endpoint]) -> Vec<u64> {
    join_all(
        endpoints
            .iter()
            .map(|endpoint| fetch_balance(clock, endpoint)),
    )
    .await
}
```

Full tested solution: [`src/solutions/p0504_join_vs_sequential_await.rs`](../src/solutions/p0504_join_vs_sequential_await.rs)

</details>
