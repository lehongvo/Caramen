# Problem 0649: Ledger Invariant Tests

- **Difficulty:** Medium
- **Topics:** property-based testing, invariants, shrinking, traits and generics, closures, `Result`
- **Source:** Original · [The Rust Book 11: Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html), [`proptest`](https://docs.rs/proptest/latest/proptest/)

## Real-world context

**From job descriptions:** property-based testing and fuzzing for a Rust node, next to storage
and consensus work ([Matter Labs: Software Engineer, Node](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)).

Libraries such as `proptest` generate random operation sequences, check invariants after every
step and shrink a failing sequence to a small one. Here you build that loop by hand for a token
ledger whose total supply may change only through mint and burn.

## Problem

A token ledger has four fixed accounts (`ACCOUNTS`) and three operations (`Op::Mint`,
`Op::Burn`, `Op::Transfer`). The given `Ledger` trait exposes them, `balance` and
`total_supply`. The given `TestLedger` implements it and can contain one planted `Bug`
(`Bug::None` is the correct ledger). The given `gen_sequence(seed, len)` produces a
deterministic random list of operations. Your job is the **test harness**:

```text
pub fn first_violation<L: Ledger>(new_ledger: impl Fn() -> L, ops: &[Op]) -> Option<Violation>
pub fn shrink<T: Clone>(items: Vec<T>, still_fails: impl Fn(&[T]) -> bool) -> Vec<T>
pub fn check<L: Ledger>(new_ledger: impl Fn() -> L, seed: u64, cases: u64, max_len: usize) -> Result<(), Failure>
```

**`first_violation`** creates a fresh ledger with `new_ledger()`, applies the operations in
order with the given `apply` helper, and after **each** operation checks these invariants in
this order. It returns the first one that is broken, or `None`:
1. `Violation::FailedOpChangedState`: the operation returned `Err`, but the four balances or
   `total_supply` differ from their values before the operation (errors must be atomic);
2. `Violation::SumMismatch`: the sum of the four balances (computed in `u128`) is not equal
   to `total_supply()`;
3. `Violation::ModelMismatch`: `total_supply()` is not equal to a model that adds `amount` for
   every **successful** `Mint`, subtracts it for every successful `Burn`, and ignores `Transfer`.
   Keep the model in `i128`.

**`shrink`** makes a failing list smaller. Run this loop and return the list:
`repeat { for i in 0.. { try the list without items[i]; if still_fails says it still fails,
keep the shorter list and do not advance i, otherwise advance i } } until a whole pass removed
nothing`. The result still fails, and removing any single item makes it pass.

**`check`** runs `cases` random cases. Case number `c` (starting at 0) uses
`gen_sequence(seed.wrapping_add(c), 1 + c as usize % max_len)`. At the first case where
`first_violation` is `Some`, shrink that sequence (a candidate "still fails" when
`first_violation` of it is `Some`), compute the violation of the **shrunk** sequence, and return
`Err(Failure { case, ops, violation })`. If no case fails, return `Ok(())`.

## Examples

```text
first_violation(correct ledger, [Mint alice 10, Burn alice 99])          -> None   (the burn fails cleanly)
first_violation(Bug::SelfTransferMints, [Mint alice 10, Transfer alice->alice 5])
                                                                        -> Some(SumMismatch)
first_violation(Bug::BurnSaturates, [Mint alice 5, Burn alice 6])        -> Some(ModelMismatch)

shrink([4, 1, 3, 2, 5, 6], |xs| xs.iter().sum::<i32>() >= 10)           -> [5, 6]
```

## Constraints

- `max_len >= 1`. `new_ledger` is called once per `first_violation` call, never shared.
- `shrink` must not call `still_fails` on the original list, only on shorter candidates, and
  it must terminate.

## Hints

1. `ACCOUNTS.map(|name| ledger.balance(name))` snapshots all balances as a `[u64; 4]`, which you
   can compare with `==` before and after an operation.
2. To pass `new_ledger` on to `first_violation` many times from `check`, hand it
   `&new_ledger`: a shared reference to an `Fn` closure is itself an `Fn`.
3. In `shrink`, build the candidate with `items.clone()` and `remove(i)`.

## Starter code

Write your code in [`src/practice/p0649_ledger_invariant_tests.rs`](../src/practice/p0649_ledger_invariant_tests.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0649
```

```rust
use std::collections::BTreeMap;

pub const ACCOUNTS: [&str; 4] = ["alice", "bob", "carol", "dave"];

/// Largest amount a single transfer may move.
pub const MAX_TRANSFER: u64 = 1_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Mint {
        to: &'static str,
        amount: u64,
    },
    Burn {
        from: &'static str,
        amount: u64,
    },
    Transfer {
        from: &'static str,
        to: &'static str,
        amount: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedgerError {
    InsufficientFunds,
    Overflow,
    LimitExceeded,
}

pub trait Ledger {
    fn mint(&mut self, to: &str, amount: u64) -> Result<(), LedgerError>;
    fn burn(&mut self, from: &str, amount: u64) -> Result<(), LedgerError>;
    fn transfer(&mut self, from: &str, to: &str, amount: u64) -> Result<(), LedgerError>;
    fn balance(&self, who: &str) -> u64;
    fn total_supply(&self) -> u64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bug {
    /// The correct ledger.
    None,
    /// A transfer from an account to itself creates money.
    SelfTransferMints,
    /// Burning more than the balance succeeds and burns what is there.
    BurnSaturates,
    /// Minting wraps around instead of failing on overflow.
    MintWraps,
    /// A transfer above `MAX_TRANSFER` is rejected only after the sender was debited.
    DebitBeforeLimitCheck,
}

pub struct TestLedger {
    bug: Bug,
    balances: BTreeMap<String, u64>,
    supply: u64,
}

impl TestLedger {
    pub fn new(bug: Bug) -> TestLedger {
        TestLedger {
            bug,
            balances: BTreeMap::new(),
            supply: 0,
        }
    }

    fn set(&mut self, who: &str, value: u64) {
        self.balances.insert(who.to_string(), value);
    }
}

impl Ledger for TestLedger {
    fn mint(&mut self, to: &str, amount: u64) -> Result<(), LedgerError> {
        if self.bug == Bug::MintWraps {
            self.set(to, self.balance(to).wrapping_add(amount));
            self.supply = self.supply.wrapping_add(amount);
            return Ok(());
        }
        let supply = self
            .supply
            .checked_add(amount)
            .ok_or(LedgerError::Overflow)?;
        self.set(to, self.balance(to) + amount); // cannot overflow: a balance never exceeds the supply
        self.supply = supply;
        Ok(())
    }

    fn burn(&mut self, from: &str, amount: u64) -> Result<(), LedgerError> {
        let balance = self.balance(from);
        let burned = match balance.checked_sub(amount) {
            Some(_) => amount,
            None if self.bug == Bug::BurnSaturates => balance,
            None => return Err(LedgerError::InsufficientFunds),
        };
        self.set(from, balance - burned);
        self.supply -= burned;
        Ok(())
    }

    fn transfer(&mut self, from: &str, to: &str, amount: u64) -> Result<(), LedgerError> {
        let (from_balance, to_balance) = (self.balance(from), self.balance(to));
        if self.bug == Bug::SelfTransferMints {
            let remaining = from_balance
                .checked_sub(amount)
                .ok_or(LedgerError::InsufficientFunds)?;
            if amount > MAX_TRANSFER {
                return Err(LedgerError::LimitExceeded);
            }
            self.set(from, remaining);
            self.set(to, to_balance + amount); // for from == to this overwrites the debit
            return Ok(());
        }
        if self.bug == Bug::DebitBeforeLimitCheck {
            let remaining = from_balance
                .checked_sub(amount)
                .ok_or(LedgerError::InsufficientFunds)?;
            self.set(from, remaining);
            if amount > MAX_TRANSFER {
                return Err(LedgerError::LimitExceeded);
            }
            self.set(to, self.balance(to) + amount);
            return Ok(());
        }
        if amount > MAX_TRANSFER {
            return Err(LedgerError::LimitExceeded);
        }
        let remaining = from_balance
            .checked_sub(amount)
            .ok_or(LedgerError::InsufficientFunds)?;
        self.set(from, remaining);
        self.set(to, self.balance(to) + amount); // cannot overflow: the supply is the upper bound
        Ok(())
    }

    fn balance(&self, who: &str) -> u64 {
        self.balances.get(who).copied().unwrap_or(0)
    }

    fn total_supply(&self) -> u64 {
        self.supply
    }
}

/// Applies one operation to a ledger.
pub fn apply<L: Ledger>(ledger: &mut L, op: &Op) -> Result<(), LedgerError> {
    match op {
        Op::Mint { to, amount } => ledger.mint(to, *amount),
        Op::Burn { from, amount } => ledger.burn(from, *amount),
        Op::Transfer { from, to, amount } => ledger.transfer(from, to, *amount),
    }
}

/// A small deterministic random generator (SplitMix64).
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}

fn gen_account(rng: &mut Rng) -> &'static str {
    ACCOUNTS[rng.below(ACCOUNTS.len() as u64) as usize]
}

fn gen_amount(rng: &mut Rng) -> u64 {
    match rng.below(8) {
        0 => 0,
        1..=3 => 1 + rng.below(100),
        4 | 5 => 1 + rng.below(10_000),
        6 => 1 + rng.below(2_000_000),
        _ => u64::MAX / 2 + rng.below(1000),
    }
}

/// Generates `len` random operations, the same list for the same `(seed, len)`.
pub fn gen_sequence(seed: u64, len: usize) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    (0..len)
        .map(|_| match rng.below(6) {
            0 | 1 => Op::Mint {
                to: gen_account(&mut rng),
                amount: gen_amount(&mut rng),
            },
            2 => Op::Burn {
                from: gen_account(&mut rng),
                amount: gen_amount(&mut rng),
            },
            _ => Op::Transfer {
                from: gen_account(&mut rng),
                to: gen_account(&mut rng),
                amount: gen_amount(&mut rng),
            },
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Violation {
    FailedOpChangedState,
    SumMismatch,
    ModelMismatch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub case: u64,
    pub ops: Vec<Op>,
    pub violation: Violation,
}

pub fn first_violation<L: Ledger>(new_ledger: impl Fn() -> L, ops: &[Op]) -> Option<Violation> {
    todo!("Write your solution here")
}

pub fn shrink<T: Clone>(items: Vec<T>, still_fails: impl Fn(&[T]) -> bool) -> Vec<T> {
    todo!("Write your solution here")
}

pub fn check<L: Ledger>(
    new_ledger: impl Fn() -> L,
    seed: u64,
    cases: u64,
    max_len: usize,
) -> Result<(), Failure> {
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

    fn ledger_with(bug: Bug) -> impl Fn() -> TestLedger {
        move || TestLedger::new(bug)
    }

    fn mint(to: &'static str, amount: u64) -> Op {
        Op::Mint { to, amount }
    }

    fn burn(from: &'static str, amount: u64) -> Op {
        Op::Burn { from, amount }
    }

    fn transfer(from: &'static str, to: &'static str, amount: u64) -> Op {
        Op::Transfer { from, to, amount }
    }

    /// Each planted bug, the violation that `check(.., seed 1, 400, 40)` reports for it, and the
    /// length of the shrunk counterexample.
    const MUTANTS: [(Bug, Violation, usize); 4] = [
        // Two transfers fund `dave`, and only then does the self-transfer have enough to move:
        // removing any single operation hides the bug, so the shrunk list keeps all four.
        (Bug::SelfTransferMints, Violation::SumMismatch, 4),
        // Burning from an empty account already "succeeds", so one operation is enough.
        (Bug::BurnSaturates, Violation::ModelMismatch, 1),
        (Bug::MintWraps, Violation::SumMismatch, 2),
        (
            Bug::DebitBeforeLimitCheck,
            Violation::FailedOpChangedState,
            2,
        ),
    ];

    #[test]
    fn shrink_keeps_a_minimal_failing_core() {
        let shrunk = shrink((1..=10).collect(), |xs: &[i32]| {
            xs.contains(&3) && xs.contains(&8)
        });
        assert_eq!(shrunk, [3, 8]);
    }

    #[test]
    fn shrink_removes_from_the_front_first_and_repeats_passes() {
        let shrunk = shrink(vec![4, 1, 3, 2, 5, 6], |xs: &[i32]| {
            xs.iter().sum::<i32>() >= 10
        });
        assert_eq!(shrunk, [5, 6]);
    }

    #[test]
    fn shrink_makes_another_pass_when_a_removal_unlocks_an_earlier_one() {
        // 10 cannot go first, because {20, 30} no longer fails; once 20 is gone, {30} still fails.
        let shrunk = shrink(vec![10, 20, 30], |xs: &[i32]| {
            let (a, b, c) = (xs.contains(&10), xs.contains(&20), xs.contains(&30));
            (a && c) || (c && !a && !b)
        });
        assert_eq!(shrunk, [30]);
    }

    #[test]
    fn shrink_can_remove_everything_and_never_touches_the_original() {
        assert!(shrink(vec!['a', 'b', 'c'], |_| true).is_empty());
        let calls = std::cell::RefCell::new(Vec::new());
        let shrunk = shrink(vec![1, 2], |xs: &[i32]| {
            calls.borrow_mut().push(xs.len());
            xs.len() == 2
        });
        assert_eq!(shrunk, [1, 2]);
        assert!(calls.borrow().iter().all(|&len| len < 2));
    }

    #[test]
    fn the_correct_ledger_has_no_violation_on_tricky_sequences() {
        let ops = [
            mint("alice", 100),
            transfer("alice", "bob", 30),
            burn("bob", 10),
            transfer("alice", "alice", 5),
            burn("alice", 1000),
            mint("carol", u64::MAX),
            mint("alice", 1),
            transfer("carol", "dave", 1_000_001),
            transfer("carol", "dave", 7),
            burn("dave", 7),
        ];
        assert_eq!(first_violation(ledger_with(Bug::None), &ops), None);
        assert_eq!(first_violation(ledger_with(Bug::None), &[]), None);
    }

    #[test]
    fn each_planted_bug_is_caught_by_a_short_hand_written_sequence() {
        let cases = [
            (
                Bug::SelfTransferMints,
                vec![mint("alice", 10), transfer("alice", "alice", 5)],
                Violation::SumMismatch,
            ),
            (
                Bug::BurnSaturates,
                vec![mint("alice", 5), burn("alice", 6)],
                Violation::ModelMismatch,
            ),
            (
                Bug::MintWraps,
                vec![mint("alice", u64::MAX), mint("alice", 2)],
                Violation::ModelMismatch,
            ),
            (
                Bug::DebitBeforeLimitCheck,
                vec![
                    mint("alice", 2_000_000),
                    transfer("alice", "bob", 1_500_000),
                ],
                Violation::FailedOpChangedState,
            ),
        ];
        for (bug, ops, expected) in cases {
            assert_eq!(first_violation(ledger_with(bug), &ops), Some(expected));
            assert_eq!(first_violation(ledger_with(Bug::None), &ops), None);
        }
    }

    #[test]
    fn a_violation_is_reported_even_when_later_operations_hide_it() {
        let ops = [
            mint("alice", 5),
            burn("alice", 6),
            mint("alice", 1),
            burn("alice", 1),
        ];
        assert_eq!(
            first_violation(ledger_with(Bug::BurnSaturates), &ops),
            Some(Violation::ModelMismatch)
        );
    }

    #[test]
    fn the_correct_ledger_survives_many_random_cases() {
        for seed in [1, 2, 3, 1000] {
            assert_eq!(check(ledger_with(Bug::None), seed, 400, 40), Ok(()));
        }
        assert_eq!(check(ledger_with(Bug::SelfTransferMints), 1, 0, 40), Ok(()));
    }

    #[test]
    fn random_search_finds_every_planted_bug_and_shrinks_the_counterexample() {
        for (bug, expected, witness_len) in MUTANTS {
            let failure = check(ledger_with(bug), 1, 400, 40).unwrap_err();
            assert_eq!(failure.ops.len(), witness_len, "{bug:?}: {:?}", failure.ops);
            assert_eq!(failure.violation, expected, "{bug:?}");
            // The counterexample is a real witness: it fails on the buggy ledger only.
            assert_eq!(
                first_violation(ledger_with(bug), &failure.ops),
                Some(failure.violation)
            );
            assert_eq!(first_violation(ledger_with(Bug::None), &failure.ops), None);
            // It is also 1-minimal: dropping any single operation makes the failure disappear.
            for i in 0..failure.ops.len() {
                let mut shorter = failure.ops.clone();
                shorter.remove(i);
                assert_eq!(first_violation(ledger_with(bug), &shorter), None);
            }
        }
    }

    #[test]
    fn check_reports_the_first_failing_case_and_is_repeatable() {
        let max_len = 40;
        for (bug, _, _) in MUTANTS {
            let failure = check(ledger_with(bug), 7, 400, max_len).unwrap_err();
            assert_eq!(
                Err(failure.clone()),
                check(ledger_with(bug), 7, 400, max_len)
            );
            for case in 0..failure.case {
                let ops = gen_sequence(7 + case, 1 + case as usize % max_len);
                assert_eq!(first_violation(ledger_with(bug), &ops), None, "case {case}");
            }
            let ops = gen_sequence(7 + failure.case, 1 + failure.case as usize % max_len);
            assert!(first_violation(ledger_with(bug), &ops).is_some());
        }
    }

    #[test]
    fn single_operation_cases_expose_only_the_one_step_bug() {
        for (bug, _, _) in MUTANTS {
            let result = check(ledger_with(bug), 1, 400, 1);
            assert_eq!(result.is_err(), bug == Bug::BurnSaturates, "{bug:?}");
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a property test is three pieces. A generator makes inputs (given), an oracle decides
whether a run is wrong (`first_violation`: an accounting identity, a simple model and an
atomicity rule), and a shrinker turns a long random failure into a short, readable one.
Each planted bug breaks a different rule, so each one needs a different check to be caught.
Shrinking by removal stops at a list where no single operation can be dropped. That is not
always the shortest witness: real libraries also shrink the values (smaller amounts) and try
several removals at once.

**Complexity:** `first_violation` is `O(ops)`. `shrink` calls `still_fails` `O(n^2)` times in
the worst case for `n` items, which is fine because counterexamples are short.

**Rust concepts:**
- A generic function with a trait bound (`L: Ledger`) and a factory closure (`impl Fn() -> L`)
  runs the same harness against any implementation.
- `&F` implements `Fn` whenever `F` does, so one closure can be lent to many calls.
- [`array::map`](https://doc.rust-lang.org/std/primitive.array.html#method.map) builds a
  snapshot with no allocation.
- Mixed-width arithmetic with `u128` and `i128` keeps the oracle itself free of overflow.

```rust
use std::collections::BTreeMap;

pub const ACCOUNTS: [&str; 4] = ["alice", "bob", "carol", "dave"];

/// Largest amount a single transfer may move.
pub const MAX_TRANSFER: u64 = 1_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Mint {
        to: &'static str,
        amount: u64,
    },
    Burn {
        from: &'static str,
        amount: u64,
    },
    Transfer {
        from: &'static str,
        to: &'static str,
        amount: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedgerError {
    InsufficientFunds,
    Overflow,
    LimitExceeded,
}

pub trait Ledger {
    fn mint(&mut self, to: &str, amount: u64) -> Result<(), LedgerError>;
    fn burn(&mut self, from: &str, amount: u64) -> Result<(), LedgerError>;
    fn transfer(&mut self, from: &str, to: &str, amount: u64) -> Result<(), LedgerError>;
    fn balance(&self, who: &str) -> u64;
    fn total_supply(&self) -> u64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bug {
    /// The correct ledger.
    None,
    /// A transfer from an account to itself creates money.
    SelfTransferMints,
    /// Burning more than the balance succeeds and burns what is there.
    BurnSaturates,
    /// Minting wraps around instead of failing on overflow.
    MintWraps,
    /// A transfer above `MAX_TRANSFER` is rejected only after the sender was debited.
    DebitBeforeLimitCheck,
}

pub struct TestLedger {
    bug: Bug,
    balances: BTreeMap<String, u64>,
    supply: u64,
}

impl TestLedger {
    pub fn new(bug: Bug) -> TestLedger {
        TestLedger {
            bug,
            balances: BTreeMap::new(),
            supply: 0,
        }
    }

    fn set(&mut self, who: &str, value: u64) {
        self.balances.insert(who.to_string(), value);
    }
}

impl Ledger for TestLedger {
    fn mint(&mut self, to: &str, amount: u64) -> Result<(), LedgerError> {
        if self.bug == Bug::MintWraps {
            self.set(to, self.balance(to).wrapping_add(amount));
            self.supply = self.supply.wrapping_add(amount);
            return Ok(());
        }
        let supply = self
            .supply
            .checked_add(amount)
            .ok_or(LedgerError::Overflow)?;
        self.set(to, self.balance(to) + amount); // cannot overflow: a balance never exceeds the supply
        self.supply = supply;
        Ok(())
    }

    fn burn(&mut self, from: &str, amount: u64) -> Result<(), LedgerError> {
        let balance = self.balance(from);
        let burned = match balance.checked_sub(amount) {
            Some(_) => amount,
            None if self.bug == Bug::BurnSaturates => balance,
            None => return Err(LedgerError::InsufficientFunds),
        };
        self.set(from, balance - burned);
        self.supply -= burned;
        Ok(())
    }

    fn transfer(&mut self, from: &str, to: &str, amount: u64) -> Result<(), LedgerError> {
        let (from_balance, to_balance) = (self.balance(from), self.balance(to));
        if self.bug == Bug::SelfTransferMints {
            let remaining = from_balance
                .checked_sub(amount)
                .ok_or(LedgerError::InsufficientFunds)?;
            if amount > MAX_TRANSFER {
                return Err(LedgerError::LimitExceeded);
            }
            self.set(from, remaining);
            self.set(to, to_balance + amount); // for from == to this overwrites the debit
            return Ok(());
        }
        if self.bug == Bug::DebitBeforeLimitCheck {
            let remaining = from_balance
                .checked_sub(amount)
                .ok_or(LedgerError::InsufficientFunds)?;
            self.set(from, remaining);
            if amount > MAX_TRANSFER {
                return Err(LedgerError::LimitExceeded);
            }
            self.set(to, self.balance(to) + amount);
            return Ok(());
        }
        if amount > MAX_TRANSFER {
            return Err(LedgerError::LimitExceeded);
        }
        let remaining = from_balance
            .checked_sub(amount)
            .ok_or(LedgerError::InsufficientFunds)?;
        self.set(from, remaining);
        self.set(to, self.balance(to) + amount); // cannot overflow: the supply is the upper bound
        Ok(())
    }

    fn balance(&self, who: &str) -> u64 {
        self.balances.get(who).copied().unwrap_or(0)
    }

    fn total_supply(&self) -> u64 {
        self.supply
    }
}

/// Applies one operation to a ledger.
pub fn apply<L: Ledger>(ledger: &mut L, op: &Op) -> Result<(), LedgerError> {
    match op {
        Op::Mint { to, amount } => ledger.mint(to, *amount),
        Op::Burn { from, amount } => ledger.burn(from, *amount),
        Op::Transfer { from, to, amount } => ledger.transfer(from, to, *amount),
    }
}

/// A small deterministic random generator (SplitMix64).
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}

fn gen_account(rng: &mut Rng) -> &'static str {
    ACCOUNTS[rng.below(ACCOUNTS.len() as u64) as usize]
}

fn gen_amount(rng: &mut Rng) -> u64 {
    match rng.below(8) {
        0 => 0,
        1..=3 => 1 + rng.below(100),
        4 | 5 => 1 + rng.below(10_000),
        6 => 1 + rng.below(2_000_000),
        _ => u64::MAX / 2 + rng.below(1000),
    }
}

/// Generates `len` random operations, the same list for the same `(seed, len)`.
pub fn gen_sequence(seed: u64, len: usize) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    (0..len)
        .map(|_| match rng.below(6) {
            0 | 1 => Op::Mint {
                to: gen_account(&mut rng),
                amount: gen_amount(&mut rng),
            },
            2 => Op::Burn {
                from: gen_account(&mut rng),
                amount: gen_amount(&mut rng),
            },
            _ => Op::Transfer {
                from: gen_account(&mut rng),
                to: gen_account(&mut rng),
                amount: gen_amount(&mut rng),
            },
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Violation {
    FailedOpChangedState,
    SumMismatch,
    ModelMismatch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub case: u64,
    pub ops: Vec<Op>,
    pub violation: Violation,
}

fn snapshot<L: Ledger>(ledger: &L) -> ([u64; 4], u64) {
    (
        ACCOUNTS.map(|name| ledger.balance(name)),
        ledger.total_supply(),
    )
}

pub fn first_violation<L: Ledger>(new_ledger: impl Fn() -> L, ops: &[Op]) -> Option<Violation> {
    let mut ledger = new_ledger();
    let mut model: i128 = 0;
    for op in ops {
        let before = snapshot(&ledger);
        let result = apply(&mut ledger, op);
        if result.is_err() && snapshot(&ledger) != before {
            return Some(Violation::FailedOpChangedState);
        }
        if result.is_ok() {
            match op {
                Op::Mint { amount, .. } => model += i128::from(*amount),
                Op::Burn { amount, .. } => model -= i128::from(*amount),
                Op::Transfer { .. } => {}
            }
        }
        let sum: u128 = ACCOUNTS
            .iter()
            .map(|name| u128::from(ledger.balance(name)))
            .sum();
        if sum != u128::from(ledger.total_supply()) {
            return Some(Violation::SumMismatch);
        }
        if i128::from(ledger.total_supply()) != model {
            return Some(Violation::ModelMismatch);
        }
    }
    None
}

pub fn shrink<T: Clone>(items: Vec<T>, still_fails: impl Fn(&[T]) -> bool) -> Vec<T> {
    let mut items = items;
    loop {
        let mut removed_any = false;
        let mut i = 0;
        while i < items.len() {
            let mut candidate = items.clone();
            candidate.remove(i);
            if still_fails(&candidate) {
                items = candidate;
                removed_any = true;
            } else {
                i += 1;
            }
        }
        if !removed_any {
            return items;
        }
    }
}

pub fn check<L: Ledger>(
    new_ledger: impl Fn() -> L,
    seed: u64,
    cases: u64,
    max_len: usize,
) -> Result<(), Failure> {
    for case in 0..cases {
        let len = 1 + case as usize % max_len;
        let ops = gen_sequence(seed.wrapping_add(case), len);
        if let Some(found) = first_violation(&new_ledger, &ops) {
            let ops = shrink(ops, |candidate| {
                first_violation(&new_ledger, candidate).is_some()
            });
            let violation = first_violation(&new_ledger, &ops).unwrap_or(found);
            return Err(Failure {
                case,
                ops,
                violation,
            });
        }
    }
    Ok(())
}
```

Full tested solution: [`src/solutions/p0649_ledger_invariant_tests.rs`](../src/solutions/p0649_ledger_invariant_tests.rs)

</details>
