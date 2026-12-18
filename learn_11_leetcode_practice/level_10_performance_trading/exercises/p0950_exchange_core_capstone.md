# Problem 0950: Exchange Core Capstone

- **Difficulty:** Hard
- **Topics:** system design, text protocol parsing, pipeline composition, write-ahead journal, risk reservation, market data feed, deterministic replay
- **Source:** Original · [`str::split_ascii_whitespace`](https://doc.rust-lang.org/std/primitive.str.html#method.split_ascii_whitespace), [The Rust Book 7](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)

## Real-world context

**From job descriptions:** a CLOB matching engine together with WebSocket services
([Radley James: Software Engineer (Rust), CLOB startup](https://freehire.me/jobs/software-engineer-rust-radley-james-lgx5yvj5)).

A small exchange is a pipeline: a gateway parses client messages, the risk engine gates them,
the matching engine trades them, the journal makes every accepted command durable, and the
market data feed tells subscribers what changed. The interview version of this task asks you to
wire those parts so that nothing is lost on a crash.

## Problem

Combine the engine from the earlier problems: `Book` and `Order` (self-trade prevention),
`RiskEngine` (risk checks), `snapshot` and `diff` (L2 depth) and `Journal`, `Exchange` and
`read` (journal and replay). `Config`, `Request`, `Rejection`, `Response`, `MarketData`,
`ReplayError`, the `Core` struct, its accessors and the private helper `process` are given.
`process` applies one accepted command to the engine, updates the risk engine and the list of
open orders from the resulting events, and publishes the market data messages. Implement:

```text
pub fn parse_request(line: &str) -> Option<Request>
impl Core { pub fn handle(&mut self, line: &str) -> Response
            pub fn replay(bytes: &[u8], config: Config) -> Result<Core, ReplayError> }
```

**`parse_request`** is the gateway. Tokens are separated by any amount of ASCII whitespace
(a trailing newline is fine). The verb is upper case and the token count is exact:

- `NEW <id> <account> <B|S> <price> <qty> <N|O>`: `B` is `Buy`, `S` is `Sell`, `N` is
  `StpMode::CancelNewest` and `O` is `StpMode::CancelOldest`.
- `CANCEL <id> <account>`, `HALT` and `RESUME`.
- Numbers are one or more ASCII digits that fit the type (`id`, `price`, `qty`: `u64`,
  `account`: `u32`). `+5`, `-5`, `5.0` and `1_000` are not numbers. A price or quantity of `0`
  parses fine: the risk engine rejects it later.
- Anything else returns `None`.

**`handle`** runs one line through the pipeline and returns a `Response`:

1. `parse_request` returns `None`: `Response::Rejected(Rejection::Malformed)`.
2. `HALT` and `RESUME` call `halt` and `resume` on the risk engine and answer `Response::Ack`.
3. `CANCEL`: the id must be an order that is still open (`Rejection::UnknownOrder` otherwise)
   and it must belong to `account` (`Rejection::NotOwner`). Cancels do not go through the risk
   engine, so they work during a halt and for a killed account.
4. `NEW`: an id that is already open is `Rejection::DuplicateId`. Otherwise `RiskEngine::check`
   decides: `Err(r)` is `Rejection::Risk(r)`. Rejected requests change nothing but the risk
   engine's own reject counters: they are not journaled and publish no market data.
5. An accepted `NEW` or `CANCEL` is written to the journal **first**
   (`Journal::append`, the command is `Command::Submit` or `Command::Cancel`), then given to
   `process`. The answer is `Response::Accepted { seq, events }` with the journal sequence
   number and the events `process` returned (a cancel returns one `Event::Cancelled` with the
   order's remaining quantity).

**`replay`** rebuilds a `Core` from a journal image: `read` the bytes (`ReplayError::Journal`
on an error), start from `Core::new(config)` and replay each record in order. For a `Submit`,
call `RiskEngine::check` first to rebuild the reservation. If it rejects, stop with
`ReplayError::Risk { seq, reject }`. Then call `process`. At the end, set the core's journal to
`Journal::from_bytes(bytes)` so the node can keep appending after the last valid record (a torn
tail is dropped). The halt flag and reject counters are not part of the journal and start fresh.

## Examples

```text
limits: max order qty 100, max open orders 5, max position 150, price band 50 ticks,
        kill after 3 rejects; reference price 10000; depth 2

NEW 1 1 S 10001 10 N  -> Accepted { seq: 1, events: [Rested { order: 1, qty: 10 }] }
                         feed: Depth { seq: 1, updates: [Sell 10001 -> 10] }
NEW 2 2 B 10001 4 N   -> Accepted { seq: 2, events: [Fill { maker: 1, taker: 2, price: 10001, qty: 4 }] }
                         feed: Trade { seq: 2, price: 10001, qty: 4 },
                               Depth { seq: 3, updates: [Sell 10001 -> 6] }
CANCEL 1 2            -> Rejected(NotOwner)
CANCEL 9 1            -> Rejected(UnknownOrder)
CANCEL 1 1            -> Accepted { seq: 3, events: [Cancelled { order: 1, qty: 6 }] }
                         feed: Depth { seq: 4, updates: [Sell 10001 -> 0] }
NEW 3 1 B 10000 1000 N -> Rejected(Risk(OrderTooLarge))
NEW 4 1 B 10000       -> Rejected(Malformed)
```

## Constraints

- Feed messages are numbered 1, 2, 3, ... without gaps, in the order they are published.
- The same journal must always give the same book, risk state, open orders and feed.
- `parse_request` must never panic, whatever the line contains (for example non-ASCII text).

## Hints

1. Write `parse_request` with `split_ascii_whitespace` and a slice pattern on the collected
   tokens. A helper that accepts digits only and then calls `parse` keeps `+5` out.
2. `handle` is a chain of early returns: parse, operator commands, cancel checks or duplicate
   and risk checks, then journal and `process`. The risk check must come before the journal.
3. `replay` and `handle` share `process`, so the live engine and the recovered one cannot
   drift apart.

## Starter code

Write your code in [`src/practice/p0950_exchange_core_capstone.rs`](../src/practice/p0950_exchange_core_capstone.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0950
```

```rust
use crate::solutions::p0943_self_trade_prevention::{Event, Order, Side, StpMode};
use crate::solutions::p0944_risk_checks_kill_switch::{Limits, Reject, RiskEngine};
use crate::solutions::p0946_l2_depth_snapshot::{LevelUpdate, Snapshot, diff, snapshot};
use crate::solutions::p0947_journal_and_replay::{Command, Exchange, Journal, JournalError, read};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub limits: Limits,
    pub reference_price: u64,
    /// How many price levels per side the market data feed shows.
    pub depth: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    New { order: Order, mode: StpMode },
    Cancel { id: u64, account: u32 },
    Halt,
    Resume,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejection {
    Malformed,
    UnknownOrder,
    NotOwner,
    DuplicateId,
    Risk(Reject),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Response {
    Accepted { seq: u64, events: Vec<Event> },
    Rejected(Rejection),
    Ack,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarketData {
    Trade { seq: u64, price: u64, qty: u64 },
    Depth { seq: u64, updates: Vec<LevelUpdate> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplayError {
    Journal(JournalError),
    Risk { seq: u64, reject: Reject },
}

struct OpenOrder {
    account: u32,
    side: Side,
    remaining: u64,
}

pub struct Core {
    config: Config,
    risk: RiskEngine,
    exchange: Exchange,
    journal: Journal,
    open: HashMap<u64, OpenOrder>,
    feed: Vec<MarketData>,
    last_snapshot: Snapshot,
}

impl Core {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            risk: RiskEngine::new(config.limits, config.reference_price),
            exchange: Exchange::new(),
            journal: Journal::new(),
            open: HashMap::new(),
            feed: Vec::new(),
            last_snapshot: Snapshot::default(),
        }
    }

    /// Every resting order: bids from the highest price down, then asks from the lowest price up.
    pub fn book_orders(&self) -> Vec<Order> {
        self.exchange.book().orders()
    }

    pub fn position(&self, account: u32) -> i64 {
        self.risk.position(account)
    }

    pub fn open_orders(&self, account: u32) -> u32 {
        self.risk.open_orders(account)
    }

    pub fn is_killed(&self, account: u32) -> bool {
        self.risk.is_killed(account)
    }

    pub fn is_halted(&self) -> bool {
        self.risk.is_halted()
    }

    pub fn feed(&self) -> &[MarketData] {
        &self.feed
    }

    pub fn journal_bytes(&self) -> &[u8] {
        self.journal.bytes()
    }

    fn next_feed_seq(&self) -> u64 {
        self.feed.len() as u64 + 1
    }

    /// Applies an accepted command: engine, open orders, risk bookkeeping and market data.
    /// Returns the events of the command (a `Cancel` of an open order reports one `Cancelled`).
    fn process(&mut self, cmd: &Command) -> Vec<Event> {
        let events = match cmd {
            Command::Submit { order, .. } => {
                let events = self.exchange.apply(cmd);
                self.settle(order, &events);
                events
            }
            Command::Cancel { id } => {
                self.exchange.apply(cmd);
                match self.open.remove(id) {
                    Some(open) => {
                        self.risk.on_close(open.account, open.side, open.remaining);
                        vec![Event::Cancelled {
                            order: *id,
                            qty: open.remaining,
                        }]
                    }
                    None => Vec::new(),
                }
            }
        };
        self.publish(&events);
        events
    }

    /// Updates open orders and the risk engine from the events of one submitted order.
    fn settle(&mut self, order: &Order, events: &[Event]) {
        self.open.insert(
            order.id,
            OpenOrder {
                account: order.account,
                side: order.side,
                remaining: order.qty,
            },
        );
        for event in events {
            match *event {
                Event::Fill {
                    maker, taker, qty, ..
                } => {
                    for id in [maker, taker] {
                        let Some(open) = self.open.get_mut(&id) else {
                            continue;
                        };
                        open.remaining = open.remaining.saturating_sub(qty);
                        let (account, side, done) = (open.account, open.side, open.remaining == 0);
                        self.risk.on_fill(account, side, qty);
                        if done {
                            self.risk.on_close(account, side, 0);
                            self.open.remove(&id);
                        }
                    }
                }
                Event::Cancelled { order: id, qty } => {
                    if let Some(open) = self.open.remove(&id) {
                        self.risk.on_close(open.account, open.side, qty);
                    }
                }
                Event::Rested { .. } => {}
            }
        }
    }

    /// Publishes the trades of `events`, then the depth changes since the last snapshot.
    fn publish(&mut self, events: &[Event]) {
        for event in events {
            if let Event::Fill { price, qty, .. } = *event {
                let seq = self.next_feed_seq();
                self.feed.push(MarketData::Trade { seq, price, qty });
            }
        }
        let current = snapshot(&self.exchange.book().orders(), self.config.depth);
        let updates = diff(&self.last_snapshot, &current);
        if !updates.is_empty() {
            let seq = self.next_feed_seq();
            self.feed.push(MarketData::Depth { seq, updates });
        }
        self.last_snapshot = current;
    }
}

pub fn parse_request(line: &str) -> Option<Request> {
    todo!("Write your solution here")
}

impl Core {
    pub fn handle(&mut self, line: &str) -> Response {
        todo!("Write your solution here")
    }

    pub fn replay(bytes: &[u8], config: Config) -> Result<Core, ReplayError> {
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
    use std::collections::BTreeMap;

    fn config() -> Config {
        Config {
            limits: Limits {
                max_order_qty: 100,
                max_order_notional: 10_000_000,
                max_open_orders: 5,
                max_position: 150,
                price_band_ticks: 50,
                kill_after_rejects: 3,
            },
            reference_price: 10_000,
            depth: 2,
        }
    }

    fn order(id: u64, account: u32, side: Side, price: u64, qty: u64) -> Order {
        Order {
            id,
            account,
            side,
            price,
            qty,
        }
    }

    fn run(core: &mut Core, lines: &[&str]) -> Vec<Response> {
        lines.iter().map(|line| core.handle(line)).collect()
    }

    fn rejected(rejection: Rejection) -> Response {
        Response::Rejected(rejection)
    }

    fn accepted(seq: u64, events: Vec<Event>) -> Response {
        Response::Accepted { seq, events }
    }

    fn update(side: Side, price: u64, qty: u64) -> LevelUpdate {
        LevelUpdate { side, price, qty }
    }

    /// The accepted-only commands of a session, in a mixed order.
    const SESSION: [&str; 14] = [
        "NEW 1 1 S 10003 10 N",
        "NEW 2 2 S 10001 6 N",
        "NEW 3 3 B 9999 8 N",
        "NEW 4 4 B 10001 9 N",
        "NEW 5 1 B 10002 3 O",
        "CANCEL 3 3",
        "NEW 6 2 S 10010 5 N",
        "NEW 7 5 B 9998 4 N",
        "NEW 8 5 B 9997 4 N",
        "NEW 9 6 S 9990 30 N",
        "CANCEL 99 1",
        "NEW 10 1 B 10000 0 N",
        "NEW 11 3 B 10003 12 N",
        "NEW 12 4 S 10002 7 O",
    ];

    #[test]
    fn gateway_parses_every_request_shape() {
        assert_eq!(
            parse_request("NEW 7 3 B 10001 25 N"),
            Some(Request::New {
                order: order(7, 3, Side::Buy, 10_001, 25),
                mode: StpMode::CancelNewest
            })
        );
        assert_eq!(
            parse_request("  NEW\t8   4 S 9 1 O\n"),
            Some(Request::New {
                order: order(8, 4, Side::Sell, 9, 1),
                mode: StpMode::CancelOldest
            })
        );
        assert_eq!(
            parse_request("CANCEL 18446744073709551615 4294967295"),
            Some(Request::Cancel {
                id: u64::MAX,
                account: u32::MAX
            })
        );
        assert_eq!(parse_request("HALT"), Some(Request::Halt));
        assert_eq!(parse_request("RESUME\n"), Some(Request::Resume));
        // A zero price and quantity parse; the risk engine rejects them.
        assert!(parse_request("NEW 1 1 B 0 0 N").is_some());
    }

    #[test]
    fn gateway_rejects_malformed_lines() {
        let bad = [
            "",
            "   ",
            "new 1 1 B 1 1 N",
            "NEW 1 1 B 1 1",
            "NEW 1 1 B 1 1 N extra",
            "NEW 1 1 X 1 1 N",
            "NEW 1 1 B 1 1 M",
            "NEW +1 1 B 1 1 N",
            "NEW 1 -1 B 1 1 N",
            "NEW 1 1 B 1.5 1 N",
            "NEW 1 1 B 1_000 1 N",
            "NEW 1 1 B 1 18446744073709551616 N",
            "NEW 1 4294967296 B 1 1 N",
            "NEW 1 1 b 1 1 N",
            "CANCEL 1",
            "CANCEL 1 2 3",
            "CANCEL x 2",
            "HALT now",
            "RESUME 1",
            "BUY 1 1",
        ];
        for line in bad {
            assert_eq!(parse_request(line), None, "{line:?}");
        }
        let mut core = Core::new(config());
        assert_eq!(core.handle("NEW 1 1 B 1"), rejected(Rejection::Malformed));
        assert_eq!(
            core.handle("\u{e9}\u{1f980}"),
            rejected(Rejection::Malformed)
        );
        assert!(core.feed().is_empty() && core.journal_bytes().is_empty());
    }

    #[test]
    fn example_session() {
        let mut core = Core::new(config());
        let responses = run(
            &mut core,
            &[
                "NEW 1 1 S 10001 10 N",
                "NEW 2 2 B 10001 4 N",
                "CANCEL 1 2",
                "CANCEL 9 1",
                "CANCEL 1 1",
                "NEW 3 1 B 10000 1000 N",
                "NEW 4 1 B 10000",
            ],
        );
        assert_eq!(
            responses,
            vec![
                accepted(1, vec![Event::Rested { order: 1, qty: 10 }]),
                accepted(
                    2,
                    vec![Event::Fill {
                        maker: 1,
                        taker: 2,
                        price: 10_001,
                        qty: 4
                    }]
                ),
                rejected(Rejection::NotOwner),
                rejected(Rejection::UnknownOrder),
                accepted(3, vec![Event::Cancelled { order: 1, qty: 6 }]),
                rejected(Rejection::Risk(Reject::OrderTooLarge)),
                rejected(Rejection::Malformed),
            ]
        );
        assert_eq!(
            core.feed(),
            [
                MarketData::Depth {
                    seq: 1,
                    updates: vec![update(Side::Sell, 10_001, 10)]
                },
                MarketData::Trade {
                    seq: 2,
                    price: 10_001,
                    qty: 4
                },
                MarketData::Depth {
                    seq: 3,
                    updates: vec![update(Side::Sell, 10_001, 6)]
                },
                MarketData::Depth {
                    seq: 4,
                    updates: vec![update(Side::Sell, 10_001, 0)]
                },
            ]
        );
        assert!(core.book_orders().is_empty());
        // Account 2 bought 4, account 1 sold 4; no order of either is open any more.
        assert_eq!((core.position(2), core.open_orders(2)), (4, 0));
        assert_eq!((core.position(1), core.open_orders(1)), (-4, 0));
    }

    #[test]
    fn rejected_requests_are_not_journaled_and_publish_nothing() {
        let mut core = Core::new(config());
        core.handle("NEW 1 1 S 10001 10 N");
        let journal_before = core.journal_bytes().to_vec();
        let feed_len = core.feed().len();
        let responses = run(
            &mut core,
            &[
                "NEW 1 2 B 10000 1 N",
                "NEW 2 2 B 10051 1 N",
                "CANCEL 1 2",
                "CANCEL 5 1",
                "garbage",
            ],
        );
        assert_eq!(
            responses,
            vec![
                rejected(Rejection::DuplicateId),
                rejected(Rejection::Risk(Reject::OutsidePriceBand)),
                rejected(Rejection::NotOwner),
                rejected(Rejection::UnknownOrder),
                rejected(Rejection::Malformed),
            ]
        );
        assert_eq!(core.journal_bytes(), journal_before.as_slice());
        assert_eq!(core.feed().len(), feed_len);
        assert_eq!(
            core.book_orders(),
            vec![order(1, 1, Side::Sell, 10_001, 10)]
        );
    }

    #[test]
    fn a_filled_order_id_can_be_used_again_but_an_open_one_cannot() {
        let mut core = Core::new(config());
        let responses = run(
            &mut core,
            &[
                "NEW 1 1 S 10001 5 N",
                "NEW 1 2 B 10000 5 N",
                "NEW 2 2 B 10001 5 N",
                "NEW 1 3 B 10000 5 N",
            ],
        );
        assert_eq!(responses[1], rejected(Rejection::DuplicateId));
        assert!(matches!(responses[2], Response::Accepted { seq: 2, .. }));
        // Order 1 was filled by order 2, so id 1 is free again.
        assert!(matches!(responses[3], Response::Accepted { seq: 3, .. }));
    }

    #[test]
    fn halt_blocks_new_orders_but_not_cancels() {
        let mut core = Core::new(config());
        core.handle("NEW 1 1 B 9999 5 N");
        assert_eq!(core.handle("HALT"), Response::Ack);
        assert!(core.is_halted());
        assert_eq!(
            core.handle("NEW 2 1 B 9999 5 N"),
            rejected(Rejection::Risk(Reject::Halted))
        );
        assert_eq!(
            core.handle("CANCEL 1 1"),
            accepted(2, vec![Event::Cancelled { order: 1, qty: 5 }])
        );
        assert_eq!(core.handle("RESUME"), Response::Ack);
        assert!(!core.is_halted());
        assert!(matches!(
            core.handle("NEW 2 1 B 9999 5 N"),
            Response::Accepted { seq: 3, .. }
        ));
    }

    #[test]
    fn repeated_bad_orders_kill_the_account_but_it_may_still_cancel() {
        let mut core = Core::new(config());
        core.handle("NEW 9 5 B 9990 5 N");
        for _ in 0..3 {
            assert_eq!(
                core.handle("NEW 10 5 B 10000 0 N"),
                rejected(Rejection::Risk(Reject::InvalidOrder))
            );
        }
        assert!(core.is_killed(5));
        assert_eq!(
            core.handle("NEW 11 5 B 9990 5 N"),
            rejected(Rejection::Risk(Reject::AccountKilled))
        );
        assert!(matches!(
            core.handle("NEW 11 6 B 9990 5 N"),
            Response::Accepted { .. }
        ));
        assert_eq!(
            core.handle("CANCEL 9 5"),
            accepted(3, vec![Event::Cancelled { order: 9, qty: 5 }])
        );
        assert_eq!(core.open_orders(5), 0);
    }

    #[test]
    fn self_trade_cancel_releases_the_risk_reservation() {
        let mut core = Core::new(config());
        let responses = run(&mut core, &["NEW 1 1 S 10002 5 N", "NEW 2 1 B 10002 3 O"]);
        assert_eq!(
            responses[1],
            accepted(
                2,
                vec![
                    Event::Cancelled { order: 1, qty: 5 },
                    Event::Rested { order: 2, qty: 3 }
                ]
            )
        );
        assert_eq!((core.position(1), core.open_orders(1)), (0, 1));
        // The 5 reserved sell lots of order 1 are free again: 100 + 50 reaches the limit exactly.
        assert!(matches!(
            core.handle("NEW 3 1 S 10005 100 N"),
            Response::Accepted { .. }
        ));
        assert!(matches!(
            core.handle("NEW 4 1 S 10005 50 N"),
            Response::Accepted { .. }
        ));
        assert_eq!(
            core.handle("NEW 5 1 S 10005 1 N"),
            rejected(Rejection::Risk(Reject::PositionLimit))
        );
    }

    #[test]
    fn partial_fills_keep_the_taker_open_until_it_is_done() {
        let mut core = Core::new(config());
        let responses = run(&mut core, &["NEW 1 1 S 10001 4 N", "NEW 2 2 B 10001 10 N"]);
        assert_eq!(
            responses[1],
            accepted(
                2,
                vec![
                    Event::Fill {
                        maker: 1,
                        taker: 2,
                        price: 10_001,
                        qty: 4
                    },
                    Event::Rested { order: 2, qty: 6 }
                ]
            )
        );
        assert_eq!((core.position(2), core.open_orders(2)), (4, 1));
        assert_eq!((core.position(1), core.open_orders(1)), (-4, 0));
        // Account 2 holds 4 lots and has 6 more open: 4 + 6 + 100 = 110 is within the limit of 150.
        assert_eq!(
            core.handle("NEW 3 2 B 10000 100 N"),
            accepted(3, vec![Event::Rested { order: 3, qty: 100 }])
        );
        // 4 + 106 open + 41 = 151 is one lot too many.
        assert_eq!(
            core.handle("NEW 4 2 B 10000 41 N"),
            rejected(Rejection::Risk(Reject::PositionLimit))
        );
        // Cancelling the open remainder of order 2 reports exactly what is left.
        assert_eq!(
            core.handle("CANCEL 2 2"),
            accepted(4, vec![Event::Cancelled { order: 2, qty: 6 }])
        );
    }

    #[test]
    fn the_feed_lets_a_subscriber_rebuild_the_depth_view() {
        let mut core = Core::new(config());
        let mut view: (BTreeMap<u64, u64>, BTreeMap<u64, u64>) = Default::default();
        let mut applied = 0;
        for line in SESSION {
            core.handle(line);
            for message in &core.feed()[applied..] {
                if let MarketData::Depth { updates, .. } = message {
                    for u in updates {
                        let side = match u.side {
                            Side::Buy => &mut view.0,
                            Side::Sell => &mut view.1,
                        };
                        if u.qty == 0 {
                            side.remove(&u.price);
                        } else {
                            side.insert(u.price, u.qty);
                        }
                    }
                }
            }
            applied = core.feed().len();
            let expected = snapshot(&core.book_orders(), 2);
            let levels = |levels: &[crate::solutions::p0946_l2_depth_snapshot::Level]| {
                levels
                    .iter()
                    .map(|l| (l.price, l.qty))
                    .collect::<BTreeMap<_, _>>()
            };
            assert_eq!(view.0, levels(&expected.bids), "bids after {line}");
            assert_eq!(view.1, levels(&expected.asks), "asks after {line}");
        }
        // Sequence numbers are 1, 2, 3, ... with no gaps, and both message kinds appear.
        let seqs: Vec<u64> = core
            .feed()
            .iter()
            .map(|m| match m {
                MarketData::Trade { seq, .. } | MarketData::Depth { seq, .. } => *seq,
            })
            .collect();
        assert_eq!(seqs, (1..=seqs.len() as u64).collect::<Vec<_>>());
        assert!(
            core.feed()
                .iter()
                .any(|m| matches!(m, MarketData::Trade { .. }))
        );
    }

    #[test]
    fn replay_rebuilds_book_risk_open_orders_and_feed() {
        let mut live = Core::new(config());
        run(&mut live, &SESSION);
        let journal = live.journal_bytes().to_vec();
        // Rejected lines (CANCEL 99, the zero-price order) are not in the journal.
        let records = read(&journal).unwrap().records;
        assert_eq!(records.len(), SESSION.len() - 2);

        let replayed = Core::replay(&journal, config()).unwrap();
        assert_eq!(replayed.book_orders(), live.book_orders());
        assert_eq!(replayed.feed(), live.feed());
        assert_eq!(replayed.journal_bytes(), journal.as_slice());
        for account in 1..=6 {
            assert_eq!(
                replayed.position(account),
                live.position(account),
                "account {account}"
            );
            assert_eq!(
                replayed.open_orders(account),
                live.open_orders(account),
                "account {account}"
            );
        }
        // Positions of the two sides of every trade add up to zero.
        let net: i64 = (1..=6).map(|account| replayed.position(account)).sum();
        assert_eq!(net, 0);
    }

    #[test]
    fn a_recovered_core_keeps_trading_exactly_like_the_live_one() {
        let mut live = Core::new(config());
        run(&mut live, &SESSION);
        let mut recovered = Core::replay(live.journal_bytes(), config()).unwrap();
        let more = ["NEW 20 7 S 10001 4 N", "CANCEL 6 2", "NEW 21 7 B 9996 9 N"];
        let live_answers = run(&mut live, &more);
        let recovered_answers = run(&mut recovered, &more);
        assert_eq!(live_answers, recovered_answers);
        assert_eq!(live.feed(), recovered.feed());
        assert_eq!(live.journal_bytes(), recovered.journal_bytes());
    }

    #[test]
    fn a_torn_journal_tail_is_dropped_and_numbering_continues() {
        let mut live = Core::new(config());
        run(
            &mut live,
            &["NEW 1 1 S 10001 10 N", "NEW 2 2 B 10001 4 N", "CANCEL 1 1"],
        );
        let bytes = live.journal_bytes();
        // Cut the last record (a cancel, 25 bytes) in half.
        let crashed = &bytes[..bytes.len() - 12];
        let mut recovered = Core::replay(crashed, config()).unwrap();
        // The cancel never happened: order 1 still rests with 6 lots.
        assert_eq!(
            recovered.book_orders(),
            vec![order(1, 1, Side::Sell, 10_001, 6)]
        );
        assert_eq!(recovered.open_orders(1), 1);
        // The next accepted command gets sequence number 3 again.
        assert_eq!(
            recovered.handle("CANCEL 1 1"),
            accepted(3, vec![Event::Cancelled { order: 1, qty: 6 }])
        );
        assert_eq!(recovered.journal_bytes(), live.journal_bytes());
    }

    #[test]
    fn replay_reports_a_damaged_journal_and_a_journal_that_breaks_the_limits() {
        let mut live = Core::new(config());
        run(&mut live, &["NEW 1 1 S 10001 10 N", "NEW 2 2 B 10001 4 N"]);
        let mut damaged = live.journal_bytes().to_vec();
        damaged[14] ^= 0x40;
        assert_eq!(
            Core::replay(&damaged, config()).err(),
            Some(ReplayError::Journal(JournalError::BadChecksum {
                offset: 0
            }))
        );

        // A well-formed journal whose first order is far too large for these limits.
        let mut foreign = Journal::new();
        foreign.append(&Command::Submit {
            order: order(1, 1, Side::Buy, 10_000, 5_000),
            mode: StpMode::CancelNewest,
        });
        assert_eq!(
            Core::replay(foreign.bytes(), config()).err(),
            Some(ReplayError::Risk {
                seq: 1,
                reject: Reject::OrderTooLarge
            })
        );
        assert!(Core::replay(&[], config()).unwrap().feed().is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every accepted command goes through the same two steps, `Journal::append` and
`process`. Live traffic does them after the gateway and risk checks. Recovery does them from the
journal, after rebuilding the risk reservation. Because the engine is deterministic, both give
the same state.

**Rust concepts:**
- A slice pattern on `&[&str]` (`["NEW", id, account, side, price, qty, mode]`) checks the verb
  and the token count in one `match`.
- `Option` combinators and `?` in a function that returns `Option` keep the parser flat.
- `Result<_, ReplayError>` with `map_err` wraps two different error types into one.
- Reusing `process` for live and replay is the "single code path" rule of deterministic
  systems: a second implementation would be a second source of bugs.
- Borrowing disjoint fields (`self.journal`, `self.risk`) in one method works because the
  compiler tracks fields separately inside a method body.

```rust
use crate::solutions::p0943_self_trade_prevention::{Event, Order, Side, StpMode};
use crate::solutions::p0944_risk_checks_kill_switch::{Limits, Reject, RiskEngine};
use crate::solutions::p0946_l2_depth_snapshot::{LevelUpdate, Snapshot, diff, snapshot};
use crate::solutions::p0947_journal_and_replay::{Command, Exchange, Journal, JournalError, read};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub limits: Limits,
    pub reference_price: u64,
    /// How many price levels per side the market data feed shows.
    pub depth: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    New { order: Order, mode: StpMode },
    Cancel { id: u64, account: u32 },
    Halt,
    Resume,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejection {
    Malformed,
    UnknownOrder,
    NotOwner,
    DuplicateId,
    Risk(Reject),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Response {
    Accepted { seq: u64, events: Vec<Event> },
    Rejected(Rejection),
    Ack,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarketData {
    Trade { seq: u64, price: u64, qty: u64 },
    Depth { seq: u64, updates: Vec<LevelUpdate> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplayError {
    Journal(JournalError),
    Risk { seq: u64, reject: Reject },
}

struct OpenOrder {
    account: u32,
    side: Side,
    remaining: u64,
}

pub struct Core {
    config: Config,
    risk: RiskEngine,
    exchange: Exchange,
    journal: Journal,
    open: HashMap<u64, OpenOrder>,
    feed: Vec<MarketData>,
    last_snapshot: Snapshot,
}

impl Core {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            risk: RiskEngine::new(config.limits, config.reference_price),
            exchange: Exchange::new(),
            journal: Journal::new(),
            open: HashMap::new(),
            feed: Vec::new(),
            last_snapshot: Snapshot::default(),
        }
    }

    /// Every resting order: bids from the highest price down, then asks from the lowest price up.
    pub fn book_orders(&self) -> Vec<Order> {
        self.exchange.book().orders()
    }

    pub fn position(&self, account: u32) -> i64 {
        self.risk.position(account)
    }

    pub fn open_orders(&self, account: u32) -> u32 {
        self.risk.open_orders(account)
    }

    pub fn is_killed(&self, account: u32) -> bool {
        self.risk.is_killed(account)
    }

    pub fn is_halted(&self) -> bool {
        self.risk.is_halted()
    }

    pub fn feed(&self) -> &[MarketData] {
        &self.feed
    }

    pub fn journal_bytes(&self) -> &[u8] {
        self.journal.bytes()
    }

    fn next_feed_seq(&self) -> u64 {
        self.feed.len() as u64 + 1
    }

    /// Applies an accepted command: engine, open orders, risk bookkeeping and market data.
    /// Returns the events of the command (a `Cancel` of an open order reports one `Cancelled`).
    fn process(&mut self, cmd: &Command) -> Vec<Event> {
        let events = match cmd {
            Command::Submit { order, .. } => {
                let events = self.exchange.apply(cmd);
                self.settle(order, &events);
                events
            }
            Command::Cancel { id } => {
                self.exchange.apply(cmd);
                match self.open.remove(id) {
                    Some(open) => {
                        self.risk.on_close(open.account, open.side, open.remaining);
                        vec![Event::Cancelled {
                            order: *id,
                            qty: open.remaining,
                        }]
                    }
                    None => Vec::new(),
                }
            }
        };
        self.publish(&events);
        events
    }

    /// Updates open orders and the risk engine from the events of one submitted order.
    fn settle(&mut self, order: &Order, events: &[Event]) {
        self.open.insert(
            order.id,
            OpenOrder {
                account: order.account,
                side: order.side,
                remaining: order.qty,
            },
        );
        for event in events {
            match *event {
                Event::Fill {
                    maker, taker, qty, ..
                } => {
                    for id in [maker, taker] {
                        let Some(open) = self.open.get_mut(&id) else {
                            continue;
                        };
                        open.remaining = open.remaining.saturating_sub(qty);
                        let (account, side, done) = (open.account, open.side, open.remaining == 0);
                        self.risk.on_fill(account, side, qty);
                        if done {
                            self.risk.on_close(account, side, 0);
                            self.open.remove(&id);
                        }
                    }
                }
                Event::Cancelled { order: id, qty } => {
                    if let Some(open) = self.open.remove(&id) {
                        self.risk.on_close(open.account, open.side, qty);
                    }
                }
                Event::Rested { .. } => {}
            }
        }
    }

    /// Publishes the trades of `events`, then the depth changes since the last snapshot.
    fn publish(&mut self, events: &[Event]) {
        for event in events {
            if let Event::Fill { price, qty, .. } = *event {
                let seq = self.next_feed_seq();
                self.feed.push(MarketData::Trade { seq, price, qty });
            }
        }
        let current = snapshot(&self.exchange.book().orders(), self.config.depth);
        let updates = diff(&self.last_snapshot, &current);
        if !updates.is_empty() {
            let seq = self.next_feed_seq();
            self.feed.push(MarketData::Depth { seq, updates });
        }
        self.last_snapshot = current;
    }
}

/// One or more ASCII digits that fit the type. `str::parse` alone also accepts a leading `+`.
fn number<T: std::str::FromStr>(token: &str) -> Option<T> {
    if token.is_empty() || !token.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    token.parse().ok()
}

pub fn parse_request(line: &str) -> Option<Request> {
    let tokens: Vec<&str> = line.split_ascii_whitespace().collect();
    match tokens[..] {
        ["HALT"] => Some(Request::Halt),
        ["RESUME"] => Some(Request::Resume),
        ["CANCEL", id, account] => Some(Request::Cancel {
            id: number(id)?,
            account: number(account)?,
        }),
        ["NEW", id, account, side, price, qty, mode] => {
            let side = match side {
                "B" => Side::Buy,
                "S" => Side::Sell,
                _ => return None,
            };
            let mode = match mode {
                "N" => StpMode::CancelNewest,
                "O" => StpMode::CancelOldest,
                _ => return None,
            };
            Some(Request::New {
                order: Order {
                    id: number(id)?,
                    account: number(account)?,
                    side,
                    price: number(price)?,
                    qty: number(qty)?,
                },
                mode,
            })
        }
        _ => None,
    }
}

impl Core {
    pub fn handle(&mut self, line: &str) -> Response {
        let Some(request) = parse_request(line) else {
            return Response::Rejected(Rejection::Malformed);
        };
        let cmd = match request {
            Request::Halt => {
                self.risk.halt();
                return Response::Ack;
            }
            Request::Resume => {
                self.risk.resume();
                return Response::Ack;
            }
            Request::Cancel { id, account } => {
                match self.open.get(&id) {
                    None => return Response::Rejected(Rejection::UnknownOrder),
                    Some(open) if open.account != account => {
                        return Response::Rejected(Rejection::NotOwner);
                    }
                    Some(_) => {}
                }
                Command::Cancel { id }
            }
            Request::New { order, mode } => {
                if self.open.contains_key(&order.id) {
                    return Response::Rejected(Rejection::DuplicateId);
                }
                if let Err(reject) = self.risk.check(&order) {
                    return Response::Rejected(Rejection::Risk(reject));
                }
                Command::Submit { order, mode }
            }
        };
        let seq = self.journal.append(&cmd);
        let events = self.process(&cmd);
        Response::Accepted { seq, events }
    }

    pub fn replay(bytes: &[u8], config: Config) -> Result<Core, ReplayError> {
        let recovery = read(bytes).map_err(ReplayError::Journal)?;
        let mut core = Core::new(config);
        for (seq, cmd) in &recovery.records {
            if let Command::Submit { order, .. } = cmd {
                core.risk
                    .check(order)
                    .map_err(|reject| ReplayError::Risk { seq: *seq, reject })?;
            }
            core.process(cmd);
        }
        core.journal = Journal::from_bytes(bytes).map_err(ReplayError::Journal)?;
        Ok(core)
    }
}
```

Full tested solution: [`src/solutions/p0950_exchange_core_capstone.rs`](../src/solutions/p0950_exchange_core_capstone.rs)

</details>
