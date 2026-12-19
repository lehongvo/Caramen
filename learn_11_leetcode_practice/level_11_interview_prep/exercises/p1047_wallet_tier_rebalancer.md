# Problem 1047: Wallet Tier Rebalancer

- **Difficulty:** Medium
- **Topics:** system design in code, hot/warm/cold custody, plan then apply, approvals over a digest, `HashSet`, atomic updates
- **Source:** Original · [std::collections::HashSet](https://doc.rust-lang.org/std/collections/struct.HashSet.html) · [u128::checked_sub](https://doc.rust-lang.org/std/primitive.u128.html#method.checked_sub)

## Real-world context

**From interviews:** a crypto exchange design answer splits custody into hot, warm and cold wallets and also covers deposit detection, withdrawals, a double-entry ledger and compliance ([techinterview.org: System design for a crypto exchange wallet](https://www.techinterview.org/post/3233474481/system-design-design-coinbase-crypto-exchange-wallet-custody-trading-engine-blockchain-integration-compliance-security/)).

A custody team runs this logic as a scheduled job that proposes sweeps between tiers. The sweep into or out of cold storage is the step that humans must sign off, so the proposal has to be a reviewable object and not a side effect.

## Problem

**Time box:** 45 minutes (10 minutes for the design brief, 35 minutes for the code).

### Design brief

An exchange keeps customer funds in three wallet tiers per asset:

- **Hot**: online keys, signs withdrawals automatically. It holds only a small float (the usual rule of thumb in such interview answers is a few percent of the assets).
- **Warm**: semi-online keys, the buffer that refills hot.
- **Cold**: offline keys and several people. It holds most of the funds.

**Requirements.** A rebalancer job looks at the three balances of one asset every few minutes and proposes the transfers that bring hot and warm back to their target levels. Moves between hot and warm are automatic. **Every move into or out of cold needs approval** from a quorum of distinct approvers before anything is executed.

**Scale assumptions.** About 200 assets, one plan per asset per run, at most four moves per plan, a quorum of 2 approvers. Balances are integers in the asset's smallest unit (satoshi, lamport, wei) and fit in `u128`.

**Failure modes the code must handle.**

- Cold storage does not hold enough to refill hot: the plan moves what it can and reports the `shortfall` so that someone is paged.
- The policy is nonsense (`min > target` or `target > max`): refuse to plan.
- A plan is approved and then edited: approvals sign a **digest of the exact moves**, so an edited plan has no valid approvals.
- A plan is stale when it runs (balances changed since planning): the whole plan is rejected and **nothing** is applied, never half of it.
- The same approver signs twice, or signs a different plan: that must not count towards the quorum.

### What to implement

Implement one method and three functions. Amounts are `u128`; the examples read them as whole USDC to stay short.

```text
pub enum Tier { Hot, Warm, Cold }
pub struct Band { pub min: u128, pub target: u128, pub max: u128 }   // valid when min <= target <= max
pub struct Policy { pub hot: Band, pub warm: Band }
pub struct Holdings { pub asset: String, pub hot: u128, pub warm: u128, pub cold: u128 }
pub struct Move { pub from: Tier, pub to: Tier, pub amount: u128 }
pub struct Plan { pub asset: String, pub moves: Vec<Move>, pub shortfall: u128 }
```

#### `Move::needs_approval(&self) -> bool`

`true` exactly when `from` or `to` is `Tier::Cold`.

#### `plan_rebalance(holdings: &Holdings, policy: &Policy) -> Result<Plan, PlanError>`

1. If either band is invalid, return `Err(PlanError::InvalidPolicy)`.
2. **Hot.** If `hot < policy.hot.min`, hot wants `hot_in = target - hot`. If `hot > policy.hot.max`, hot gives back `hot_out = hot - target`. Otherwise both are 0. (They are never both positive.)
3. **Warm.** Let `warm_after = warm + hot_out - hot_in`, as if hot were fully served. (It can be negative on paper; do the comparison without `u128` underflow.)
   - If `warm_after < policy.warm.min`: warm wants `policy.warm.target - warm_after` from cold. `cold_to_warm` is that amount, but at most `holdings.cold`.
   - Else if `warm_after > policy.warm.max`: `warm_to_cold = warm_after - policy.warm.target`.
   - Otherwise nothing moves between warm and cold.
4. `warm_to_hot = min(hot_in, warm + cold_to_warm)`: hot gets what warm can really pay once the cold refill has arrived.
5. `moves` lists the non-zero moves in **this order**, which keeps every move payable when the plan is executed top to bottom: `Cold -> Warm` (`cold_to_warm`), `Warm -> Hot` (`warm_to_hot`), `Hot -> Warm` (`hot_out`), `Warm -> Cold` (`warm_to_cold`).
6. `shortfall = policy.hot.min - final_hot` (0 if `final_hot` is not below the minimum), where `final_hot = hot + warm_to_hot - hot_out`.
7. `asset` is copied from `holdings`.

#### `plan_digest(plan: &Plan) -> [u8; 32]`

`sha256` (use `crate::hash::sha256`) of these bytes, in order:

```text
1 byte    length of the asset name in bytes (asset names are at most 255 bytes)
n bytes   the asset name (UTF-8)
then for every move, in plan order:
  1 byte  tag of `from`   (Hot = 0, Warm = 1, Cold = 2)
  1 byte  tag of `to`
  16 bytes the amount, big-endian
```

`shortfall` is not part of the digest (it is information for the on-call, not an action). The helper `Tier::tag` is given.

#### `apply_plan(holdings: &mut Holdings, plan: &Plan, approvals: &[Approval], quorum: usize) -> Result<(), ApplyError>`

An `Approval { approver: String, digest: [u8; 32] }` says that `approver` signed the plan with that digest. Check in this order and stop at the first failure:

1. `plan.asset != holdings.asset`: `Err(ApplyError::WrongAsset)`.
2. If at least one move `needs_approval`: count the **distinct** `approver` names among the approvals whose `digest` equals `plan_digest(plan)`. If that count `have` is below `quorum`, return `Err(ApplyError::NotEnoughApprovals { have, need: quorum })`. A plan without cold moves needs no approvals at all.
3. Execute the moves in order on a copy. If a move takes more than its source tier holds, return `Err(ApplyError::Insufficient { index })` with the index of that move in `plan.moves`, and leave `holdings` **unchanged**.
4. Otherwise store the copy in `holdings`.

## Examples

Policy used below: hot `{ min: 50, target: 100, max: 200 }`, warm `{ min: 500, target: 1000, max: 2000 }`.

```text
hot 300, warm 1200, cold 10000
  -> moves [Hot -> Warm 200], shortfall 0          (hot above max: back to target; no approval)

hot 20, warm 520, cold 10000
  -> moves [Cold -> Warm 560, Warm -> Hot 80]      (warm_after = 440 < 500, so warm is refilled to 1000;
                                                     the first move needs approval)

hot 100, warm 2500, cold 1000
  -> moves [Warm -> Cold 1500]                     (warm above max: back to target; needs approval)

hot 10, warm 0, cold 30
  -> moves [Cold -> Warm 30, Warm -> Hot 30], shortfall 10   (cold cannot cover the gap)
```

## Constraints

- Every balance and every band bound is below `2^100`, so sums of three of them never overflow `u128`.
- `quorum` may be 0 (then no approval is ever required).

## Follow-ups

1. The job runs every minute and the previous plan is still waiting for its second approver. How do you stop the next run from planning on balances that are already earmarked? (Think: plan ids, in-flight moves counted in the next plan, plan expiry.)
2. Why do approvers sign a digest of the moves and not "plan 42"? What else would you add to the signed bytes in production (chain, destination addresses, expiry time)?
3. A compromised rebalancer service can propose any plan. What stops it from draining cold storage even if it can also forge approvals in its own database?

## Hints

1. Compute `hot_in`, `hot_out`, `cold_to_warm`, `warm_to_cold` and `warm_to_hot` as plain numbers first, then build the move list from a small array and drop the zeros.
2. `warm_after < warm.min` can be written without subtraction: `warm + hot_out < hot_in + warm.min`.
3. For the approval count, collect the matching approvers into a `HashSet<&str>`; its `len()` is the number of distinct approvers.

## Starter code

Write your code in [`src/practice/p1047_wallet_tier_rebalancer.rs`](../src/practice/p1047_wallet_tier_rebalancer.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1047
```

```rust
use crate::hash::sha256;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    Hot,
    Warm,
    Cold,
}

impl Tier {
    /// The byte that represents the tier in the plan digest.
    pub fn tag(self) -> u8 {
        match self {
            Tier::Hot => 0,
            Tier::Warm => 1,
            Tier::Cold => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Band {
    pub min: u128,
    pub target: u128,
    pub max: u128,
}

impl Band {
    pub fn is_valid(&self) -> bool {
        self.min <= self.target && self.target <= self.max
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Policy {
    pub hot: Band,
    pub warm: Band,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holdings {
    pub asset: String,
    pub hot: u128,
    pub warm: u128,
    pub cold: u128,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub from: Tier,
    pub to: Tier,
    pub amount: u128,
}

impl Move {
    pub fn needs_approval(&self) -> bool {
        todo!("Write your solution here")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub asset: String,
    pub moves: Vec<Move>,
    pub shortfall: u128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approval {
    pub approver: String,
    pub digest: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    InvalidPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyError {
    WrongAsset,
    NotEnoughApprovals { have: usize, need: usize },
    Insufficient { index: usize },
}

pub fn plan_rebalance(holdings: &Holdings, policy: &Policy) -> Result<Plan, PlanError> {
    todo!("Write your solution here")
}

pub fn plan_digest(plan: &Plan) -> [u8; 32] {
    todo!("Write your solution here")
}

pub fn apply_plan(
    holdings: &mut Holdings,
    plan: &Plan,
    approvals: &[Approval],
    quorum: usize,
) -> Result<(), ApplyError> {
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

    const POLICY: Policy = Policy {
        hot: Band {
            min: 50,
            target: 100,
            max: 200,
        },
        warm: Band {
            min: 500,
            target: 1000,
            max: 2000,
        },
    };

    fn holdings(hot: u128, warm: u128, cold: u128) -> Holdings {
        Holdings {
            asset: "USDC".into(),
            hot,
            warm,
            cold,
        }
    }

    fn mv(from: Tier, to: Tier, amount: u128) -> Move {
        Move { from, to, amount }
    }

    fn plan(hot: u128, warm: u128, cold: u128) -> Plan {
        plan_rebalance(&holdings(hot, warm, cold), &POLICY).unwrap()
    }

    fn approve(who: &str, digest: [u8; 32]) -> Approval {
        Approval {
            approver: who.into(),
            digest,
        }
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn balanced_tiers_need_no_moves() {
        let p = plan(100, 1000, 50_000);
        assert!(p.moves.is_empty());
        assert_eq!(p.shortfall, 0);
        assert_eq!(p.asset, "USDC");
        // Inside the band but not at the target: still nothing to do.
        assert!(plan(200, 2000, 5).moves.is_empty());
        assert!(plan(50, 500, 5).moves.is_empty());
    }

    #[test]
    fn hot_above_max_goes_back_to_warm_without_approval() {
        let p = plan(300, 1200, 10_000);
        assert_eq!(p.moves, [mv(Tier::Hot, Tier::Warm, 200)]);
        assert!(p.moves.iter().all(|m| !m.needs_approval()));
        assert_eq!(p.shortfall, 0);
    }

    #[test]
    fn hot_below_min_is_refilled_from_warm() {
        let p = plan(20, 700, 10_000);
        assert_eq!(p.moves, [mv(Tier::Warm, Tier::Hot, 80)]);
        assert!(!p.moves[0].needs_approval());
    }

    #[test]
    fn warm_refill_from_cold_comes_first_and_needs_approval() {
        let p = plan(20, 520, 10_000);
        assert_eq!(
            p.moves,
            [
                mv(Tier::Cold, Tier::Warm, 560),
                mv(Tier::Warm, Tier::Hot, 80)
            ]
        );
        assert!(p.moves[0].needs_approval());
        assert!(!p.moves[1].needs_approval());
        // Warm alone is short and hot is fine: only the cold refill.
        assert_eq!(
            plan(100, 100, 10_000).moves,
            [mv(Tier::Cold, Tier::Warm, 900)]
        );
    }

    #[test]
    fn warm_above_max_is_swept_to_cold_with_approval() {
        let p = plan(100, 2500, 1000);
        assert_eq!(p.moves, [mv(Tier::Warm, Tier::Cold, 1500)]);
        assert!(p.moves[0].needs_approval());
        // A hot surplus can push warm over its maximum in the same plan.
        let p = plan(400, 1900, 0);
        assert_eq!(
            p.moves,
            [
                mv(Tier::Hot, Tier::Warm, 300),
                mv(Tier::Warm, Tier::Cold, 1200)
            ]
        );
    }

    #[test]
    fn cold_that_cannot_cover_the_gap_reports_a_shortfall() {
        let p = plan(10, 0, 30);
        assert_eq!(
            p.moves,
            [
                mv(Tier::Cold, Tier::Warm, 30),
                mv(Tier::Warm, Tier::Hot, 30)
            ]
        );
        assert_eq!(p.shortfall, 10);
        // Nothing anywhere: no moves, the whole gap to the minimum is the shortfall.
        let p = plan(10, 0, 0);
        assert!(p.moves.is_empty());
        assert_eq!(p.shortfall, 40);
    }

    #[test]
    fn invalid_policy_is_refused() {
        let mut bad = POLICY;
        bad.hot.min = 150;
        assert_eq!(
            plan_rebalance(&holdings(100, 1000, 1), &bad),
            Err(PlanError::InvalidPolicy)
        );
        let mut bad = POLICY;
        bad.warm.max = 900;
        assert_eq!(
            plan_rebalance(&holdings(100, 1000, 1), &bad),
            Err(PlanError::InvalidPolicy)
        );
    }

    #[test]
    fn digest_matches_a_pinned_value() {
        // sha256 of: 04 "USDC" | 02 01 <560 as 16 bytes BE> | 01 00 <80 as 16 bytes BE>,
        // computed with Python's hashlib.
        let p = plan(20, 520, 10_000);
        assert_eq!(
            hex(&plan_digest(&p)),
            "b28c668f95d51c9906fb095e2907d9824d4b3b7faa1d2ca876c9b72a0688b13a"
        );
        let mut other = p.clone();
        other.moves[1].amount = 81;
        assert_ne!(plan_digest(&p), plan_digest(&other));
    }

    #[test]
    fn cold_moves_need_a_quorum_of_distinct_approvers() {
        let p = plan(20, 520, 10_000);
        let d = plan_digest(&p);
        let mut h = holdings(20, 520, 10_000);

        assert_eq!(
            apply_plan(&mut h, &p, &[], 2),
            Err(ApplyError::NotEnoughApprovals { have: 0, need: 2 })
        );
        // The same approver twice counts once.
        assert_eq!(
            apply_plan(&mut h, &p, &[approve("alice", d), approve("alice", d)], 2),
            Err(ApplyError::NotEnoughApprovals { have: 1, need: 2 })
        );
        // An approval of some other plan does not count.
        let wrong = [approve("alice", d), approve("bob", [7; 32])];
        assert_eq!(
            apply_plan(&mut h, &p, &wrong, 2),
            Err(ApplyError::NotEnoughApprovals { have: 1, need: 2 })
        );
        assert_eq!(h, holdings(20, 520, 10_000));

        assert_eq!(
            apply_plan(&mut h, &p, &[approve("alice", d), approve("bob", d)], 2),
            Ok(())
        );
        assert_eq!(h, holdings(100, 1000, 9440));
    }

    #[test]
    fn an_edited_plan_loses_its_approvals() {
        let mut p = plan(20, 520, 10_000);
        let signed = plan_digest(&p);
        p.moves[0].amount = 9000;
        let mut h = holdings(20, 520, 10_000);
        let approvals = [approve("alice", signed), approve("bob", signed)];
        assert_eq!(
            apply_plan(&mut h, &p, &approvals, 2),
            Err(ApplyError::NotEnoughApprovals { have: 0, need: 2 })
        );
        assert_eq!(h, holdings(20, 520, 10_000));
    }

    #[test]
    fn hot_warm_plans_run_without_any_approval() {
        let p = plan(300, 1200, 10_000);
        let mut h = holdings(300, 1200, 10_000);
        assert_eq!(apply_plan(&mut h, &p, &[], 2), Ok(()));
        assert_eq!(h, holdings(100, 1400, 10_000));
    }

    #[test]
    fn a_stale_plan_is_rejected_and_nothing_is_applied() {
        let p = Plan {
            asset: "USDC".into(),
            moves: vec![
                mv(Tier::Hot, Tier::Warm, 10),
                mv(Tier::Warm, Tier::Cold, 500),
            ],
            shortfall: 0,
        };
        let d = plan_digest(&p);
        let approvals = [approve("alice", d), approve("bob", d)];
        let mut h = holdings(20, 0, 0);
        assert_eq!(
            apply_plan(&mut h, &p, &approvals, 2),
            Err(ApplyError::Insufficient { index: 1 })
        );
        assert_eq!(h, holdings(20, 0, 0));
    }

    #[test]
    fn a_plan_for_another_asset_is_rejected() {
        let p = plan(300, 1200, 10_000);
        let mut h = holdings(300, 1200, 10_000);
        h.asset = "USDT".into();
        assert_eq!(apply_plan(&mut h, &p, &[], 2), Err(ApplyError::WrongAsset));
    }

    #[test]
    fn planning_and_applying_conserves_funds_and_converges() {
        for hot in [0, 10, 50, 99, 100, 200, 201, 500] {
            for warm in [0, 100, 499, 500, 1000, 2000, 2001, 5000] {
                for cold in [0, 30, 10_000] {
                    let before = holdings(hot, warm, cold);
                    let p = plan_rebalance(&before, &POLICY).unwrap();
                    let d = plan_digest(&p);
                    let approvals = [approve("alice", d), approve("bob", d)];
                    let mut after = before.clone();
                    apply_plan(&mut after, &p, &approvals, 2).unwrap();

                    let ctx = format!("hot {hot} warm {warm} cold {cold}");
                    assert_eq!(
                        after.hot + after.warm + after.cold,
                        hot + warm + cold,
                        "{ctx}"
                    );
                    assert!(after.hot <= POLICY.hot.max, "{ctx}");
                    assert!(after.warm <= POLICY.warm.max, "{ctx}");
                    assert_eq!(
                        POLICY.hot.min.saturating_sub(after.hot),
                        p.shortfall,
                        "{ctx}"
                    );
                    if cold == 10_000 {
                        assert_eq!(p.shortfall, 0, "{ctx}");
                        assert!(after.warm >= POLICY.warm.min, "{ctx}");
                        let again = plan_rebalance(&after, &POLICY).unwrap();
                        assert!(again.moves.is_empty(), "{ctx}");
                    }
                }
            }
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** treat hot as the driver. Its need or surplus decides what warm must pay or absorb, and warm's resulting level decides what moves to or from cold. Because every quantity is computed from the original balances and the moves are ordered `Cold -> Warm`, `Warm -> Hot`, `Hot -> Warm`, `Warm -> Cold`, executing the plan top to bottom never asks a tier for more than it holds. Approvals are bound to the plan by hashing a canonical encoding of the moves, and `apply_plan` works on a copy so a failure cannot leave a half-applied plan.

**Rust concepts:**
- [`HashSet`](https://doc.rust-lang.org/std/collections/struct.HashSet.html) deduplicates approver names; collecting `&str` borrows from the approvals without cloning.
- [`u128::checked_sub`](https://doc.rust-lang.org/std/primitive.u128.html#method.checked_sub) turns an overdraft into `None`, which `ok_or` converts into the error with the move index.
- Work on a clone and assign it back at the end (or return early): the cheapest way to get all-or-nothing updates without a rollback log.
- [`u128::to_be_bytes`](https://doc.rust-lang.org/std/primitive.u128.html#method.to_be_bytes) gives the fixed 16-byte big-endian amount used in the digest.
- `Result` plus `?`/`ok_or` keeps every failure mode explicit in the type, which is what a design review wants to see.

```rust
use crate::hash::sha256;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    Hot,
    Warm,
    Cold,
}

impl Tier {
    /// The byte that represents the tier in the plan digest.
    pub fn tag(self) -> u8 {
        match self {
            Tier::Hot => 0,
            Tier::Warm => 1,
            Tier::Cold => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Band {
    pub min: u128,
    pub target: u128,
    pub max: u128,
}

impl Band {
    pub fn is_valid(&self) -> bool {
        self.min <= self.target && self.target <= self.max
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Policy {
    pub hot: Band,
    pub warm: Band,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holdings {
    pub asset: String,
    pub hot: u128,
    pub warm: u128,
    pub cold: u128,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub from: Tier,
    pub to: Tier,
    pub amount: u128,
}

impl Move {
    pub fn needs_approval(&self) -> bool {
        self.from == Tier::Cold || self.to == Tier::Cold
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub asset: String,
    pub moves: Vec<Move>,
    pub shortfall: u128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approval {
    pub approver: String,
    pub digest: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    InvalidPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyError {
    WrongAsset,
    NotEnoughApprovals { have: usize, need: usize },
    Insufficient { index: usize },
}

pub fn plan_rebalance(holdings: &Holdings, policy: &Policy) -> Result<Plan, PlanError> {
    let (hot, warm) = (&policy.hot, &policy.warm);
    if !hot.is_valid() || !warm.is_valid() {
        return Err(PlanError::InvalidPolicy);
    }
    let hot_in = if holdings.hot < hot.min {
        hot.target - holdings.hot
    } else {
        0
    };
    let hot_out = if holdings.hot > hot.max {
        holdings.hot - hot.target
    } else {
        0
    };

    // warm_after = warm_plus - hot_in; compare without subtracting.
    let warm_plus = holdings.warm + hot_out;
    let mut cold_to_warm = 0;
    let mut warm_to_cold = 0;
    if warm_plus < hot_in + warm.min {
        cold_to_warm = (warm.target + hot_in - warm_plus).min(holdings.cold);
    } else if warm_plus > hot_in + warm.max {
        warm_to_cold = warm_plus - hot_in - warm.target;
    }
    let warm_to_hot = hot_in.min(holdings.warm + cold_to_warm);
    let final_hot = holdings.hot + warm_to_hot - hot_out;

    let moves = [
        (Tier::Cold, Tier::Warm, cold_to_warm),
        (Tier::Warm, Tier::Hot, warm_to_hot),
        (Tier::Hot, Tier::Warm, hot_out),
        (Tier::Warm, Tier::Cold, warm_to_cold),
    ]
    .into_iter()
    .filter(|&(_, _, amount)| amount > 0)
    .map(|(from, to, amount)| Move { from, to, amount })
    .collect();

    Ok(Plan {
        asset: holdings.asset.clone(),
        moves,
        shortfall: hot.min.saturating_sub(final_hot),
    })
}

pub fn plan_digest(plan: &Plan) -> [u8; 32] {
    let mut bytes = vec![plan.asset.len() as u8];
    bytes.extend_from_slice(plan.asset.as_bytes());
    for mv in &plan.moves {
        bytes.push(mv.from.tag());
        bytes.push(mv.to.tag());
        bytes.extend_from_slice(&mv.amount.to_be_bytes());
    }
    sha256(&bytes)
}

fn balance_mut(holdings: &mut Holdings, tier: Tier) -> &mut u128 {
    match tier {
        Tier::Hot => &mut holdings.hot,
        Tier::Warm => &mut holdings.warm,
        Tier::Cold => &mut holdings.cold,
    }
}

pub fn apply_plan(
    holdings: &mut Holdings,
    plan: &Plan,
    approvals: &[Approval],
    quorum: usize,
) -> Result<(), ApplyError> {
    if plan.asset != holdings.asset {
        return Err(ApplyError::WrongAsset);
    }
    if plan.moves.iter().any(Move::needs_approval) {
        let digest = plan_digest(plan);
        let have = approvals
            .iter()
            .filter(|a| a.digest == digest)
            .map(|a| a.approver.as_str())
            .collect::<HashSet<_>>()
            .len();
        if have < quorum {
            return Err(ApplyError::NotEnoughApprovals { have, need: quorum });
        }
    }
    let mut next = holdings.clone();
    for (index, mv) in plan.moves.iter().enumerate() {
        let source = balance_mut(&mut next, mv.from);
        *source = source
            .checked_sub(mv.amount)
            .ok_or(ApplyError::Insufficient { index })?;
        *balance_mut(&mut next, mv.to) += mv.amount;
    }
    *holdings = next;
    Ok(())
}
```

Full tested solution: [`src/solutions/p1047_wallet_tier_rebalancer.rs`](../src/solutions/p1047_wallet_tier_rebalancer.rs)

</details>
