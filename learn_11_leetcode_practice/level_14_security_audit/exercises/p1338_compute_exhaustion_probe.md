# Problem 1338: Compute Exhaustion Probe

- **Difficulty:** Hard
- **Topics:** Anchor, compute units, denial of service, unbounded loops, binary search, paging, LiteSVM
- **Source:** Original. Read
  [`TransactionMetadata`](https://docs.rs/litesvm/0.18.4/litesvm/types/struct.TransactionMetadata.html)
  (the `compute_units_consumed` field) and the
  [compute budget interface](https://docs.rs/solana-compute-budget-interface/latest/solana_compute_budget_interface/).

## Real-world context

**From job descriptions:** Zama's Solana Program Engineer role lists "compute units, account size, transaction size, versioned transactions" among the things the engineer must know ([Zama: Solana Program Engineer](https://web3.career/solana-program-engineer-zama/156736)).

A crank that loops over a list anyone can lengthen is a classic Solana denial of service: one `settle` call that no
longer fits its compute budget leaves every queued request stuck. Auditors find the input that scales the cost by
probing the instruction with growing sizes, and then ask for a bound the program enforces itself.

## Problem

The program is a withdrawal-request queue. It is almost finished, but `settle` can be made to fail by anyone.

- `Queue { head, settled_total, fees_total, entries }` is one PDA (seeds `[b"queue"]`). `entries` holds at most
  `CAPACITY` (160) requests `Entry { owner, amount }`; `head` is the index of the first request that is not settled.
- `enqueue(amount)`: **anyone** appends a request (`amount > 0`, no deposit). When `head` has reached the end of
  `entries`, the round restarts at the front first. A 161st pending request fails with `QueueFull` (6001).
- `settle()`: any keeper settles the requests from `head` to the end, in order. For each one the fee is
  `amount * FEE_BPS / 10_000` (rounded down), `paid = amount - fee`, the program logs one line
  `settled <paid> for <owner>`, adds `paid` to `settled_total` and `fee` to `fees_total`. Then `head` moves to the end.

A transaction without a ComputeBudget instruction gets **200,000 compute units** per instruction (the most a
transaction can ask for is 1,400,000). The loop in `settle` costs roughly the same for every request, and
base58-formatting an owner key into the log line is not cheap, so enough pending requests push one `settle`
call over the default budget. An attacker only needs to call `enqueue` (a transaction fee each) until that
happens. Asking for more units only postpones the failure: a real queue has no small cap (this simplified one
stops at `CAPACITY`), and a keeper that does not know to ask fails at once.

You write three things:

1. `find_limit(max_n, budget, measure)`, a probe: the largest queue length `n` in `0..=max_n` whose `settle`
   fits in `budget`. `measure(n)` runs `settle` on a queue of `n` pending requests and returns `Some(units)` when
   it succeeded (`units` is the compute units it consumed) or `None` when it failed. A length **fits** when
   `measure(n)` is `Some(units)` with `units <= budget`. Assume that if `n` fits then every smaller length fits;
   `n = 0` is assumed to fit and you never need to measure it. Return `0` when nothing above 0 fits. Use a
   **binary search**: the tests count your calls to `measure` (at most `ceil(log2(max_n + 1))`).
2. The bound: `MAX_BATCH`, the most requests one `settle` call may process, and the line of `settle` that uses
   it. In the starter `MAX_BATCH` is `u32::MAX` and `settle` ignores it, so the loop is unbounded. Run your probe
   against the starter to see where it breaks, then choose `MAX_BATCH` so that:
   - a full queue (`CAPACITY` pending requests) is settled in several calls, each consuming **at most 100,000**
     compute units (half of the default budget, so other instructions can share the transaction);
   - an honest round (up to `HONEST_ROUND` = 10 requests) still settles in one call;
   - `MAX_BATCH` is below `CAPACITY`.

   Anyone can keep calling `settle` until `head` reaches the end, so no request is lost, only spread over calls.
3. Nothing else changes: do not edit the accounts, `FEE_BPS`, `CAPACITY` or the tests.

## Examples

```text
find_limit with measure(n) = Some(1_000 + 3_000 * n), budget 200_000, max_n 1_000
  -> 66        (n = 66 costs 199_000, n = 67 costs 202_000)
find_limit with a measure that fails (None) from n = 40 on, budget 200_000, max_n 160
  -> 39
find_limit with measure(n) = Some(100 * n), budget 5_000, max_n 1_000
  -> 50        (a cost equal to the budget fits)
find_limit when every n up to max_n fits               -> max_n
find_limit when no n above 0 fits                      -> 0

one honest request of 1_000_000 and 159 dust requests of 1, then settle until head == 160:
  fees_total = 2_500, settled_total = 997_500 + 159 = 997_659, and the first settle call
  already covers the honest request (head >= 1 after it)
```

## Constraints

- `find_limit` calls `measure` at most `ceil(log2(max_n + 1))` times (about 8 for `max_n = 160`) and never with
  a value above `max_n`.
- Measuring one length means a whole `settle` transaction, so a linear scan is not acceptable for real queues.
- `FEE_BPS` is 25 and `CAPACITY` is 160.

## Hints

1. Keep `lo` (a length that fits, start at 0) and `hi` (the largest length that might fit, start at `max_n`).
   Probe the upper middle `lo + (hi - lo + 1) / 2` so that the interval always shrinks.
2. `measure(mid)` returns an `Option<u64>`: `is_some_and(|units| units <= budget)` is the whole "fits" test.
3. The probe on the starter gives you the number of pending requests that breaks `settle` (about 84). Pick
   `MAX_BATCH` well below the length that uses 100,000 units, and use `.min(...)` in `settle` so that the loop
   never goes past `head + MAX_BATCH`.

## Starter code

Write your code in [`anchor/practice/p1338_compute_exhaustion_probe/src/lib.rs`](../anchor/practice/p1338_compute_exhaustion_probe/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1338_compute_exhaustion_probe/Cargo.toml
cargo test -p p1338_compute_exhaustion_probe_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("3dwdEXQ2Nni6r2YhPK64qSRHiHRPFm4tkja9YEG6h2CK");

/// Requests the queue can hold at once.
pub const CAPACITY: usize = 160;
/// Fee taken on every settled request, in basis points.
pub const FEE_BPS: u64 = 25;
/// Requests in a normal round: one `settle` call must still cover all of them.
pub const HONEST_ROUND: u32 = 10;
/// The most requests one `settle` call may process.
pub const MAX_BATCH: u32 = u32::MAX;

#[program]
pub mod p1338_compute_exhaustion_probe {
    use super::*;

    pub fn initialize(_ctx: Context<Initialize>) -> Result<()> {
        Ok(())
    }

    /// Anyone may queue a request; there is no deposit.
    pub fn enqueue(ctx: Context<Enqueue>, amount: u64) -> Result<()> {
        require!(amount > 0, QueueError::ZeroAmount);
        let queue = &mut ctx.accounts.queue;
        if queue.head as usize == queue.entries.len() {
            // Everything was settled: start a new round at the front.
            queue.entries.clear();
            queue.head = 0;
        }
        require!(queue.entries.len() < CAPACITY, QueueError::QueueFull);
        queue.entries.push(Entry {
            owner: ctx.accounts.requester.key(),
            amount,
        });
        Ok(())
    }

    /// Settles pending requests in order, taking a fee on each, and logs one line per request.
    pub fn settle(ctx: Context<Settle>) -> Result<()> {
        let queue = &mut ctx.accounts.queue;
        let start = queue.head as usize;
        let end = queue.entries.len();
        for i in start..end {
            let entry = queue.entries[i];
            let fee = entry.amount * FEE_BPS / 10_000;
            let paid = entry.amount - fee;
            msg!("settled {} for {}", paid, entry.owner);
            queue.settled_total += paid;
            queue.fees_total += fee;
        }
        queue.head = end as u32;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + Queue::INIT_SPACE,
        seeds = [b"queue"],
        bump
    )]
    pub queue: Account<'info, Queue>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Enqueue<'info> {
    #[account(mut, seeds = [b"queue"], bump)]
    pub queue: Account<'info, Queue>,
    pub requester: Signer<'info>,
}

#[derive(Accounts)]
pub struct Settle<'info> {
    #[account(mut, seeds = [b"queue"], bump)]
    pub queue: Account<'info, Queue>,
    pub keeper: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Queue {
    /// Index of the first request that is not settled yet.
    pub head: u32,
    pub settled_total: u64,
    pub fees_total: u64,
    #[max_len(CAPACITY)]
    pub entries: Vec<Entry>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, InitSpace)]
pub struct Entry {
    pub owner: Pubkey,
    pub amount: u64,
}

#[error_code]
pub enum QueueError {
    #[msg("a request must be for at least one unit")]
    ZeroAmount,
    #[msg("the queue is full")]
    QueueFull,
}

/// The largest queue length in `0..=max_n` whose `settle` fits in `budget` compute units.
///
/// `measure(n)` runs `settle` on `n` pending requests: `Some(units)` if it succeeded, `None` if it failed.
pub fn find_limit(max_n: u32, budget: u64, measure: &mut dyn FnMut(u32) -> Option<u64>) -> u32 {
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
    use anchor_lang::{AccountSerialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    /// What a transaction gets without a ComputeBudget instruction.
    const DEFAULT_BUDGET: u64 = 200_000;

    fn queue_address() -> Pubkey {
        Pubkey::find_program_address(&[b"queue"], &ID).0
    }

    fn world() -> (LiteSVM, Keypair) {
        let (mut svm, payer) = test_utils::setup!(ID);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                queue: queue_address(),
                payer: payer.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize {}.data(),
        };
        send(&mut svm, &payer, &[ix], &[]).expect("initialize");
        (svm, payer)
    }

    fn enqueue(svm: &mut LiteSVM, requester: &Keypair, amount: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Enqueue {
                queue: queue_address(),
                requester: requester.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::Enqueue { amount }.data(),
        };
        send(svm, requester, &[ix], &[])
    }

    fn settle(svm: &mut LiteSVM, keeper: &Keypair) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Settle {
                queue: queue_address(),
                keeper: keeper.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::Settle {}.data(),
        };
        send(svm, keeper, &[ix], &[])
    }

    fn queue(svm: &LiteSVM) -> Queue {
        let account = svm.get_account(&queue_address()).expect("queue exists");
        Queue::try_deserialize(&mut account.data.as_slice()).expect("a Queue")
    }

    /// Writes a queue with `n` pending requests of the same owner and size straight into the account.
    fn plant(svm: &mut LiteSVM, owner: Pubkey, n: u32) {
        let queue = Queue {
            head: 0,
            settled_total: 0,
            fees_total: 0,
            entries: (0..n)
                .map(|_| Entry {
                    owner,
                    amount: 1_000,
                })
                .collect(),
        };
        let mut data = Vec::new();
        queue.try_serialize(&mut data).expect("serialize");
        data.resize(8 + Queue::INIT_SPACE, 0);
        let mut account = svm.get_account(&queue_address()).expect("queue exists");
        account.data = data;
        svm.set_account(queue_address(), account)
            .expect("set_account");
    }

    /// The probe's `measure` for the real program: a queue of `n` pending requests, one `settle`.
    fn measure_real(svm: &mut LiteSVM, keeper: &Keypair, n: u32) -> Option<u64> {
        plant(svm, keeper.pubkey(), n);
        settle(svm, keeper)
            .ok()
            .map(|meta| meta.compute_units_consumed)
    }

    #[test]
    fn find_limit_finds_the_edge_of_a_linear_cost() {
        let mut linear = |n: u32| Some(1_000 + 3_000 * u64::from(n));
        assert_eq!(find_limit(1_000, 200_000, &mut linear), 66);
        // A cost equal to the budget fits.
        let mut exact = |n: u32| Some(100 * u64::from(n));
        assert_eq!(find_limit(1_000, 5_000, &mut exact), 50);
    }

    #[test]
    fn find_limit_treats_a_failed_run_as_not_fitting() {
        let mut fails_from_40 = |n: u32| {
            if n >= 40 {
                None
            } else {
                Some(10 * u64::from(n))
            }
        };
        assert_eq!(find_limit(160, 200_000, &mut fails_from_40), 39);
    }

    #[test]
    fn find_limit_edge_cases() {
        let mut cheap = |_: u32| Some(1);
        assert_eq!(find_limit(160, 200_000, &mut cheap), 160, "everything fits");
        let mut expensive = |_: u32| Some(500_000);
        assert_eq!(find_limit(160, 200_000, &mut expensive), 0, "nothing fits");
        let mut never_called = |_: u32| -> Option<u64> { panic!("max_n = 0 needs no measurement") };
        assert_eq!(find_limit(0, 200_000, &mut never_called), 0);
    }

    #[test]
    fn find_limit_is_a_binary_search() {
        let mut calls = 0u32;
        let mut seen_max = 0u32;
        let mut measure = |n: u32| {
            calls += 1;
            seen_max = seen_max.max(n);
            Some(2_300 * u64::from(n) + 6_500)
        };
        assert_eq!(find_limit(160, 200_000, &mut measure), 84);
        assert!(
            calls <= 8,
            "ceil(log2(161)) = 8 measurements at most, got {calls}"
        );
        assert!(seen_max <= 160, "never measure above max_n");

        let mut calls = 0u32;
        let mut huge = |n: u32| {
            calls += 1;
            Some(u64::from(n))
        };
        assert_eq!(find_limit(1_000_000, 123_456, &mut huge), 123_456);
        assert!(calls <= 20, "ceil(log2(1_000_001)) = 20, got {calls}");
    }

    #[test]
    fn find_limit_agrees_with_the_real_cost_curve() {
        let (mut svm, keeper) = world();
        // Oracle: walk up from 0 until the first length that does not fit a 60,000-unit budget.
        let budget = 60_000;
        let mut expected = CAPACITY as u32;
        for n in 1..=CAPACITY as u32 {
            if !measure_real(&mut svm, &keeper, n).is_some_and(|units| units <= budget) {
                expected = n - 1;
                break;
            }
        }
        let found = find_limit(CAPACITY as u32, budget, &mut |n| {
            measure_real(&mut svm, &keeper, n)
        });
        assert_eq!(found, expected);
        assert!(
            found >= 10,
            "the probe must see a real cost curve, got {found}"
        );
    }

    #[test]
    fn a_full_queue_settles_within_half_the_default_budget() {
        let (mut svm, keeper) = world();
        plant(&mut svm, keeper.pubkey(), CAPACITY as u32);
        let meta = settle(&mut svm, &keeper).expect("a full queue must be settleable");
        assert!(
            meta.compute_units_consumed <= DEFAULT_BUDGET / 2,
            "one settle call used {} units",
            meta.compute_units_consumed
        );
        assert!(queue(&svm).head >= 1, "the call must make progress");
    }

    #[test]
    fn a_flooded_queue_is_drained_in_batches_without_losing_a_request() {
        let (mut svm, keeper) = world();
        let alice = funded_keypair(&mut svm, 1_000_000_000);
        let attacker = funded_keypair(&mut svm, 1_000_000_000);
        enqueue(&mut svm, &alice, 1_000_000).expect("alice's request");
        for _ in 1..CAPACITY {
            enqueue(&mut svm, &attacker, 1).expect("a dust request");
        }
        let full = enqueue(&mut svm, &attacker, 1);
        assert_eq!(custom_error(&full), Some(u32::from(QueueError::QueueFull)));

        let mut calls = 0;
        while (queue(&svm).head as usize) < CAPACITY {
            let meta = settle(&mut svm, &keeper).expect("every call must succeed");
            assert!(meta.compute_units_consumed <= DEFAULT_BUDGET / 2);
            calls += 1;
            if calls == 1 {
                assert!(
                    queue(&svm).head >= 1,
                    "the first call covers the honest request"
                );
            }
        }
        assert_eq!(calls, CAPACITY.div_ceil(MAX_BATCH as usize));
        let done = queue(&svm);
        assert_eq!(done.fees_total, 2_500);
        assert_eq!(done.settled_total, 997_500 + 159);
    }

    #[test]
    fn an_honest_round_still_settles_in_one_call() {
        let (mut svm, keeper) = world();
        let alice = funded_keypair(&mut svm, 1_000_000_000);
        for i in 0..HONEST_ROUND {
            enqueue(&mut svm, &alice, 10_000 + u64::from(i)).expect("honest request");
        }
        settle(&mut svm, &keeper).expect("settle");
        let done = queue(&svm);
        assert_eq!(done.head, HONEST_ROUND);
        // fee = amount * 25 / 10_000 rounded down: 25 for 10_000..10_039
        assert_eq!(done.fees_total, 25 * u64::from(HONEST_ROUND));
        assert_eq!(
            done.settled_total,
            100_000 + 45 - 25 * u64::from(HONEST_ROUND)
        );
        assert!(
            MAX_BATCH >= HONEST_ROUND && (MAX_BATCH as usize) < CAPACITY,
            "MAX_BATCH must cover an honest round and still be a bound, got {MAX_BATCH}"
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The loop in `settle` runs once per pending request, and `enqueue` is free, so the attacker controls the
number of iterations. A base58 log line per request makes each iteration expensive (about 2,300 compute units
on the reference build), so about 85 requests are enough to exhaust the 200,000-unit default.
The probe is a textbook binary search for the edge of a monotone predicate: about 8 transactions instead of 160.

The fix is to **bound the work per call** instead of the queue: `settle` processes at most `MAX_BATCH` requests
from `head` and records where it stopped, so any number of calls drains the queue and the cost of one call no
longer depends on what the attacker did. The reference uses 32 requests per call (about 80,000 units, 40% of the
budget). A bound on the queue length itself (rejecting `enqueue`) would only move the denial of service
from `settle` to `enqueue`.

**Rust concepts:** `&mut dyn FnMut(u32) -> Option<u64>` as a callback, `Option::is_some_and`,
`u32::div_ceil`, `Vec` in an Anchor account (`#[max_len]`, `InitSpace`), `Ord::min`.

```rust
use anchor_lang::prelude::*;

declare_id!("3dwdEXQ2Nni6r2YhPK64qSRHiHRPFm4tkja9YEG6h2CK");

/// Requests the queue can hold at once.
pub const CAPACITY: usize = 160;
/// Fee taken on every settled request, in basis points.
pub const FEE_BPS: u64 = 25;
/// Requests in a normal round: one `settle` call must still cover all of them.
pub const HONEST_ROUND: u32 = 10;
/// The most requests one `settle` call may process.
pub const MAX_BATCH: u32 = 32;

#[program]
pub mod p1338_compute_exhaustion_probe {
    use super::*;

    pub fn initialize(_ctx: Context<Initialize>) -> Result<()> {
        Ok(())
    }

    /// Anyone may queue a request; there is no deposit.
    pub fn enqueue(ctx: Context<Enqueue>, amount: u64) -> Result<()> {
        require!(amount > 0, QueueError::ZeroAmount);
        let queue = &mut ctx.accounts.queue;
        if queue.head as usize == queue.entries.len() {
            // Everything was settled: start a new round at the front.
            queue.entries.clear();
            queue.head = 0;
        }
        require!(queue.entries.len() < CAPACITY, QueueError::QueueFull);
        queue.entries.push(Entry {
            owner: ctx.accounts.requester.key(),
            amount,
        });
        Ok(())
    }

    /// Settles pending requests in order, taking a fee on each, and logs one line per request.
    pub fn settle(ctx: Context<Settle>) -> Result<()> {
        let queue = &mut ctx.accounts.queue;
        let start = queue.head as usize;
        let end = queue.entries.len().min(start + MAX_BATCH as usize);
        for i in start..end {
            let entry = queue.entries[i];
            let fee = entry.amount * FEE_BPS / 10_000;
            let paid = entry.amount - fee;
            msg!("settled {} for {}", paid, entry.owner);
            queue.settled_total += paid;
            queue.fees_total += fee;
        }
        queue.head = end as u32;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + Queue::INIT_SPACE,
        seeds = [b"queue"],
        bump
    )]
    pub queue: Account<'info, Queue>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Enqueue<'info> {
    #[account(mut, seeds = [b"queue"], bump)]
    pub queue: Account<'info, Queue>,
    pub requester: Signer<'info>,
}

#[derive(Accounts)]
pub struct Settle<'info> {
    #[account(mut, seeds = [b"queue"], bump)]
    pub queue: Account<'info, Queue>,
    pub keeper: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Queue {
    /// Index of the first request that is not settled yet.
    pub head: u32,
    pub settled_total: u64,
    pub fees_total: u64,
    #[max_len(CAPACITY)]
    pub entries: Vec<Entry>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, InitSpace)]
pub struct Entry {
    pub owner: Pubkey,
    pub amount: u64,
}

#[error_code]
pub enum QueueError {
    #[msg("a request must be for at least one unit")]
    ZeroAmount,
    #[msg("the queue is full")]
    QueueFull,
}

/// The largest queue length in `0..=max_n` whose `settle` fits in `budget` compute units.
///
/// `measure(n)` runs `settle` on `n` pending requests: `Some(units)` if it succeeded, `None` if it failed.
pub fn find_limit(max_n: u32, budget: u64, measure: &mut dyn FnMut(u32) -> Option<u64>) -> u32 {
    let (mut lo, mut hi) = (0, max_n);
    while lo < hi {
        let mid = lo + (hi - lo).div_ceil(2);
        if measure(mid).is_some_and(|units| units <= budget) {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo
}
```

Full tested solution: [`anchor/solutions/p1338_compute_exhaustion_probe/src/lib.rs`](../anchor/solutions/p1338_compute_exhaustion_probe/src/lib.rs)

</details>
