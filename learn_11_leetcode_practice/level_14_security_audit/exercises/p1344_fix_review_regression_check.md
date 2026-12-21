# Problem 1344: Review a Fix and Catch Regressions

- **Difficulty:** Medium
- **Topics:** `Option` combinators, slices of structs, derived `Ord`, set-style comparisons with `contains`, sorting
- **Source:** Original · [`Iterator::all`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.all), [`Option::is_some_and`](https://doc.rust-lang.org/std/option/enum.Option.html#method.is_some_and), [Derivable traits](https://doc.rust-lang.org/book/appendix-03-derivable-traits.html)

## Real-world context

**From job descriptions:** Rain's Senior Blockchain Security Engineer role covers the review of contract changes before release: "Review smart contract changes and upgrades before they ship, across Solidity (EVM), Rust (Solana), and Soroban (Stellar)." ([Rain: Senior Blockchain Security Engineer](https://jobs.ashbyhq.com/rain/aa39ee38-a16f-4538-9137-fa517c66fd6b)).

After an audit the team ships a fix commit and the auditor reviews it. A fix can close one hole
and open another (a new `delegatecall`, a check that moved out of the function), so a fix review
compares the code before and after, finding by finding.

## Problem

A parser has turned the audited commit (`before`) and the fix commit (`after`) into one
`FunctionState` per function: the set of **facts** it found there. Facts are either guards
(checks the function has) or risks (dangerous constructs it uses). The types are written for
you, including `Fact::is_guard`:

```text
pub enum Fact {           // guards:  AccessControl, ReentrancyGuard, ReturnValueChecked, InputValidated
    ...                   // risks:   Delegatecall, UncheckedBlock, LowLevelCall, InlineAssembly
}
pub struct FunctionState { pub file: String, pub name: String, pub facts: Vec<Fact> }
pub struct Finding { pub id: u32, pub file: String, pub function: String, pub required: Vec<Fact> }
pub enum FixStatus { Fixed, PartiallyFixed, NotFixed }
pub struct Regression { pub file: String, pub function: String, pub kind: RegressionKind, pub fact: Fact }
pub enum RegressionKind { GuardRemoved, RiskAdded }
pub struct FixReview { pub statuses: Vec<(u32, FixStatus)>, pub regressions: Vec<Regression>, pub can_close: bool }

pub fn review_fix(before: &[FunctionState], after: &[FunctionState], findings: &[Finding]) -> FixReview
```

A `Finding` names a function and the guards (`required`, at least one) it must have after the
fix. A `(file, name)` pair appears at most once per snapshot and a fact at most once per function.

**Status of each finding** (the `statuses` list has one entry per finding, in input order):

- `Fixed`: the function exists in `after` and has **every** required fact.
- `PartiallyFixed`: the function exists in `after`, some required fact is still missing, and at
  least one required fact is present in `after` that the function did **not** have in `before`
  (the fix made progress). A function that is missing from `before` had no facts there.
- `NotFixed`: everything else, including a function that no longer exists in `after`.

**Regressions** compare the two snapshots function by function:

- `RiskAdded`: a risk fact is in the `after` function but was not in the same function in
  `before`. A function that is new in `after` has all its risk facts reported this way.
- `GuardRemoved`: a guard fact was in the `before` function and is not in the same function in
  `after`. Functions that exist only in `before` (deleted) report nothing.

`regressions` is sorted with the derived `Ord` of `Regression` (file, then function, then kind
with `GuardRemoved` before `RiskAdded`, then fact in declaration order). `can_close` is true
only if every status is `Fixed` and there are no regressions (so it is true for no findings and
no regressions).

## Examples

```text
before: withdraw {}                      after: withdraw {AccessControl, Delegatecall}
finding 1: withdraw requires [AccessControl]
  -> statuses [(1, Fixed)], regressions [ RiskAdded Delegatecall in withdraw ], can_close false

finding 2: claim requires [AccessControl, InputValidated]
before: claim {}                         after: claim {InputValidated}
  -> (2, PartiallyFixed)
after: claim {}   -> (2, NotFixed)
```

## Constraints

- A finding's `required` list holds guards only; the lists and snapshots can be long but are
  small enough for nested loops.
- Two findings may point at the same function.

## Hints

1. Write a small `find(snapshot, file, name) -> Option<&FunctionState>` and use it three times.
2. For the status, compute two things: is every required fact in `after`, and is any required
   fact in `after` but not in `before`?
3. Derive `PartialOrd, Ord` on `Regression` and call `sort()` instead of writing a comparator.

## Starter code

Write your code in [`src/practice/p1344_fix_review_regression_check.rs`](../src/practice/p1344_fix_review_regression_check.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1344
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fact {
    AccessControl,
    ReentrancyGuard,
    ReturnValueChecked,
    InputValidated,
    Delegatecall,
    UncheckedBlock,
    LowLevelCall,
    InlineAssembly,
}

impl Fact {
    pub fn is_guard(self) -> bool {
        matches!(
            self,
            Fact::AccessControl
                | Fact::ReentrancyGuard
                | Fact::ReturnValueChecked
                | Fact::InputValidated
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionState {
    pub file: String,
    pub name: String,
    pub facts: Vec<Fact>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub id: u32,
    pub file: String,
    pub function: String,
    pub required: Vec<Fact>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixStatus {
    Fixed,
    PartiallyFixed,
    NotFixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RegressionKind {
    GuardRemoved,
    RiskAdded,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Regression {
    pub file: String,
    pub function: String,
    pub kind: RegressionKind,
    pub fact: Fact,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixReview {
    pub statuses: Vec<(u32, FixStatus)>,
    pub regressions: Vec<Regression>,
    pub can_close: bool,
}

pub fn review_fix(
    before: &[FunctionState],
    after: &[FunctionState],
    findings: &[Finding],
) -> FixReview {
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

    const FILE: &str = "src/Vault.sol";

    fn state(name: &str, facts: &[Fact]) -> FunctionState {
        FunctionState {
            file: FILE.to_string(),
            name: name.to_string(),
            facts: facts.to_vec(),
        }
    }

    fn finding(id: u32, function: &str, required: &[Fact]) -> Finding {
        Finding {
            id,
            file: FILE.to_string(),
            function: function.to_string(),
            required: required.to_vec(),
        }
    }

    fn regression(function: &str, kind: RegressionKind, fact: Fact) -> Regression {
        Regression {
            file: FILE.to_string(),
            function: function.to_string(),
            kind,
            fact,
        }
    }

    fn statuses(
        before: &[FunctionState],
        after: &[FunctionState],
        findings: &[Finding],
    ) -> Vec<FixStatus> {
        review_fix(before, after, findings)
            .statuses
            .into_iter()
            .map(|(_, s)| s)
            .collect()
    }

    #[test]
    fn example_fixed_but_a_delegatecall_slipped_in() {
        let before = [state("withdraw", &[])];
        let after = [state(
            "withdraw",
            &[Fact::AccessControl, Fact::Delegatecall],
        )];
        let review = review_fix(
            &before,
            &after,
            &[finding(1, "withdraw", &[Fact::AccessControl])],
        );
        assert_eq!(review.statuses, [(1, FixStatus::Fixed)]);
        assert_eq!(
            review.regressions,
            [regression(
                "withdraw",
                RegressionKind::RiskAdded,
                Fact::Delegatecall
            )]
        );
        assert!(!review.can_close);
    }

    #[test]
    fn every_required_fact_makes_it_fixed() {
        let before = [state("claim", &[])];
        let after = [state("claim", &[Fact::InputValidated, Fact::AccessControl])];
        let required = [Fact::AccessControl, Fact::InputValidated];
        let review = review_fix(&before, &after, &[finding(7, "claim", &required)]);
        assert_eq!(review.statuses, [(7, FixStatus::Fixed)]);
        assert!(review.regressions.is_empty());
        assert!(review.can_close);
    }

    #[test]
    fn progress_without_completion_is_partially_fixed() {
        let required = [Fact::AccessControl, Fact::InputValidated];
        let findings = [finding(2, "claim", &required)];
        let before = [state("claim", &[])];
        let after = [state("claim", &[Fact::InputValidated])];
        assert_eq!(
            statuses(&before, &after, &findings),
            [FixStatus::PartiallyFixed]
        );
        // Once both guards hold, the finding is fixed whatever the function had before.
        let before = [state("claim", &[Fact::AccessControl])];
        let after = [state("claim", &[Fact::AccessControl, Fact::InputValidated])];
        assert_eq!(statuses(&before, &after, &findings), [FixStatus::Fixed]);
    }

    #[test]
    fn no_new_required_fact_means_not_fixed() {
        let required = [Fact::AccessControl, Fact::InputValidated];
        let findings = [finding(2, "claim", &required)];
        let untouched = [state("claim", &[])];
        assert_eq!(
            statuses(&untouched, &untouched, &findings),
            [FixStatus::NotFixed]
        );
        // A required fact that was already there before the fix is not progress.
        let before = [state("claim", &[Fact::AccessControl])];
        assert_eq!(statuses(&before, &before, &findings), [FixStatus::NotFixed]);
    }

    #[test]
    fn a_removed_function_cannot_be_verified() {
        let before = [state("claim", &[])];
        let after = [state("other", &[Fact::AccessControl])];
        let findings = [finding(3, "claim", &[Fact::AccessControl])];
        assert_eq!(statuses(&before, &after, &findings), [FixStatus::NotFixed]);
    }

    #[test]
    fn a_function_new_in_the_fix_counts_as_having_no_facts_before() {
        let after = [state("claim", &[Fact::AccessControl, Fact::InputValidated])];
        let required = [
            Fact::AccessControl,
            Fact::InputValidated,
            Fact::ReentrancyGuard,
        ];
        let findings = [finding(4, "claim", &required)];
        assert_eq!(
            statuses(&[], &after, &findings),
            [FixStatus::PartiallyFixed]
        );
    }

    #[test]
    fn statuses_keep_the_input_order_and_match_by_file_and_name() {
        let before = [state("a", &[]), state("b", &[])];
        let after = [state("a", &[Fact::AccessControl]), state("b", &[])];
        let other_file = Finding {
            file: "src/Pool.sol".to_string(),
            ..finding(9, "a", &[Fact::AccessControl])
        };
        let findings = [
            finding(20, "b", &[Fact::AccessControl]),
            other_file,
            finding(5, "a", &[Fact::AccessControl]),
        ];
        let review = review_fix(&before, &after, &findings);
        assert_eq!(
            review.statuses,
            [
                (20, FixStatus::NotFixed),
                (9, FixStatus::NotFixed),
                (5, FixStatus::Fixed)
            ]
        );
    }

    #[test]
    fn removed_guards_and_added_risks_are_regressions_sorted_by_the_derived_order() {
        let before = [
            state("deposit", &[Fact::ReentrancyGuard, Fact::InputValidated]),
            state("borrow", &[Fact::AccessControl, Fact::LowLevelCall]),
            state("repay", &[Fact::UncheckedBlock]),
        ];
        let after = [
            state("repay", &[Fact::UncheckedBlock, Fact::InlineAssembly]),
            state("borrow", &[Fact::LowLevelCall, Fact::Delegatecall]),
            state("deposit", &[Fact::InputValidated]),
        ];
        let review = review_fix(&before, &after, &[]);
        assert_eq!(
            review.regressions,
            [
                regression("borrow", RegressionKind::GuardRemoved, Fact::AccessControl),
                regression("borrow", RegressionKind::RiskAdded, Fact::Delegatecall),
                regression(
                    "deposit",
                    RegressionKind::GuardRemoved,
                    Fact::ReentrancyGuard
                ),
                regression("repay", RegressionKind::RiskAdded, Fact::InlineAssembly),
            ]
        );
        assert!(review.statuses.is_empty());
        assert!(!review.can_close);
    }

    #[test]
    fn new_and_deleted_functions_follow_the_stated_rules() {
        let before = [state("old", &[Fact::AccessControl, Fact::Delegatecall])];
        let after = [state("fresh", &[Fact::AccessControl, Fact::LowLevelCall])];
        let review = review_fix(&before, &after, &[]);
        assert_eq!(
            review.regressions,
            [regression(
                "fresh",
                RegressionKind::RiskAdded,
                Fact::LowLevelCall
            )]
        );
    }

    #[test]
    fn can_close_needs_every_finding_fixed_and_a_clean_diff() {
        let before = [state("a", &[]), state("b", &[])];
        let clean = [
            state("a", &[Fact::AccessControl]),
            state("b", &[Fact::InputValidated]),
        ];
        let both = [
            finding(1, "a", &[Fact::AccessControl]),
            finding(2, "b", &[Fact::InputValidated]),
        ];
        assert!(review_fix(&before, &clean, &both).can_close);
        assert!(review_fix(&before, &before, &[]).can_close);
        let one_missing = [
            finding(1, "a", &[Fact::AccessControl]),
            finding(2, "b", &[Fact::AccessControl]),
        ];
        assert!(!review_fix(&before, &clean, &one_missing).can_close);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** look each function up by `(file, name)` in both snapshots. A finding is `Fixed` when
all required facts hold after the fix, `PartiallyFixed` when at least one of them is newly
present, and `NotFixed` otherwise. Regressions are the risk facts that appear and the guard
facts that disappear; sorting uses the derived order.

**Rust concepts:**
- `Option::is_some_and` and `Iterator::all` / `any` express "exists and satisfies" in one line.
- A function that is `None` in `before` is treated as having no facts: `is_some_and` returns
  `false` for it.
- `#[derive(PartialOrd, Ord)]` on a struct compares fields in declaration order, which is the
  tie rule of the statement.
- `Iterator::map(..).collect::<Vec<_>>()` keeps the input order for `statuses`.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fact {
    AccessControl,
    ReentrancyGuard,
    ReturnValueChecked,
    InputValidated,
    Delegatecall,
    UncheckedBlock,
    LowLevelCall,
    InlineAssembly,
}

impl Fact {
    pub fn is_guard(self) -> bool {
        matches!(
            self,
            Fact::AccessControl
                | Fact::ReentrancyGuard
                | Fact::ReturnValueChecked
                | Fact::InputValidated
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionState {
    pub file: String,
    pub name: String,
    pub facts: Vec<Fact>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub id: u32,
    pub file: String,
    pub function: String,
    pub required: Vec<Fact>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixStatus {
    Fixed,
    PartiallyFixed,
    NotFixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RegressionKind {
    GuardRemoved,
    RiskAdded,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Regression {
    pub file: String,
    pub function: String,
    pub kind: RegressionKind,
    pub fact: Fact,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixReview {
    pub statuses: Vec<(u32, FixStatus)>,
    pub regressions: Vec<Regression>,
    pub can_close: bool,
}

fn find<'a>(snapshot: &'a [FunctionState], file: &str, name: &str) -> Option<&'a FunctionState> {
    snapshot.iter().find(|f| f.file == file && f.name == name)
}

fn status(finding: &Finding, before: &[FunctionState], after: &[FunctionState]) -> FixStatus {
    let Some(now) = find(after, &finding.file, &finding.function) else {
        return FixStatus::NotFixed;
    };
    let was = find(before, &finding.file, &finding.function);
    if finding.required.iter().all(|fact| now.facts.contains(fact)) {
        FixStatus::Fixed
    } else if finding.required.iter().any(|fact| {
        now.facts.contains(fact) && !was.is_some_and(|before| before.facts.contains(fact))
    }) {
        FixStatus::PartiallyFixed
    } else {
        FixStatus::NotFixed
    }
}

pub fn review_fix(
    before: &[FunctionState],
    after: &[FunctionState],
    findings: &[Finding],
) -> FixReview {
    let statuses: Vec<(u32, FixStatus)> = findings
        .iter()
        .map(|finding| (finding.id, status(finding, before, after)))
        .collect();

    let mut regressions = Vec::new();
    for now in after {
        let was = find(before, &now.file, &now.name);
        let regression = |kind, fact| Regression {
            file: now.file.clone(),
            function: now.name.clone(),
            kind,
            fact,
        };
        for &fact in &now.facts {
            let existed = was.is_some_and(|old| old.facts.contains(&fact));
            if !fact.is_guard() && !existed {
                regressions.push(regression(RegressionKind::RiskAdded, fact));
            }
        }
        let old_facts: &[Fact] = was.map_or(&[], |old| old.facts.as_slice());
        for &fact in old_facts {
            if fact.is_guard() && !now.facts.contains(&fact) {
                regressions.push(regression(RegressionKind::GuardRemoved, fact));
            }
        }
    }
    regressions.sort();

    let can_close = regressions.is_empty() && statuses.iter().all(|(_, s)| *s == FixStatus::Fixed);
    FixReview {
        statuses,
        regressions,
        can_close,
    }
}
```

Full tested solution: [`src/solutions/p1344_fix_review_regression_check.rs`](../src/solutions/p1344_fix_review_regression_check.rs)

</details>
