# Problem 1346: Audit a Timelock Queue

- **Difficulty:** Medium
- **Topics:** Keccak-256 function selectors, `saturating_*` arithmetic, enums with data, filtering and sorting, `split_first_chunk`
- **Source:** Original · [Compound Timelock.sol](https://github.com/compound-finance/compound-protocol/blob/master/contracts/Timelock.sol), [OpenZeppelin TimelockController](https://docs.openzeppelin.com/contracts/5.x/api/governance#TimelockController), [Solidity ABI: function selector](https://docs.soliditylang.org/en/latest/abi-spec.html#function-selector)

## Real-world context

**From security reviews:** Immunefi's review of the 2026 Solana hacks reports that "6 in 10 critical vulnerabilities on Solana projects came after the first year" ([Immunefi: 2026 Solana hacks](https://immunefi.com/blog/research/2026-solana-hacks/)).

Protocols keep shipping upgrades and governance changes long after launch, and the queue of a
timelock is the last place where a bad change can still be caught. A reviewer or a monitoring
bot scans the queue for calls that change code, owners, oracles or the delay itself, and says
how much time is left to react.

## Problem

A Compound-style timelock holds governance actions that may run only after their `eta`. Each
queued action is a target, a function `signature` text and the encoded arguments `data`. The
contract builds the call like this: if `signature` is empty, `data` **is** the whole calldata
(selector included); otherwise the calldata is the first four bytes of
`keccak256(signature)` followed by `data`. Implement `audit_queue`, which lists the actions that
need a human look. The types are already written:

```text
pub struct QueuedAction {
    pub id: u32, pub target: Address, pub signature: String, pub data: Vec<u8>,
    pub queued_at: u64, pub eta: u64, pub status: Status,   // Queued, Executed, Cancelled
}
pub struct Policy { pub min_delay: u64, pub grace_period: u64, pub urgent_window: u64 }  // seconds
pub enum Risk { Upgrade, Ownership, Oracle, DelayChange, ShortDelay }
pub enum Phase { Waiting { seconds_left: u64 }, Executable }
pub struct Alert { pub id: u32, pub target: Address, pub risks: Vec<Risk>, pub phase: Phase, pub urgent: bool }

pub fn audit_queue(queue: &[QueuedAction], now: u64, policy: &Policy) -> Vec<Alert>
```

**Which actions are looked at.** Only `Status::Queued` actions. An action whose
`eta + grace_period` is smaller than `now` is stale (it can no longer run) and is skipped; use
saturating addition. For the others, the phase is `Waiting { seconds_left: eta - now }` while
`now < eta`, and `Executable` from `eta` on.

**Risks of an action** (a `Vec<Risk>` sorted by the declaration order of `Risk`, no repeats):

- Work out the 4-byte selector of the call as described above (no selector if `signature` is
  empty and `data` has fewer than 4 bytes). Compare it with the selectors of the signatures in
  `RISKY_SIGNATURES` (already in the code, with the risk of each one). Compare **selectors**, not
  names: `upgradeTo(uint256)` is a different function from `upgradeTo(address)`.
- `ShortDelay` is added when `eta - queued_at` (saturating) is smaller than `policy.min_delay`:
  the action did not wait the delay the protocol promises. This applies to every action, even a
  harmless one.

**Output.** One `Alert` per looked-at action that has at least one risk, sorted by `eta`
(earliest first) and then by `id`. `urgent` is true if the phase is `Executable`, or the phase is
`Waiting` with `seconds_left <= policy.urgent_window`.

Use `crate::hash::keccak256` for the selectors.

## Examples

```text
now = 10_000, policy { min_delay: 172_800, grace_period: 1_209_600, urgent_window: 21_600 }

id 1: signature "upgradeTo(address)", queued_at 10_000, eta 182_800, Queued
  -> Alert { id: 1, risks: [Upgrade], phase: Waiting { seconds_left: 172_800 }, urgent: false }

id 2: signature "", data = 0xf2fde38b ++ 32 bytes (transferOwnership), queued_at 0, eta 12_000
  -> Alert { id: 2, risks: [Ownership, ShortDelay], phase: Waiting { seconds_left: 2_000 }, urgent: true }
     (12_000 - 0 is less than min_delay, and 2_000 <= urgent_window)

id 3: signature "transfer(address,uint256)" with a normal delay -> no alert
id 4: status Executed -> ignored
```

## Constraints

- `signature` is compared byte for byte through its Keccak-256 hash; do not trim or lowercase it.
- `eta`, `queued_at` and `now` are Unix timestamps in seconds and may be anything in `u64`;
  `eta` can be smaller than `queued_at`.

## Hints

1. Build the list of risky selectors once: `keccak256(sig.as_bytes())[..4]` for each entry of
   `RISKY_SIGNATURES`.
2. `data.split_first_chunk::<4>()` gives the first four bytes of the data, if there are four.
3. Filter with `filter_map`, push the alerts, then `sort_by_key` on `(eta, id)`: the alert does
   not store `eta`, so sort the actions first.

## Starter code

Write your code in [`src/practice/p1346_timelock_queue_audit.rs`](../src/practice/p1346_timelock_queue_audit.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1346
```

```rust
use crate::hash::keccak256;

pub type Address = [u8; 20];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Queued,
    Executed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedAction {
    pub id: u32,
    pub target: Address,
    pub signature: String,
    pub data: Vec<u8>,
    pub queued_at: u64,
    pub eta: u64,
    pub status: Status,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Policy {
    pub min_delay: u64,
    pub grace_period: u64,
    pub urgent_window: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Risk {
    Upgrade,
    Ownership,
    Oracle,
    DelayChange,
    ShortDelay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Waiting { seconds_left: u64 },
    Executable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alert {
    pub id: u32,
    pub target: Address,
    pub risks: Vec<Risk>,
    pub phase: Phase,
    pub urgent: bool,
}

/// Canonical signatures of the calls that change code, owners, oracles or the delay.
const RISKY_SIGNATURES: [(&str, Risk); 18] = [
    ("upgradeTo(address)", Risk::Upgrade),
    ("upgradeToAndCall(address,bytes)", Risk::Upgrade),
    ("upgrade(address,address)", Risk::Upgrade),
    ("upgradeAndCall(address,address,bytes)", Risk::Upgrade),
    ("transferOwnership(address)", Risk::Ownership),
    ("renounceOwnership()", Risk::Ownership),
    ("grantRole(bytes32,address)", Risk::Ownership),
    ("revokeRole(bytes32,address)", Risk::Ownership),
    ("changeAdmin(address)", Risk::Ownership),
    ("setPendingAdmin(address)", Risk::Ownership),
    ("acceptAdmin()", Risk::Ownership),
    ("_setPriceOracle(address)", Risk::Oracle),
    ("setPriceOracle(address)", Risk::Oracle),
    ("setOracle(address)", Risk::Oracle),
    ("setAssetSources(address[],address[])", Risk::Oracle),
    ("setFallbackOracle(address)", Risk::Oracle),
    ("setDelay(uint256)", Risk::DelayChange),
    ("updateDelay(uint256)", Risk::DelayChange),
];

pub fn audit_queue(queue: &[QueuedAction], now: u64, policy: &Policy) -> Vec<Alert> {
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

    const NOW: u64 = 10_000;
    const DAY: u64 = 86_400;
    const POLICY: Policy = Policy {
        min_delay: 2 * DAY,
        grace_period: 14 * DAY,
        urgent_window: 21_600,
    };

    fn action(id: u32, signature: &str, eta: u64) -> QueuedAction {
        QueuedAction {
            id,
            target: [id as u8; 20],
            signature: signature.to_string(),
            data: vec![0u8; 32],
            queued_at: eta.saturating_sub(2 * DAY),
            eta,
            status: Status::Queued,
        }
    }

    fn raw(id: u32, selector: [u8; 4], eta: u64) -> QueuedAction {
        let mut data = selector.to_vec();
        data.extend_from_slice(&[0u8; 32]);
        QueuedAction {
            signature: String::new(),
            data,
            ..action(id, "", eta)
        }
    }

    fn risks_of_one(action: QueuedAction) -> Vec<Risk> {
        let mut alerts = audit_queue(&[action], NOW, &POLICY);
        assert!(alerts.len() <= 1);
        alerts.pop().map(|a| a.risks).unwrap_or_default()
    }

    #[test]
    fn waiting_upgrade_reports_the_time_left() {
        let eta = NOW + 2 * DAY;
        let alerts = audit_queue(&[action(1, "upgradeTo(address)", eta)], NOW, &POLICY);
        assert_eq!(
            alerts,
            [Alert {
                id: 1,
                target: [1; 20],
                risks: vec![Risk::Upgrade],
                phase: Phase::Waiting {
                    seconds_left: 2 * DAY
                },
                urgent: false,
            }]
        );
    }

    #[test]
    fn short_delay_and_urgency_from_the_example() {
        let mut ownership = raw(2, [0xf2, 0xfd, 0xe3, 0x8b], 12_000);
        ownership.queued_at = 0;
        let alerts = audit_queue(&[ownership], NOW, &POLICY);
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].risks, [Risk::Ownership, Risk::ShortDelay]);
        assert_eq!(
            alerts[0].phase,
            Phase::Waiting {
                seconds_left: 2_000
            }
        );
        assert!(alerts[0].urgent);
    }

    #[test]
    fn every_category_is_recognised_by_text_signature_and_by_raw_calldata() {
        let cases = [
            (
                "upgradeToAndCall(address,bytes)",
                [0x4f, 0x1e, 0xf2, 0x86],
                Risk::Upgrade,
            ),
            (
                "grantRole(bytes32,address)",
                [0x2f, 0x2f, 0xf1, 0x5d],
                Risk::Ownership,
            ),
            (
                "setAssetSources(address[],address[])",
                [0xab, 0xfd, 0x53, 0x10],
                Risk::Oracle,
            ),
            (
                "_setPriceOracle(address)",
                [0x55, 0xee, 0x1f, 0xe1],
                Risk::Oracle,
            ),
            (
                "setDelay(uint256)",
                [0xe1, 0x77, 0x24, 0x6e],
                Risk::DelayChange,
            ),
            (
                "updateDelay(uint256)",
                [0x64, 0xd6, 0x23, 0x53],
                Risk::DelayChange,
            ),
        ];
        let eta = NOW + 3 * DAY;
        for (signature, selector, risk) in cases {
            assert_eq!(
                risks_of_one(action(1, signature, eta)),
                [risk],
                "{signature}"
            );
            assert_eq!(
                risks_of_one(raw(1, selector, eta)),
                [risk],
                "raw {selector:02x?}"
            );
        }
    }

    #[test]
    fn a_text_signature_wins_over_the_data_bytes() {
        // With a non-empty signature the data holds only arguments, even if it starts like a selector.
        let mut harmless = action(1, "transfer(address,uint256)", NOW + 3 * DAY);
        harmless.data = vec![0x36, 0x59, 0xcf, 0xe6, 0, 0, 0, 0];
        assert!(risks_of_one(harmless).is_empty());
    }

    #[test]
    fn selectors_are_compared_not_names_or_spellings() {
        let eta = NOW + 3 * DAY;
        for signature in [
            "upgradeTo(uint256)",
            "UpgradeTo(address)",
            "upgradeTo(address )",
            " upgradeTo(address)",
            "upgradeTo",
            "",
        ] {
            let mut a = action(1, signature, eta);
            a.data = vec![0u8; 3];
            assert!(risks_of_one(a).is_empty(), "{signature:?}");
        }
    }

    #[test]
    fn short_calldata_without_a_signature_has_no_selector() {
        let mut a = action(1, "", NOW + 3 * DAY);
        a.data = vec![0x36, 0x59, 0xcf];
        assert!(risks_of_one(a).is_empty());
    }

    #[test]
    fn executed_and_cancelled_actions_are_ignored() {
        let eta = NOW + 3 * DAY;
        let mut executed = action(1, "upgradeTo(address)", eta);
        executed.status = Status::Executed;
        let mut cancelled = action(2, "upgradeTo(address)", eta);
        cancelled.status = Status::Cancelled;
        assert!(audit_queue(&[executed, cancelled], NOW, &POLICY).is_empty());
    }

    #[test]
    fn executable_and_stale_boundaries() {
        let eta = 1_000_000;
        let a = action(1, "upgradeTo(address)", eta);
        let at_eta = audit_queue(std::slice::from_ref(&a), eta, &POLICY);
        assert_eq!(at_eta[0].phase, Phase::Executable);
        assert!(at_eta[0].urgent);
        let last_second = eta + POLICY.grace_period;
        assert_eq!(
            audit_queue(std::slice::from_ref(&a), last_second, &POLICY).len(),
            1
        );
        assert!(audit_queue(&[a], last_second + 1, &POLICY).is_empty());
    }

    #[test]
    fn urgent_window_is_inclusive() {
        let eta = NOW + POLICY.urgent_window;
        let at_limit = audit_queue(&[action(1, "upgradeTo(address)", eta)], NOW, &POLICY);
        assert!(at_limit[0].urgent);
        let past_limit = audit_queue(&[action(1, "upgradeTo(address)", eta + 1)], NOW, &POLICY);
        assert!(!past_limit[0].urgent);
    }

    #[test]
    fn a_short_delay_alone_is_reported_even_for_a_harmless_call() {
        let eta = NOW + 3 * DAY;
        let mut a = action(1, "transfer(address,uint256)", eta);
        a.queued_at = eta - POLICY.min_delay + 1;
        assert_eq!(risks_of_one(a.clone()), [Risk::ShortDelay]);
        a.queued_at = eta - POLICY.min_delay;
        assert!(risks_of_one(a.clone()).is_empty());
        // `eta` before `queued_at` is the shortest delay of all.
        a.queued_at = eta + 5;
        assert_eq!(risks_of_one(a), [Risk::ShortDelay]);
    }

    #[test]
    fn risks_are_sorted_and_alerts_follow_eta_then_id() {
        let late = NOW + 5 * DAY;
        let mut upgrade_fast = action(7, "upgradeTo(address)", NOW + 3 * DAY);
        upgrade_fast.queued_at = upgrade_fast.eta - DAY;
        let oracle_a = action(4, "setOracle(address)", late);
        let oracle_b = action(3, "setPriceOracle(address)", late);
        let harmless = action(1, "transfer(address,uint256)", NOW + 2 * DAY);
        let alerts = audit_queue(&[oracle_a, harmless, oracle_b, upgrade_fast], NOW, &POLICY);
        let summary: Vec<(u32, Vec<Risk>)> = alerts.into_iter().map(|a| (a.id, a.risks)).collect();
        assert_eq!(
            summary,
            [
                (7, vec![Risk::Upgrade, Risk::ShortDelay]),
                (3, vec![Risk::Oracle]),
                (4, vec![Risk::Oracle]),
            ]
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** compute the selector of every action the way the contract does, compare it with the
selectors of the risky signatures, add `ShortDelay` from the timestamps, keep the actions with
at least one risk, and emit the alerts in `(eta, id)` order.

**Rust concepts:**
- `keccak256(..)[..4]` takes a prefix of a `[u8; 32]`; `try_into` or `first_chunk` turns it into
  `[u8; 4]`.
- `saturating_add` and `saturating_sub` keep timestamp arithmetic from wrapping.
- `filter_map` combines "skip this one" and "transform this one" in a single pass.
- A sort on a key that is not part of the output: sort the inputs, then map.

```rust
use crate::hash::keccak256;

pub type Address = [u8; 20];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Queued,
    Executed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedAction {
    pub id: u32,
    pub target: Address,
    pub signature: String,
    pub data: Vec<u8>,
    pub queued_at: u64,
    pub eta: u64,
    pub status: Status,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Policy {
    pub min_delay: u64,
    pub grace_period: u64,
    pub urgent_window: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Risk {
    Upgrade,
    Ownership,
    Oracle,
    DelayChange,
    ShortDelay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Waiting { seconds_left: u64 },
    Executable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alert {
    pub id: u32,
    pub target: Address,
    pub risks: Vec<Risk>,
    pub phase: Phase,
    pub urgent: bool,
}

/// Canonical signatures of the calls that change code, owners, oracles or the delay.
const RISKY_SIGNATURES: [(&str, Risk); 18] = [
    ("upgradeTo(address)", Risk::Upgrade),
    ("upgradeToAndCall(address,bytes)", Risk::Upgrade),
    ("upgrade(address,address)", Risk::Upgrade),
    ("upgradeAndCall(address,address,bytes)", Risk::Upgrade),
    ("transferOwnership(address)", Risk::Ownership),
    ("renounceOwnership()", Risk::Ownership),
    ("grantRole(bytes32,address)", Risk::Ownership),
    ("revokeRole(bytes32,address)", Risk::Ownership),
    ("changeAdmin(address)", Risk::Ownership),
    ("setPendingAdmin(address)", Risk::Ownership),
    ("acceptAdmin()", Risk::Ownership),
    ("_setPriceOracle(address)", Risk::Oracle),
    ("setPriceOracle(address)", Risk::Oracle),
    ("setOracle(address)", Risk::Oracle),
    ("setAssetSources(address[],address[])", Risk::Oracle),
    ("setFallbackOracle(address)", Risk::Oracle),
    ("setDelay(uint256)", Risk::DelayChange),
    ("updateDelay(uint256)", Risk::DelayChange),
];

fn selector_of(signature: &str) -> [u8; 4] {
    let hash = keccak256(signature.as_bytes());
    [hash[0], hash[1], hash[2], hash[3]]
}

/// The first four bytes of the calldata the timelock would send, if there are four.
fn call_selector(action: &QueuedAction) -> Option<[u8; 4]> {
    if action.signature.is_empty() {
        action.data.split_first_chunk::<4>().map(|(s, _)| *s)
    } else {
        Some(selector_of(&action.signature))
    }
}

fn risks_of(action: &QueuedAction, policy: &Policy) -> Vec<Risk> {
    let mut risks = Vec::new();
    if let Some(selector) = call_selector(action)
        && let Some((_, risk)) = RISKY_SIGNATURES
            .iter()
            .find(|(signature, _)| selector_of(signature) == selector)
    {
        risks.push(*risk);
    }
    if action.eta.saturating_sub(action.queued_at) < policy.min_delay {
        risks.push(Risk::ShortDelay);
    }
    risks.sort();
    risks
}

pub fn audit_queue(queue: &[QueuedAction], now: u64, policy: &Policy) -> Vec<Alert> {
    let mut live: Vec<&QueuedAction> = queue
        .iter()
        .filter(|a| a.status == Status::Queued)
        .filter(|a| a.eta.saturating_add(policy.grace_period) >= now)
        .collect();
    live.sort_by_key(|a| (a.eta, a.id));
    live.into_iter()
        .filter_map(|action| {
            let risks = risks_of(action, policy);
            if risks.is_empty() {
                return None;
            }
            let (phase, urgent) = if now < action.eta {
                let seconds_left = action.eta - now;
                (
                    Phase::Waiting { seconds_left },
                    seconds_left <= policy.urgent_window,
                )
            } else {
                (Phase::Executable, true)
            };
            Some(Alert {
                id: action.id,
                target: action.target,
                risks,
                phase,
                urgent,
            })
        })
        .collect()
}
```

Full tested solution: [`src/solutions/p1346_timelock_queue_audit.rs`](../src/solutions/p1346_timelock_queue_audit.rs)

</details>
