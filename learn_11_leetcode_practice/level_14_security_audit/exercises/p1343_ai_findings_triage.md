# Problem 1343: Triage the Findings of an AI Audit Tool

- **Difficulty:** Medium
- **Topics:** `BTreeMap` grouping, `Option` early returns, `std::cmp::Reverse`, `sort_by_key`, matching on strings
- **Source:** Original · [`BTreeMap::entry`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.entry), [`std::cmp::Reverse`](https://doc.rust-lang.org/std/cmp/struct.Reverse.html), [The Rust Book 6.2](https://doc.rust-lang.org/book/ch06-02-match.html)

## Real-world context

**From job descriptions:** Rain's Senior Blockchain Security Engineer role asks the engineer to "triage findings from audits, our AI red team, and our bug bounty" ([Rain: Senior Blockchain Security Engineer](https://jobs.ashbyhq.com/rain/aa39ee38-a16f-4538-9137-fa517c66fd6b)).

An AI audit tool reports many findings that cannot happen, because it missed a guard or invented
a function, and many that repeat each other. The first pass of a triage drops what the code
facts disprove and merges what repeats, so a human only reads the rest.

## Problem

You get the findings of an AI tool and a table of facts about every function in scope (the
facts come from a parser, so you can trust them). Implement `triage`. The types are already
written; `Severity` is the enum of problem 1341 (`Low < Medium < High`).

```text
pub struct AiFinding {
    pub id: u32,            // unique in the input
    pub rule: String,       // "reentrancy", "access-control", "integer-overflow", or any other text
    pub file: String,
    pub function: String,
    pub severity: Severity,
    pub confidence: u8,     // 0..=100
}

pub struct FunctionFacts {  // at most one entry per (file, name)
    pub file: String,
    pub name: String,
    pub visibility: Visibility,        // External, Public, Internal, Private
    pub is_view: bool,
    pub modifiers: Vec<String>,
    pub makes_external_call: bool,
    pub writes_state_after_call: bool, // a state variable is written after an external call
    pub has_unchecked_block: bool,
    pub compiler: (u8, u8),            // Solidity version, (0, 8) means 0.8
}

pub fn triage(findings: &[AiFinding], facts: &[FunctionFacts]) -> Triage
```

**Step 1: drop false positives.** Find the facts of the finding's `(file, function)`. The first
reason below that applies is the one reported:

- No facts exist for that `(file, function)`: `UnknownFunction` (the tool invented the
  location). This applies to every rule.
- Rule `"reentrancy"`: `NoExternalCall` if the function makes no external call; else
  `ReentrancyGuard` if a modifier is named exactly `nonReentrant`; else `EffectsBeforeCall` if
  it does not write state after the call.
- Rule `"access-control"`: `NotExternallyReachable` if the visibility is `Internal` or
  `Private`; else `ReadOnly` if the function is a view; else `AccessModifier` if some modifier
  name starts with `only` (`onlyOwner`, `onlyRole`, ...). A modifier such as `whenNotPaused` is
  not an access check.
- Rule `"integer-overflow"`: `CheckedArithmetic` if the compiler is 0.8 or newer (compare the
  pair `(major, minor)`) and the function has no unchecked block.
- Any other rule is never dropped for these reasons: the facts cannot disprove it.

**Step 2: merge duplicates.** Among the findings that are left, those with the same
`(rule, file, function)` are duplicates. The survivor of a group is the finding with the highest
severity; ties go to the higher confidence, then to the smaller id. The other ids of the group
are listed in `merged`, ascending.

**Step 3: order the result.** `kept` is sorted by the survivor's severity (highest first), then
confidence (highest first), then id (smallest first). `dropped` is sorted by id.

## Examples

```text
facts: Vault.withdraw makes an external call and writes state after it, no guard.
       Vault.sweep has `nonReentrant`.
findings: 1 reentrancy in withdraw (High, 90)
          2 reentrancy in sweep    (High, 80)
          3 reentrancy in mint     (Medium, 70)     <- no facts for `mint`

triage -> kept:    [ {id: 1, merged: []} ]
          dropped: [ {id: 2, ReentrancyGuard}, {id: 3, UnknownFunction} ]

findings 4 (Medium, 60), 5 (High, 95), 6 (High, 95) all report "access-control" on the same
open function
    -> kept: [ {id: 5, merged: [4, 6]} ]      (High beats Medium; 5 and 6 tie, smaller id wins)
```

## Constraints

- Finding ids are unique. Rule names are compared exactly (case-sensitive).
- Findings and facts can be empty; then the result is empty.

## Hints

1. Write one helper that returns `Option<DropReason>` for a finding and its facts, using early
   `return`s in the statement's order.
2. Group the survivors in a `BTreeMap<(&str, &str, &str), Vec<&AiFinding>>` keyed by rule,
   file and function.
3. `sort_by_key` with a tuple such as `(Reverse(severity), Reverse(confidence), id)` sorts by
   three keys at once.

## Starter code

Write your code in [`src/practice/p1343_ai_findings_triage.rs`](../src/practice/p1343_ai_findings_triage.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1343
```

```rust
use crate::solutions::p1341_severity_matrix_classifier::Severity;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiFinding {
    pub id: u32,
    pub rule: String,
    pub file: String,
    pub function: String,
    pub severity: Severity,
    pub confidence: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    External,
    Public,
    Internal,
    Private,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionFacts {
    pub file: String,
    pub name: String,
    pub visibility: Visibility,
    pub is_view: bool,
    pub modifiers: Vec<String>,
    pub makes_external_call: bool,
    pub writes_state_after_call: bool,
    pub has_unchecked_block: bool,
    pub compiler: (u8, u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropReason {
    UnknownFunction,
    NoExternalCall,
    ReentrancyGuard,
    EffectsBeforeCall,
    NotExternallyReachable,
    ReadOnly,
    AccessModifier,
    CheckedArithmetic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub id: u32,
    pub merged: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dropped {
    pub id: u32,
    pub reason: DropReason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Triage {
    pub kept: Vec<Kept>,
    pub dropped: Vec<Dropped>,
}

pub fn triage(findings: &[AiFinding], facts: &[FunctionFacts]) -> Triage {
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

    fn ai(id: u32, rule: &str, function: &str, severity: Severity, confidence: u8) -> AiFinding {
        AiFinding {
            id,
            rule: rule.to_string(),
            file: FILE.to_string(),
            function: function.to_string(),
            severity,
            confidence,
        }
    }

    fn func(name: &str) -> FunctionFacts {
        FunctionFacts {
            file: FILE.to_string(),
            name: name.to_string(),
            visibility: Visibility::External,
            is_view: false,
            modifiers: Vec::new(),
            makes_external_call: false,
            writes_state_after_call: false,
            has_unchecked_block: false,
            compiler: (0, 8),
        }
    }

    fn calls_then_writes(name: &str) -> FunctionFacts {
        FunctionFacts {
            makes_external_call: true,
            writes_state_after_call: true,
            ..func(name)
        }
    }

    fn with_modifier(mut f: FunctionFacts, modifier: &str) -> FunctionFacts {
        f.modifiers.push(modifier.to_string());
        f
    }

    fn dropped_reasons(findings: &[AiFinding], facts: &[FunctionFacts]) -> Vec<DropReason> {
        triage(findings, facts)
            .dropped
            .into_iter()
            .map(|d| d.reason)
            .collect()
    }

    #[test]
    fn example_from_the_statement() {
        let facts = [
            calls_then_writes("withdraw"),
            with_modifier(calls_then_writes("sweep"), "nonReentrant"),
        ];
        let findings = [
            ai(1, "reentrancy", "withdraw", Severity::High, 90),
            ai(2, "reentrancy", "sweep", Severity::High, 80),
            ai(3, "reentrancy", "mint", Severity::Medium, 70),
        ];
        let result = triage(&findings, &facts);
        assert_eq!(
            result.kept,
            [Kept {
                id: 1,
                merged: vec![]
            }]
        );
        assert_eq!(
            result.dropped,
            [
                Dropped {
                    id: 2,
                    reason: DropReason::ReentrancyGuard
                },
                Dropped {
                    id: 3,
                    reason: DropReason::UnknownFunction
                },
            ]
        );
    }

    #[test]
    fn nothing_in_nothing_out() {
        let result = triage(&[], &[]);
        assert!(result.kept.is_empty() && result.dropped.is_empty());
    }

    #[test]
    fn reentrancy_reasons_follow_the_priority_order() {
        let no_call = with_modifier(func("a"), "nonReentrant");
        let guarded = with_modifier(calls_then_writes("b"), "nonReentrant");
        let effects_first = FunctionFacts {
            makes_external_call: true,
            ..func("c")
        };
        let facts = [no_call, guarded, effects_first, calls_then_writes("d")];
        let findings: Vec<AiFinding> = ["a", "b", "c", "d"]
            .iter()
            .zip(1..)
            .map(|(name, id)| ai(id, "reentrancy", name, Severity::High, 50))
            .collect();
        assert_eq!(
            dropped_reasons(&findings, &facts),
            [
                DropReason::NoExternalCall,
                DropReason::ReentrancyGuard,
                DropReason::EffectsBeforeCall
            ]
        );
        assert_eq!(triage(&findings, &facts).kept.len(), 1);
    }

    #[test]
    fn access_control_reasons_follow_the_priority_order() {
        let private_and_guarded = FunctionFacts {
            visibility: Visibility::Private,
            ..with_modifier(func("a"), "onlyOwner")
        };
        let view_and_guarded = FunctionFacts {
            is_view: true,
            ..with_modifier(func("b"), "onlyOwner")
        };
        let guarded = with_modifier(func("c"), "onlyRole");
        let paused_only = with_modifier(func("d"), "whenNotPaused");
        let internal = FunctionFacts {
            visibility: Visibility::Internal,
            ..func("e")
        };
        let facts = [
            private_and_guarded,
            view_and_guarded,
            guarded,
            paused_only,
            internal,
        ];
        let findings: Vec<AiFinding> = ["a", "b", "c", "d", "e"]
            .iter()
            .zip(1..)
            .map(|(name, id)| ai(id, "access-control", name, Severity::High, 50))
            .collect();
        assert_eq!(
            dropped_reasons(&findings, &facts),
            [
                DropReason::NotExternallyReachable,
                DropReason::ReadOnly,
                DropReason::AccessModifier,
                DropReason::NotExternallyReachable
            ]
        );
        assert_eq!(triage(&findings, &facts).kept[0].id, 4);
    }

    #[test]
    fn overflow_is_only_a_false_positive_on_checked_arithmetic() {
        let checked = func("checked");
        let unchecked_block = FunctionFacts {
            has_unchecked_block: true,
            ..func("unchecked")
        };
        let old_compiler = FunctionFacts {
            compiler: (0, 7),
            ..func("old")
        };
        let newer = FunctionFacts {
            compiler: (1, 0),
            ..func("newer")
        };
        let facts = [checked, unchecked_block, old_compiler, newer];
        let findings: Vec<AiFinding> = ["checked", "unchecked", "old", "newer"]
            .iter()
            .zip(1..)
            .map(|(name, id)| ai(id, "integer-overflow", name, Severity::Medium, 50))
            .collect();
        let result = triage(&findings, &facts);
        let kept: Vec<u32> = result.kept.iter().map(|k| k.id).collect();
        assert_eq!(kept, [2, 3]);
        assert_eq!(
            result.dropped,
            [
                Dropped {
                    id: 1,
                    reason: DropReason::CheckedArithmetic
                },
                Dropped {
                    id: 4,
                    reason: DropReason::CheckedArithmetic
                },
            ]
        );
    }

    #[test]
    fn rules_the_facts_cannot_disprove_are_kept_but_missing_functions_never_are() {
        let facts = [func("flashLoan")];
        let findings = [
            ai(1, "flash-loan", "flashLoan", Severity::Low, 10),
            ai(2, "flash-loan", "ghost", Severity::High, 99),
            ai(3, "Reentrancy", "flashLoan", Severity::Low, 10),
        ];
        let result = triage(&findings, &facts);
        let kept: Vec<u32> = result.kept.iter().map(|k| k.id).collect();
        assert_eq!(kept, [1, 3]);
        assert_eq!(
            result.dropped,
            [Dropped {
                id: 2,
                reason: DropReason::UnknownFunction
            }]
        );
    }

    #[test]
    fn duplicates_merge_into_the_most_severe_then_most_confident_then_smallest_id() {
        let facts = [func("setOracle")];
        let findings = [
            ai(7, "access-control", "setOracle", Severity::Medium, 99),
            ai(6, "access-control", "setOracle", Severity::High, 95),
            ai(3, "access-control", "setOracle", Severity::High, 95),
            ai(5, "access-control", "setOracle", Severity::High, 60),
        ];
        let result = triage(&findings, &facts);
        assert_eq!(
            result.kept,
            [Kept {
                id: 3,
                merged: vec![5, 6, 7]
            }]
        );
        assert!(result.dropped.is_empty());
    }

    #[test]
    fn same_function_different_rule_or_file_is_not_a_duplicate() {
        let other_file = AiFinding {
            file: "src/Pool.sol".to_string(),
            ..ai(3, "access-control", "setOracle", Severity::High, 50)
        };
        let other_facts = FunctionFacts {
            file: "src/Pool.sol".to_string(),
            ..func("setOracle")
        };
        let facts = [func("setOracle"), other_facts];
        let findings = [
            ai(1, "access-control", "setOracle", Severity::High, 50),
            ai(2, "price-manipulation", "setOracle", Severity::High, 50),
            other_file,
        ];
        let result = triage(&findings, &facts);
        assert_eq!(result.kept.len(), 3);
        assert!(result.kept.iter().all(|k| k.merged.is_empty()));
    }

    #[test]
    fn kept_findings_are_ordered_by_severity_then_confidence_then_id() {
        let facts = [func("a"), func("b"), func("c"), func("d"), func("e")];
        let findings = [
            ai(10, "x", "a", Severity::Low, 99),
            ai(11, "x", "b", Severity::High, 40),
            ai(12, "x", "c", Severity::High, 90),
            ai(13, "x", "d", Severity::Medium, 90),
            ai(9, "x", "e", Severity::Medium, 90),
        ];
        let kept: Vec<u32> = triage(&findings, &facts)
            .kept
            .iter()
            .map(|k| k.id)
            .collect();
        assert_eq!(kept, [12, 11, 9, 13, 10]);
    }

    #[test]
    fn dropped_findings_are_ordered_by_id() {
        let facts = [func("a")];
        let findings = [
            ai(30, "reentrancy", "ghost", Severity::High, 50),
            ai(10, "reentrancy", "a", Severity::High, 50),
            ai(20, "reentrancy", "ghost", Severity::High, 50),
        ];
        let ids: Vec<u32> = triage(&findings, &facts)
            .dropped
            .iter()
            .map(|d| d.id)
            .collect();
        assert_eq!(ids, [10, 20, 30]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** classify every finding with a pure function from (finding, facts) to an optional
drop reason, group what remains by `(rule, file, function)`, pick one survivor per group with a
sort key, and sort the survivors with the same key.

**Rust concepts:**
- A helper that returns `Option<DropReason>` turns a priority list of rules into early returns.
- `BTreeMap::entry(..).or_default().push(..)` groups items by a borrowed tuple key.
- `std::cmp::Reverse` flips one component of a tuple sort key.
- Tuple comparison is lexicographic, so the order of the components is the order of the tie
  rules.

```rust
use crate::solutions::p1341_severity_matrix_classifier::Severity;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiFinding {
    pub id: u32,
    pub rule: String,
    pub file: String,
    pub function: String,
    pub severity: Severity,
    pub confidence: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    External,
    Public,
    Internal,
    Private,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionFacts {
    pub file: String,
    pub name: String,
    pub visibility: Visibility,
    pub is_view: bool,
    pub modifiers: Vec<String>,
    pub makes_external_call: bool,
    pub writes_state_after_call: bool,
    pub has_unchecked_block: bool,
    pub compiler: (u8, u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropReason {
    UnknownFunction,
    NoExternalCall,
    ReentrancyGuard,
    EffectsBeforeCall,
    NotExternallyReachable,
    ReadOnly,
    AccessModifier,
    CheckedArithmetic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub id: u32,
    pub merged: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dropped {
    pub id: u32,
    pub reason: DropReason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Triage {
    pub kept: Vec<Kept>,
    pub dropped: Vec<Dropped>,
}

use std::cmp::Reverse;
use std::collections::BTreeMap;

fn false_positive(finding: &AiFinding, facts: &[FunctionFacts]) -> Option<DropReason> {
    let Some(function) = facts
        .iter()
        .find(|f| f.file == finding.file && f.name == finding.function)
    else {
        return Some(DropReason::UnknownFunction);
    };
    match finding.rule.as_str() {
        "reentrancy" => {
            if !function.makes_external_call {
                Some(DropReason::NoExternalCall)
            } else if function.modifiers.iter().any(|m| m == "nonReentrant") {
                Some(DropReason::ReentrancyGuard)
            } else if !function.writes_state_after_call {
                Some(DropReason::EffectsBeforeCall)
            } else {
                None
            }
        }
        "access-control" => {
            if matches!(
                function.visibility,
                Visibility::Internal | Visibility::Private
            ) {
                Some(DropReason::NotExternallyReachable)
            } else if function.is_view {
                Some(DropReason::ReadOnly)
            } else if function.modifiers.iter().any(|m| m.starts_with("only")) {
                Some(DropReason::AccessModifier)
            } else {
                None
            }
        }
        "integer-overflow" => (function.compiler >= (0, 8) && !function.has_unchecked_block)
            .then_some(DropReason::CheckedArithmetic),
        _ => None,
    }
}

fn survivor_key(finding: &AiFinding) -> (Reverse<Severity>, Reverse<u8>, u32) {
    (
        Reverse(finding.severity),
        Reverse(finding.confidence),
        finding.id,
    )
}

pub fn triage(findings: &[AiFinding], facts: &[FunctionFacts]) -> Triage {
    let mut dropped = Vec::new();
    let mut groups: BTreeMap<(&str, &str, &str), Vec<&AiFinding>> = BTreeMap::new();
    for finding in findings {
        match false_positive(finding, facts) {
            Some(reason) => dropped.push(Dropped {
                id: finding.id,
                reason,
            }),
            None => groups
                .entry((&finding.rule, &finding.file, &finding.function))
                .or_default()
                .push(finding),
        }
    }
    let mut survivors: Vec<(&AiFinding, Vec<u32>)> = groups
        .into_values()
        .map(|mut group| {
            group.sort_by_key(|f| survivor_key(f));
            let mut merged: Vec<u32> = group[1..].iter().map(|f| f.id).collect();
            merged.sort_unstable();
            (group[0], merged)
        })
        .collect();
    survivors.sort_by_key(|(f, _)| survivor_key(f));
    dropped.sort_by_key(|d| d.id);
    Triage {
        kept: survivors
            .into_iter()
            .map(|(f, merged)| Kept { id: f.id, merged })
            .collect(),
        dropped,
    }
}
```

Full tested solution: [`src/solutions/p1343_ai_findings_triage.rs`](../src/solutions/p1343_ai_findings_triage.rs)

</details>
