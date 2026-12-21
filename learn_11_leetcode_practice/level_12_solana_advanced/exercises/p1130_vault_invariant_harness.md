# Problem 1130: Vault Invariant Harness

- **Difficulty:** Hard
- **Topics:** Anchor 1.x, LiteSVM, invariant testing, share vault (ERC-4626 style), exchange rate, rounding direction, donation (inflation) attack, seeded random operations, before/after snapshots
- **Source:** Original · [EIP-4626: Tokenized Vaults](https://eips.ethereum.org/EIPS/eip-4626) ·
  [OpenZeppelin: ERC-4626 and the inflation attack](https://docs.openzeppelin.com/contracts/5.x/erc4626)

## Real-world context

**From job descriptions:** M0's Solana posting asks engineers to "Prepare codebases for third-party audits, including writing comprehensive tests, invariants, and fuzz harnesses"
([Senior Solana Engineer: M0](https://venturecareers.galaxy.com/companies/m0/jobs/80052100-senior-solana-engineer)).

An invariant harness does not predict the next state, it states what must stay true after any
operation and lets a seeded generator hunt for the operation that breaks it. Share vaults (staking
pools, yield vaults, liquid-staking tokens) are the classic target: their exchange rate must never
go down for the people already inside.

## Problem

A vault holds lamports and issues shares. The assets of the vault are not tracked in a field: they
are the vault PDA's lamports above its rent-exempt minimum, so anybody can add assets by sending
lamports to it, which the tests call a **donation** (yield, or an attack). State:
`Vault { total_shares, bump }` (PDA, seeds `[b"vault"]`) and `Position { owner, shares, bump }` per
user (seeds `[b"position", owner]`). Given: `initialize`, `open` and every account struct. You write:

1. `deposit(assets)`:
   - `assets == 0`: `ZeroAmount`.
   - Let `A` be the vault's assets and `S` its `total_shares` before the call. The shares minted are
     `assets` when `S == 0`, otherwise `assets * S / A`, rounded down, computed in `u128`
     (a division by zero or a result that does not fit in `u64` is `Overflow`).
   - 0 shares: `ZeroShares` (a deposit that would mint nothing is refused instead of giving
     the money to the existing holders).
   - Otherwise move `assets` lamports from the owner to the vault with a System program transfer and
     add the shares to the position and to `total_shares`.
2. `redeem(shares)`:
   - `shares == 0`: `ZeroAmount`; more shares than the position holds: `InsufficientShares`.
   - The payout is `shares * A / S`, rounded down (`u128`). Subtract the shares from the position and
     from `total_shares`, then move the payout from the vault to the owner by editing lamports
     directly (`sub_lamports` / `add_lamports`: the vault is owned by this program).

Error numbers: `ZeroAmount` 6000, `ZeroShares` 6001, `InsufficientShares` 6002, `Overflow` 6003.

Rounding in both directions favours the vault, as [EIP-4626](https://eips.ethereum.org/EIPS/eip-4626)
recommends: minting rounds down, paying out rounds down.

**The invariants.** The harness records a snapshot (`A`, `S`, every position, every wallet) before and
after each random operation (`deposit`, `redeem`, or a donation, which is a plain System transfer to the
vault) and checks, with `A'`, `S'` being the values after:

1. *Conservation*: wallets plus the vault's lamports never change; `S == sum of the positions`.
2. *Monotone exchange rate*: when shares exist before and after, `A' / S' >= A / S`. It is compared by
   cross multiplication, `A' * S >= A * S'` in `u128`, because a division would round. A redeem that burns
   the last share ends at `S' == 0` and `A' == 0`.
3. *No free lunch*: a deposit mints at most its exact share (`minted * A <= assets * S`) and a redeem
   pays at most its exact value (`paid * S <= shares * A`).
4. *No empty operations*: an accepted deposit mints at least one share and an accepted redeem pays
   at least one lamport.
5. *Atomic failures*: a refused operation changes nothing, and it fails with the error the formulas
   predict.

One scripted test replays the inflation attack: the first depositor puts in 1 lamport, donates
10_000_000 and a victim then deposits 9_999_999, which would round down to zero shares. Invariants 2
and 3 still hold in that case (the rate only goes up, nobody is paid too much), so only rule 4 and the
`ZeroShares` check protect the victim: a harness is only as strong as the list of properties.
Build the program first with
`cargo build-sbf --manifest-path solutions/p1130_vault_invariant_harness/Cargo.toml`, then run
`cargo test -p p1130_vault_invariant_harness`.

## Examples

```text
deposit(alice, 1_000)               -> alice 1_000 shares (S == 0: one share per lamport), A = 1_000
donate 1_000 (a plain transfer)     -> A = 2_000, S = 1_000: one share is now worth 2 lamports
deposit(bob, 1_000)                 -> 1_000 * 1_000 / 2_000 = 500 shares; A = 3_000, S = 1_500
redeem(alice, 1_000)                -> 1_000 * 3_000 / 1_500 = 2_000 lamports; A = 1_000, S = 500

rounding: A = 3, S = 2:  deposit(2) mints 2 * 2 / 3 = 1 share (not 1.33); then A = 5, S = 3 and
          5 / 3 = 1.67 >= 3 / 2 = 1.5, the rate rose

inflation attack: deposit(attacker, 1), donate 10_000_000, deposit(victim, 9_999_999)
          -> 9_999_999 * 1 / 10_000_001 = 0 shares -> error ZeroShares (6001), the victim keeps the money
```

## Constraints

- Every product is `u128`; no `as` casts that can wrap.
- Compute the assets from the vault account's lamports and the rent-exempt minimum
  (`Rent::get()?.minimum_balance(...)`), never from a stored counter.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. `vault.to_account_info().lamports()` is the vault's balance and `data_len()` its size; the assets
   are that balance minus `Rent::get()?.minimum_balance(data_len)`.
2. Read `A` and `S` first and write the new state last: `A` changes the moment lamports move.
3. When a property fails the message names the seed, the step and the property: print the two
   snapshots to see which number moved the wrong way.

## Starter code

Write your code in [`anchor/practice/p1130_vault_invariant_harness/src/lib.rs`](../anchor/practice/p1130_vault_invariant_harness/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1130_vault_invariant_harness/Cargo.toml
cargo test -p p1130_vault_invariant_harness_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

declare_id!("HTjL8r4k5fWGgQuHdmBqtjVzGPRC7guMMjVuC5mPHBEm");

#[program]
pub mod p1130_vault_invariant_harness {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.vault.set_inner(Vault {
            total_shares: 0,
            bump: ctx.bumps.vault,
        });
        Ok(())
    }

    pub fn open(ctx: Context<Open>) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            owner: ctx.accounts.owner.key(),
            shares: 0,
            bump: ctx.bumps.position,
        });
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, assets: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn redeem(ctx: Context<Redeem>, shares: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// The vault's assets: its lamports above the rent-exempt minimum.
pub fn vault_assets(vault: &Account<Vault>) -> Result<u64> {
    todo!("Write your solution here")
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
pub struct Open<'info> {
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
    #[account(mut, seeds = [b"vault"], bump = vault.bump)]
    pub vault: Account<'info, Vault>,
    #[account(
        mut,
        seeds = [b"position", owner.key().as_ref()],
        bump = position.bump,
        has_one = owner
    )]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Redeem<'info> {
    #[account(mut, seeds = [b"vault"], bump = vault.bump)]
    pub vault: Account<'info, Vault>,
    #[account(
        mut,
        seeds = [b"position", owner.key().as_ref()],
        bump = position.bump,
        has_one = owner
    )]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub total_shares: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub owner: Pubkey,
    pub shares: u64,
    pub bump: u8,
}

#[error_code]
pub enum VaultError {
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("the deposit is too small to mint a single share")]
    ZeroShares,
    #[msg("the position holds fewer shares than requested")]
    InsufficientShares,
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
    use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const USERS: usize = 4;
    const WALLET: u64 = 100_000_000_000;

    /// SplitMix64: a tiny seeded generator, so that every run of a seed is the same sequence.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }

        fn below(&mut self, n: u64) -> u64 {
            self.next() % n
        }
    }

    #[derive(Clone, Copy, Debug)]
    enum Op {
        Deposit {
            user: usize,
            assets: u64,
        },
        Redeem {
            user: usize,
            shares: u64,
        },
        /// A plain System transfer to the vault: yield, or the first half of an attack.
        Donate {
            user: usize,
            amount: u64,
        },
    }

    /// Everything the invariants look at, read back from the chain.
    #[derive(Clone, Debug, PartialEq)]
    struct Snapshot {
        assets: u64,
        shares: u64,
        positions: [u64; USERS],
        wallets: [u64; USERS],
        vault_lamports: u64,
    }

    struct World {
        svm: LiteSVM,
        fee_payer: Keypair,
        users: Vec<Keypair>,
        vault: Pubkey,
        rent: u64,
        total: u64,
    }

    fn position_address(owner: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"position", owner.as_ref()], &ID).0
    }

    fn code(e: VaultError) -> Option<u32> {
        Some(u32::from(e))
    }

    fn world() -> World {
        let (mut svm, fee_payer) = test_utils::setup!(ID);
        let vault = Pubkey::find_program_address(&[b"vault"], &ID).0;
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                vault,
                payer: fee_payer.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize {}.data(),
        };
        send(&mut svm, &fee_payer, &[ix], &[]).expect("initialize");
        let mut users = Vec::new();
        for _ in 0..USERS {
            let user = funded_keypair(&mut svm, WALLET);
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::Open {
                    position: position_address(&user.pubkey()),
                    owner: user.pubkey(),
                    system_program: SYSTEM,
                }
                .to_account_metas(None),
                data: instruction::Open {}.data(),
            };
            send(&mut svm, &fee_payer, &[ix], &[&user]).expect("open");
            users.push(user);
        }
        let rent = svm.get_balance(&vault).expect("vault exists");
        let mut w = World {
            svm,
            fee_payer,
            users,
            vault,
            rent,
            total: 0,
        };
        let s = w.snapshot();
        w.total = s.wallets.iter().sum::<u64>() + s.vault_lamports;
        w
    }

    impl World {
        fn run(&mut self, op: Op) -> TransactionResult {
            let (ix, user) = match op {
                Op::Deposit { user, assets } => (
                    Instruction {
                        program_id: ID,
                        accounts: accounts::Deposit {
                            vault: self.vault,
                            position: position_address(&self.users[user].pubkey()),
                            owner: self.users[user].pubkey(),
                            system_program: SYSTEM,
                        }
                        .to_account_metas(None),
                        data: instruction::Deposit { assets }.data(),
                    },
                    user,
                ),
                Op::Redeem { user, shares } => (
                    Instruction {
                        program_id: ID,
                        accounts: accounts::Redeem {
                            vault: self.vault,
                            position: position_address(&self.users[user].pubkey()),
                            owner: self.users[user].pubkey(),
                        }
                        .to_account_metas(None),
                        data: instruction::Redeem { shares }.data(),
                    },
                    user,
                ),
                Op::Donate { user, amount } => (
                    anchor_lang::solana_program::system_instruction::transfer(
                        &self.users[user].pubkey(),
                        &self.vault,
                        amount,
                    ),
                    user,
                ),
            };
            send(&mut self.svm, &self.fee_payer, &[ix], &[&self.users[user]])
        }

        fn snapshot(&self) -> Snapshot {
            let account = self.svm.get_account(&self.vault).expect("vault exists");
            let vault = Vault::try_deserialize(&mut account.data.as_slice()).expect("a Vault");
            Snapshot {
                assets: account.lamports - self.rent,
                shares: vault.total_shares,
                positions: std::array::from_fn(|i| {
                    let account = self
                        .svm
                        .get_account(&position_address(&self.users[i].pubkey()))
                        .expect("position exists");
                    Position::try_deserialize(&mut account.data.as_slice())
                        .expect("a Position")
                        .shares
                }),
                wallets: std::array::from_fn(|i| {
                    self.svm
                        .get_balance(&self.users[i].pubkey())
                        .expect("wallet")
                }),
                vault_lamports: account.lamports,
            }
        }
    }

    /// What the formulas say about `op` on the state `before`: `Ok(())` or the exact error number.
    fn predict(before: &Snapshot, op: Op) -> std::result::Result<(), u32> {
        match op {
            Op::Deposit { assets, .. } => {
                if assets == 0 {
                    return Err(u32::from(VaultError::ZeroAmount));
                }
                let minted = if before.shares == 0 {
                    u128::from(assets)
                } else {
                    u128::from(assets) * u128::from(before.shares) / u128::from(before.assets)
                };
                if minted == 0 {
                    return Err(u32::from(VaultError::ZeroShares));
                }
                Ok(())
            }
            Op::Redeem { user, shares } => {
                if shares == 0 {
                    Err(u32::from(VaultError::ZeroAmount))
                } else if shares > before.positions[user] {
                    Err(u32::from(VaultError::InsufficientShares))
                } else {
                    Ok(())
                }
            }
            Op::Donate { .. } => Ok(()),
        }
    }

    /// The five invariants. `ok` tells whether the operation succeeded.
    fn check_invariants(
        before: &Snapshot,
        after: &Snapshot,
        op: Op,
        ok: bool,
        total: u64,
        context: &str,
    ) {
        // 1. Conservation.
        assert_eq!(
            after.wallets.iter().sum::<u64>() + after.vault_lamports,
            total,
            "{context}: lamports appeared or vanished"
        );
        assert_eq!(
            after.positions.iter().sum::<u64>(),
            after.shares,
            "{context}: total_shares is not the sum of the positions"
        );
        // 5. A refused operation changes nothing.
        if !ok {
            assert_eq!(
                before, after,
                "{context}: a failed operation changed the state"
            );
            return;
        }
        // 2. The exchange rate never goes down for the people who are in (cross multiplication).
        if before.shares > 0 && after.shares > 0 {
            assert!(
                u128::from(after.assets) * u128::from(before.shares)
                    >= u128::from(before.assets) * u128::from(after.shares),
                "{context}: the exchange rate fell: {before:?} -> {after:?}"
            );
        }
        match op {
            Op::Deposit { user, assets } => {
                let minted = after.positions[user] - before.positions[user];
                assert_eq!(
                    after.shares - before.shares,
                    minted,
                    "{context}: shares of others changed"
                );
                // 4. Not an empty operation.
                assert!(minted >= 1, "{context}: a deposit minted nothing");
                // 3. No free shares.
                if before.shares > 0 {
                    assert!(
                        u128::from(minted) * u128::from(before.assets)
                            <= u128::from(assets) * u128::from(before.shares),
                        "{context}: minted more than the exact share"
                    );
                } else {
                    assert_eq!(
                        minted, assets,
                        "{context}: the first deposit is one share per lamport"
                    );
                }
                assert_eq!(after.assets, before.assets + assets, "{context}: assets");
            }
            Op::Redeem { user, shares } => {
                let paid = after.wallets[user] - before.wallets[user];
                assert_eq!(
                    before.positions[user] - after.positions[user],
                    shares,
                    "{context}: burnt shares"
                );
                assert_eq!(
                    before.assets - after.assets,
                    paid,
                    "{context}: the vault paid what the wallet got"
                );
                // 4. Not an empty operation.
                assert!(paid >= 1, "{context}: a redeem paid nothing");
                if after.shares == 0 {
                    assert_eq!(
                        after.assets, 0,
                        "{context}: the last holder takes every asset"
                    );
                }
                // 3. No free payout.
                assert!(
                    u128::from(paid) * u128::from(before.shares)
                        <= u128::from(shares) * u128::from(before.assets),
                    "{context}: paid more than the exact value"
                );
            }
            Op::Donate { amount, .. } => {
                assert_eq!(
                    after.assets,
                    before.assets + amount,
                    "{context}: a donation adds assets"
                );
                assert_eq!(
                    after.shares, before.shares,
                    "{context}: a donation mints no shares"
                );
            }
        }
    }

    /// One operation: run it, predict it, and check the invariants. Returns the error number of the
    /// failure, `None` when the operation succeeded.
    fn step(w: &mut World, op: Op, context: &str) -> Option<u32> {
        let before = w.snapshot();
        let expected = predict(&before, op);
        let result = w.run(op);
        let after = w.snapshot();
        match expected {
            Ok(()) => assert!(
                result.is_ok(),
                "{context}: the program refused a valid operation: {:?}",
                result.as_ref().err().map(|e| &e.err)
            ),
            Err(code) => assert_eq!(custom_error(&result), Some(code), "{context}: wrong error"),
        }
        check_invariants(&before, &after, op, result.is_ok(), w.total, context);
        custom_error(&result)
    }

    fn pick(rng: &mut Rng, limit: u64) -> u64 {
        match rng.below(8) {
            0 => 0,
            1 => 1,
            2 => limit,
            3 => limit + 1,
            4 => limit.saturating_sub(1),
            _ => 1 + rng.below(limit.max(10)),
        }
    }

    fn random_op(rng: &mut Rng, s: &Snapshot) -> Op {
        let user = rng.below(USERS as u64) as usize;
        match rng.below(10) {
            0..=4 => Op::Deposit {
                user,
                assets: pick(rng, 2_000_000),
            },
            5..=7 => Op::Redeem {
                user,
                shares: pick(rng, s.positions[user]),
            },
            _ => Op::Donate {
                user,
                // Now and then a very large donation makes one share worth a lot of lamports.
                amount: if rng.below(4) == 0 {
                    1_000_000_000
                } else {
                    1 + rng.below(3_000_000)
                },
            },
        }
    }

    #[derive(Default, Debug)]
    struct Coverage {
        deposits: u32,
        redeems: u32,
        donations: u32,
        zero_shares: u32,
        rate_above_one: u32,
    }

    fn run_sequence(seed: u64, steps: usize) -> Coverage {
        let mut w = world();
        let mut rng = Rng(seed);
        let mut coverage = Coverage::default();
        for n in 0..steps {
            let op = random_op(&mut rng, &w.snapshot());
            let context = format!("seed {seed}, step {n}, {op:?}");
            let error = step(&mut w, op, &context);
            match op {
                Op::Deposit { .. } if error.is_none() => coverage.deposits += 1,
                Op::Redeem { .. } if error.is_none() => coverage.redeems += 1,
                Op::Donate { .. } => coverage.donations += 1,
                _ => {}
            }
            if error == code(VaultError::ZeroShares) {
                coverage.zero_shares += 1;
            }
            let s = w.snapshot();
            if s.assets > s.shares {
                coverage.rate_above_one += 1;
            }
        }
        coverage
    }

    fn assert_every_path_was_reached(seed: u64, c: &Coverage) {
        assert!(
            c.deposits > 5 && c.redeems > 5 && c.donations > 5 && c.rate_above_one > 5,
            "seed {seed} was too tame: {c:?}"
        );
    }

    #[test]
    fn shares_follow_the_documented_examples() {
        let mut w = world();
        step(
            &mut w,
            Op::Deposit {
                user: 0,
                assets: 1_000,
            },
            "alice deposits",
        );
        assert_eq!((w.snapshot().assets, w.snapshot().shares), (1_000, 1_000));
        step(
            &mut w,
            Op::Donate {
                user: 3,
                amount: 1_000,
            },
            "a donation",
        );
        step(
            &mut w,
            Op::Deposit {
                user: 1,
                assets: 1_000,
            },
            "bob deposits",
        );
        let s = w.snapshot();
        assert_eq!((s.positions[0], s.positions[1]), (1_000, 500));
        assert_eq!((s.assets, s.shares), (3_000, 1_500));
        let wallet = s.wallets[0];
        step(
            &mut w,
            Op::Redeem {
                user: 0,
                shares: 1_000,
            },
            "alice redeems",
        );
        let s = w.snapshot();
        assert_eq!(s.wallets[0] - wallet, 2_000);
        assert_eq!((s.assets, s.shares), (1_000, 500));
    }

    #[test]
    fn rounding_never_lowers_the_rate() {
        let mut w = world();
        // A = 3, S = 2: the first deposit makes S = 2, the donation makes A = 3.
        step(&mut w, Op::Deposit { user: 0, assets: 2 }, "seed the vault");
        step(
            &mut w,
            Op::Donate { user: 1, amount: 1 },
            "donate one lamport",
        );
        step(
            &mut w,
            Op::Deposit { user: 2, assets: 2 },
            "rounds 1.33 shares down to 1",
        );
        let s = w.snapshot();
        assert_eq!((s.assets, s.shares, s.positions[2]), (5, 3, 1));
        step(
            &mut w,
            Op::Redeem { user: 2, shares: 1 },
            "1 * 5 / 3 = 1.67 rounds down to 1",
        );
        let s = w.snapshot();
        assert_eq!((s.assets, s.shares), (4, 2));
    }

    #[test]
    fn the_inflation_attack_is_refused_and_the_victim_keeps_the_money() {
        let mut w = world();
        step(
            &mut w,
            Op::Deposit { user: 0, assets: 1 },
            "attacker deposits 1 lamport",
        );
        step(
            &mut w,
            Op::Donate {
                user: 0,
                amount: 10_000_000,
            },
            "attacker donates",
        );
        let victim_wallet = w.snapshot().wallets[1];
        let error = step(
            &mut w,
            Op::Deposit {
                user: 1,
                assets: 9_999_999,
            },
            "victim deposits",
        );
        assert_eq!(error, code(VaultError::ZeroShares));
        assert_eq!(w.snapshot().wallets[1], victim_wallet);
        // A deposit that earns at least one share is accepted, and rounds in the vault's favour.
        step(
            &mut w,
            Op::Deposit {
                user: 1,
                assets: 10_000_001,
            },
            "victim deposits enough",
        );
        assert_eq!(w.snapshot().positions[1], 1);
    }

    #[test]
    fn redeeming_everything_empties_the_vault() {
        let mut w = world();
        step(
            &mut w,
            Op::Deposit {
                user: 0,
                assets: 700,
            },
            "deposit",
        );
        step(
            &mut w,
            Op::Donate {
                user: 1,
                amount: 300,
            },
            "donate",
        );
        let before = w.snapshot().wallets[0];
        step(
            &mut w,
            Op::Redeem {
                user: 0,
                shares: 700,
            },
            "redeem all",
        );
        let s = w.snapshot();
        assert_eq!((s.assets, s.shares), (0, 0));
        assert_eq!(
            s.wallets[0] - before,
            1_000,
            "the donation goes to the last holder"
        );
        let error = step(&mut w, Op::Redeem { user: 0, shares: 1 }, "nothing left");
        assert_eq!(error, code(VaultError::InsufficientShares));
        step(
            &mut w,
            Op::Deposit { user: 2, assets: 5 },
            "a fresh vault restarts at one share per lamport",
        );
        assert_eq!(w.snapshot().positions[2], 5);
    }

    #[test]
    fn refused_operations_have_the_documented_errors() {
        let mut w = world();
        let error = step(&mut w, Op::Deposit { user: 0, assets: 0 }, "zero deposit");
        assert_eq!(error, code(VaultError::ZeroAmount));
        let error = step(&mut w, Op::Redeem { user: 0, shares: 0 }, "zero redeem");
        assert_eq!(error, code(VaultError::ZeroAmount));
        let error = step(
            &mut w,
            Op::Redeem { user: 0, shares: 1 },
            "redeem without shares",
        );
        assert_eq!(error, code(VaultError::InsufficientShares));
        step(
            &mut w,
            Op::Deposit {
                user: 0,
                assets: 10,
            },
            "deposit",
        );
        let error = step(
            &mut w,
            Op::Redeem { user: 1, shares: 1 },
            "somebody else's shares",
        );
        assert_eq!(error, code(VaultError::InsufficientShares));
    }

    #[test]
    fn invariants_hold_for_random_sequences_of_seed_1() {
        let c = run_sequence(1, 150);
        assert_every_path_was_reached(1, &c);
    }

    #[test]
    fn invariants_hold_for_random_sequences_of_seed_2() {
        let c = run_sequence(2, 150);
        assert_every_path_was_reached(2, &c);
    }

    #[test]
    fn invariants_hold_for_a_long_sequence_of_a_date_seed() {
        let c = run_sequence(20_261_221, 400);
        assert_every_path_was_reached(20_261_221, &c);
        assert!(
            c.zero_shares > 0,
            "the long run should hit the zero-share refusal: {c:?}"
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Both formulas are the proportional share with one rounding choice made on purpose: the
vault keeps the remainder. That single choice is what makes the exchange rate monotone: minting
`floor(a * S / A)` shares for `a` assets gives `(A + a) / (S + minted) >= A / S`, and paying
`floor(s * A / S)` for `s` shares gives `(A - paid) / (S - s) >= A / S`. The `ZeroShares` rule closes
the donation hole that the rate invariant cannot see.

The harness does not contain the program's formulas for the *state*; it reads the state back and
checks relations between the state before and after, which is why it keeps working when the
implementation changes. Only the prediction of the error (zero shares, too many shares) uses the
formulas.

**Rust concepts:** `u128` arithmetic for products, `checked_div`, `Rent::get()`, `Lamports`
(`lamports`, `sub_lamports`, `add_lamports`), `CpiContext` for the System transfer.

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

declare_id!("HTjL8r4k5fWGgQuHdmBqtjVzGPRC7guMMjVuC5mPHBEm");

#[program]
pub mod p1130_vault_invariant_harness {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.vault.set_inner(Vault {
            total_shares: 0,
            bump: ctx.bumps.vault,
        });
        Ok(())
    }

    pub fn open(ctx: Context<Open>) -> Result<()> {
        ctx.accounts.position.set_inner(Position {
            owner: ctx.accounts.owner.key(),
            shares: 0,
            bump: ctx.bumps.position,
        });
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, assets: u64) -> Result<()> {
        require!(assets > 0, VaultError::ZeroAmount);
        let total_assets = vault_assets(&ctx.accounts.vault)?;
        let total_shares = ctx.accounts.vault.total_shares;
        let minted = if total_shares == 0 {
            assets
        } else {
            let minted = u128::from(assets)
                .checked_mul(u128::from(total_shares))
                .and_then(|product| product.checked_div(u128::from(total_assets)))
                .ok_or(VaultError::Overflow)?;
            u64::try_from(minted).map_err(|_| error!(VaultError::Overflow))?
        };
        require!(minted > 0, VaultError::ZeroShares);
        system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                Transfer {
                    from: ctx.accounts.owner.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                },
            ),
            assets,
        )?;
        let position = &mut ctx.accounts.position;
        position.shares = position
            .shares
            .checked_add(minted)
            .ok_or(VaultError::Overflow)?;
        let vault = &mut ctx.accounts.vault;
        vault.total_shares = total_shares
            .checked_add(minted)
            .ok_or(VaultError::Overflow)?;
        Ok(())
    }

    pub fn redeem(ctx: Context<Redeem>, shares: u64) -> Result<()> {
        require!(shares > 0, VaultError::ZeroAmount);
        require!(
            shares <= ctx.accounts.position.shares,
            VaultError::InsufficientShares
        );
        let total_assets = vault_assets(&ctx.accounts.vault)?;
        let total_shares = ctx.accounts.vault.total_shares;
        let payout = u128::from(shares)
            .checked_mul(u128::from(total_assets))
            .and_then(|product| product.checked_div(u128::from(total_shares)))
            .ok_or(VaultError::Overflow)?;
        let payout = u64::try_from(payout).map_err(|_| error!(VaultError::Overflow))?;
        ctx.accounts.position.shares -= shares;
        ctx.accounts.vault.total_shares -= shares;
        ctx.accounts.vault.sub_lamports(payout)?;
        ctx.accounts.owner.add_lamports(payout)?;
        Ok(())
    }
}

/// The vault's assets: its lamports above the rent-exempt minimum.
pub fn vault_assets(vault: &Account<Vault>) -> Result<u64> {
    let info = vault.to_account_info();
    let rent = Rent::get()?.minimum_balance(info.data_len());
    Ok(info.lamports().saturating_sub(rent))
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
pub struct Open<'info> {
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
    #[account(mut, seeds = [b"vault"], bump = vault.bump)]
    pub vault: Account<'info, Vault>,
    #[account(
        mut,
        seeds = [b"position", owner.key().as_ref()],
        bump = position.bump,
        has_one = owner
    )]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Redeem<'info> {
    #[account(mut, seeds = [b"vault"], bump = vault.bump)]
    pub vault: Account<'info, Vault>,
    #[account(
        mut,
        seeds = [b"position", owner.key().as_ref()],
        bump = position.bump,
        has_one = owner
    )]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub total_shares: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Position {
    pub owner: Pubkey,
    pub shares: u64,
    pub bump: u8,
}

#[error_code]
pub enum VaultError {
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("the deposit is too small to mint a single share")]
    ZeroShares,
    #[msg("the position holds fewer shares than requested")]
    InsufficientShares,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1130_vault_invariant_harness/src/lib.rs`](../anchor/solutions/p1130_vault_invariant_harness/src/lib.rs)

</details>
