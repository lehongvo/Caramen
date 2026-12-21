# Problem 1103: A 10 KB Fill History in a Zero-Copy Ring Buffer

- **Difficulty:** Hard
- **Topics:** Anchor 1.x, zero-copy accounts, `AccountLoader`, `#[account(zero_copy)]`, `#[repr(C)]` layout, ring buffer, wrap-around indexing, return data, compute units, LiteSVM
- **Source:** Original · [Anchor: zero-copy](https://www.anchor-lang.com/docs/features/zero-copy) · [`AccountLoader`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/accounts/account_loader/struct.AccountLoader.html)

## Real-world context

**From job descriptions:** The Solana Foundation's program engineer role lists an understanding
of "state compression, account metering, and program optimization" as desired background
([Solana Program Engineer – Solana Foundation](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

An order book, a perpetuals market or an oracle keeps its latest trades, fills or prices in a
fixed-size ring inside one account: appending must cost the same whether the ring is empty or
full, and readers want only the last few entries. A Borsh `Account<T>` would copy all 10 KB
into the heap on every call; a zero-copy `AccountLoader` reads and writes the account bytes in
place.

## Problem

A market keeps its most recent trades in one zero-copy account, `FillRing`:

```text
offset  size   field
     0     8   Anchor discriminator
     8    32   authority   (the only key that may append)
    40     8   head        (index of the slot the NEXT fill is written to, always < CAPACITY)
    48     8   count       (number of valid fills, at most CAPACITY)
    56  32*318 fills       (the ring)
```

A `Fill` is 32 bytes: `slot`, `price` (in ticks), `qty` (in lots) as `u64`, `side` (`0` buy,
`1` sell) and 7 bytes of explicit padding (a `Pod` type may not have implicit padding).
`CAPACITY` is 318, the most fills that fit in an account that `init` can create: an account
made by a CPI to the System program cannot be larger than 10_240 bytes, and
`FillRing::SPACE` is 10_232. While the ring is not full, fills sit at `0..count`; once it is
full, a new fill overwrites the oldest one. `init_ring` (given) creates a ring for an
authority.

Your job:

1. `FillRing::push(fill)`: write the fill at `head`, move `head` forward by one (wrapping to 0
   after `CAPACITY - 1`) and increase `count`, which never exceeds `CAPACITY`.
2. `FillRing::latest()`: the newest fill, or `None` when the ring is empty.
3. `FillRing::last(n)`: a `Vec` with the `n` newest fills in chronological order (the newest
   last); fewer than `n` when the ring holds fewer; empty for `n == 0`.
4. The body of `append(fill)`: the fill's `slot` must not be older than the slot of the latest
   fill (`FillError::OutOfOrder`; an equal slot is fine), otherwise push it. Only the authority
   may append (`has_one`, given).
5. The body of `recent(n)`: fail with `FillError::TooManyRequested` when `n > MAX_RECENT` (31
   fills are the most that fit into the 1_024 bytes of return data: `4 + 31 * 32 = 996`);
   otherwise return the `n` newest fills as the instruction's return data.

Work through `load()` and `load_mut()` and never copy the ring: `let copy = *ring;` would put
10 KB into a stack frame that may hold 4 KB (the SBF build prints `overflows the maximum
allowed frame space`, and the program may then misbehave at run time). Reads and writes go
straight to the account bytes. The tests run real transactions in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled
program, plus plain unit tests of `push` and `last`.

## Examples

```text
empty ring, fills with slots 10, 11, 12, 13, 14 appended
recent(3)  -> slots [12, 13, 14]
recent(31) -> slots [10, 11, 12, 13, 14]
recent(32) -> error TooManyRequested (6001)

a ring that has received 318 fills (slots 1..=318): head = 0, count = 318
append(slot 319) -> overwrites index 0 (slot 1): head = 1, count = 318
last(2)          -> slots [318, 319]

latest slot is 319
append(slot 318) -> error OutOfOrder (6000)
append(slot 319) -> ok
```

## Constraints

- Appending is O(1): it must not touch more than the one slot, `head` and `count`.
- Do not change the account structs, the instruction signatures, the layout or the tests.
- A rejected `append` changes nothing.

## Hints

1. `ctx.accounts.ring.load_mut()?` returns a `RefMut<FillRing>`; `load()?` returns a `Ref`.
   Both point into the account data. Convert `head` and `count` with `as usize` for indexing.
2. The `k`-th newest fill (`k = 1` is the newest) sits at index `(head + CAPACITY - k) %
   CAPACITY`, also after the ring has wrapped. Clamp `n` to `count` first.
3. In `append`, read `latest()` before you `push`; drop the borrow of `latest()` before the
   push (a `let` of the slot number is enough).

## Starter code

Write your code in [`anchor/practice/p1103_zero_copy_fill_ring/src/lib.rs`](../anchor/practice/p1103_zero_copy_fill_ring/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1103_zero_copy_fill_ring/Cargo.toml
cargo test -p p1103_zero_copy_fill_ring_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("B4k4fkKDQ5hm3qQnUhp7M19uLwptwNGsfEe5v1BHev7D");

/// Fills the ring holds: the most 32-byte fills that fit in an `init`-created account.
pub const CAPACITY: usize = 318;
/// Most fills `recent` may return (`4 + 31 * 32 = 996` bytes fit in 1_024 bytes of return data).
pub const MAX_RECENT: u8 = 31;

#[program]
pub mod p1103_zero_copy_fill_ring {
    use super::*;

    pub fn init_ring(ctx: Context<InitRing>) -> Result<()> {
        let mut ring = ctx.accounts.ring.load_init()?;
        ring.authority = ctx.accounts.authority.key();
        Ok(())
    }

    pub fn append(ctx: Context<Append>, fill: Fill) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn recent(ctx: Context<Read>, n: u8) -> Result<Vec<Fill>> {
        todo!("Write your solution here")
    }
}

impl FillRing {
    /// Account size: the 8-byte discriminator plus the struct (10_232 bytes).
    pub const SPACE: usize = 8 + std::mem::size_of::<FillRing>();

    /// Writes `fill` at `head`, advances `head` (wrapping) and `count` (at most `CAPACITY`).
    pub fn push(&mut self, fill: Fill) {
        todo!("Write your solution here")
    }

    /// The newest fill, `None` for an empty ring.
    pub fn latest(&self) -> Option<&Fill> {
        todo!("Write your solution here")
    }

    /// The `n` newest fills, oldest first (fewer when the ring holds fewer).
    pub fn last(&self, n: usize) -> Vec<Fill> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct InitRing<'info> {
    #[account(init, payer = authority, space = FillRing::SPACE)]
    pub ring: AccountLoader<'info, FillRing>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Append<'info> {
    #[account(mut, has_one = authority)]
    pub ring: AccountLoader<'info, FillRing>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct Read<'info> {
    pub ring: AccountLoader<'info, FillRing>,
}

/// One trade: 32 bytes, no implicit padding.
#[zero_copy]
#[derive(Default, Debug, PartialEq, Eq, AnchorSerialize, AnchorDeserialize)]
pub struct Fill {
    pub slot: u64,
    /// Price in ticks.
    pub price: u64,
    /// Quantity in lots.
    pub qty: u64,
    /// 0 = buy, 1 = sell.
    pub side: u8,
    pub padding: [u8; 7],
}

#[account(zero_copy)]
pub struct FillRing {
    pub authority: Pubkey,
    /// Index the next fill is written to (always below `CAPACITY`).
    pub head: u64,
    /// Number of valid fills (at most `CAPACITY`).
    pub count: u64,
    pub fills: [Fill; CAPACITY],
}

#[error_code]
pub enum FillError {
    #[msg("the fill is older than the latest fill in the ring")]
    OutOfOrder,
    #[msg("more fills requested than the return data can hold")]
    TooManyRequested,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::{Discriminator, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;

    fn fill(slot: u64) -> Fill {
        Fill {
            slot,
            price: 1_000 + slot,
            qty: 2 * slot,
            side: (slot % 2) as u8,
            padding: [0; 7],
        }
    }

    fn empty_ring() -> Box<FillRing> {
        Box::new(FillRing {
            authority: Pubkey::default(),
            head: 0,
            count: 0,
            fills: [Fill::default(); CAPACITY],
        })
    }

    /// What a ring must look like after `n` pushes of `fill(1)`, `fill(2)`, ... `fill(n)`, written
    /// down from the definition (not with `push`): the fill with number `s` lives at `(s - 1) %
    /// CAPACITY`, only the newest `CAPACITY` survive, `head` is `n % CAPACITY`.
    fn model_ring(authority: Pubkey, n: u64) -> Box<FillRing> {
        let mut ring = empty_ring();
        ring.authority = authority;
        let first = n.saturating_sub(CAPACITY as u64) + 1;
        for s in first..=n {
            ring.fills[((s - 1) % CAPACITY as u64) as usize] = fill(s);
        }
        ring.head = n % CAPACITY as u64;
        ring.count = n.min(CAPACITY as u64);
        ring
    }

    /// The account bytes of `ring`: discriminator, authority, head, count, then 32 bytes per fill.
    fn ring_bytes(ring: &FillRing) -> Vec<u8> {
        let mut data = FillRing::DISCRIMINATOR.to_vec();
        data.extend_from_slice(ring.authority.as_ref());
        data.extend_from_slice(&ring.head.to_le_bytes());
        data.extend_from_slice(&ring.count.to_le_bytes());
        for f in &ring.fills {
            data.extend_from_slice(&f.slot.to_le_bytes());
            data.extend_from_slice(&f.price.to_le_bytes());
            data.extend_from_slice(&f.qty.to_le_bytes());
            data.push(f.side);
            data.extend_from_slice(&f.padding);
        }
        data
    }

    fn slots(fills: &[Fill]) -> Vec<u64> {
        fills.iter().map(|f| f.slot).collect()
    }

    fn init_ring(svm: &mut LiteSVM, authority: &Keypair) -> Pubkey {
        let ring = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::InitRing {
                ring: ring.pubkey(),
                authority: authority.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitRing {}.data(),
        };
        send(svm, authority, &[ix], &[&ring]).expect("init_ring");
        ring.pubkey()
    }

    fn append(
        svm: &mut LiteSVM,
        authority: &Keypair,
        ring: Pubkey,
        fill: Fill,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Append {
                ring,
                authority: authority.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::Append { fill }.data(),
        };
        send(svm, authority, &[ix], &[])
    }

    fn recent_tx(svm: &mut LiteSVM, payer: &Keypair, ring: Pubkey, n: u8) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Read { ring }.to_account_metas(None),
            data: instruction::Recent { n }.data(),
        };
        send(svm, payer, &[ix], &[])
    }

    /// The fills `recent(n)` returns, decoded from the transaction's return data.
    fn recent(svm: &mut LiteSVM, payer: &Keypair, ring: Pubkey, n: u8) -> Vec<Fill> {
        let meta = recent_tx(svm, payer, ring, n).expect("recent");
        Vec::<Fill>::try_from_slice(&meta.return_data.data).expect("a Vec<Fill> as return data")
    }

    fn raw(svm: &LiteSVM, ring: Pubkey) -> Vec<u8> {
        svm.get_account(&ring).expect("ring exists").data
    }

    /// (head, count) read straight from the account bytes.
    fn head_and_count(svm: &LiteSVM, ring: Pubkey) -> (u64, u64) {
        let data = raw(svm, ring);
        (
            u64::from_le_bytes(data[40..48].try_into().unwrap()),
            u64::from_le_bytes(data[48..56].try_into().unwrap()),
        )
    }

    #[test]
    fn push_follows_the_ring_definition_through_a_wrap() {
        for n in [
            0,
            1,
            5,
            CAPACITY as u64 - 1,
            CAPACITY as u64,
            CAPACITY as u64 + 1,
            2 * CAPACITY as u64 + 7,
        ] {
            let mut ring = empty_ring();
            for s in 1..=n {
                ring.push(fill(s));
            }
            let model = model_ring(Pubkey::default(), n);
            assert_eq!(
                (ring.head, ring.count),
                (model.head, model.count),
                "n = {n}"
            );
            assert!(
                ring.fills == model.fills,
                "the stored fills differ for n = {n}"
            );
        }
    }

    #[test]
    fn latest_and_last_read_newest_entries_in_chronological_order() {
        let none = model_ring(Pubkey::default(), 0);
        assert_eq!(none.latest(), None);
        assert!(none.last(5).is_empty());

        let few = model_ring(Pubkey::default(), 10);
        assert_eq!(few.latest(), Some(&fill(10)));
        assert_eq!(slots(&few.last(3)), vec![8, 9, 10]);
        assert_eq!(slots(&few.last(50)), (1..=10).collect::<Vec<u64>>());
        assert!(few.last(0).is_empty());

        // 322 fills have been pushed: the ring wrapped and `head` is 4.
        let wrapped = model_ring(Pubkey::default(), CAPACITY as u64 + 4);
        assert_eq!(wrapped.latest(), Some(&fill(CAPACITY as u64 + 4)));
        let tail = wrapped.last(6);
        assert_eq!(
            slots(&tail),
            (CAPACITY as u64 - 1..=CAPACITY as u64 + 4).collect::<Vec<u64>>()
        );
        assert_eq!(wrapped.last(1000).len(), CAPACITY);
        assert_eq!(wrapped.last(CAPACITY)[0], fill(5), "the oldest survivor");
    }

    #[test]
    fn appends_are_read_back_in_order_from_a_10_kb_account() {
        let (mut svm, authority) = test_utils::setup!(ID);
        let ring = init_ring(&mut svm, &authority);
        for s in 10..15 {
            append(&mut svm, &authority, ring, fill(s)).expect("append");
        }
        let data = raw(&svm, ring);
        assert_eq!(data.len(), 10_232);
        assert_eq!(FillRing::SPACE, 10_232);
        assert_eq!(&data[..8], FillRing::DISCRIMINATOR);
        assert_eq!(&data[8..40], authority.pubkey().as_ref());
        assert_eq!(head_and_count(&svm, ring), (5, 5));
        assert_eq!(
            slots(&recent(&mut svm, &authority, ring, 3)),
            vec![12, 13, 14]
        );
        assert_eq!(
            slots(&recent(&mut svm, &authority, ring, 31)),
            vec![10, 11, 12, 13, 14]
        );
        assert!(recent(&mut svm, &authority, ring, 0).is_empty());
        assert_eq!(recent(&mut svm, &authority, ring, 1), vec![fill(14)]);
    }

    #[test]
    fn a_full_pass_over_the_ring_overwrites_the_oldest_fills() {
        let (mut svm, authority) = test_utils::setup!(ID);
        let ring = init_ring(&mut svm, &authority);
        let total = CAPACITY as u64 + 7;
        for s in 1..=total {
            append(&mut svm, &authority, ring, fill(s)).expect("append");
        }
        assert_eq!(head_and_count(&svm, ring), (7, CAPACITY as u64));
        assert_eq!(
            raw(&svm, ring),
            ring_bytes(&model_ring(authority.pubkey(), total)),
            "every byte of the account matches the ring definition"
        );
        assert_eq!(
            slots(&recent(&mut svm, &authority, ring, 4)),
            vec![total - 3, total - 2, total - 1, total]
        );
    }

    #[test]
    fn wrap_around_inside_the_account_keeps_the_newest_fills() {
        let (mut svm, authority) = test_utils::setup!(ID);
        // A ring that is two fills short of the wrap: 316 fills pushed, head = 316.
        let ring = Pubkey::new_unique();
        let start = model_ring(authority.pubkey(), CAPACITY as u64 - 2);
        put_account(&mut svm, ring, ID, ring_bytes(&start));
        for s in CAPACITY as u64 - 1..=CAPACITY as u64 + 3 {
            append(&mut svm, &authority, ring, fill(s)).expect("append");
        }
        let total = CAPACITY as u64 + 3;
        assert_eq!(head_and_count(&svm, ring), (3, CAPACITY as u64));
        assert_eq!(
            raw(&svm, ring),
            ring_bytes(&model_ring(authority.pubkey(), total))
        );
        let tail = recent(&mut svm, &authority, ring, 31);
        assert_eq!(slots(&tail), (total - 30..=total).collect::<Vec<u64>>());
    }

    #[test]
    fn rejects_a_fill_older_than_the_latest_and_changes_nothing() {
        let (mut svm, authority) = test_utils::setup!(ID);
        let ring = init_ring(&mut svm, &authority);
        append(&mut svm, &authority, ring, fill(10)).expect("first fill");
        append(&mut svm, &authority, ring, fill(12)).expect("a later slot");
        let before = raw(&svm, ring);
        let result = append(&mut svm, &authority, ring, fill(11));
        assert_eq!(
            custom_error(&result),
            Some(u32::from(FillError::OutOfOrder))
        );
        assert_eq!(raw(&svm, ring), before);
        append(&mut svm, &authority, ring, fill(12)).expect("the same slot is fine");
        assert_eq!(head_and_count(&svm, ring), (3, 3));
    }

    #[test]
    fn only_the_authority_may_append() {
        let (mut svm, authority) = test_utils::setup!(ID);
        let ring = init_ring(&mut svm, &authority);
        append(&mut svm, &authority, ring, fill(1)).expect("the authority appends");
        let thief = funded_keypair(&mut svm, 1_000_000_000);
        let result = append(&mut svm, &thief, ring, fill(2));
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(head_and_count(&svm, ring), (1, 1));
    }

    #[test]
    fn recent_refuses_more_fills_than_the_return_data_can_hold() {
        let (mut svm, authority) = test_utils::setup!(ID);
        let ring = Pubkey::new_unique();
        put_account(
            &mut svm,
            ring,
            ID,
            ring_bytes(&model_ring(authority.pubkey(), 40)),
        );
        let thirty_one = recent(&mut svm, &authority, ring, MAX_RECENT);
        assert_eq!(slots(&thirty_one), (10..=40).collect::<Vec<u64>>());
        let result = recent_tx(&mut svm, &authority, ring, MAX_RECENT + 1);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(FillError::TooManyRequested))
        );
    }

    #[test]
    fn appending_costs_the_same_on_an_empty_and_a_full_ring() {
        let (mut svm, authority) = test_utils::setup!(ID);
        let empty = init_ring(&mut svm, &authority);
        let first = append(&mut svm, &authority, empty, fill(1)).expect("append to empty");
        let full = Pubkey::new_unique();
        let state = model_ring(authority.pubkey(), 3 * CAPACITY as u64 + 11);
        put_account(&mut svm, full, ID, ring_bytes(&state));
        let next = state.latest().expect("a full ring").slot + 1;
        let second = append(&mut svm, &authority, full, fill(next)).expect("append to full");
        assert!(
            first.compute_units_consumed < 6_000,
            "append to an empty ring used {} CU",
            first.compute_units_consumed
        );
        assert!(
            second.compute_units_consumed < first.compute_units_consumed + 500,
            "append to a full ring used {} CU, an empty one {}",
            second.compute_units_consumed,
            first.compute_units_consumed
        );
        let read = recent_tx(&mut svm, &authority, full, MAX_RECENT).expect("recent");
        assert!(
            read.compute_units_consumed < 10_000,
            "recent(31) used {} CU",
            read.compute_units_consumed
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** A ring buffer needs one cursor. `head` always points at the slot the next fill goes
to, so `push` is a single write, an increment modulo `CAPACITY` and a saturating counter.
Reading backwards from `head` works with and without wrap-around, because
`(head + CAPACITY - k) % CAPACITY` is the index `k` steps behind `head`, and
`n.min(count)` keeps it from running into slots that were never written. With
`AccountLoader` the handlers touch only the bytes they need: `load_mut()` hands out a
reference to the account data (checking the owner, the discriminator and the size once), so
an append costs the same on an empty and a full ring. The common pitfalls are copying the
struct (the SBF stack frame is 4 KB, the account is 10 KB) and a Borsh `Account<FillRing>`,
which would deserialize all of it on every call. Return data is capped at 1_024 bytes, hence
`MAX_RECENT`.

**Rust concepts:** `#[repr(C)]` and `Pod` layouts, `Ref` and `RefMut` guards, `usize`
arithmetic with `%` and `min`, iterator ranges with `rev`, `Option::then`, borrow scopes. See
[`AccountLoader`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/accounts/account_loader/struct.AccountLoader.html).

```rust
use anchor_lang::prelude::*;

declare_id!("B4k4fkKDQ5hm3qQnUhp7M19uLwptwNGsfEe5v1BHev7D");

/// Fills the ring holds: the most 32-byte fills that fit in an `init`-created account.
pub const CAPACITY: usize = 318;
/// Most fills `recent` may return (`4 + 31 * 32 = 996` bytes fit in 1_024 bytes of return data).
pub const MAX_RECENT: u8 = 31;

#[program]
pub mod p1103_zero_copy_fill_ring {
    use super::*;

    pub fn init_ring(ctx: Context<InitRing>) -> Result<()> {
        let mut ring = ctx.accounts.ring.load_init()?;
        ring.authority = ctx.accounts.authority.key();
        Ok(())
    }

    pub fn append(ctx: Context<Append>, fill: Fill) -> Result<()> {
        let mut ring = ctx.accounts.ring.load_mut()?;
        if let Some(latest) = ring.latest() {
            require!(fill.slot >= latest.slot, FillError::OutOfOrder);
        }
        ring.push(fill);
        Ok(())
    }

    pub fn recent(ctx: Context<Read>, n: u8) -> Result<Vec<Fill>> {
        require!(n <= MAX_RECENT, FillError::TooManyRequested);
        let ring = ctx.accounts.ring.load()?;
        Ok(ring.last(usize::from(n)))
    }
}

impl FillRing {
    /// Account size: the 8-byte discriminator plus the struct (10_232 bytes).
    pub const SPACE: usize = 8 + std::mem::size_of::<FillRing>();

    /// Writes `fill` at `head`, advances `head` (wrapping) and `count` (at most `CAPACITY`).
    pub fn push(&mut self, fill: Fill) {
        let head = self.head as usize;
        self.fills[head] = fill;
        self.head = ((head + 1) % CAPACITY) as u64;
        self.count = (self.count + 1).min(CAPACITY as u64);
    }

    /// The newest fill, `None` for an empty ring.
    pub fn latest(&self) -> Option<&Fill> {
        (self.count > 0).then(|| &self.fills[(self.head as usize + CAPACITY - 1) % CAPACITY])
    }

    /// The `n` newest fills, oldest first (fewer when the ring holds fewer).
    pub fn last(&self, n: usize) -> Vec<Fill> {
        let wanted = n.min(self.count as usize);
        let head = self.head as usize;
        (1..=wanted)
            .rev()
            .map(|k| self.fills[(head + CAPACITY - k) % CAPACITY])
            .collect()
    }
}

#[derive(Accounts)]
pub struct InitRing<'info> {
    #[account(init, payer = authority, space = FillRing::SPACE)]
    pub ring: AccountLoader<'info, FillRing>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Append<'info> {
    #[account(mut, has_one = authority)]
    pub ring: AccountLoader<'info, FillRing>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct Read<'info> {
    pub ring: AccountLoader<'info, FillRing>,
}

/// One trade: 32 bytes, no implicit padding.
#[zero_copy]
#[derive(Default, Debug, PartialEq, Eq, AnchorSerialize, AnchorDeserialize)]
pub struct Fill {
    pub slot: u64,
    /// Price in ticks.
    pub price: u64,
    /// Quantity in lots.
    pub qty: u64,
    /// 0 = buy, 1 = sell.
    pub side: u8,
    pub padding: [u8; 7],
}

#[account(zero_copy)]
pub struct FillRing {
    pub authority: Pubkey,
    /// Index the next fill is written to (always below `CAPACITY`).
    pub head: u64,
    /// Number of valid fills (at most `CAPACITY`).
    pub count: u64,
    pub fills: [Fill; CAPACITY],
}

#[error_code]
pub enum FillError {
    #[msg("the fill is older than the latest fill in the ring")]
    OutOfOrder,
    #[msg("more fills requested than the return data can hold")]
    TooManyRequested,
}
```

Full tested solution: [`anchor/solutions/p1103_zero_copy_fill_ring/src/lib.rs`](../anchor/solutions/p1103_zero_copy_fill_ring/src/lib.rs)

</details>
