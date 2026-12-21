# Problem 1335: Property Fuzzing an Anchor Share Vault

- **Difficulty:** Hard
- **Topics:** Anchor, property-based testing, fuzzing, seeded PRNG, invariants, share accounting, rounding direction, test-case shrinking, LiteSVM
- **Source:** Original. Read [EIP-4626: Tokenized Vault Standard](https://eips.ethereum.org/EIPS/eip-4626)
  (security considerations on rounding), [`Account`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/accounts/account/struct.Account.html)
  and [`LiteSVM`](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html).

## Real-world context

**From job descriptions:** Jito Labs' Senior Security Engineer role asks for "Experience with fuzzing, formal verification, or property-based testing of financial logic" ([Jito Labs: Senior Security Engineer, Product](https://jobs.ashbyhq.com/jito-labs/4422a816-97a3-444c-96ef-b37a6c5e59df)).

A fuzzing campaign on a program has three parts: a generator of random but reproducible inputs, properties that
must hold after every step, and a shrinker that cuts a failing input down to a report a human can read. This
problem builds all three for a share vault, the building block of staking pools, LST programs and lending markets.

## Problem

The program below is a pooled vault. `deposit(amount)` moves lamports into the vault and mints shares,
`donate(amount)` adds lamports without minting shares (staking rewards, fees or a plain donation), and
`withdraw(shares)` burns shares and pays out lamports. The vault keeps `total_assets` (the lamports it owns above
its rent minimum) and `total_shares`; each user has a `Position { owner, shares }`.

- `deposit`: `shares = amount` when `total_shares == 0`, otherwise `amount * total_shares / total_assets`, rounded **down**.
  A deposit that would mint zero shares is rejected with `ZeroShares` (6001).
- `withdraw(shares)` (**buggy, given**): pays `assets = ceil(shares * total_assets / total_shares)`, rounded **up**:
  in the user's favour. A user without enough shares is rejected with `InsufficientShares` (6000).
- `withdraw_fixed(shares)`: the same with `assets` rounded **down**. EIP-4626 asks vaults to favour the vault, not the
  user, in both directions.

Nobody has to know that the bug exists. You build the campaign that finds it. Write three pure functions
(no SVM in them) and the tests run them against the real compiled program:

1. `generate(seed, len) -> Vec<Op>`: a reproducible random sequence. Use the given `Rng::new(seed)` and
   `rng.below(n)` (a value in `0..n`) and nothing else, in this exact order for every step:

   ```text
   kind = rng.below(10)
   0..=3 -> Deposit  { user: rng.below(NUM_USERS), amount: 1 + rng.below(AMOUNT_MAX) }   (user first, then amount)
   4..=5 -> Donate   { amount: 1 + rng.below(DONATE_MAX) }
   6..=9 -> Withdraw { user: rng.below(NUM_USERS), shares: 1 + rng.below(SHARES_MAX) }   (user first, then shares)
   ```

2. `violated(before, after) -> Option<Violation>`: the properties, checked after each executed operation on two
   `Snapshot`s. In this order, the first that applies is reported:
   - `AssetsMismatch`: `after.total_assets != after.vault_lamports` (the books differ from the real lamports);
   - `SharesMismatch`: `after.total_shares` is not the sum of `after.user_shares`;
   - `PriceDropped`: the share price `total_assets / total_shares` went down, when there are shares before and after.
     Compare with cross-multiplication in `u128`, never with division:
     `after.total_assets * before.total_shares < before.total_assets * after.total_shares`.

   With correct rounding none of them can happen: a deposit, a withdrawal or a donation never lowers the price.
3. `shrink(ops, fails) -> Vec<Op>`: `fails(candidate)` tells whether a sequence still triggers the bug (`ops` itself
   does). Return a **1-minimal** sequence: one from which no single operation can be removed without losing the
   failure. The scan is exact: `i = 0`; while `i < ops.len()`, if the sequence without `ops[i]` still fails, remove
   it and do not advance `i`, otherwise `i += 1`; after a full scan, if anything was removed, scan again; stop
   when a full scan removes nothing.

Operations that the program rejects with its own errors (`InsufficientShares`, `ZeroShares`) change nothing and
are not checked. The given harness (in the tests) runs a sequence on a fresh vault, takes a snapshot before and
after each operation, and returns the first violation; `fuzz` tries seeds in order, shrinks the first failing
sequence with your `shrink` and returns it.

## Examples

```text
generate(7, 6) = [Withdraw{user:0,shares:7}, Deposit{user:1,amount:6}, Withdraw{user:0,shares:6},
                  Donate{amount:34}, Withdraw{user:0,shares:5}, Deposit{user:0,amount:28}]

the minimal bug (3 operations): Deposit{user:0,amount:10}, Donate{amount:3}, Withdraw{user:0,shares:1}
  after the donation: total_assets = 13, total_shares = 10 (price 1.3)
  buggy withdraw of 1 share: ceil(1 * 13 / 10) = 2 lamports -> total_assets = 11, total_shares = 9
  11 * 10 = 110 < 13 * 9 = 117  -> PriceDropped: the other holders lost value, the withdrawer gained 0.7 lamports
  withdraw_fixed pays floor(1.3) = 1 lamport -> 12 * 10 = 120 >= 117, no violation

shrink(ops = [dep, don, dep, wd, don, wd, dep], fails = "has a Donate followed later by a Withdraw")
  -> [don, wd]
```

## Constraints

- `generate` is deterministic: the same `(seed, len)` always gives the same sequence, and it consumes the
  generator exactly as listed (the tests pin the output for fixed seeds).
- `violated` has no false positives: a deposit, a donation or a rounded-down withdrawal never triggers it.
- `shrink` only calls `fails` on sub-sequences of `ops` (in their original order).
- Do not change the program, `Rng`, the types or the harness.

## Hints

1. `rng.below(10)` first, then match on the result; the operation fields are drawn in the order they appear
   in the statement. `as u8` turns the user index into the field type.
2. `Snapshot` derives `Copy`: `after.user_shares.iter().sum::<u64>()` is the shares total. Widen to
   `u128::from(..)` before multiplying two `u64` values.
3. To drop the element at `i`: `let mut candidate = ops.clone(); candidate.remove(i);`.

## Starter code

Write your code in [`anchor/practice/p1335_property_fuzz_anchor_vault/src/lib.rs`](../anchor/practice/p1335_property_fuzz_anchor_vault/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1335_property_fuzz_anchor_vault/Cargo.toml
cargo test -p p1335_property_fuzz_anchor_vault_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

declare_id!("Bb4vLecvggEUNQuNLyt4vcePEyKfMUiHuSTfqBoGuYfS");

/// Number of users in a campaign.
pub const NUM_USERS: usize = 3;
pub const AMOUNT_MAX: u64 = 50;
pub const DONATE_MAX: u64 = 50;
pub const SHARES_MAX: u64 = 20;

#[program]
pub mod p1335_property_fuzz_anchor_vault {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.vault.set_inner(Vault {
            total_assets: 0,
            total_shares: 0,
        });
        Ok(())
    }

    pub fn open_position(ctx: Context<OpenPosition>) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            owner: ctx.accounts.owner.key(),
            shares: 0,
        });
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let shares = if vault.total_shares == 0 {
            amount
        } else {
            let minted = (u128::from(amount) * u128::from(vault.total_shares))
                .checked_div(u128::from(vault.total_assets))
                .ok_or(VaultError::EmptyVault)?;
            u64::try_from(minted).map_err(|_| VaultError::Overflow)?
        };
        require!(shares > 0, VaultError::ZeroShares);
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                Transfer {
                    from: ctx.accounts.owner.to_account_info(),
                    to: vault.to_account_info(),
                },
            ),
            amount,
        )?;
        vault.total_assets = vault
            .total_assets
            .checked_add(amount)
            .ok_or(VaultError::Overflow)?;
        vault.total_shares = vault
            .total_shares
            .checked_add(shares)
            .ok_or(VaultError::Overflow)?;
        let position = &mut ctx.accounts.position;
        position.shares = position
            .shares
            .checked_add(shares)
            .ok_or(VaultError::Overflow)?;
        Ok(())
    }

    /// Adds lamports to the vault without minting shares.
    pub fn donate(ctx: Context<Donate>, amount: u64) -> Result<()> {
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                Transfer {
                    from: ctx.accounts.donor.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                },
            ),
            amount,
        )?;
        let vault = &mut ctx.accounts.vault;
        vault.total_assets = vault
            .total_assets
            .checked_add(amount)
            .ok_or(VaultError::Overflow)?;
        Ok(())
    }

    /// Buggy: the payout is rounded up, in the user's favour.
    pub fn withdraw(ctx: Context<Withdraw>, shares: u64) -> Result<()> {
        let (product, total_shares) = claim(ctx.accounts, shares)?;
        let assets = product.div_ceil(total_shares);
        pay_out(ctx.accounts, shares, assets)
    }

    /// Correct: the payout is rounded down.
    pub fn withdraw_fixed(ctx: Context<Withdraw>, shares: u64) -> Result<()> {
        let (product, total_shares) = claim(ctx.accounts, shares)?;
        let assets = product / total_shares;
        pay_out(ctx.accounts, shares, assets)
    }
}

/// Checks that the position holds `shares`; returns `shares * total_assets` and `total_shares`.
fn claim(accounts: &Withdraw, shares: u64) -> Result<(u128, u128)> {
    require!(
        accounts.position.shares >= shares,
        VaultError::InsufficientShares
    );
    let product = u128::from(shares) * u128::from(accounts.vault.total_assets);
    // `shares <= position.shares <= total_shares`; a zero request would divide nothing by a zero supply.
    let total_shares = u128::from(accounts.vault.total_shares).max(1);
    Ok((product, total_shares))
}

fn pay_out(accounts: &mut Withdraw, shares: u64, assets: u128) -> Result<()> {
    let assets = u64::try_from(assets).map_err(|_| VaultError::Overflow)?;
    accounts.position.shares -= shares;
    accounts.vault.total_shares -= shares;
    accounts.vault.total_assets -= assets;
    **accounts.vault.to_account_info().try_borrow_mut_lamports()? -= assets;
    **accounts.owner.to_account_info().try_borrow_mut_lamports()? += assets;
    Ok(())
}

/// The address of the vault.
pub fn vault_address() -> Pubkey {
    Pubkey::find_program_address(&[b"vault"], &crate::ID).0
}

/// The address of the position of `owner`.
pub fn position_address(owner: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"position", owner.as_ref()], &crate::ID).0
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = payer, space = 8 + Vault::INIT_SPACE, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Position::INIT_SPACE,
        seeds = [b"position", owner.key().as_ref()],
        bump
    )]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut, has_one = owner)]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Donate<'info> {
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub donor: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut, has_one = owner)]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Vault {
    /// Lamports the vault owns above its rent minimum.
    pub total_assets: u64,
    pub total_shares: u64,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub owner: Pubkey,
    pub shares: u64,
}

#[error_code]
pub enum VaultError {
    #[msg("the position holds fewer shares than requested")]
    InsufficientShares,
    #[msg("the deposit would mint zero shares")]
    ZeroShares,
    #[msg("shares exist but the vault holds no assets")]
    EmptyVault,
    #[msg("arithmetic overflow")]
    Overflow,
}

/// A small reproducible generator (SplitMix64).
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A value in `0..n` (`n > 0`).
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}

/// One step of a campaign.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    Deposit { user: u8, amount: u64 },
    Donate { amount: u64 },
    Withdraw { user: u8, shares: u64 },
}

/// The state that the properties look at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub total_assets: u64,
    pub total_shares: u64,
    /// Lamports of the vault account above its rent minimum.
    pub vault_lamports: u64,
    pub user_shares: [u64; NUM_USERS],
}

/// A broken property.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Violation {
    AssetsMismatch,
    SharesMismatch,
    PriceDropped,
}

/// A reproducible random sequence of `len` operations (see the statement for the exact recipe).
pub fn generate(seed: u64, len: usize) -> Vec<Op> {
    todo!("Write your solution here")
}

/// The first broken property after one executed operation, if any.
pub fn violated(before: &Snapshot, after: &Snapshot) -> Option<Violation> {
    todo!("Write your solution here")
}

/// A 1-minimal sub-sequence of `ops` that still fails (see the statement for the exact scan).
pub fn shrink(ops: Vec<Op>, fails: &mut dyn FnMut(&[Op]) -> bool) -> Vec<Op> {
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
    use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
    use std::ops::Range;
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const SOL: u64 = 1_000_000_000;
    /// Seeds tried by a campaign, and the length of each sequence.
    const SEEDS: Range<u64> = 0..40;
    const LEN: usize = 10;

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum Target {
        Buggy,
        Fixed,
    }

    /// A vault on a fresh chain: initialized, three users with an open position, one donor.
    struct Chain {
        svm: LiteSVM,
        users: Vec<Keypair>,
        donor: Keypair,
    }

    fn keypair(tag: u8) -> Keypair {
        Keypair::new_from_array([tag; 32])
    }

    /// Built once per test, then cloned for every sequence: a fresh vault is a `LiteSVM::clone`.
    fn template() -> LiteSVM {
        let (mut svm, payer) = test_utils::setup!(ID);
        let init = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                vault: vault_address(),
                payer: payer.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize {}.data(),
        };
        send(&mut svm, &payer, &[init], &[]).expect("initialize");
        for tag in 1..=NUM_USERS as u8 {
            let user = keypair(tag);
            svm.airdrop(&user.pubkey(), 10 * SOL).expect("airdrop");
            let open = Instruction {
                program_id: ID,
                accounts: accounts::OpenPosition {
                    position: position_address(&user.pubkey()),
                    owner: user.pubkey(),
                    system_program: SYSTEM,
                }
                .to_account_metas(None),
                data: instruction::OpenPosition {}.data(),
            };
            send(&mut svm, &user, &[open], &[]).expect("open_position");
        }
        svm.airdrop(&keypair(100).pubkey(), 10 * SOL)
            .expect("airdrop");
        svm
    }

    fn chain(template: &LiteSVM) -> Chain {
        Chain {
            svm: template.clone(),
            users: (1..=NUM_USERS as u8).map(keypair).collect(),
            donor: keypair(100),
        }
    }

    fn send_op(chain: &mut Chain, target: Target, op: &Op) -> TransactionResult {
        match op {
            Op::Deposit { user, amount } => {
                let user = &chain.users[usize::from(*user)];
                let ix = Instruction {
                    program_id: ID,
                    accounts: accounts::Deposit {
                        vault: vault_address(),
                        position: position_address(&user.pubkey()),
                        owner: user.pubkey(),
                        system_program: SYSTEM,
                    }
                    .to_account_metas(None),
                    data: instruction::Deposit { amount: *amount }.data(),
                };
                send(&mut chain.svm, user, &[ix], &[])
            }
            Op::Donate { amount } => {
                let ix = Instruction {
                    program_id: ID,
                    accounts: accounts::Donate {
                        vault: vault_address(),
                        donor: chain.donor.pubkey(),
                        system_program: SYSTEM,
                    }
                    .to_account_metas(None),
                    data: instruction::Donate { amount: *amount }.data(),
                };
                send(&mut chain.svm, &chain.donor, &[ix], &[])
            }
            Op::Withdraw { user, shares } => {
                let user = &chain.users[usize::from(*user)];
                let data = match target {
                    Target::Buggy => instruction::Withdraw { shares: *shares }.data(),
                    Target::Fixed => instruction::WithdrawFixed { shares: *shares }.data(),
                };
                let ix = Instruction {
                    program_id: ID,
                    accounts: accounts::Withdraw {
                        vault: vault_address(),
                        position: position_address(&user.pubkey()),
                        owner: user.pubkey(),
                    }
                    .to_account_metas(None),
                    data,
                };
                send(&mut chain.svm, user, &[ix], &[])
            }
        }
    }

    fn snapshot(chain: &Chain) -> Snapshot {
        let account = chain.svm.get_account(&vault_address()).expect("vault");
        let vault = Vault::try_deserialize(&mut account.data.as_slice()).expect("a Vault");
        let rent = chain
            .svm
            .minimum_balance_for_rent_exemption(account.data.len());
        let mut user_shares = [0; NUM_USERS];
        for (slot, user) in user_shares.iter_mut().zip(&chain.users) {
            let account = chain
                .svm
                .get_account(&position_address(&user.pubkey()))
                .expect("position");
            *slot = Position::try_deserialize(&mut account.data.as_slice())
                .expect("a Position")
                .shares;
        }
        Snapshot {
            total_assets: vault.total_assets,
            total_shares: vault.total_shares,
            vault_lamports: account.lamports - rent,
            user_shares,
        }
    }

    /// Runs `ops` on a fresh vault; the index and kind of the first violation, if any.
    fn run(template: &LiteSVM, target: Target, ops: &[Op]) -> Option<(usize, Violation)> {
        let mut chain = chain(template);
        for (i, op) in ops.iter().enumerate() {
            let before = snapshot(&chain);
            let result = send_op(&mut chain, target, op);
            if result.is_err() {
                let code = custom_error(&result);
                assert!(
                    code == Some(u32::from(VaultError::InsufficientShares))
                        || code == Some(u32::from(VaultError::ZeroShares))
                        || code == Some(u32::from(VaultError::EmptyVault)),
                    "operation {i} ({op:?}) failed unexpectedly: {:?}",
                    instruction_error(&result)
                );
                continue;
            }
            if let Some(violation) = violated(&before, &snapshot(&chain)) {
                return Some((i, violation));
            }
        }
        None
    }

    #[derive(Debug)]
    struct Finding {
        seed: u64,
        ops: Vec<Op>,
        violation: Violation,
    }

    /// Tries `seeds` in order; shrinks the first failing sequence.
    fn fuzz(template: &LiteSVM, target: Target, seeds: Range<u64>, len: usize) -> Option<Finding> {
        for seed in seeds {
            let ops = generate(seed, len);
            if let Some((at, _)) = run(template, target, &ops) {
                let failing = ops[..=at].to_vec();
                let minimal = shrink(failing, &mut |candidate| {
                    run(template, target, candidate).is_some()
                });
                let (_, violation) =
                    run(template, target, &minimal).expect("the shrunk sequence must still fail");
                return Some(Finding {
                    seed,
                    ops: minimal,
                    violation,
                });
            }
        }
        None
    }

    fn deposit(user: u8, amount: u64) -> Op {
        Op::Deposit { user, amount }
    }

    fn donate(amount: u64) -> Op {
        Op::Donate { amount }
    }

    fn withdraw(user: u8, shares: u64) -> Op {
        Op::Withdraw { user, shares }
    }

    fn snap(assets: u64, shares: u64, lamports: u64, users: [u64; NUM_USERS]) -> Snapshot {
        Snapshot {
            total_assets: assets,
            total_shares: shares,
            vault_lamports: lamports,
            user_shares: users,
        }
    }

    #[test]
    fn generate_is_reproducible_and_follows_the_recipe() {
        assert_eq!(
            generate(7, 6),
            vec![
                withdraw(0, 7),
                deposit(1, 6),
                withdraw(0, 6),
                donate(34),
                withdraw(0, 5),
                deposit(0, 28),
            ]
        );
        assert_eq!(
            generate(0, 4),
            vec![donate(1), withdraw(1, 8), deposit(2, 41), withdraw(2, 2)]
        );
        assert_eq!(generate(8, 10), generate(8, 10));
        assert_ne!(generate(8, 10), generate(9, 10));
        assert_eq!(
            &generate(8, 10)[..4],
            &generate(8, 4)[..],
            "a prefix of a longer run"
        );
        assert!(generate(8, 0).is_empty());
    }

    #[test]
    fn generate_stays_in_range_and_mixes_all_three_operations() {
        let ops = generate(12345, 2_000);
        let (mut deposits, mut donations, mut withdrawals) = (0, 0, 0);
        for op in &ops {
            match op {
                Op::Deposit { user, amount } => {
                    deposits += 1;
                    assert!(usize::from(*user) < NUM_USERS && (1..=AMOUNT_MAX).contains(amount));
                }
                Op::Donate { amount } => {
                    donations += 1;
                    assert!((1..=DONATE_MAX).contains(amount));
                }
                Op::Withdraw { user, shares } => {
                    withdrawals += 1;
                    assert!(usize::from(*user) < NUM_USERS && (1..=SHARES_MAX).contains(shares));
                }
            }
        }
        // 40% / 20% / 40% of 2,000 with generous margins.
        assert!((600..=1_000).contains(&deposits), "deposits: {deposits}");
        assert!((250..=550).contains(&donations), "donations: {donations}");
        assert!(
            (600..=1_000).contains(&withdrawals),
            "withdrawals: {withdrawals}"
        );
    }

    #[test]
    fn violated_accepts_every_legal_transition() {
        // Price 1.3: (13, 10).
        let before = snap(13, 10, 13, [5, 5, 0]);
        // deposit of 7: floor(7 * 10 / 13) = 5 shares
        assert_eq!(violated(&before, &snap(20, 15, 20, [10, 5, 0])), None);
        // withdraw of 3 shares, rounded down: floor(3.9) = 3
        assert_eq!(violated(&before, &snap(10, 7, 10, [2, 5, 0])), None);
        // donation
        assert_eq!(violated(&before, &snap(20, 10, 20, [5, 5, 0])), None);
        // the price stays equal: withdraw 5 shares at price 2.0
        assert_eq!(
            violated(&snap(20, 10, 20, [5, 5, 0]), &snap(10, 5, 10, [0, 5, 0])),
            None
        );
        // first deposit, with and without an earlier donation; a full exit
        assert_eq!(
            violated(&snap(0, 0, 0, [0; 3]), &snap(5, 5, 5, [5, 0, 0])),
            None
        );
        assert_eq!(
            violated(&snap(4, 0, 4, [0; 3]), &snap(9, 5, 9, [5, 0, 0])),
            None
        );
        assert_eq!(violated(&before, &snap(0, 0, 0, [0, 0, 0])), None);
    }

    #[test]
    fn violated_reports_each_broken_property_in_order() {
        let before = snap(13, 10, 13, [5, 5, 0]);
        // the book says 10 but the vault holds 11 lamports
        assert_eq!(
            violated(&before, &snap(10, 7, 11, [2, 5, 0])),
            Some(Violation::AssetsMismatch)
        );
        // 9 shares in total, 4 + 4 + 0 held
        assert_eq!(
            violated(&before, &snap(13, 9, 13, [4, 4, 0])),
            Some(Violation::SharesMismatch)
        );
        // the minimal bug of the statement: 13/10 -> 11/9
        assert_eq!(
            violated(&before, &snap(11, 9, 11, [4, 5, 0])),
            Some(Violation::PriceDropped)
        );
        // priority: assets, then shares, then price
        assert_eq!(
            violated(&before, &snap(11, 9, 12, [4, 4, 0])),
            Some(Violation::AssetsMismatch)
        );
        assert_eq!(
            violated(&before, &snap(11, 9, 11, [4, 4, 0])),
            Some(Violation::SharesMismatch)
        );
        // the product comparison does not overflow
        let big = snap(u64::MAX, u64::MAX, u64::MAX, [u64::MAX, 0, 0]);
        assert_eq!(violated(&big, &big), None);
        let worse = snap(u64::MAX - 1, u64::MAX, u64::MAX - 1, [u64::MAX, 0, 0]);
        assert_eq!(violated(&big, &worse), Some(Violation::PriceDropped));
    }

    #[test]
    fn shrink_returns_a_one_minimal_failing_sequence() {
        let fails_with_donate_then_withdraw = |ops: &[Op]| {
            ops.iter()
                .position(|op| matches!(op, Op::Donate { .. }))
                .is_some_and(|d| ops[d..].iter().any(|op| matches!(op, Op::Withdraw { .. })))
        };
        let ops = vec![
            deposit(0, 1),
            donate(2),
            deposit(1, 3),
            withdraw(0, 4),
            donate(5),
            withdraw(1, 6),
            deposit(2, 7),
        ];
        let mut calls = Vec::new();
        let minimal = shrink(ops.clone(), &mut |candidate: &[Op]| {
            calls.push(candidate.len());
            fails_with_donate_then_withdraw(candidate)
        });
        assert_eq!(minimal, vec![donate(5), withdraw(1, 6)]);
        assert!(
            calls.iter().all(|len| *len < ops.len()),
            "only strict sub-sequences are tried"
        );

        // Nothing can be removed from a sequence that fails only as a whole.
        let whole = vec![donate(1), withdraw(0, 1)];
        let kept = shrink(whole.clone(), &mut |candidate: &[Op]| {
            candidate == whole.as_slice()
        });
        assert_eq!(kept, whole);
        assert!(shrink(Vec::new(), &mut |_: &[Op]| true).is_empty());
    }

    #[test]
    fn the_hand_made_minimal_sequence_breaks_only_the_buggy_withdraw() {
        let template = template();
        let ops = [deposit(0, 10), donate(3), withdraw(0, 1)];
        assert_eq!(
            run(&template, Target::Buggy, &ops),
            Some((2, Violation::PriceDropped))
        );
        assert_eq!(run(&template, Target::Fixed, &ops), None);
    }

    #[test]
    fn the_campaign_finds_the_rounding_bug_and_shrinks_it() {
        let template = template();
        let finding = fuzz(&template, Target::Buggy, SEEDS, LEN).expect("the bug is found");
        assert_eq!(finding.violation, Violation::PriceDropped, "{finding:?}");
        assert!(finding.ops.len() <= 4, "shrunk to {:?}", finding.ops);
        assert!(finding.ops.iter().any(|op| matches!(op, Op::Donate { .. })));
        assert!(matches!(finding.ops.last(), Some(Op::Withdraw { .. })));
        // The shrunk sequence is a reproducible report, and 1-minimal.
        assert!(run(&template, Target::Buggy, &finding.ops).is_some());
        for i in 0..finding.ops.len() {
            let mut without = finding.ops.clone();
            without.remove(i);
            assert!(
                run(&template, Target::Buggy, &without).is_none(),
                "operation {i} of {:?} is not needed",
                finding.ops
            );
        }
        // Reproducible: the same campaign finds the same seed and report.
        let again = fuzz(&template, Target::Buggy, SEEDS, LEN).expect("again");
        assert_eq!((again.seed, again.ops), (finding.seed, finding.ops));
    }

    #[test]
    fn the_campaign_finds_nothing_when_the_withdrawal_rounds_down() {
        let template = template();
        assert!(fuzz(&template, Target::Fixed, SEEDS, LEN).is_none());
        // A longer sequence on a few more seeds still holds every property.
        assert!(fuzz(&template, Target::Fixed, 100..110, 40).is_none());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** A property is a statement that must hold after every operation; here the share price must never fall,
because deposits round shares down and withdrawals round assets down (the vault keeps the dust). The program
rounds the withdrawal up, so each withdrawal at a non-integer price (which donations create) pays the user a
fraction of a lamport that belongs to everybody else. The campaign finds it within a few seeds because the
operation mix contains all three kinds, and shrinking turns a ten-step random failure into the three-step story
(deposit, donate, withdraw) that goes into the audit report. Checking the price by cross-multiplication
avoids a division that would itself round.

The bookkeeping invariants (`AssetsMismatch`, `SharesMismatch`) do not fire for this bug, which is the point: a
campaign needs several properties, and the one that catches a rounding bug is a **relation between two states**,
not a property of one.

**Rust concepts:** a seeded PRNG used through `&mut` methods, `Iterator::map`/`collect`, `u128` widening,
`Option` returns, `&mut dyn FnMut(&[Op]) -> bool` callbacks, `Vec::remove` and clone-then-test shrinking, Anchor
`AccountDeserialize` in the harness.

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

declare_id!("Bb4vLecvggEUNQuNLyt4vcePEyKfMUiHuSTfqBoGuYfS");

/// Number of users in a campaign.
pub const NUM_USERS: usize = 3;
pub const AMOUNT_MAX: u64 = 50;
pub const DONATE_MAX: u64 = 50;
pub const SHARES_MAX: u64 = 20;

#[program]
pub mod p1335_property_fuzz_anchor_vault {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.vault.set_inner(Vault {
            total_assets: 0,
            total_shares: 0,
        });
        Ok(())
    }

    pub fn open_position(ctx: Context<OpenPosition>) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            owner: ctx.accounts.owner.key(),
            shares: 0,
        });
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        let shares = if vault.total_shares == 0 {
            amount
        } else {
            let minted = (u128::from(amount) * u128::from(vault.total_shares))
                .checked_div(u128::from(vault.total_assets))
                .ok_or(VaultError::EmptyVault)?;
            u64::try_from(minted).map_err(|_| VaultError::Overflow)?
        };
        require!(shares > 0, VaultError::ZeroShares);
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                Transfer {
                    from: ctx.accounts.owner.to_account_info(),
                    to: vault.to_account_info(),
                },
            ),
            amount,
        )?;
        vault.total_assets = vault
            .total_assets
            .checked_add(amount)
            .ok_or(VaultError::Overflow)?;
        vault.total_shares = vault
            .total_shares
            .checked_add(shares)
            .ok_or(VaultError::Overflow)?;
        let position = &mut ctx.accounts.position;
        position.shares = position
            .shares
            .checked_add(shares)
            .ok_or(VaultError::Overflow)?;
        Ok(())
    }

    /// Adds lamports to the vault without minting shares.
    pub fn donate(ctx: Context<Donate>, amount: u64) -> Result<()> {
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                Transfer {
                    from: ctx.accounts.donor.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                },
            ),
            amount,
        )?;
        let vault = &mut ctx.accounts.vault;
        vault.total_assets = vault
            .total_assets
            .checked_add(amount)
            .ok_or(VaultError::Overflow)?;
        Ok(())
    }

    /// Buggy: the payout is rounded up, in the user's favour.
    pub fn withdraw(ctx: Context<Withdraw>, shares: u64) -> Result<()> {
        let (product, total_shares) = claim(ctx.accounts, shares)?;
        let assets = product.div_ceil(total_shares);
        pay_out(ctx.accounts, shares, assets)
    }

    /// Correct: the payout is rounded down.
    pub fn withdraw_fixed(ctx: Context<Withdraw>, shares: u64) -> Result<()> {
        let (product, total_shares) = claim(ctx.accounts, shares)?;
        let assets = product / total_shares;
        pay_out(ctx.accounts, shares, assets)
    }
}

/// Checks that the position holds `shares`; returns `shares * total_assets` and `total_shares`.
fn claim(accounts: &Withdraw, shares: u64) -> Result<(u128, u128)> {
    require!(
        accounts.position.shares >= shares,
        VaultError::InsufficientShares
    );
    let product = u128::from(shares) * u128::from(accounts.vault.total_assets);
    // `shares <= position.shares <= total_shares`; a zero request would divide nothing by a zero supply.
    let total_shares = u128::from(accounts.vault.total_shares).max(1);
    Ok((product, total_shares))
}

fn pay_out(accounts: &mut Withdraw, shares: u64, assets: u128) -> Result<()> {
    let assets = u64::try_from(assets).map_err(|_| VaultError::Overflow)?;
    accounts.position.shares -= shares;
    accounts.vault.total_shares -= shares;
    accounts.vault.total_assets -= assets;
    **accounts.vault.to_account_info().try_borrow_mut_lamports()? -= assets;
    **accounts.owner.to_account_info().try_borrow_mut_lamports()? += assets;
    Ok(())
}

/// The address of the vault.
pub fn vault_address() -> Pubkey {
    Pubkey::find_program_address(&[b"vault"], &crate::ID).0
}

/// The address of the position of `owner`.
pub fn position_address(owner: &Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"position", owner.as_ref()], &crate::ID).0
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = payer, space = 8 + Vault::INIT_SPACE, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Position::INIT_SPACE,
        seeds = [b"position", owner.key().as_ref()],
        bump
    )]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut, has_one = owner)]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Donate<'info> {
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub donor: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut, has_one = owner)]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Vault {
    /// Lamports the vault owns above its rent minimum.
    pub total_assets: u64,
    pub total_shares: u64,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub owner: Pubkey,
    pub shares: u64,
}

#[error_code]
pub enum VaultError {
    #[msg("the position holds fewer shares than requested")]
    InsufficientShares,
    #[msg("the deposit would mint zero shares")]
    ZeroShares,
    #[msg("shares exist but the vault holds no assets")]
    EmptyVault,
    #[msg("arithmetic overflow")]
    Overflow,
}

/// A small reproducible generator (SplitMix64).
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A value in `0..n` (`n > 0`).
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}

/// One step of a campaign.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    Deposit { user: u8, amount: u64 },
    Donate { amount: u64 },
    Withdraw { user: u8, shares: u64 },
}

/// The state that the properties look at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub total_assets: u64,
    pub total_shares: u64,
    /// Lamports of the vault account above its rent minimum.
    pub vault_lamports: u64,
    pub user_shares: [u64; NUM_USERS],
}

/// A broken property.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Violation {
    AssetsMismatch,
    SharesMismatch,
    PriceDropped,
}

/// A reproducible random sequence of `len` operations (see the statement for the exact recipe).
pub fn generate(seed: u64, len: usize) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    (0..len)
        .map(|_| match rng.below(10) {
            0..=3 => Op::Deposit {
                user: rng.below(NUM_USERS as u64) as u8,
                amount: 1 + rng.below(AMOUNT_MAX),
            },
            4..=5 => Op::Donate {
                amount: 1 + rng.below(DONATE_MAX),
            },
            _ => Op::Withdraw {
                user: rng.below(NUM_USERS as u64) as u8,
                shares: 1 + rng.below(SHARES_MAX),
            },
        })
        .collect()
}

/// The first broken property after one executed operation, if any.
pub fn violated(before: &Snapshot, after: &Snapshot) -> Option<Violation> {
    if after.total_assets != after.vault_lamports {
        return Some(Violation::AssetsMismatch);
    }
    if after.total_shares != after.user_shares.iter().sum::<u64>() {
        return Some(Violation::SharesMismatch);
    }
    if before.total_shares > 0
        && after.total_shares > 0
        && u128::from(after.total_assets) * u128::from(before.total_shares)
            < u128::from(before.total_assets) * u128::from(after.total_shares)
    {
        return Some(Violation::PriceDropped);
    }
    None
}

/// A 1-minimal sub-sequence of `ops` that still fails (see the statement for the exact scan).
pub fn shrink(ops: Vec<Op>, fails: &mut dyn FnMut(&[Op]) -> bool) -> Vec<Op> {
    let mut ops = ops;
    loop {
        let mut removed = false;
        let mut i = 0;
        while i < ops.len() {
            let mut candidate = ops.clone();
            candidate.remove(i);
            if fails(&candidate) {
                ops = candidate;
                removed = true;
            } else {
                i += 1;
            }
        }
        if !removed {
            return ops;
        }
    }
}
```

Full tested solution: [`anchor/solutions/p1335_property_fuzz_anchor_vault/src/lib.rs`](../anchor/solutions/p1335_property_fuzz_anchor_vault/src/lib.rs)

</details>
