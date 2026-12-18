# Problem 0313: Volume by Token Pipeline

- **Difficulty:** Easy
- **Topics:** iterator adapters, `filter`, `map`, `sum`, `fold`, `reduce`, ties in `max_by_key`, explicit lifetimes
- **Source:** Original · [The Rust Book 13.2: Iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html) · [`Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html)

## Real-world context

**From interviews:** interviewing.io collects the Rust idioms interviewers ask about, with mock problems such as Meeting Rooms, K nearest and Leaderboard ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

Turning a list of records into a few numbers is the core of reporting code: daily volume per
market, average fill size, the biggest fill. An interviewer expects a short iterator pipeline
here, not index loops with mutable counters.

## Problem

A trade record looks like this (given):

```text
pub enum Status { Filled, Rejected, Cancelled }

pub struct Trade {
    pub user: String,
    pub token: String,
    pub qty: u64,          // base-token units
    pub price_ticks: u64,  // price of one unit, in integer ticks
    pub status: Status,
}
```

Only trades with status `Filled` count in the three reports below. Write each report as one
iterator pipeline over `trades`, without building a temporary `Vec`.

- `filled_volume(trades: &[Trade], token: &str) -> u64`: the sum of `qty * price_ticks` over
  the filled trades of `token`. `0` if there are none.
- `average_fill_qty(trades: &[Trade], token: &str) -> Option<u64>`: the integer mean of `qty`
  (sum divided by count, rounded down) over the filled trades of `token`, or `None` if there
  are none.
- `largest_fill<'a>(trades: &'a [Trade], token: &str) -> Option<&'a Trade>`: the filled trade
  of `token` with the greatest `qty`. If several trades share that `qty`, return the **first**
  of them in the slice. `None` if there are none.

## Examples

```text
trades = [
  alice  SOL  qty 10  price 150  Filled
  bob    SOL  qty  4  price 152  Filled
  carol  SOL  qty 50  price 149  Rejected
  dave   JUP  qty 700 price   2  Filled
  erin   SOL  qty 10  price 151  Filled
]

filled_volume(trades, "SOL")     = 10*150 + 4*152 + 10*151 = 3618
filled_volume(trades, "BONK")    = 0
average_fill_qty(trades, "SOL")  = Some(8)       ((10 + 4 + 10) / 3)
average_fill_qty(trades, "BONK") = None
largest_fill(trades, "SOL")      = Some(alice's trade)   (erin also has qty 10; alice is first)
```

## Constraints

- `trades` may be empty.
- Every sum fits in a `u64`; you do not need checked arithmetic here.

## Hints

1. Start every pipeline with `trades.iter().filter(|t| t.status == Status::Filled && t.token == token)`.
2. `sum::<u64>()` after a `map`; for the mean, `fold` a `(count, total)` pair and let
   `checked_div` deal with a count of `0`.
3. `max_by_key` returns the **last** maximum, which is the wrong end for the tie rule. Look at
   `reduce`, or reverse the iterator first.

## Starter code

Write your code in [`src/practice/p0313_volume_by_token_pipeline.rs`](../src/practice/p0313_volume_by_token_pipeline.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0313
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Filled,
    Rejected,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trade {
    pub user: String,
    pub token: String,
    pub qty: u64,
    pub price_ticks: u64,
    pub status: Status,
}

pub fn filled_volume(trades: &[Trade], token: &str) -> u64 {
    todo!("Write your solution here")
}

pub fn average_fill_qty(trades: &[Trade], token: &str) -> Option<u64> {
    todo!("Write your solution here")
}

pub fn largest_fill<'a>(trades: &'a [Trade], token: &str) -> Option<&'a Trade> {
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

    fn trade(user: &str, token: &str, qty: u64, price_ticks: u64, status: Status) -> Trade {
        Trade {
            user: user.into(),
            token: token.into(),
            qty,
            price_ticks,
            status,
        }
    }

    fn sample() -> Vec<Trade> {
        vec![
            trade("alice", "SOL", 10, 150, Status::Filled),
            trade("bob", "SOL", 4, 152, Status::Filled),
            trade("carol", "SOL", 50, 149, Status::Rejected),
            trade("dave", "JUP", 700, 2, Status::Filled),
            trade("erin", "SOL", 10, 151, Status::Filled),
        ]
    }

    #[test]
    fn example_volume_counts_only_filled_trades_of_the_token() {
        let trades = sample();
        assert_eq!(filled_volume(&trades, "SOL"), 3618);
        assert_eq!(filled_volume(&trades, "JUP"), 1400);
    }

    #[test]
    fn volume_is_zero_without_matching_fills() {
        let trades = sample();
        assert_eq!(filled_volume(&trades, "BONK"), 0);
        assert_eq!(filled_volume(&[], "SOL"), 0);
        let only_cancelled = vec![trade("a", "SOL", 5, 100, Status::Cancelled)];
        assert_eq!(filled_volume(&only_cancelled, "SOL"), 0);
    }

    #[test]
    fn token_match_is_exact() {
        let trades = vec![
            trade("a", "SOL", 1, 10, Status::Filled),
            trade("b", "sol", 1, 10, Status::Filled),
            trade("c", "SOLX", 1, 10, Status::Filled),
        ];
        assert_eq!(filled_volume(&trades, "SOL"), 10);
    }

    #[test]
    fn average_rounds_down() {
        let trades = sample();
        assert_eq!(average_fill_qty(&trades, "SOL"), Some(8));
        assert_eq!(average_fill_qty(&trades, "JUP"), Some(700));
        let trades = vec![
            trade("a", "SOL", 1, 1, Status::Filled),
            trade("b", "SOL", 2, 1, Status::Filled),
        ];
        assert_eq!(average_fill_qty(&trades, "SOL"), Some(1));
    }

    #[test]
    fn average_is_none_without_fills() {
        let trades = sample();
        assert_eq!(average_fill_qty(&trades, "BONK"), None);
        assert_eq!(average_fill_qty(&[], "SOL"), None);
        let rejected = vec![trade("a", "SOL", 5, 100, Status::Rejected)];
        assert_eq!(average_fill_qty(&rejected, "SOL"), None);
    }

    #[test]
    fn largest_fill_prefers_the_first_on_ties() {
        let trades = sample();
        let best = largest_fill(&trades, "SOL").expect("SOL has fills");
        assert_eq!(best.user, "alice");
        assert!(std::ptr::eq(best, &trades[0]));
    }

    #[test]
    fn largest_fill_ignores_unfilled_and_other_tokens() {
        let trades = sample();
        // carol's rejected 50 and dave's JUP 700 must not win for SOL.
        assert_eq!(largest_fill(&trades, "SOL").map(|t| t.qty), Some(10));
        assert_eq!(
            largest_fill(&trades, "JUP").map(|t| t.user.as_str()),
            Some("dave")
        );
    }

    #[test]
    fn largest_fill_is_none_without_fills() {
        let trades = sample();
        assert_eq!(largest_fill(&trades, "BONK"), None);
        assert_eq!(largest_fill(&[], "SOL"), None);
    }

    #[test]
    fn largest_fill_picks_a_later_strictly_larger_trade() {
        let trades = vec![
            trade("a", "SOL", 3, 1, Status::Filled),
            trade("b", "SOL", 9, 1, Status::Filled),
            trade("c", "SOL", 9, 1, Status::Filled),
            trade("d", "SOL", 2, 1, Status::Filled),
        ];
        assert_eq!(
            largest_fill(&trades, "SOL").map(|t| t.user.as_str()),
            Some("b")
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the same `filter` selects the relevant trades in all three reports; then a `map` and
`sum`, a `fold` and a `reduce` finish the job without any intermediate collection.

**Rust concepts:**
- [Iterator adapters](https://doc.rust-lang.org/book/ch13-02-iterators.html) such as `filter`
  and `map` are lazy; consumers such as `sum`, `fold` and `reduce` drive them. The compiler
  turns the chain into a single loop.
- [`u64::checked_div`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_div)
  returns `None` for a zero divisor, which is exactly the "no fills" case.
- [`Iterator::reduce`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.reduce)
  keeps the current best and only replaces it on a strictly greater `qty`, so the first of
  equal trades wins. [`max_by_key`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.max_by_key)
  documents that it returns the last maximum element.
- `largest_fill` has two reference parameters, so lifetime elision cannot tell which one the
  returned reference borrows from: `'a` on `trades` says it.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Filled,
    Rejected,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trade {
    pub user: String,
    pub token: String,
    pub qty: u64,
    pub price_ticks: u64,
    pub status: Status,
}

pub fn filled_volume(trades: &[Trade], token: &str) -> u64 {
    trades
        .iter()
        .filter(|t| t.status == Status::Filled && t.token == token)
        .map(|t| t.qty * t.price_ticks)
        .sum()
}

pub fn average_fill_qty(trades: &[Trade], token: &str) -> Option<u64> {
    let (count, total) = trades
        .iter()
        .filter(|t| t.status == Status::Filled && t.token == token)
        .fold((0u64, 0u64), |(count, total), t| (count + 1, total + t.qty));
    total.checked_div(count)
}

pub fn largest_fill<'a>(trades: &'a [Trade], token: &str) -> Option<&'a Trade> {
    trades
        .iter()
        .filter(|t| t.status == Status::Filled && t.token == token)
        .reduce(|best, t| if t.qty > best.qty { t } else { best })
}
```

Full tested solution: [`src/solutions/p0313_volume_by_token_pipeline.rs`](../src/solutions/p0313_volume_by_token_pipeline.rs)

</details>
