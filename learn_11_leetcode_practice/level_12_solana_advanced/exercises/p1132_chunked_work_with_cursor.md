# Problem 1132: Chunked Work With a Cursor

- **Difficulty:** Hard
- **Topics:** Anchor 1.x, LiteSVM, `remaining_accounts`, cursor in account state, resumable batch jobs, transaction account and size limits, compute-unit ceilings, `Account::try_from`, `exit`
- **Source:** Original · [Anchor `Context`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/context/struct.Context.html) ·
  [`PACKET_DATA_SIZE`, the 1232-byte limit of a transaction](https://docs.rs/solana-packet/latest/solana_packet/constant.PACKET_DATA_SIZE.html)

## Real-world context

**From job descriptions:** Asymmetric Research's Solana security-tooling posting lists CU optimization among the skills it wants
([Rust Security Tooling/Automation Engineer: Asymmetric Research](https://jobs.solana.com/companies/asymmetric-research-2/jobs/55491829-rust-security-tooling-automation-engineer)).

Interest accrual, funding settlement and reward distribution touch every account of a protocol,
and a transaction can carry only a few dozen accounts and a bounded number of compute units. The
standard answer is a permissionless crank: anybody sends a batch of accounts, and a cursor stored on
chain remembers how far the job got, so no account is skipped, none is processed twice and a crashed
keeper is simply replaced by another.

## Problem

A job accrues interest once per round on every `Position { index, balance, accrued, last_round, bump }`
(PDA, seeds `[b"position", index as 4 little-endian bytes]`, `index` = 0, 1, 2, ... in
registration order). The state of the job is `Crank { total, cursor, round, bump }` (PDA, seeds
`[b"crank"]`): `total` positions exist, `cursor` is the index of the next position to accrue,
`round` is the current round (it starts at 1). Given: `initialize`, `register(balance)` (creates the
next position, `last_round` 0) and the account structs. You write `crank()`.

`crank` takes **no list in its data**: the positions to process are the transaction's
`ctx.remaining_accounts`, in order, and they must be exactly the positions `cursor`, `cursor + 1`, ...
Rules, checked in this order (any failure reverts the whole transaction):

1. no remaining account: `EmptyChunk`.
2. more than `MAX_CHUNK` (16) accounts: `ChunkTooLarge`.
3. `cursor + number of accounts > total`: `ChunkPastEnd`.
4. for each account `i`, in order: it must be writable (`NotWritable`), deserialize as a `Position`
   owned by this program (use `Account::<Position>::try_from(info)`, whose own errors are returned
   as they are), have `index == cursor + i` (`WrongPosition`: a skipped, repeated or reordered
   account) and live at the address derived from its stored `index` and `bump`, which is
   `Pubkey::create_program_address(&[b"position", &index.to_le_bytes(), &[bump]], &crate::ID)`
   (`WrongPosition` again: do not trust the data alone to say where an account lives).
5. accrue: `accrued += balance * RATE_BPS / 10_000` (`RATE_BPS` is 100, one percent per round,
   rounded down, `u128` product, `Overflow` if `accrued` would not fit in a `u64`) and set
   `last_round = round`. The accounts are not in the `Accounts` struct, so Anchor will not write them
   back: call `position.exit(&crate::ID)?` after changing one.
6. `cursor += number of accounts`. When the cursor reaches `total`, the round is complete:
   `round += 1` and `cursor = 0`.

Error numbers: `EmptyChunk` 6000, `ChunkTooLarge` 6001, `ChunkPastEnd` 6002, `WrongPosition` 6003,
`NotWritable` 6004, `Overflow` 6005.

**What the tests show.** A round over 120 positions needs 8 transactions (7 chunks of 16, one of 8).
The test driver loops "send `min(16, remaining)` positions from the cursor" until the round number
changes, the way a keeper does, and checks that every position was accrued exactly once. Each
transaction stays under a compute-unit ceiling that the reference solution meets with a margin, and
the total of the round is more than one transaction could ever spend (200_000 CU is the default
budget of a transaction without a compute-budget instruction). One transaction carrying a hundred
positions is refused before the program even runs: LiteSVM answers `TooManyAccountLocks`, and on a
real cluster the 1232-byte limit on the size of a transaction stops it as well. Build the program first with
`cargo build-sbf --manifest-path solutions/p1132_chunked_work_with_cursor/Cargo.toml`, then run
`cargo test -p p1132_chunked_work_with_cursor`.

## Examples

```text
5 positions with balances 1_000, 2_000, 3_000, 4_000, 5_001, cursor 0, round 1
crank([p0, p1])        -> accrued 10, 20; cursor 2
crank([p3])            -> WrongPosition (6003): the next position is p2, nothing changes
crank([p2, p3, p4])    -> accrued 30, 40, 50 (5_001 * 100 / 10_000 = 50.01 rounds down); cursor 0, round 2
crank([p0])            -> accrued 20 for p0 in round 2
crank([])              -> EmptyChunk (6000)
crank([p1, p2, p3, p4, p0, p1]) with cursor 1 and total 5 -> ChunkPastEnd (6002)
```

## Constraints

- The cursor and the round live in the `Crank` account; do not keep them anywhere else.
- No arithmetic may overflow: `u128` products, checked additions.
- Do not change the account structs, the instruction signatures, `MAX_CHUNK`, `RATE_BPS` or the tests.

## Hints

1. `for (i, info) in ctx.remaining_accounts.iter().enumerate()`; `info.is_writable` is the flag the
   client set in the account list.
2. `let mut position = Account::<Position>::try_from(info)?;` deserializes and checks the owner and
   the discriminator; mutate it, then `position.exit(&crate::ID)?;` writes it back.
3. Do all three whole-chunk checks (empty, too large, past the end) before touching any account.
4. The stored bump makes the address check one `create_program_address` (1_500 compute units).
   `find_program_address` would try bumps from 255 downwards, at 1_500 units per try, and the tests'
   ceiling per chunk is built to notice that.

## Starter code

Write your code in [`anchor/practice/p1132_chunked_work_with_cursor/src/lib.rs`](../anchor/practice/p1132_chunked_work_with_cursor/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1132_chunked_work_with_cursor/Cargo.toml
cargo test -p p1132_chunked_work_with_cursor_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("7fbRRwUpoLiQ1WNYAAVoboYWF7mrxtwzL2RyVXWhswhR");

/// The largest number of positions one `crank` call may process.
pub const MAX_CHUNK: usize = 16;
/// Interest per round, in basis points of the balance.
pub const RATE_BPS: u64 = 100;

#[program]
pub mod p1132_chunked_work_with_cursor {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.crank.set_inner(Crank {
            total: 0,
            cursor: 0,
            round: 1,
            bump: ctx.bumps.crank,
        });
        Ok(())
    }

    pub fn register(ctx: Context<Register>, balance: u64) -> Result<()> {
        let crank = &mut ctx.accounts.crank;
        ctx.accounts.position.set_inner(Position {
            index: crank.total,
            balance,
            accrued: 0,
            last_round: 0,
            bump: ctx.bumps.position,
        });
        crank.total = crank.total.checked_add(1).ok_or(CrankError::Overflow)?;
        Ok(())
    }

    /// Accrues the next `remaining_accounts.len()` positions (see the statement).
    pub fn crank(ctx: Context<CrankChunk>) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = payer, space = 8 + Crank::INIT_SPACE, seeds = [b"crank"], bump)]
    pub crank: Account<'info, Crank>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Register<'info> {
    #[account(mut, seeds = [b"crank"], bump = crank.bump)]
    pub crank: Account<'info, Crank>,
    #[account(
        init,
        payer = payer,
        space = 8 + Position::INIT_SPACE,
        seeds = [b"position", crank.total.to_le_bytes().as_ref()],
        bump
    )]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

/// The positions to process are `ctx.remaining_accounts`.
#[derive(Accounts)]
pub struct CrankChunk<'info> {
    #[account(mut, seeds = [b"crank"], bump = crank.bump)]
    pub crank: Account<'info, Crank>,
}

#[account]
#[derive(InitSpace)]
pub struct Crank {
    /// Number of registered positions.
    pub total: u32,
    /// Index of the next position to accrue.
    pub cursor: u32,
    /// Current round, starting at 1.
    pub round: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub index: u32,
    pub balance: u64,
    pub accrued: u64,
    /// The last round in which this position was accrued (0 = never).
    pub last_round: u64,
    pub bump: u8,
}

#[error_code]
pub enum CrankError {
    #[msg("a chunk needs at least one position")]
    EmptyChunk,
    #[msg("a chunk holds at most MAX_CHUNK positions")]
    ChunkTooLarge,
    #[msg("the chunk reaches past the last position")]
    ChunkPastEnd,
    #[msg("the account is not the next position of the cursor")]
    WrongPosition,
    #[msg("a position of the chunk is not writable")]
    NotWritable,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::{AccountDeserialize, AccountSerialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    /// A compute-unit ceiling for one chunk of `MAX_CHUNK` positions that the reference meets with a margin.
    const CHUNK_CU_CEILING: u64 = 60_000;

    struct World {
        svm: LiteSVM,
        payer: Keypair,
        crank: Pubkey,
    }

    fn position_address(index: u32) -> Pubkey {
        Pubkey::find_program_address(&[b"position", &index.to_le_bytes()], &ID).0
    }

    fn code(e: CrankError) -> Option<u32> {
        Some(u32::from(e))
    }

    /// A job with one position per balance.
    fn world(balances: &[u64]) -> World {
        let (mut svm, payer) = test_utils::setup!(ID);
        let crank = Pubkey::find_program_address(&[b"crank"], &ID).0;
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                crank,
                payer: payer.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize {}.data(),
        };
        send(&mut svm, &payer, &[ix], &[]).expect("initialize");
        for (index, balance) in (0u32..).zip(balances) {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::Register {
                    crank,
                    position: position_address(index),
                    payer: payer.pubkey(),
                    system_program: SYSTEM,
                }
                .to_account_metas(None),
                data: instruction::Register { balance: *balance }.data(),
            };
            send(&mut svm, &payer, &[ix], &[]).expect("register");
        }
        World { svm, payer, crank }
    }

    fn crank_ix(w: &World, positions: &[Pubkey], writable: bool) -> Instruction {
        let mut accounts = accounts::CrankChunk { crank: w.crank }.to_account_metas(None);
        accounts.extend(positions.iter().map(|p| {
            if writable {
                AccountMeta::new(*p, false)
            } else {
                AccountMeta::new_readonly(*p, false)
            }
        }));
        Instruction {
            program_id: ID,
            accounts,
            data: instruction::Crank {}.data(),
        }
    }

    /// Sends one `crank` over the positions with the given indexes.
    fn crank(w: &mut World, indexes: &[u32]) -> TransactionResult {
        let addresses: Vec<Pubkey> = indexes.iter().map(|i| position_address(*i)).collect();
        let ix = crank_ix(w, &addresses, true);
        send(&mut w.svm, &w.payer, &[ix], &[])
    }

    fn crank_state(w: &World) -> Crank {
        let account = w.svm.get_account(&w.crank).expect("crank exists");
        Crank::try_deserialize(&mut account.data.as_slice()).expect("a Crank")
    }

    fn position(w: &World, index: u32) -> Position {
        let account = w
            .svm
            .get_account(&position_address(index))
            .expect("position");
        Position::try_deserialize(&mut account.data.as_slice()).expect("a Position")
    }

    /// `(cursor, round, accrued of every position)`: everything a failed chunk must leave alone.
    fn fingerprint(w: &World) -> (u32, u64, Vec<u64>) {
        let crank = crank_state(w);
        (
            crank.cursor,
            crank.round,
            (0..crank.total).map(|i| position(w, i).accrued).collect(),
        )
    }

    /// What a keeper does: send the next chunk from the cursor until the round number changes.
    /// Returns the compute units used by each transaction.
    fn run_round(w: &mut World) -> Vec<u64> {
        let round = crank_state(w).round;
        let mut used = Vec::new();
        while crank_state(w).round == round {
            let state = crank_state(w);
            let n = (state.total - state.cursor).min(MAX_CHUNK as u32);
            let indexes: Vec<u32> = (state.cursor..state.cursor + n).collect();
            let meta = crank(w, &indexes).expect("a chunk from the cursor succeeds");
            used.push(meta.compute_units_consumed);
        }
        used
    }

    #[test]
    fn the_example_walks_through_a_round_and_wraps_the_cursor() {
        let mut w = world(&[1_000, 2_000, 3_000, 4_000, 5_001]);
        crank(&mut w, &[0, 1]).expect("the first two");
        assert_eq!((position(&w, 0).accrued, position(&w, 1).accrued), (10, 20));
        assert_eq!(crank_state(&w).cursor, 2);
        let before = fingerprint(&w);
        let result = crank(&mut w, &[3]);
        assert_eq!(custom_error(&result), code(CrankError::WrongPosition));
        assert_eq!(fingerprint(&w), before, "a refused chunk changes nothing");
        crank(&mut w, &[2, 3, 4]).expect("the rest of the round");
        let accrued: Vec<u64> = (0..5).map(|i| position(&w, i).accrued).collect();
        assert_eq!(
            accrued,
            [10, 20, 30, 40, 50],
            "5_001 * 100 / 10_000 rounds down to 50"
        );
        let state = crank_state(&w);
        assert_eq!((state.cursor, state.round), (0, 2));
        assert!((0..5).all(|i| position(&w, i).last_round == 1));
        crank(&mut w, &[0]).expect("round 2 starts at the first position");
        assert_eq!(
            (position(&w, 0).accrued, position(&w, 0).last_round),
            (20, 2)
        );
        assert_eq!(crank_state(&w).cursor, 1);
    }

    #[test]
    fn a_round_over_many_positions_takes_several_transactions_under_the_ceilings() {
        let balances: Vec<u64> = (1..=120).map(|i| i * 10_000).collect();
        let mut w = world(&balances);
        let used = run_round(&mut w);
        assert_eq!(used.len(), 8, "7 chunks of 16 and one of 8");
        for (n, cu) in used.iter().enumerate() {
            assert!(*cu <= CHUNK_CU_CEILING, "chunk {n} used {cu} compute units");
        }
        assert!(
            used.iter().sum::<u64>() > 200_000,
            "the whole round costs more than one default transaction budget: {used:?}"
        );
        let state = crank_state(&w);
        assert_eq!((state.cursor, state.round), (0, 2));
        for (i, balance) in (0u32..).zip(&balances) {
            let p = position(&w, i);
            assert_eq!(p.accrued, balance / 100, "position {i} accrued once");
            assert_eq!(p.last_round, 1);
        }
        // The second round accrues every position once more.
        run_round(&mut w);
        assert_eq!(position(&w, 119).accrued, 2 * (1_200_000 / 100));
        assert_eq!(crank_state(&w).round, 3);
    }

    #[test]
    fn the_cursor_lets_another_keeper_resume_after_a_failure() {
        let balances: Vec<u64> = (1..=40).map(|i| i * 1_000).collect();
        let mut w = world(&balances);
        let first: Vec<u32> = (0..16).collect();
        crank(&mut w, &first).expect("keeper 1, chunk 1");
        // Keeper 1 sends a bad second chunk (it skips position 16), then disappears.
        let skipping: Vec<u32> = (17..33).collect();
        let result = crank(&mut w, &skipping);
        assert_eq!(custom_error(&result), code(CrankError::WrongPosition));
        assert_eq!(crank_state(&w).cursor, 16);
        // Keeper 2 reads the cursor and carries on; the round completes without any position
        // missing or doubled.
        let rest = run_round(&mut w);
        assert_eq!(rest.len(), 2, "chunks of 16 and 8");
        for i in 0..40 {
            assert_eq!(
                position(&w, i).accrued,
                u64::from(i + 1) * 10,
                "position {i}"
            );
        }
    }

    #[test]
    fn chunks_that_are_empty_too_large_or_past_the_end_are_refused() {
        let balances: Vec<u64> = vec![1_000; 40];
        let mut w = world(&balances);
        let before = fingerprint(&w);
        let result = crank(&mut w, &[]);
        assert_eq!(custom_error(&result), code(CrankError::EmptyChunk));
        let too_many: Vec<u32> = (0..17).collect();
        let result = crank(&mut w, &too_many);
        assert_eq!(custom_error(&result), code(CrankError::ChunkTooLarge));
        assert_eq!(fingerprint(&w), before);
        // Move the cursor to 36, then ask for 5 positions: 36 + 5 > 40.
        for chunk in [0..16, 16..32, 32..36] {
            let indexes: Vec<u32> = chunk.collect();
            crank(&mut w, &indexes).expect("chunk");
        }
        let before = fingerprint(&w);
        let result = crank(&mut w, &[36, 37, 38, 39, 0]);
        assert_eq!(custom_error(&result), code(CrankError::ChunkPastEnd));
        assert_eq!(fingerprint(&w), before);
        crank(&mut w, &[36, 37, 38, 39]).expect("exactly to the end");
        assert_eq!(crank_state(&w).round, 2);
    }

    #[test]
    fn skipped_repeated_and_reordered_positions_are_rejected_atomically() {
        let mut w = world(&[1_000; 6]);
        crank(&mut w, &[0, 1]).expect("two");
        let before = fingerprint(&w);
        for bad in [
            vec![2, 4],
            vec![2, 2],
            vec![3, 2],
            vec![1, 2],
            vec![2, 3, 5],
        ] {
            let result = crank(&mut w, &bad);
            assert_eq!(
                custom_error(&result),
                code(CrankError::WrongPosition),
                "{bad:?}"
            );
            assert_eq!(
                fingerprint(&w),
                before,
                "{bad:?} must change nothing, not even position 2"
            );
        }
        crank(&mut w, &[2, 3]).expect("the right chunk still works");
    }

    #[test]
    fn read_only_and_foreign_accounts_are_rejected() {
        let mut w = world(&[1_000; 4]);
        let before = fingerprint(&w);
        // The position is right but the client did not mark it writable.
        let ix = crank_ix(&w, &[position_address(0)], false);
        let result = send(&mut w.svm, &w.payer, &[ix], &[]);
        assert_eq!(custom_error(&result), code(CrankError::NotWritable));
        // A look-alike: the right layout (a Position with index 0) in an account owned by the System program.
        let mut data = Vec::new();
        Position {
            index: 0,
            balance: u64::MAX,
            accrued: 0,
            last_round: 0,
            bump: 0,
        }
        .try_serialize(&mut data)
        .unwrap();
        let fake = Pubkey::new_unique();
        put_account(&mut w.svm, fake, SYSTEM, data.clone());
        let ix = crank_ix(&w, &[fake], true);
        let result = send(&mut w.svm, &w.payer, &[ix], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::AccountOwnedByWrongProgram as u32)
        );
        // Owned by this program with the right index, but not at the PDA address of that index.
        let imposter = Pubkey::new_unique();
        put_account(&mut w.svm, imposter, ID, data);
        let ix = crank_ix(&w, &[imposter], true);
        let result = send(&mut w.svm, &w.payer, &[ix], &[]);
        assert_eq!(custom_error(&result), code(CrankError::WrongPosition));
        assert_eq!(fingerprint(&w), before);
    }

    #[test]
    fn one_transaction_with_every_position_cannot_be_sent() {
        let mut w = world(&[1_000; 100]);
        // A chunk of 16 is fine: the limit is the size of one transaction, not the job.
        let first: Vec<u32> = (0..16).collect();
        crank(&mut w, &first).expect("a chunk of 16");
        let before = fingerprint(&w);
        let all: Vec<Pubkey> = (0..100).map(position_address).collect();
        let ix = crank_ix(&w, &all, true);
        let result = send(&mut w.svm, &w.payer, &[ix], &[]);
        assert!(
            result.is_err(),
            "100 positions do not fit in one transaction"
        );
        assert!(
            matches!(&result, Err(failed) if failed.err == TransactionError::TooManyAccountLocks),
            "the runtime refuses it before the program runs: {:?}",
            result.as_ref().err().map(|failed| &failed.err)
        );
        assert_eq!(fingerprint(&w), before);
    }

    #[test]
    fn interest_overflow_is_an_error() {
        let mut w = world(&[u64::MAX, 1_000]);
        // `accrued` of position 0 is planted at u64::MAX, so the interest cannot be added.
        let mut data = Vec::new();
        Position {
            index: 0,
            balance: u64::MAX,
            accrued: u64::MAX,
            last_round: 0,
            bump: position(&w, 0).bump,
        }
        .try_serialize(&mut data)
        .unwrap();
        put_account(&mut w.svm, position_address(0), ID, data);
        let result = crank(&mut w, &[0]);
        assert_eq!(custom_error(&result), code(CrankError::Overflow));
        // The cursor stayed at 0: position 1 is not the next one.
        let result = crank(&mut w, &[1]);
        assert_eq!(custom_error(&result), code(CrankError::WrongPosition));
        assert_eq!(crank_state(&w).cursor, 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The job is split along the one thing a transaction cannot grow, its account list, and the
cursor in the `Crank` account is the only state that links the pieces. Because the program insists that
the accounts are exactly `cursor..cursor + n` in order, a keeper cannot skip a position (it would
never be accrued in this round), repeat one (accrued twice) or process them out of order, whatever the
client sends; and since the cursor only moves when a chunk succeeds, a transaction that fails halfway
leaves the job exactly where it was and the next keeper retries the same chunk.

Each position costs a fixed number of compute units (the deserialization and the write-back
dominate), so the cost of a transaction is linear in the chunk size and `MAX_CHUNK` is chosen from a
measurement, with a margin, not from the account limit alone: the program refuses a bigger chunk
with its own error instead of letting the runtime run out of compute units halfway.

**Rust concepts:** `remaining_accounts`, iterator `enumerate`, `Account::try_from` and `exit` for
accounts outside the `Accounts` struct, `u32`/`u64` conversions, early returns with `require!`,
checked arithmetic.

```rust
use anchor_lang::prelude::*;

declare_id!("7fbRRwUpoLiQ1WNYAAVoboYWF7mrxtwzL2RyVXWhswhR");

/// The largest number of positions one `crank` call may process.
pub const MAX_CHUNK: usize = 16;
/// Interest per round, in basis points of the balance.
pub const RATE_BPS: u64 = 100;

#[program]
pub mod p1132_chunked_work_with_cursor {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.crank.set_inner(Crank {
            total: 0,
            cursor: 0,
            round: 1,
            bump: ctx.bumps.crank,
        });
        Ok(())
    }

    pub fn register(ctx: Context<Register>, balance: u64) -> Result<()> {
        let crank = &mut ctx.accounts.crank;
        ctx.accounts.position.set_inner(Position {
            index: crank.total,
            balance,
            accrued: 0,
            last_round: 0,
            bump: ctx.bumps.position,
        });
        crank.total = crank.total.checked_add(1).ok_or(CrankError::Overflow)?;
        Ok(())
    }

    /// Accrues the next `remaining_accounts.len()` positions (see the statement).
    pub fn crank(ctx: Context<CrankChunk>) -> Result<()> {
        let chunk = ctx.remaining_accounts;
        require!(!chunk.is_empty(), CrankError::EmptyChunk);
        require!(chunk.len() <= MAX_CHUNK, CrankError::ChunkTooLarge);
        let crank = &mut ctx.accounts.crank;
        let len = u32::try_from(chunk.len()).map_err(|_| error!(CrankError::ChunkTooLarge))?;
        let end = crank.cursor.checked_add(len).ok_or(CrankError::Overflow)?;
        require!(end <= crank.total, CrankError::ChunkPastEnd);
        for (i, info) in (0u32..).zip(chunk.iter()) {
            require!(info.is_writable, CrankError::NotWritable);
            let mut position = Account::<Position>::try_from(info)?;
            require!(
                position.index == crank.cursor + i,
                CrankError::WrongPosition
            );
            let address = Pubkey::create_program_address(
                &[b"position", &position.index.to_le_bytes(), &[position.bump]],
                &crate::ID,
            )
            .map_err(|_| error!(CrankError::WrongPosition))?;
            require_keys_eq!(*info.key, address, CrankError::WrongPosition);
            let interest = u128::from(position.balance) * u128::from(RATE_BPS) / 10_000;
            let interest = u64::try_from(interest).map_err(|_| error!(CrankError::Overflow))?;
            position.accrued = position
                .accrued
                .checked_add(interest)
                .ok_or(CrankError::Overflow)?;
            position.last_round = crank.round;
            position.exit(&crate::ID)?;
        }
        crank.cursor = end;
        if crank.cursor == crank.total {
            crank.cursor = 0;
            crank.round = crank.round.checked_add(1).ok_or(CrankError::Overflow)?;
        }
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = payer, space = 8 + Crank::INIT_SPACE, seeds = [b"crank"], bump)]
    pub crank: Account<'info, Crank>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Register<'info> {
    #[account(mut, seeds = [b"crank"], bump = crank.bump)]
    pub crank: Account<'info, Crank>,
    #[account(
        init,
        payer = payer,
        space = 8 + Position::INIT_SPACE,
        seeds = [b"position", crank.total.to_le_bytes().as_ref()],
        bump
    )]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

/// The positions to process are `ctx.remaining_accounts`.
#[derive(Accounts)]
pub struct CrankChunk<'info> {
    #[account(mut, seeds = [b"crank"], bump = crank.bump)]
    pub crank: Account<'info, Crank>,
}

#[account]
#[derive(InitSpace)]
pub struct Crank {
    /// Number of registered positions.
    pub total: u32,
    /// Index of the next position to accrue.
    pub cursor: u32,
    /// Current round, starting at 1.
    pub round: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub index: u32,
    pub balance: u64,
    pub accrued: u64,
    /// The last round in which this position was accrued (0 = never).
    pub last_round: u64,
    pub bump: u8,
}

#[error_code]
pub enum CrankError {
    #[msg("a chunk needs at least one position")]
    EmptyChunk,
    #[msg("a chunk holds at most MAX_CHUNK positions")]
    ChunkTooLarge,
    #[msg("the chunk reaches past the last position")]
    ChunkPastEnd,
    #[msg("the account is not the next position of the cursor")]
    WrongPosition,
    #[msg("a position of the chunk is not writable")]
    NotWritable,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1132_chunked_work_with_cursor/src/lib.rs`](../anchor/solutions/p1132_chunked_work_with_cursor/src/lib.rs)

</details>
