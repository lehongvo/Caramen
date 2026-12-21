# Problem 1323: Realloc Refund to a Caller-Chosen Account

**Review task:** the starter compiles and runs, but it has a vulnerability. Find it, fix it and explain the fix.

- **Difficulty:** Medium
- **Topics:** Anchor, `realloc` constraint, rent refund on shrink, `has_one`, sponsored accounts, lamport accounting, LiteSVM
- **Source:** Original. Read [Anchor: account constraints (`realloc`)](https://www.anchor-lang.com/docs/references/account-constraints)
  and [`Rent`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/prelude/struct.Rent.html).

## Real-world context

**From job descriptions:** Zama's Solana Program Engineer role asks for "PDAs and seeds, account validation, CPIs and signer privileges, rent, and upgrade authority" ([Zama: Solana Program Engineer](https://web3.career/solana-program-engineer-zama/156736)).

Rent is money, and resizing an account moves it. Programs that sponsor the rent of user accounts
(onboarding flows, session accounts, order books) have a resize instruction, and a review of that
instruction asks who receives the lamports when the account shrinks.

## Problem

A sponsored registry program lets an app pay the rent of a user's list of entries.

- `Registry { owner, funder, entries: Vec<Pubkey> }`: a PDA at seeds `[b"registry", owner]`. The
  `funder` (the sponsor) paid its rent when `create(capacity)` made it; `owner` is the user who
  may add entries and resize it. The account is allocated for `capacity` entries:
  `Registry::space(capacity) = 8 + 32 + 32 + 4 + 32 * capacity` bytes.
- `add(entry)`: the owner appends an entry; it fails with `RegistryError::Full` when the allocation
  is full.
- `resize(new_capacity)`: the owner changes the allocation (`BelowUsed` when it would drop below the
  number of stored entries). Anchor's `realloc` constraint does the money part: when the account
  **grows**, the missing rent is moved from `realloc::payer` to the account through a system
  program transfer, so the payer must sign. When it **shrinks**, Anchor moves the freed rent
  (the lamports above the new rent-exempt minimum) to `realloc::payer` directly, and **nobody has to
  sign** for that.

The rule of the program: the rent of a registry always goes back to whoever paid it, the
`funder` stored in the account. The starter lets the caller name the account that receives the
refund. Find the vulnerability and fix it in the accounts of `resize`. The tests run real
transactions in [LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) and
compare lamports exactly; do not change them or the instruction signatures.

## Examples

```text
sponsor creates a registry with capacity 10 for user U (the sponsor pays rent(space(10)))
U calls resize(2) naming the sponsor as funder    -> the sponsor gets rent(space(10)) - rent(space(2)) back
U calls resize(8) naming the sponsor as funder,
  with the sponsor signing                        -> the sponsor pays rent(space(8)) - rent(space(2))
U calls resize(2) naming U as funder              -> must fail (ConstraintHasOne, 2001); in the
                                                     starter U walks away with the sponsor's rent
U calls resize(1) with 2 entries stored           -> RegistryError::BelowUsed (6001)
```

## Constraints

- Keep growth working: the sponsor pays for it and signs for it.
- A refused call changes no balance and no data length.
- Do not change the account structs' fields, the instruction signatures or the tests.

## Hints

1. Who is `realloc::payer = funder` in the starter? Look for a check that ties that account to the
   registry, the way `has_one = owner` ties the signer.
2. `has_one = funder` compares the `funder` field stored in the registry with the key of the
   account passed under that name.
3. The fix is one constraint; the value of the exercise is in knowing why the refund needs no signature.

## Starter code

Write your code in [`anchor/practice/p1323_realloc_lamport_drain/src/lib.rs`](../anchor/practice/p1323_realloc_lamport_drain/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1323_realloc_lamport_drain/Cargo.toml
cargo test -p p1323_realloc_lamport_drain_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("ABiV8ERroBwixcmYjTKHMThvrfZrmSgKKGJfvfYo8KRb");

/// Bytes before the entries: discriminator, owner, funder and the length prefix of the `Vec`.
pub const HEADER: usize = 8 + 32 + 32 + 4;

#[program]
pub mod p1323_realloc_lamport_drain {
    use super::*;

    pub fn create(ctx: Context<Create>, capacity: u32) -> Result<()> {
        let _ = capacity;
        ctx.accounts.registry.set_inner(Registry {
            owner: ctx.accounts.owner.key(),
            funder: ctx.accounts.funder.key(),
            entries: Vec::new(),
        });
        Ok(())
    }

    pub fn add(ctx: Context<Add>, entry: Pubkey) -> Result<()> {
        let registry = &mut ctx.accounts.registry;
        let capacity = Registry::capacity(registry.to_account_info().data_len());
        require!(registry.entries.len() < capacity, RegistryError::Full);
        registry.entries.push(entry);
        Ok(())
    }

    pub fn resize(ctx: Context<Resize>, new_capacity: u32) -> Result<()> {
        require!(
            new_capacity as usize >= ctx.accounts.registry.entries.len(),
            RegistryError::BelowUsed
        );
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(capacity: u32)]
pub struct Create<'info> {
    #[account(mut)]
    pub funder: Signer<'info>,
    /// CHECK: only its address is stored: the user the registry belongs to.
    pub owner: UncheckedAccount<'info>,
    #[account(
        init,
        payer = funder,
        space = Registry::space(capacity),
        seeds = [b"registry", owner.key().as_ref()],
        bump
    )]
    pub registry: Account<'info, Registry>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Add<'info> {
    pub owner: Signer<'info>,
    #[account(mut, has_one = owner)]
    pub registry: Account<'info, Registry>,
}

#[derive(Accounts)]
#[instruction(new_capacity: u32)]
pub struct Resize<'info> {
    pub owner: Signer<'info>,
    #[account(
        mut,
        has_one = owner,
        realloc = Registry::space(new_capacity),
        realloc::payer = funder,
        realloc::zero = false
    )]
    pub registry: Account<'info, Registry>,
    /// Pays when the registry grows (and must sign then) and receives the refund when it shrinks.
    #[account(mut)]
    pub funder: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct Registry {
    pub owner: Pubkey,
    pub funder: Pubkey,
    pub entries: Vec<Pubkey>,
}

impl Registry {
    /// The account size for `capacity` entries.
    pub fn space(capacity: u32) -> usize {
        HEADER + 32 * capacity as usize
    }

    /// How many entries fit in an account of `data_len` bytes.
    pub fn capacity(data_len: usize) -> usize {
        data_len.saturating_sub(HEADER) / 32
    }
}

#[error_code]
pub enum RegistryError {
    #[msg("the registry is full")]
    Full,
    #[msg("the new capacity is below the number of stored entries")]
    BelowUsed,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::{InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const SOL: u64 = 1_000_000_000;

    fn registry_address(owner: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"registry", owner.as_ref()], &ID).0
    }

    fn rent(svm: &LiteSVM, capacity: u32) -> u64 {
        svm.minimum_balance_for_rent_exemption(Registry::space(capacity))
    }

    fn lamports(svm: &LiteSVM, address: &Pubkey) -> u64 {
        svm.get_account(address).map_or(0, |a| a.lamports)
    }

    fn data_len(svm: &LiteSVM, address: &Pubkey) -> usize {
        svm.get_account(address).map_or(0, |a| a.data.len())
    }

    fn entries(svm: &LiteSVM, address: &Pubkey) -> Vec<Pubkey> {
        let account = svm.get_account(address).expect("registry");
        Registry::try_deserialize(&mut account.data.as_slice())
            .expect("a Registry")
            .entries
    }

    /// A sponsor, a user and the user's registry (capacity 10) paid for by the sponsor. `payer` only
    /// pays transaction fees, so the balances of the other wallets change only through the program.
    struct World {
        svm: LiteSVM,
        payer: Keypair,
        sponsor: Keypair,
        owner: Keypair,
        registry: Pubkey,
    }

    fn world() -> World {
        let (mut svm, payer) = test_utils::setup!(ID);
        let sponsor = funded_keypair(&mut svm, 10 * SOL);
        let owner = funded_keypair(&mut svm, SOL);
        let registry = registry_address(&owner.pubkey());
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Create {
                funder: sponsor.pubkey(),
                owner: owner.pubkey(),
                registry,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Create { capacity: 10 }.data(),
        };
        send(&mut svm, &payer, &[ix], &[&sponsor]).expect("create");
        World {
            svm,
            payer,
            sponsor,
            owner,
            registry,
        }
    }

    impl World {
        fn add(&mut self, entry: Pubkey) -> TransactionResult {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::Add {
                    owner: self.owner.pubkey(),
                    registry: self.registry,
                }
                .to_account_metas(None),
                data: instruction::Add { entry }.data(),
            };
            send(&mut self.svm, &self.payer, &[ix], &[&self.owner])
        }

        /// The owner resizes, naming `funder` as the account that pays or is refunded. When `funder_signs`
        /// is true the funder signs the transaction too (needed when the registry grows).
        fn resize(
            &mut self,
            new_capacity: u32,
            funder: &Keypair,
            funder_signs: bool,
        ) -> TransactionResult {
            let mut ix = Instruction {
                program_id: ID,
                accounts: accounts::Resize {
                    owner: self.owner.pubkey(),
                    registry: self.registry,
                    funder: funder.pubkey(),
                    system_program: SYSTEM,
                }
                .to_account_metas(None),
                data: instruction::Resize { new_capacity }.data(),
            };
            if funder_signs {
                for meta in ix
                    .accounts
                    .iter_mut()
                    .filter(|m| m.pubkey == funder.pubkey())
                {
                    meta.is_signer = true;
                }
                send(&mut self.svm, &self.payer, &[ix], &[&self.owner, funder])
            } else {
                send(&mut self.svm, &self.payer, &[ix], &[&self.owner])
            }
        }

        /// The attack: the owner shrinks the registry and names its own wallet as the funder.
        #[track_caller]
        fn assert_owner_cannot_take_the_refund(&mut self) {
            let owner = self.owner.insecure_clone();
            let before = (
                lamports(&self.svm, &self.owner.pubkey()),
                lamports(&self.svm, &self.sponsor.pubkey()),
                lamports(&self.svm, &self.registry),
                data_len(&self.svm, &self.registry),
            );
            let result = self.resize(1, &owner, false);
            assert_eq!(
                custom_error(&result),
                Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32),
                "{result:?}"
            );
            let after = (
                lamports(&self.svm, &self.owner.pubkey()),
                lamports(&self.svm, &self.sponsor.pubkey()),
                lamports(&self.svm, &self.registry),
                data_len(&self.svm, &self.registry),
            );
            assert_eq!(before, after, "a refused call changes nothing");
        }
    }

    #[test]
    fn shrinking_refunds_the_sponsor_exactly() {
        let mut w = world();
        let sponsor = w.sponsor.insecure_clone();
        let freed = rent(&w.svm, 10) - rent(&w.svm, 2);
        let owner_before = lamports(&w.svm, &w.owner.pubkey());
        let sponsor_before = lamports(&w.svm, &sponsor.pubkey());
        w.resize(2, &sponsor, false).expect("shrink to 2");
        assert_eq!(lamports(&w.svm, &sponsor.pubkey()), sponsor_before + freed);
        assert_eq!(lamports(&w.svm, &w.owner.pubkey()), owner_before);
        assert_eq!(data_len(&w.svm, &w.registry), Registry::space(2));
        assert_eq!(lamports(&w.svm, &w.registry), rent(&w.svm, 2));
        w.assert_owner_cannot_take_the_refund();
    }

    #[test]
    fn growing_is_paid_by_the_signing_sponsor() {
        let mut w = world();
        let sponsor = w.sponsor.insecure_clone();
        w.resize(2, &sponsor, false).expect("shrink to 2");
        let cost = rent(&w.svm, 8) - rent(&w.svm, 2);
        let sponsor_before = lamports(&w.svm, &sponsor.pubkey());
        let owner_before = lamports(&w.svm, &w.owner.pubkey());
        w.resize(8, &sponsor, true).expect("grow to 8");
        assert_eq!(lamports(&w.svm, &sponsor.pubkey()), sponsor_before - cost);
        assert_eq!(lamports(&w.svm, &w.owner.pubkey()), owner_before);
        assert_eq!(data_len(&w.svm, &w.registry), Registry::space(8));
        w.assert_owner_cannot_take_the_refund();
    }

    #[test]
    fn the_owner_cannot_pocket_the_sponsors_rent() {
        let mut w = world();
        let sponsor_before = lamports(&w.svm, &w.sponsor.pubkey());
        let owner = w.owner.insecure_clone();
        let result = w.resize(0, &owner, false);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32),
            "{result:?}"
        );
        assert_eq!(lamports(&w.svm, &w.sponsor.pubkey()), sponsor_before);
        assert_eq!(data_len(&w.svm, &w.registry), Registry::space(10));
        assert_eq!(lamports(&w.svm, &w.registry), rent(&w.svm, 10));
    }

    #[test]
    fn entries_survive_a_resize_and_the_floor_is_the_used_count() {
        let mut w = world();
        let sponsor = w.sponsor.insecure_clone();
        let (a, b) = (Pubkey::new_unique(), Pubkey::new_unique());
        w.add(a).expect("first entry");
        w.add(b).expect("second entry");
        let result = w.resize(1, &sponsor, false);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(RegistryError::BelowUsed))
        );
        w.resize(2, &sponsor, false)
            .expect("exactly the used count");
        assert_eq!(entries(&w.svm, &w.registry), vec![a, b]);
        let result = w.add(Pubkey::new_unique());
        assert_eq!(custom_error(&result), Some(u32::from(RegistryError::Full)));
        w.assert_owner_cannot_take_the_refund();
    }

    #[test]
    fn only_the_owner_may_resize() {
        let mut w = world();
        let sponsor = w.sponsor.insecure_clone();
        let stranger = funded_keypair(&mut w.svm, SOL);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Resize {
                owner: stranger.pubkey(),
                registry: w.registry,
                funder: sponsor.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Resize { new_capacity: 1 }.data(),
        };
        let result = send(&mut w.svm, &w.payer, &[ix], &[&stranger]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(data_len(&w.svm, &w.registry), Registry::space(10));
        w.assert_owner_cannot_take_the_refund();
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** When an account shrinks, `realloc` credits the freed lamports to `realloc::payer` and
debits the account. That is plain lamport arithmetic on accounts the program may write, so it needs
no signature from the payer: the generated code only checks that the payer is not the account
itself. The starter named the refund recipient with `realloc::payer = funder` but never tied
`funder` to anything, and the owner (who signs, and passes the `has_one = owner` check) is free to
pass its own wallet as `funder`. Everything the sponsor paid above the rent of the new size then moves
to the owner in one call (`rent(space(10)) - rent(space(0))` lamports when a registry of capacity 10
shrinks to capacity 0), and without the sponsor's signature nothing stops it.

The fix is `has_one = funder` on the registry: the refund can only go to the account that paid.
Growth is unchanged, because on growth the payer must sign for the system transfer anyway, so a
caller cannot spend somebody else's lamports there.

**Rust concepts:** `realloc`, `realloc::payer`, `realloc::zero`, `has_one`, `SystemAccount`,
`#[instruction(...)]` arguments in constraints, `Vec<Pubkey>` in an `#[account]`.

```rust
use anchor_lang::prelude::*;

declare_id!("ABiV8ERroBwixcmYjTKHMThvrfZrmSgKKGJfvfYo8KRb");

/// Bytes before the entries: discriminator, owner, funder and the length prefix of the `Vec`.
pub const HEADER: usize = 8 + 32 + 32 + 4;

#[program]
pub mod p1323_realloc_lamport_drain {
    use super::*;

    pub fn create(ctx: Context<Create>, capacity: u32) -> Result<()> {
        let _ = capacity;
        ctx.accounts.registry.set_inner(Registry {
            owner: ctx.accounts.owner.key(),
            funder: ctx.accounts.funder.key(),
            entries: Vec::new(),
        });
        Ok(())
    }

    pub fn add(ctx: Context<Add>, entry: Pubkey) -> Result<()> {
        let registry = &mut ctx.accounts.registry;
        let capacity = Registry::capacity(registry.to_account_info().data_len());
        require!(registry.entries.len() < capacity, RegistryError::Full);
        registry.entries.push(entry);
        Ok(())
    }

    pub fn resize(ctx: Context<Resize>, new_capacity: u32) -> Result<()> {
        require!(
            new_capacity as usize >= ctx.accounts.registry.entries.len(),
            RegistryError::BelowUsed
        );
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(capacity: u32)]
pub struct Create<'info> {
    #[account(mut)]
    pub funder: Signer<'info>,
    /// CHECK: only its address is stored: the user the registry belongs to.
    pub owner: UncheckedAccount<'info>,
    #[account(
        init,
        payer = funder,
        space = Registry::space(capacity),
        seeds = [b"registry", owner.key().as_ref()],
        bump
    )]
    pub registry: Account<'info, Registry>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Add<'info> {
    pub owner: Signer<'info>,
    #[account(mut, has_one = owner)]
    pub registry: Account<'info, Registry>,
}

#[derive(Accounts)]
#[instruction(new_capacity: u32)]
pub struct Resize<'info> {
    pub owner: Signer<'info>,
    #[account(
        mut,
        has_one = owner,
        has_one = funder,
        realloc = Registry::space(new_capacity),
        realloc::payer = funder,
        realloc::zero = false
    )]
    pub registry: Account<'info, Registry>,
    /// Pays when the registry grows (and must sign then) and receives the refund when it shrinks.
    #[account(mut)]
    pub funder: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct Registry {
    pub owner: Pubkey,
    pub funder: Pubkey,
    pub entries: Vec<Pubkey>,
}

impl Registry {
    /// The account size for `capacity` entries.
    pub fn space(capacity: u32) -> usize {
        HEADER + 32 * capacity as usize
    }

    /// How many entries fit in an account of `data_len` bytes.
    pub fn capacity(data_len: usize) -> usize {
        data_len.saturating_sub(HEADER) / 32
    }
}

#[error_code]
pub enum RegistryError {
    #[msg("the registry is full")]
    Full,
    #[msg("the new capacity is below the number of stored entries")]
    BelowUsed,
}
```

Full tested solution: [`anchor/solutions/p1323_realloc_lamport_drain/src/lib.rs`](../anchor/solutions/p1323_realloc_lamport_drain/src/lib.rs)

</details>
