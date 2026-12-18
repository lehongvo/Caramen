# Problem 0314: Group Trades by User

- **Difficulty:** Medium
- **Topics:** `HashMap`, grouping with `entry`, borrowed keys and values, unordered iteration, `sort_by` with tie-breaks
- **Source:** Original · [The Rust Book 8.3: Hash Maps](https://doc.rust-lang.org/book/ch08-03-hash-maps.html) · [`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html)

## Real-world context

**From interviews:** a collection of scratch-building interview problems that includes rolling metrics and a log batcher ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).

Problems like these keep per-key state, and an exchange backend groups records by a key all day:
fills per account for a statement, trades per user for risk checks. A frequent follow-up is
that `HashMap` iteration order is random, so reports must sort.

## Problem

A trade record (given):

```text
pub struct Trade { pub id: u64, pub user: String, pub token: String, pub qty: u64 }
```

Implement three functions. None of them may clone a `Trade` or a user name: the maps hold
references into the input.

- `group_by_user(trades: &[Trade]) -> HashMap<&str, Vec<&Trade>>`: one entry per user that
  appears in `trades`. Each `Vec` holds that user's trades in the order of the input slice.
  Users without trades have no entry.
- `busiest_user<'a>(groups: &HashMap<&'a str, Vec<&Trade>>) -> Option<&'a str>`: the user with
  the most trades. If several users tie, return the one whose name is smallest in byte order.
  `None` for an empty map. (Because `HashMap` order is unspecified, the tie rule is what makes
  the answer deterministic.)
- `ranking_by_qty<'a>(groups: &HashMap<&'a str, Vec<&Trade>>) -> Vec<(&'a str, u64)>`: one
  `(user, total qty)` pair per user, sorted by total `qty` descending, ties by user name
  ascending.

## Examples

```text
trades = [
  #1 alice SOL qty 5
  #2 bob   JUP qty 100
  #3 alice SOL qty 7
  #4 carol SOL qty 12
  #5 bob   SOL qty 1
  #6 alice JUP qty 1
]

group_by_user(trades)   = { "alice": [#1, #3, #6], "bob": [#2, #5], "carol": [#4] }
busiest_user(groups)    = Some("alice")                  (3 trades)
ranking_by_qty(groups)  = [("bob", 101), ("alice", 13), ("carol", 12)]
```

The totals are alice `5 + 7 + 1 = 13`, bob `100 + 1 = 101` and carol `12`. If bob and carol
both had 2 trades and alice 1, `busiest_user` would return `Some("bob")`: a tie goes to the
smaller name.

## Constraints

- `trades` may be empty; user names may repeat in any order.
- Totals fit in a `u64`.

## Hints

1. `groups.entry(user).or_default().push(trade)` creates the `Vec` on first use and appends
   on every use.
2. `busiest_user` can use `min_by_key` with the key `(Reverse(group.len()), name)`:
   `std::cmp::Reverse` turns "largest count first" into "smallest key first".
3. `sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)))` sorts by quantity descending and
   then by name ascending.

## Starter code

Write your code in [`src/practice/p0314_group_trades_by_user.rs`](../src/practice/p0314_group_trades_by_user.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0314
```

```rust
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trade {
    pub id: u64,
    pub user: String,
    pub token: String,
    pub qty: u64,
}

pub fn group_by_user(trades: &[Trade]) -> HashMap<&str, Vec<&Trade>> {
    todo!("Write your solution here")
}

pub fn busiest_user<'a>(groups: &HashMap<&'a str, Vec<&Trade>>) -> Option<&'a str> {
    todo!("Write your solution here")
}

pub fn ranking_by_qty<'a>(groups: &HashMap<&'a str, Vec<&Trade>>) -> Vec<(&'a str, u64)> {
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

    fn trade(id: u64, user: &str, token: &str, qty: u64) -> Trade {
        Trade {
            id,
            user: user.into(),
            token: token.into(),
            qty,
        }
    }

    fn sample() -> Vec<Trade> {
        vec![
            trade(1, "alice", "SOL", 5),
            trade(2, "bob", "JUP", 100),
            trade(3, "alice", "SOL", 7),
            trade(4, "carol", "SOL", 12),
            trade(5, "bob", "SOL", 1),
            trade(6, "alice", "JUP", 1),
        ]
    }

    fn ids(groups: &HashMap<&str, Vec<&Trade>>, user: &str) -> Vec<u64> {
        groups[user].iter().map(|t| t.id).collect()
    }

    #[test]
    fn example_groups_keep_input_order() {
        let trades = sample();
        let groups = group_by_user(&trades);
        assert_eq!(groups.len(), 3);
        assert_eq!(ids(&groups, "alice"), [1, 3, 6]);
        assert_eq!(ids(&groups, "bob"), [2, 5]);
        assert_eq!(ids(&groups, "carol"), [4]);
    }

    #[test]
    fn groups_borrow_from_the_input() {
        let trades = sample();
        let groups = group_by_user(&trades);
        assert!(std::ptr::eq(groups["carol"][0], &trades[3]));
        assert!(std::ptr::eq(groups["bob"][1], &trades[4]));
    }

    #[test]
    fn empty_input_gives_an_empty_map() {
        let groups = group_by_user(&[]);
        assert!(groups.is_empty());
        assert_eq!(busiest_user(&groups), None);
        assert!(ranking_by_qty(&groups).is_empty());
    }

    #[test]
    fn busiest_user_has_the_most_trades() {
        let trades = sample();
        let groups = group_by_user(&trades);
        assert_eq!(busiest_user(&groups), Some("alice"));
    }

    #[test]
    fn busiest_user_ties_go_to_the_smallest_name() {
        let trades = vec![
            trade(1, "zed", "SOL", 1),
            trade(2, "bob", "SOL", 1),
            trade(3, "zed", "SOL", 1),
            trade(4, "bob", "SOL", 1),
            trade(5, "carol", "SOL", 1),
            trade(6, "amy", "SOL", 1),
        ];
        // Every new HashMap iterates in its own random order, so repeat with fresh maps.
        for _ in 0..20 {
            let groups = group_by_user(&trades);
            assert_eq!(busiest_user(&groups), Some("bob"));
        }
    }

    #[test]
    fn ranking_sorts_by_total_quantity_descending() {
        let trades = sample();
        let groups = group_by_user(&trades);
        assert_eq!(
            ranking_by_qty(&groups),
            [("bob", 101), ("alice", 13), ("carol", 12)]
        );
    }

    #[test]
    fn ranking_ties_go_to_the_smaller_name() {
        let trades = vec![
            trade(1, "dave", "SOL", 10),
            trade(2, "erin", "SOL", 10),
            trade(3, "cleo", "SOL", 4),
            trade(4, "cleo", "SOL", 6),
            trade(5, "abe", "SOL", 1),
        ];
        let groups = group_by_user(&trades);
        assert_eq!(
            ranking_by_qty(&groups),
            [("cleo", 10), ("dave", 10), ("erin", 10), ("abe", 1)]
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one pass with the entry API builds the groups. The other two functions iterate the
map, so they must not depend on its order: a total order (count, then name) picks the winner,
and a full sort produces the ranking.

**Rust concepts:**
- [`HashMap::entry`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.entry)
  with `or_default()` looks the key up once and inserts an empty `Vec` only when it is missing.
- Keys of type `&str` and values of type `&Trade` borrow from the input slice, so grouping
  allocates only the map and the vectors, not new strings. `group_by_user` has one reference
  parameter, so elision works. The other two return `&'a str` borrowed from the *keys* of the
  map, not from the reference to the map itself, so they need the named lifetime `'a`.
- Iterating a `HashMap` visits entries in an unspecified order that changes between runs.
  Break ties explicitly with a tuple key (`Reverse(len)` then name) or sort the output.
- [`std::cmp::Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html) flips the order
  of one component of a tuple key; [`Ordering::then_with`](https://doc.rust-lang.org/std/cmp/enum.Ordering.html#method.then_with)
  chains comparators.

```rust
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trade {
    pub id: u64,
    pub user: String,
    pub token: String,
    pub qty: u64,
}

pub fn group_by_user(trades: &[Trade]) -> HashMap<&str, Vec<&Trade>> {
    let mut groups: HashMap<&str, Vec<&Trade>> = HashMap::new();
    for trade in trades {
        groups.entry(trade.user.as_str()).or_default().push(trade);
    }
    groups
}

pub fn busiest_user<'a>(groups: &HashMap<&'a str, Vec<&Trade>>) -> Option<&'a str> {
    groups
        .iter()
        .min_by_key(|(name, trades)| (std::cmp::Reverse(trades.len()), **name))
        .map(|(name, _)| *name)
}

pub fn ranking_by_qty<'a>(groups: &HashMap<&'a str, Vec<&Trade>>) -> Vec<(&'a str, u64)> {
    let mut ranking: Vec<(&str, u64)> = groups
        .iter()
        .map(|(name, trades)| (*name, trades.iter().map(|t| t.qty).sum()))
        .collect();
    ranking.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    ranking
}
```

Full tested solution: [`src/solutions/p0314_group_trades_by_user.rs`](../src/solutions/p0314_group_trades_by_user.rs)

</details>
