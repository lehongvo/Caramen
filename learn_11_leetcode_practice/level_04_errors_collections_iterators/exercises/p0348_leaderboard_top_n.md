# Problem 0348: Leaderboard Top N

- **Difficulty:** Medium
- **Topics:** `BTreeSet` with a composite key, `Reverse`, keeping two indexes in sync, tie-breaking, design
- **Source:** Original · [`BTreeSet`](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html), [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html)

## Real-world context

**From interviews:** a list of Rust interview questions includes mock problems such as a
leaderboard, next to Meeting Rooms, K nearest restaurants and a rate limiter ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

Trading competitions, airdrop campaigns and game backends all rank wallets by a score that
changes all the time. The interview version asks for fast updates and a fast top-N query, and
the follow-up questions are about ties and about removing a cheater.

## Problem

A trading competition ranks wallets by profit and loss (PnL, an `i64`). Implement
`Leaderboard`:

```text
Leaderboard::new() -> Self
record(&mut self, account: &str, pnl_delta: i64)
remove(&mut self, account: &str) -> bool
top(&self, n: usize) -> Vec<(String, i64)>
rank_of(&self, account: &str) -> Option<usize>
```

- `record` adds `pnl_delta` (which can be negative) to the account's score. An account that is
  not on the board yet starts at `0`, so recording `0` for a new account puts it on the board.
- `remove` takes the account off the board and returns `true`. It returns `false` if the
  account was not on the board.
- The **ranking order** is: higher score first. Accounts with equal scores are ordered by
  account name, ascending (byte order, as `String` compares).
- `top(n)` returns the first `n` accounts in ranking order as `(account, score)` pairs. If the
  board has fewer than `n` accounts it returns all of them, and `top(0)` is empty.
- `rank_of` returns the 1-based position of the account in the ranking order, or `None` if it
  is not on the board. Equal scores still get different ranks (the tie-break decides).

## Examples

```text
record("alice", 50)
record("bob", 80)
record("carol", 50)
top(2)          -> [("bob", 80), ("alice", 50)]   (alice before carol: equal score, name order)
rank_of("carol")-> Some(3)
record("carol", 40)                               (carol is now at 90)
top(1)          -> [("carol", 90)]
remove("carol") -> true
rank_of("carol")-> None
top(10)         -> [("bob", 80), ("alice", 50)]
```

## Constraints

- At most `10^5` accounts and `10^5` calls.
- Scores always stay within `-10^15..=10^15`, so `i64` arithmetic cannot overflow.
- `record`, `remove` and `top(n)` should take `O(log m + n)` time for `m` accounts. `rank_of`
  may take `O(rank)`.

## Hints

1. A `HashMap` from account to score finds the current score quickly but cannot list the best
   accounts. You need a second structure that is always sorted by the ranking order.
2. A `BTreeSet<(Reverse<i64>, String)>` iterates in exactly the ranking order: `Reverse` makes
   higher scores come first, and the name breaks ties.
3. A score change is "remove the old entry from the set, insert the new one". Do it in that
   order, or the stale entry stays in the ranking.

## Starter code

Write your code in [`src/practice/p0348_leaderboard_top_n.rs`](../src/practice/p0348_leaderboard_top_n.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0348
```

```rust
#[derive(Default)]
pub struct Leaderboard {}

impl Leaderboard {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn record(&mut self, account: &str, pnl_delta: i64) {
        todo!("Write your solution here")
    }

    pub fn remove(&mut self, account: &str) -> bool {
        todo!("Write your solution here")
    }

    pub fn top(&self, n: usize) -> Vec<(String, i64)> {
        todo!("Write your solution here")
    }

    pub fn rank_of(&self, account: &str) -> Option<usize> {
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

    fn entries(pairs: &[(&str, i64)]) -> Vec<(String, i64)> {
        pairs.iter().map(|&(a, s)| (a.to_string(), s)).collect()
    }

    #[test]
    fn example_sequence() {
        let mut board = Leaderboard::new();
        board.record("alice", 50);
        board.record("bob", 80);
        board.record("carol", 50);
        assert_eq!(board.top(2), entries(&[("bob", 80), ("alice", 50)]));
        assert_eq!(board.rank_of("carol"), Some(3));
        board.record("carol", 40);
        assert_eq!(board.top(1), entries(&[("carol", 90)]));
        assert!(board.remove("carol"));
        assert_eq!(board.rank_of("carol"), None);
        assert_eq!(board.top(10), entries(&[("bob", 80), ("alice", 50)]));
    }

    #[test]
    fn equal_scores_are_ordered_by_account_name() {
        let mut board = Leaderboard::new();
        for account in ["zed", "amy", "mia"] {
            board.record(account, 10);
        }
        assert_eq!(
            board.top(3),
            entries(&[("amy", 10), ("mia", 10), ("zed", 10)])
        );
        assert_eq!(board.rank_of("mia"), Some(2));
    }

    #[test]
    fn negative_deltas_move_an_account_down() {
        let mut board = Leaderboard::new();
        board.record("alice", 100);
        board.record("bob", 60);
        board.record("alice", -70);
        assert_eq!(board.top(2), entries(&[("bob", 60), ("alice", 30)]));
        assert_eq!(board.rank_of("alice"), Some(2));
    }

    #[test]
    fn scores_accumulate_without_duplicate_entries() {
        let mut board = Leaderboard::new();
        for _ in 0..5 {
            board.record("alice", 10);
        }
        assert_eq!(board.top(10), entries(&[("alice", 50)]));
    }

    #[test]
    fn a_zero_record_puts_a_new_account_on_the_board() {
        let mut board = Leaderboard::new();
        board.record("alice", 5);
        board.record("bob", 0);
        board.record("carol", -5);
        assert_eq!(
            board.top(5),
            entries(&[("alice", 5), ("bob", 0), ("carol", -5)])
        );
    }

    #[test]
    fn top_handles_zero_and_oversized_n() {
        let mut board = Leaderboard::new();
        assert!(board.top(3).is_empty());
        board.record("alice", 1);
        assert!(board.top(0).is_empty());
        assert_eq!(board.top(100), entries(&[("alice", 1)]));
    }

    #[test]
    fn remove_reports_whether_the_account_was_there() {
        let mut board = Leaderboard::new();
        board.record("alice", 1);
        assert!(!board.remove("bob"));
        assert!(board.remove("alice"));
        assert!(!board.remove("alice"));
        assert!(board.top(5).is_empty());
        board.record("alice", 7);
        assert_eq!(board.top(5), entries(&[("alice", 7)]));
    }

    #[test]
    fn thousand_accounts_match_a_sorted_vector() {
        let mut board = Leaderboard::new();
        let mut model: Vec<(String, i64)> = Vec::new();
        for i in 0..1000_i64 {
            let account = format!("w{i:04}");
            let score = (i * 37) % 101 - 50;
            board.record(&account, score);
            model.push((account, score));
        }
        // A second round of updates for every third account.
        for i in (0..1000_i64).step_by(3) {
            board.record(&format!("w{i:04}"), 25);
            model[i as usize].1 += 25;
        }
        model.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        assert_eq!(board.top(10), model[..10].to_vec());
        assert_eq!(board.top(1000), model);
        assert_eq!(board.rank_of(&model[499].0), Some(500));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `scores` maps an account to its score, and `ranking` is a `BTreeSet` of
`(Reverse(score), account)` that is kept in sync with it. Iterating the set yields the
accounts in ranking order, so `top(n)` is `take(n)` and `rank_of` is the position of the
account's entry. Every change to a score removes the old entry from `ranking` and inserts the
new one.

**Rust concepts:**
- [`Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html) turns an ascending order
  into a descending one without writing a custom `Ord`. Tuples compare field by field, which
  gives the "score descending, then name ascending" rule for free.
- [`BTreeSet`](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html) is a sorted
  set. Its iterator is lazy, so `take(n)` costs `O(n)` after the `O(log m)` descent, and
  `range(..entry).count()` counts the entries that sort before `entry`.
- Two collections that describe the same data must change together. Keeping that logic in the
  methods of one type means no caller can leave them out of sync.

```rust
use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap};

#[derive(Default)]
pub struct Leaderboard {
    scores: HashMap<String, i64>,
    ranking: BTreeSet<(Reverse<i64>, String)>,
}

impl Leaderboard {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, account: &str, pnl_delta: i64) {
        let old_score = self.scores.get(account).copied();
        if let Some(old_score) = old_score {
            self.ranking
                .remove(&(Reverse(old_score), account.to_string()));
        }
        let new_score = old_score.unwrap_or(0) + pnl_delta;
        self.scores.insert(account.to_string(), new_score);
        self.ranking
            .insert((Reverse(new_score), account.to_string()));
    }

    pub fn remove(&mut self, account: &str) -> bool {
        match self.scores.remove(account) {
            Some(score) => {
                self.ranking.remove(&(Reverse(score), account.to_string()));
                true
            }
            None => false,
        }
    }

    pub fn top(&self, n: usize) -> Vec<(String, i64)> {
        self.ranking
            .iter()
            .take(n)
            .map(|(Reverse(score), account)| (account.clone(), *score))
            .collect()
    }

    pub fn rank_of(&self, account: &str) -> Option<usize> {
        let score = *self.scores.get(account)?;
        // Every entry that sorts before this account's entry ranks above it.
        let entry = (Reverse(score), account.to_string());
        Some(self.ranking.range(..entry).count() + 1)
    }
}
```

Full tested solution: [`src/solutions/p0348_leaderboard_top_n.rs`](../src/solutions/p0348_leaderboard_top_n.rs)

</details>
