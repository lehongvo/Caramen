# Problem 1341: Classify Findings with a Severity Matrix

- **Difficulty:** Medium
- **Topics:** fieldless enums, `Ord` derive, lookup tables, `match`, sorting with tie-breakers
- **Source:** Original · [Cyfrin: Findings Severity](https://docs.cyfrin.io/codehawks/findings-severity), [The Rust Book 6.2](https://doc.rust-lang.org/book/ch06-02-match.html), [`slice::sort_by`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by)

## Real-world context

**From security reviews:** Trail of Bits says that "Your performance on these public leaderboards becomes your resume in this highly meritocratic field." ([Trail of Bits: Becoming a smart contract auditor](https://blog.trailofbits.com/2025/07/23/inside-ethcc8-becoming-a-smart-contract-auditor/)).

On a public audit contest, every submitted finding is rated by impact and likelihood, and a
higher severity earns a better rank and a bigger payout. A report that lists its findings most
urgent first needs the same rating, plus rules for ties.

## Problem

Audit contests rate a finding with two inputs: how bad the outcome is (**impact**) and how easy
it is to reach (**likelihood**). The matrix below is the one Cyfrin publishes for CodeHawks
contests. Implement it, then add two tie rules of this problem on top.

```text
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Impact { Low, Medium, High }
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Likelihood { Low, Medium, High }
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity { Low, Medium, High }

pub struct Assessment { pub impact: Impact, pub likelihood: Likelihood }
pub struct Rated { pub id: String, pub impact: Impact, pub likelihood: Likelihood }

pub fn severity(impact: Impact, likelihood: Likelihood) -> Severity
pub fn consensus(assessments: &[Assessment]) -> Option<Severity>
pub fn rank(findings: &[Rated]) -> Vec<&str>
```

**1. `severity`** looks the pair up in the matrix (rows are likelihood, columns are impact):

```text
                 High impact   Medium impact   Low impact
High likelihood      High          Medium        Medium
Medium likelihood    Medium        Medium        Low
Low likelihood       Medium        Low           Low
```

**2. `consensus`** rates one finding that several reviewers assessed independently. Turn every
assessment into a `Severity` with the matrix and sort the ratings from lowest to highest. The
consensus is the element at index `len / 2` (the **upper median**): with two reviewers who
disagree, the more severe rating wins. An empty slice has no consensus: return `None`.

**3. `rank`** orders findings for a report and returns their ids, most urgent first. Compare
findings by these keys, in this order:

1. higher `severity(impact, likelihood)` first;
2. on a tie, higher `impact` first (funds at risk beat an easy but small problem);
3. on a tie, higher `likelihood` first;
4. on a tie, smaller `id` first (plain `String` comparison).

## Examples

```text
severity(High, High)    -> High
severity(High, Medium)  -> Medium      (high impact alone is not enough)
severity(Low, High)     -> Medium
severity(Low, Medium)   -> Low

(each assessment below is written as (impact, likelihood))
consensus([(High, High), (Low, Low)])                   -> Some(High)    ratings [Low, High], index 1
consensus([(Low, Low), (High, High), (Medium, Medium)]) -> Some(Medium)  ratings [Low, Medium, High], index 1
consensus([])                                           -> None

rank([ {"L-1", Low, High}, {"M-1", High, Low}, {"H-1", High, High} ])
    -> ["H-1", "M-1", "L-1"]
   "L-1" is Medium (Low impact, High likelihood), "M-1" is Medium (High impact, Low likelihood);
   both are Medium, and "M-1" wins on impact.
```

## Constraints

- Use the matrix exactly as shown; there is no `Critical` or `Informational` level here.
- `rank` returns every finding exactly once, even when two findings share an id.
- No special limit on the input size.

## Hints

1. A fieldless enum casts to `usize` (`Impact::High as usize` is `2`), so a 3 by 3 array can be
   the matrix.
2. `consensus`: map, collect, `sort()`, then index. Check the empty slice first.
3. For `rank`, sort with one comparator that chains the four keys with `Ordering::then_with`
   (or compare tuples). Reverse a key by swapping the two sides of `cmp`.

## Starter code

Write your code in [`src/practice/p1341_severity_matrix_classifier.rs`](../src/practice/p1341_severity_matrix_classifier.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1341
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Impact {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Likelihood {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assessment {
    pub impact: Impact,
    pub likelihood: Likelihood,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rated {
    pub id: String,
    pub impact: Impact,
    pub likelihood: Likelihood,
}

pub fn severity(impact: Impact, likelihood: Likelihood) -> Severity {
    todo!("Write your solution here")
}

pub fn consensus(assessments: &[Assessment]) -> Option<Severity> {
    todo!("Write your solution here")
}

pub fn rank(findings: &[Rated]) -> Vec<&str> {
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

    const IMPACTS: [Impact; 3] = [Impact::Low, Impact::Medium, Impact::High];
    const LIKELIHOODS: [Likelihood; 3] = [Likelihood::Low, Likelihood::Medium, Likelihood::High];

    fn assess(impact: Impact, likelihood: Likelihood) -> Assessment {
        Assessment { impact, likelihood }
    }

    fn rated(id: &str, impact: Impact, likelihood: Likelihood) -> Rated {
        Rated {
            id: id.to_string(),
            impact,
            likelihood,
        }
    }

    #[test]
    fn matrix_matches_the_published_table_cell_by_cell() {
        use Impact::{High as IH, Low as IL, Medium as IM};
        use Likelihood::{High as LH, Low as LL, Medium as LM};
        use Severity::{High, Low, Medium};
        let cells = [
            (IH, LH, High),
            (IM, LH, Medium),
            (IL, LH, Medium),
            (IH, LM, Medium),
            (IM, LM, Medium),
            (IL, LM, Low),
            (IH, LL, Medium),
            (IM, LL, Low),
            (IL, LL, Low),
        ];
        for (impact, likelihood, expected) in cells {
            assert_eq!(
                severity(impact, likelihood),
                expected,
                "{impact:?} / {likelihood:?}"
            );
        }
    }

    #[test]
    fn only_high_impact_with_high_likelihood_is_high() {
        for impact in IMPACTS {
            for likelihood in LIKELIHOODS {
                let is_high = severity(impact, likelihood) == Severity::High;
                assert_eq!(
                    is_high,
                    impact == Impact::High && likelihood == Likelihood::High
                );
            }
        }
    }

    #[test]
    fn severity_never_drops_when_impact_or_likelihood_grows() {
        for pair in IMPACTS.windows(2) {
            for likelihood in LIKELIHOODS {
                assert!(severity(pair[0], likelihood) <= severity(pair[1], likelihood));
            }
        }
        for pair in LIKELIHOODS.windows(2) {
            for impact in IMPACTS {
                assert!(severity(impact, pair[0]) <= severity(impact, pair[1]));
            }
        }
    }

    #[test]
    fn consensus_of_nothing_is_none() {
        assert_eq!(consensus(&[]), None);
    }

    #[test]
    fn consensus_of_one_reviewer_is_that_reviewers_rating() {
        let one = [assess(Impact::High, Likelihood::Low)];
        assert_eq!(consensus(&one), Some(Severity::Medium));
    }

    #[test]
    fn two_reviewers_who_disagree_resolve_to_the_more_severe_rating() {
        let split = [
            assess(Impact::Low, Likelihood::Low),
            assess(Impact::High, Likelihood::High),
        ];
        assert_eq!(consensus(&split), Some(Severity::High));
        let reversed = [split[1], split[0]];
        assert_eq!(consensus(&reversed), Some(Severity::High));
    }

    #[test]
    fn three_reviewers_resolve_to_the_median_whatever_the_input_order() {
        let panel = [
            assess(Impact::High, Likelihood::High),
            assess(Impact::Low, Likelihood::Low),
            assess(Impact::Medium, Likelihood::Medium),
        ];
        assert_eq!(consensus(&panel), Some(Severity::Medium));
    }

    #[test]
    fn four_reviewers_use_the_upper_median() {
        let low = assess(Impact::Low, Likelihood::Low);
        let high = assess(Impact::High, Likelihood::High);
        let medium = assess(Impact::Medium, Likelihood::High);
        assert_eq!(consensus(&[low, low, high, high]), Some(Severity::High));
        assert_eq!(consensus(&[low, low, medium, high]), Some(Severity::Medium));
        assert_eq!(consensus(&[low, low, low, high]), Some(Severity::Low));
    }

    #[test]
    fn rank_breaks_a_severity_tie_by_impact_first() {
        let findings = [
            rated("L-1", Impact::Low, Likelihood::High),
            rated("M-1", Impact::High, Likelihood::Low),
            rated("H-1", Impact::High, Likelihood::High),
        ];
        assert_eq!(rank(&findings), ["H-1", "M-1", "L-1"]);
    }

    #[test]
    fn rank_uses_likelihood_then_id_after_impact() {
        let findings = [
            rated("B", Impact::Medium, Likelihood::High),
            rated("A", Impact::Medium, Likelihood::High),
            rated("C", Impact::Medium, Likelihood::Medium),
            rated("D", Impact::Low, Likelihood::Low),
        ];
        // B and A tie on all rating keys, so A comes first; C has lower likelihood but is also Medium.
        assert_eq!(rank(&findings), ["A", "B", "C", "D"]);
    }

    #[test]
    fn rank_keeps_every_finding_including_duplicate_ids() {
        let findings = [
            rated("X", Impact::Low, Likelihood::Low),
            rated("X", Impact::Medium, Likelihood::Low),
            rated("Y", Impact::High, Likelihood::High),
        ];
        assert_eq!(rank(&findings), ["Y", "X", "X"]);
        assert!(rank(&[]).is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a 3 by 3 constant table is the matrix; `consensus` is a sort plus one index; `rank`
sorts with a tuple key where the "bigger first" keys are compared in reverse.

**Complexity:** `severity` is `O(1)`; `consensus` is `O(n log n)` time and `O(n)` space; `rank`
is `O(n log n)` time and `O(n)` space.

**Rust concepts:**
- A fieldless enum with `#[derive(PartialOrd, Ord)]` orders by declaration order, so
  `Severity::Low < Severity::Medium < Severity::High`.
- `Impact::High as usize` indexes the table; the order of the variants is part of the design.
- `slice::sort_by` is stable, so equal elements keep their input order, which is the last tie
  rule for equal ids.
- Tuple comparison is lexicographic. `std::cmp::Reverse` flips one key of a tuple.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Impact {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Likelihood {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assessment {
    pub impact: Impact,
    pub likelihood: Likelihood,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rated {
    pub id: String,
    pub impact: Impact,
    pub likelihood: Likelihood,
}

use std::cmp::Reverse;

/// `MATRIX[likelihood][impact]`, both indexed Low, Medium, High.
const MATRIX: [[Severity; 3]; 3] = [
    [Severity::Low, Severity::Low, Severity::Medium],
    [Severity::Low, Severity::Medium, Severity::Medium],
    [Severity::Medium, Severity::Medium, Severity::High],
];

pub fn severity(impact: Impact, likelihood: Likelihood) -> Severity {
    MATRIX[likelihood as usize][impact as usize]
}

pub fn consensus(assessments: &[Assessment]) -> Option<Severity> {
    let mut ratings: Vec<Severity> = assessments
        .iter()
        .map(|a| severity(a.impact, a.likelihood))
        .collect();
    ratings.sort();
    ratings.get(ratings.len() / 2).copied()
}

pub fn rank(findings: &[Rated]) -> Vec<&str> {
    let mut sorted: Vec<&Rated> = findings.iter().collect();
    sorted.sort_by_key(|f| {
        (
            Reverse(severity(f.impact, f.likelihood)),
            Reverse(f.impact),
            Reverse(f.likelihood),
            f.id.as_str(),
        )
    });
    sorted.into_iter().map(|f| f.id.as_str()).collect()
}
```

Full tested solution: [`src/solutions/p1341_severity_matrix_classifier.rs`](../src/solutions/p1341_severity_matrix_classifier.rs)

</details>
