# Problem 0442: Anomaly Stream Processor

- **Difficulty:** Hard
- **Topics:** `sync_channel` backpressure, producers and one consumer, clean shutdown, rolling per-key state, `thread::scope`
- **Source:** Original · [`mpsc::sync_channel`](https://doc.rust-lang.org/std/sync/mpsc/fn.sync_channel.html), [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html), [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html)

## Real-world context

**From interviews:** Rust interviews include a take-home stream processor
([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

A typical version reads ticks from several feed connections at once, keeps rolling state per
market and flags outliers. Reviewers look at three things: per-key state that is correct, a
bounded queue between producers and consumer, and a clean shutdown when the producers finish.

## Problem

A `Tick` is a price (in ticks) of a `market`. Implement the detector first, then the pipeline.
`Config { window, max_deviation_pct }` is `Copy`; `Alert { market, index, price }` is given.

```text
impl Detector {
    pub fn new(config: Config) -> Detector
    pub fn observe(&mut self, tick: &Tick) -> Option<Alert>
}
pub fn process(streams: Vec<Vec<Tick>>, config: Config, queue_capacity: usize) -> Vec<Alert>
```

**`Detector`** keeps independent state per market. The ticks of a market are numbered
`0, 1, 2, ...` in the order the detector sees them (`index`). Let `prev` be the previous
`config.window` prices of that market and `sum` their sum. The tick is flagged when

- `prev` already holds `window` prices (the first `window` ticks of a market are never flagged), and
- `|price * window - sum| * 100 > max_deviation_pct * sum`: the price differs from the mean of
  `prev` by **more than** `max_deviation_pct` percent of that mean (above or below).

Every tick enters the window afterwards, flagged or not. `observe` returns
`Some(Alert { market, index, price })` for a flagged tick, otherwise `None`.

**`process`** gets one `Vec<Tick>` per producer (a market appears in **at most one** stream).

- Start one producer thread per stream. Each sends its ticks, in order, into a bounded channel
  made with `mpsc::sync_channel(queue_capacity)`. The calling thread is the only consumer: it owns
  one `Detector` and feeds it every tick it receives.
- When all producers are done the consumer stops. There must be no deadlock for any
  `queue_capacity`, including `0` (a rendezvous channel).
- Return all alerts sorted by `(market, index)`.

## Examples

```text
config = { window: 3, max_deviation_pct: 50 }, market 7, prices 100 102 98 101 200 103
  index 3 (101): prev = 100 102 98, sum 300, |303 - 300| * 100 = 300  <= 50 * 300  -> normal
  index 4 (200): prev = 102 98 101, sum 301, |600 - 301| * 100 = 29900 > 50 * 301 = 15050 -> flagged
  index 5 (103): prev = 98 101 200, sum 399, |309 - 399| * 100 = 9000 <= 19950  -> normal
observe results: only index 4 -> Alert { market: 7, index: 4, price: 200 }

process(vec![stream_a, stream_b], config, 1)   (stream_a has market 7, stream_b market 3)
  -> alerts of market 3 first, then market 7
```

## Constraints

- `1 <= window <= 64`, `0 <= max_deviation_pct <= 10_000`, prices at most `10^12`.
- At most 64 streams with up to `10^5` ticks each, `0 <= queue_capacity <= 10^4`.
- Do not collect all ticks into one vector first: the queue is there to bound memory.

## Hints

1. Write and test `Detector` on its own. A `VecDeque<u64>` of recent prices plus a running sum
   avoids re-adding the window on every tick.
2. Give each producer a clone of the `SyncSender`, and `drop` the original in the calling
   thread. The consumer's `for tick in rx` ends only when **every** sender is gone.
3. Spawn the producers inside `thread::scope`, run the consuming loop inside the scope too, and sort
   the alerts after it.

## Starter code

Write your code in [`src/practice/p0442_anomaly_stream_processor.rs`](../src/practice/p0442_anomaly_stream_processor.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0442
```

```rust
use std::collections::{HashMap, VecDeque};
use std::sync::mpsc;
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tick {
    pub market: u32,
    pub price: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alert {
    pub market: u32,
    pub index: usize,
    pub price: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub window: usize,
    pub max_deviation_pct: u64,
}

pub struct Detector {}

impl Detector {
    pub fn new(config: Config) -> Self {
        todo!("Write your solution here")
    }

    pub fn observe(&mut self, tick: &Tick) -> Option<Alert> {
        todo!("Write your solution here")
    }
}

pub fn process(streams: Vec<Vec<Tick>>, config: Config, queue_capacity: usize) -> Vec<Alert> {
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

    const CONFIG: Config = Config {
        window: 3,
        max_deviation_pct: 50,
    };

    fn ticks(market: u32, prices: &[u64]) -> Vec<Tick> {
        prices.iter().map(|&price| Tick { market, price }).collect()
    }

    fn run_detector(config: Config, stream: &[Tick]) -> Vec<Alert> {
        let mut detector = Detector::new(config);
        stream.iter().filter_map(|t| detector.observe(t)).collect()
    }

    fn alert(market: u32, index: usize, price: u64) -> Alert {
        Alert {
            market,
            index,
            price,
        }
    }

    #[test]
    fn the_first_window_of_ticks_is_never_flagged() {
        let stream = ticks(1, &[1, 1000, 1]);
        assert!(run_detector(CONFIG, &stream).is_empty());
    }

    #[test]
    fn spike_from_the_statement_is_flagged() {
        let stream = ticks(7, &[100, 102, 98, 101, 200, 103]);
        assert_eq!(run_detector(CONFIG, &stream), vec![alert(7, 4, 200)]);
    }

    #[test]
    fn a_crash_is_flagged_too() {
        let stream = ticks(2, &[100, 100, 100, 10, 100]);
        assert_eq!(run_detector(CONFIG, &stream), vec![alert(2, 3, 10)]);
    }

    #[test]
    fn the_threshold_is_strict() {
        let config = Config {
            window: 2,
            max_deviation_pct: 50,
        };
        let flagged = |price| run_detector(config, &ticks(1, &[100, 100, price])).len();
        assert_eq!(flagged(150), 0);
        assert_eq!(flagged(151), 1);
        assert_eq!(flagged(50), 0);
        assert_eq!(flagged(49), 1);
    }

    #[test]
    fn markets_keep_separate_windows_and_indices() {
        let config = Config {
            window: 2,
            max_deviation_pct: 20,
        };
        let mut detector = Detector::new(config);
        let mut found = Vec::new();
        for (market, price) in [
            (1, 100),
            (2, 5),
            (1, 100),
            (2, 5),
            (1, 500),
            (2, 5),
            (2, 50),
        ] {
            found.extend(detector.observe(&Tick { market, price }));
        }
        assert_eq!(found, vec![alert(1, 2, 500), alert(2, 3, 50)]);
    }

    #[test]
    fn a_zero_mean_flags_any_positive_price() {
        let config = Config {
            window: 2,
            max_deviation_pct: 50,
        };
        assert!(run_detector(config, &ticks(1, &[0, 0, 0])).is_empty());
        assert_eq!(
            run_detector(config, &ticks(1, &[0, 0, 1])),
            vec![alert(1, 2, 1)]
        );
    }

    #[test]
    fn one_stream_gives_the_same_alerts_as_the_detector() {
        let alerts = process(vec![ticks(7, &[100, 102, 98, 101, 200, 103])], CONFIG, 4);
        assert_eq!(alerts, vec![alert(7, 4, 200)]);
    }

    #[test]
    fn no_streams_or_empty_streams_give_no_alerts() {
        assert!(process(vec![], CONFIG, 0).is_empty());
        assert!(process(vec![vec![], vec![]], CONFIG, 3).is_empty());
    }

    #[test]
    fn alerts_are_sorted_by_market_then_index() {
        let spiky = [10, 10, 10, 100, 10, 10, 10, 10, 10, 10, 10, 1000];
        let config = Config {
            window: 3,
            max_deviation_pct: 100,
        };
        let streams = vec![ticks(9, &spiky), ticks(1, &spiky), ticks(5, &spiky)];
        let alerts = process(streams, config, 2);
        let markets: Vec<u32> = alerts.iter().map(|a| a.market).collect();
        assert_eq!(markets, vec![1, 1, 5, 5, 9, 9]);
        assert_eq!(alerts[0], alert(1, 3, 100));
        assert_eq!(alerts[1], alert(1, 11, 1000));
    }

    #[test]
    fn a_stream_may_carry_several_markets() {
        let mut stream = Vec::new();
        for i in 0..10u64 {
            stream.push(Tick {
                market: 1,
                price: 100,
            });
            stream.push(Tick {
                market: 2,
                price: if i == 6 { 900 } else { 100 },
            });
        }
        let config = Config {
            window: 3,
            max_deviation_pct: 300,
        };
        let alerts = process(vec![stream], config, 1);
        assert_eq!(alerts, vec![alert(2, 6, 900)]);
    }

    #[test]
    fn the_result_does_not_depend_on_the_queue_capacity() {
        let build = || -> Vec<Vec<Tick>> {
            (0..4)
                .map(|m| ticks(m, &[100, 100, 100, 400 + m as u64, 100, 100, 100, 100, 5]))
                .collect()
        };
        let mut expected: Vec<Alert> = build()
            .iter()
            .flat_map(|stream| run_detector(CONFIG, stream))
            .collect();
        expected.sort_by_key(|a| (a.market, a.index));
        assert!(expected.len() >= 8);
        for capacity in [0, 2, 3, 100, 10_000] {
            assert_eq!(
                process(build(), CONFIG, capacity),
                expected,
                "capacity {capacity}"
            );
        }
    }

    #[test]
    fn eight_noisy_producers_report_exactly_the_injected_spikes() {
        let config = Config {
            window: 10,
            max_deviation_pct: 50,
        };
        let build_stream = |market: u32| -> Vec<Tick> {
            let mut state = 0x9e37_79b9_7f4a_7c15u64 ^ u64::from(market);
            (0..400usize)
                .map(|i| {
                    state = state
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    let noise = (state >> 33) % 101; // 0..=100
                    let price = if i % 97 == 96 { 5000 } else { 950 + noise };
                    Tick { market, price }
                })
                .collect()
        };
        let streams: Vec<Vec<Tick>> = (0..8).map(build_stream).collect();
        let expected: Vec<Alert> = (0..8u32)
            .flat_map(|m| [96usize, 193, 290, 387].map(|i| alert(m, i, 5000)))
            .collect();
        for capacity in [0, 8, 1024] {
            assert_eq!(
                process(streams.clone(), config, capacity),
                expected,
                "capacity {capacity}"
            );
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a pure `Detector` with a sliding window per market, and a pipeline of one scoped
producer per stream feeding one consumer through a bounded channel. Because every market lives in
one stream, its ticks reach the consumer in order, so the sequential detector is correct.

**Rust concepts:**
- `sync_channel(n)` blocks `send` when `n` messages are queued: backpressure keeps memory
  bounded when the consumer is slower than the producers. With `n == 0` every send waits for a
  receive.
- Channel shutdown by drop: iterating a `Receiver` ends when all `Sender`s are dropped, so the
  original sender must be dropped explicitly after cloning.
- Messages from one `Sender` arrive in order, so per-market order survives the fan-in.
- Integer arithmetic instead of floats keeps the threshold test exact:
  `abs_diff` avoids signed values, and the bounds in the constraints keep the products inside `u64`.

```rust
use std::collections::{HashMap, VecDeque};
use std::sync::mpsc;
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tick {
    pub market: u32,
    pub price: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alert {
    pub market: u32,
    pub index: usize,
    pub price: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub window: usize,
    pub max_deviation_pct: u64,
}

#[derive(Default)]
struct MarketState {
    recent: VecDeque<u64>,
    sum: u64,
    seen: usize,
}

pub struct Detector {
    config: Config,
    markets: HashMap<u32, MarketState>,
}

impl Detector {
    pub fn new(config: Config) -> Self {
        Detector {
            config,
            markets: HashMap::new(),
        }
    }

    pub fn observe(&mut self, tick: &Tick) -> Option<Alert> {
        let Config {
            window,
            max_deviation_pct,
        } = self.config;
        let state = self.markets.entry(tick.market).or_default();
        let index = state.seen;
        state.seen += 1;
        let flagged = state.recent.len() == window
            && (tick.price * window as u64).abs_diff(state.sum) * 100
                > max_deviation_pct * state.sum;
        state.recent.push_back(tick.price);
        state.sum += tick.price;
        if state.recent.len() > window
            && let Some(oldest) = state.recent.pop_front()
        {
            state.sum -= oldest;
        }
        flagged.then_some(Alert {
            market: tick.market,
            index,
            price: tick.price,
        })
    }
}

pub fn process(streams: Vec<Vec<Tick>>, config: Config, queue_capacity: usize) -> Vec<Alert> {
    let (tx, rx) = mpsc::sync_channel::<Tick>(queue_capacity);
    let mut detector = Detector::new(config);
    let mut alerts = thread::scope(|s| {
        for stream in streams {
            let tx = tx.clone();
            s.spawn(move || {
                for tick in stream {
                    if tx.send(tick).is_err() {
                        break;
                    }
                }
            });
        }
        drop(tx);
        rx.iter()
            .filter_map(|tick| detector.observe(&tick))
            .collect::<Vec<Alert>>()
    });
    alerts.sort_unstable_by_key(|alert| (alert.market, alert.index));
    alerts
}
```

Full tested solution: [`src/solutions/p0442_anomaly_stream_processor.rs`](../src/solutions/p0442_anomaly_stream_processor.rs)

</details>
