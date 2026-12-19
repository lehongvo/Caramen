# Problem 1017: Merge Exchange Trade Feeds

- **Difficulty:** Hard
- **Topics:** k-way merge, `BinaryHeap` with `Reverse`, struct with a lifetime, input validation with `Result`, thin LeetCode wrapper
- **Source:** [LeetCode 23. Merge k Sorted Lists](https://leetcode.com/problems/merge-k-sorted-lists/)

## Real-world context

**From job descriptions:** EX.IO's low-latency backend role names order processing and market data distribution ([EX.IO: Low-Latency Backend Engineer](https://freehire.me/jobs/low-latency-backend-engineer-c-rust-ex-io-rkbfg556)).

A consolidated market-data service receives one trade stream per exchange, each already ordered by time. It must publish a single stream ordered by `(timestamp, venue)`, so that downstream consumers and reconciliation jobs always see the same deterministic sequence.

## Problem

**Time box:** 35 minutes.

A `Trade<'a>` has a timestamp `ts_ms: i64` (milliseconds), a `venue: &'a str`, a `price: u64` and a `qty: u64`. You get `k` feeds, `Vec<Vec<Trade<'a>>>`; each feed is supposed to be sorted by `ts_ms` (equal timestamps are allowed). Implement
`merge_trade_feeds<'a>(feeds: Vec<Vec<Trade<'a>>>) -> Result<Vec<Trade<'a>>, FeedError>`.

- **Validate first.** If some feed goes backwards in time, return `Err(FeedError::OutOfOrder { feed, index })`, where `feed` is the smallest feed number that has a problem and `index` is the position of the first trade in that feed whose `ts_ms` is smaller than the one before it. Do this before merging, so no partial result exists.
- **Merge.** Repeatedly take the first not-yet-merged trade of the feed whose head has the smallest `(ts_ms, venue, feed number)` and append it to the output. The trades of one feed keep their order. When every feed carries a single venue, the output is exactly all trades sorted by `(ts_ms, venue)`, with ties between feeds of the same venue broken by feed number.
- Empty feeds are fine, and `k` may be `0`.

The LeetCode version is a thin wrapper that is already written for you: `Solution::merge_k_lists` reads every linked list into a feed (the node value is the timestamp), calls your function and builds one list from the result. Your function does the merge.

## Examples

```text
feed 0 (binance):  (t=1, p=100) (t=4, p=101)
feed 1 (coinbase): (t=1, p=200) (t=3, p=201)
feed 2 (kraken):   (t=2, p=300)
Output timestamps and venues: (1 binance) (1 coinbase) (2 kraken) (3 coinbase) (4 binance)

feed 0: t=5, t=3        -> Err(OutOfOrder { feed: 0, index: 1 })

Solution::merge_k_lists([[1,4,5], [1,3,4], [2,6]])  ->  [1,1,2,3,4,4,5,6]
Solution::merge_k_lists([])                         ->  []
```

## Constraints

- `0 <= k <= 10_000`; the feeds hold at most `100_000` trades in total.
- Timestamps are any `i64`; venue names are non-empty strings (the LeetCode wrapper uses an empty one).
- Aim for `O(N log k)` time for `N` trades; concatenating and sorting everything is `O(N log N)`.

## Follow-ups

1. The feeds are unbounded async streams, not vectors. What does the merge look like when you can only look at one item per feed, and what happens if a quiet venue never sends anything? (Watermarks, heartbeats.)
2. Real feeds deliver a few trades slightly out of order. Instead of rejecting the whole feed, how would you repair it with a small reorder buffer, and what does that cost in latency?
3. Return an `impl Iterator<Item = Trade<'a>>` instead of a `Vec`. What state must the iterator own?

## Hints

1. Only the head of each feed can be the next output, so a min-heap of `k` heads is enough.
2. Put `Reverse((ts_ms, venue, feed))` into a `BinaryHeap`; tuples compare field by field, and `&str` is `Ord`.
3. After you pop feed `f`, push the next trade of feed `f` if there is one. `Vec::into_iter` gives you the cursor for free.

## Starter code

Write your code in [`src/practice/p1017_merge_exchange_trade_feeds.rs`](../src/practice/p1017_merge_exchange_trade_feeds.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1017
```

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trade<'a> {
    pub ts_ms: i64,
    pub venue: &'a str,
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum FeedError {
    OutOfOrder { feed: usize, index: usize },
}

pub fn merge_trade_feeds<'a>(feeds: Vec<Vec<Trade<'a>>>) -> Result<Vec<Trade<'a>>, FeedError> {
    todo!("Write your solution here")
}

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    pub fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

pub struct Solution;

impl Solution {
    pub fn merge_k_lists(lists: Vec<Option<Box<ListNode>>>) -> Option<Box<ListNode>> {
        let feeds: Vec<Vec<Trade<'static>>> = lists
            .iter()
            .map(|list| {
                let mut feed = Vec::new();
                let mut node = list.as_ref();
                while let Some(current) = node {
                    feed.push(Trade {
                        ts_ms: i64::from(current.val),
                        venue: "",
                        price: 0,
                        qty: 0,
                    });
                    node = current.next.as_ref();
                }
                feed
            })
            .collect();
        let merged = merge_trade_feeds(feeds).expect("LeetCode lists are sorted");
        let mut head = None;
        for trade in merged.iter().rev() {
            head = Some(Box::new(ListNode {
                val: trade.ts_ms as i32,
                next: head,
            }));
        }
        head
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

    fn trade(ts_ms: i64, venue: &'static str, price: u64) -> Trade<'static> {
        Trade {
            ts_ms,
            venue,
            price,
            qty: 1,
        }
    }

    fn keys(trades: &[Trade<'_>]) -> Vec<(i64, String)> {
        trades
            .iter()
            .map(|t| (t.ts_ms, t.venue.to_string()))
            .collect()
    }

    fn list(values: &[i32]) -> Option<Box<ListNode>> {
        let mut head = None;
        for &val in values.iter().rev() {
            let mut node = ListNode::new(val);
            node.next = head;
            head = Some(Box::new(node));
        }
        head
    }

    fn to_vec(mut list: &Option<Box<ListNode>>) -> Vec<i32> {
        let mut values = Vec::new();
        while let Some(node) = list {
            values.push(node.val);
            list = &node.next;
        }
        values
    }

    #[test]
    fn three_venues_merge_by_time_then_venue() {
        let feeds = vec![
            vec![trade(1, "binance", 100), trade(4, "binance", 101)],
            vec![trade(1, "coinbase", 200), trade(3, "coinbase", 201)],
            vec![trade(2, "kraken", 300)],
        ];
        let merged = merge_trade_feeds(feeds).unwrap();
        let expected: Vec<(i64, String)> = [
            (1, "binance"),
            (1, "coinbase"),
            (2, "kraken"),
            (3, "coinbase"),
            (4, "binance"),
        ]
        .iter()
        .map(|&(ts, v)| (ts, v.to_string()))
        .collect();
        assert_eq!(keys(&merged), expected);
        // The other fields travel with the trade.
        let prices: Vec<u64> = merged.iter().map(|t| t.price).collect();
        assert_eq!(prices, vec![100, 200, 300, 201, 101]);
    }

    #[test]
    fn equal_timestamp_orders_by_venue_not_by_feed_position() {
        // The feed with the alphabetically later venue is listed first.
        let feeds = vec![vec![trade(7, "kraken", 1)], vec![trade(7, "binance", 2)]];
        let merged = merge_trade_feeds(feeds).unwrap();
        assert_eq!(merged[0].venue, "binance");
        assert_eq!(merged[1].venue, "kraken");
    }

    #[test]
    fn same_venue_and_timestamp_in_two_feeds_goes_by_feed_number() {
        let feeds = vec![
            vec![trade(5, "binance", 10), trade(5, "binance", 11)],
            vec![trade(5, "binance", 20)],
        ];
        let merged = merge_trade_feeds(feeds).unwrap();
        let prices: Vec<u64> = merged.iter().map(|t| t.price).collect();
        assert_eq!(prices, vec![10, 11, 20]);
    }

    #[test]
    fn empty_input_and_empty_feeds() {
        assert_eq!(merge_trade_feeds(Vec::new()), Ok(Vec::new()));
        assert_eq!(merge_trade_feeds(vec![vec![], vec![]]), Ok(Vec::new()));
        let merged = merge_trade_feeds(vec![vec![], vec![trade(2, "kraken", 1)], vec![]]).unwrap();
        assert_eq!(merged, vec![trade(2, "kraken", 1)]);
    }

    #[test]
    fn a_single_feed_passes_through_unchanged() {
        let feed = vec![
            trade(-5, "binance", 1),
            trade(-5, "binance", 2),
            trade(9, "binance", 3),
        ];
        assert_eq!(merge_trade_feeds(vec![feed.clone()]), Ok(feed));
    }

    #[test]
    fn backwards_feed_is_rejected_with_its_position() {
        let feeds = vec![vec![trade(5, "binance", 1), trade(3, "binance", 2)]];
        assert_eq!(
            merge_trade_feeds(feeds),
            Err(FeedError::OutOfOrder { feed: 0, index: 1 })
        );
    }

    #[test]
    fn the_first_bad_feed_and_its_first_bad_trade_are_reported() {
        let ok = vec![trade(1, "a", 1), trade(1, "a", 2), trade(2, "a", 3)];
        let bad_late = vec![
            trade(1, "b", 1),
            trade(4, "b", 2),
            trade(3, "b", 3),
            trade(0, "b", 4),
        ];
        let bad_early = vec![trade(9, "c", 1), trade(8, "c", 2)];
        assert_eq!(
            merge_trade_feeds(vec![ok, bad_late, bad_early]),
            Err(FeedError::OutOfOrder { feed: 1, index: 2 })
        );
    }

    #[test]
    fn leetcode_examples() {
        let lists = vec![list(&[1, 4, 5]), list(&[1, 3, 4]), list(&[2, 6])];
        assert_eq!(
            to_vec(&Solution::merge_k_lists(lists)),
            vec![1, 1, 2, 3, 4, 4, 5, 6]
        );
        assert_eq!(Solution::merge_k_lists(Vec::new()), None);
        assert_eq!(Solution::merge_k_lists(vec![None]), None);
    }

    #[test]
    fn many_feeds_match_concatenate_and_stable_sort() {
        let venues = ["binance", "coinbase", "kraken", "okx", "bybit"];
        let mut state = 17u64;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            state >> 33
        };
        let mut feeds: Vec<Vec<Trade<'static>>> = Vec::new();
        for feed in 0..600 {
            let venue = venues[feed % venues.len()];
            let mut ts = (next() % 50) as i64;
            let mut trades = Vec::new();
            for _ in 0..(next() % 60) {
                ts += (next() % 4) as i64;
                trades.push(trade(ts, venue, next() % 1_000));
            }
            feeds.push(trades);
        }
        // Concatenating in feed order and sorting stably by (ts, venue) is the reference.
        let mut expected: Vec<Trade<'static>> = feeds.concat();
        expected.sort_by_key(|t| (t.ts_ms, t.venue));
        assert_eq!(merge_trade_feeds(feeds), Ok(expected));
    }

    #[test]
    fn leetcode_wrapper_on_many_random_lists() {
        let mut state = 23u64;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) as i32
        };
        let mut all = Vec::new();
        let mut lists = Vec::new();
        for _ in 0..100 {
            let mut values: Vec<i32> = (0..next() % 40).map(|_| next() % 2_001 - 1_000).collect();
            values.sort_unstable();
            all.extend_from_slice(&values);
            lists.push(list(&values));
        }
        all.sort_unstable();
        assert_eq!(to_vec(&Solution::merge_k_lists(lists)), all);
    }

    #[test]
    fn leetcode_wrapper_on_one_long_list() {
        let values: Vec<i32> = (0..5_000).collect();
        let merged = Solution::merge_k_lists(vec![list(&values), None, list(&[2_500])]);
        let out = to_vec(&merged);
        assert_eq!(out.len(), 5_001);
        assert!(out.windows(2).all(|w| w[0] <= w[1]));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** check every feed with `windows(2)`, then do a heap-based k-way merge. The heap holds one key `(ts_ms, venue, feed)` per non-empty feed; the trades themselves wait in per-feed iterators. Popping a key emits that feed's head and pushes the key of its next trade.

**Complexity:** `O(N log k)` time, `O(N + k)` space for `N` trades in `k` feeds.

**Rust concepts:**
- A struct with a lifetime parameter (`Trade<'a>`) can borrow its venue name; the output borrows from the same strings as the input.
- [`BinaryHeap`](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html) with [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html) is a min-heap; tuples compare lexicographically.
- [`slice::windows`](https://doc.rust-lang.org/std/primitive.slice.html#method.windows) looks at neighbouring pairs without indexing.

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trade<'a> {
    pub ts_ms: i64,
    pub venue: &'a str,
    pub price: u64,
    pub qty: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum FeedError {
    OutOfOrder { feed: usize, index: usize },
}

pub fn merge_trade_feeds<'a>(feeds: Vec<Vec<Trade<'a>>>) -> Result<Vec<Trade<'a>>, FeedError> {
    for (feed, trades) in feeds.iter().enumerate() {
        if let Some(before) = trades.windows(2).position(|w| w[1].ts_ms < w[0].ts_ms) {
            return Err(FeedError::OutOfOrder {
                feed,
                index: before + 1,
            });
        }
    }

    let total: usize = feeds.iter().map(Vec::len).sum();
    let mut cursors: Vec<std::vec::IntoIter<Trade<'a>>> =
        feeds.into_iter().map(Vec::into_iter).collect();
    let mut heads: Vec<Option<Trade<'a>>> = cursors.iter_mut().map(Iterator::next).collect();
    let mut heap: BinaryHeap<Reverse<(i64, &'a str, usize)>> = heads
        .iter()
        .enumerate()
        .filter_map(|(feed, head)| head.map(|t| Reverse((t.ts_ms, t.venue, feed))))
        .collect();

    let mut merged = Vec::with_capacity(total);
    while let Some(Reverse((_, _, feed))) = heap.pop() {
        if let Some(trade) = heads[feed].take() {
            merged.push(trade);
        }
        heads[feed] = cursors[feed].next();
        if let Some(next) = heads[feed] {
            heap.push(Reverse((next.ts_ms, next.venue, feed)));
        }
    }
    Ok(merged)
}

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    pub fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

pub struct Solution;

impl Solution {
    pub fn merge_k_lists(lists: Vec<Option<Box<ListNode>>>) -> Option<Box<ListNode>> {
        let feeds: Vec<Vec<Trade<'static>>> = lists
            .iter()
            .map(|list| {
                let mut feed = Vec::new();
                let mut node = list.as_ref();
                while let Some(current) = node {
                    feed.push(Trade {
                        ts_ms: i64::from(current.val),
                        venue: "",
                        price: 0,
                        qty: 0,
                    });
                    node = current.next.as_ref();
                }
                feed
            })
            .collect();
        let merged = merge_trade_feeds(feeds).expect("LeetCode lists are sorted");
        let mut head = None;
        for trade in merged.iter().rev() {
            head = Some(Box::new(ListNode {
                val: trade.ts_ms as i32,
                next: head,
            }));
        }
        head
    }
}
```

Full tested solution: [`src/solutions/p1017_merge_exchange_trade_feeds.rs`](../src/solutions/p1017_merge_exchange_trade_feeds.rs)

</details>
