# Problem 1101: One Wallet in Two Slots: Anchor 1.x `dup`

- **Difficulty:** Medium
- **Topics:** Anchor 1.x, duplicate mutable accounts, the `dup` constraint, account aliasing, `Account<T>` write-back order, `ConstraintDuplicateMutableAccount`, checked arithmetic, LiteSVM
- **Source:** Original · [Anchor 1.0 release notes](https://www.anchor-lang.com/docs/updates/release-notes/1-0-0) · [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints)

## Real-world context

**From security reviews:** Helius' guide to Solana program security lists duplicate mutable
accounts among the vulnerability classes a reviewer checks, next to signer, owner and reload
bugs ([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

Before Anchor 1.0 every handler with two mutable accounts of one type had to guard against the
same account in both slots by hand. Since 1.0 Anchor rejects it for you, and a program that
really wants the aliasing must write `dup`. Auditors read every `dup` in a codebase and ask the
same question: is the handler still correct when the two slots are one account?

## Problem

A small ledger program keeps `Wallet { owner, balance }` accounts. `open_wallet(balance)` (given)
creates one. Two instructions move `amount` from the wallet `from` to the wallet `to`; the owner
of `from` signs (`has_one = owner`, given):

- `transfer(amount)` is the strict version: the same wallet in both slots is an error. You do not
  write that check. Anchor 1.x refuses to deserialize an instruction in which one mutable
  `Account<T>` is listed twice and fails with `ErrorCode::ConstraintDuplicateMutableAccount`
  (error 2040), before your handler runs.
- `transfer_allow_self(amount)` is the tolerant version, in the spirit of the SPL Token
  program's own `Transfer`, where source and destination may be the same token account. A
  transfer of a wallet to itself is legal and changes nothing, but it still needs the funds.

Anchor deserializes every slot into its own copy of the data and writes the mutable copies back
one after the other, in field order, when the handler returns. With `dup` the two copies can be
the same account, and if the handler changed both, the copy written last wins. Your job:

1. The body of `transfer`: subtract `amount` from `from` (`WalletError::InsufficientFunds` when it
   does not have that much), then add it to `to` (`WalletError::Overflow` when the balance does
   not fit in a `u64`). The funds check comes first.
2. In the `TransferAllowSelf` accounts, opt `to` into aliasing with the `dup` constraint.
3. The body of `transfer_allow_self`, in this order: fail with `InsufficientFunds` when
   `from.balance < amount` (also for a transfer to itself); do nothing more when `from` and `to`
   are the same account; otherwise move the funds exactly as `transfer` does.

The tests run real transactions in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled
program, including transactions that list one wallet in both slots.

## Examples

```text
a = 100, b = 20                  (each line continues from the state the previous one left)
transfer(a -> b, 30)             -> ok: a = 70, b = 50
transfer(a -> b, 71)             -> error InsufficientFunds (6000)
transfer(a -> a, 30)             -> error 2040, the handler never runs

transfer_allow_self(a -> a, 30)  -> ok: a = 70 (unchanged; if you debit one copy and credit the
                                    other, the credit is written last and a becomes 100)
transfer_allow_self(a -> a, 71)  -> error InsufficientFunds (6000)
transfer_allow_self(a -> b, 30)  -> ok: a = 40, b = 80
```

## Constraints

- Besides adding `dup`, do not change the account structs, the instruction signatures or the
  tests.
- A failed instruction must change no wallet.
- No arithmetic may overflow or wrap: use checked operations.

## Hints

1. `u64::checked_sub` and `u64::checked_add` return `None` instead of wrapping; `ok_or` turns
   that into your error. `Option::ok_or(WalletError::Overflow)?` works because `#[error_code]`
   implements the conversion into Anchor's `Error`.
2. `#[account(mut, dup)]` is the field attribute. Without it, `transfer_allow_self(a -> a, ...)`
   never reaches your code and fails with 2040. `ctx.accounts.from.key()` is the address of an
   `Account<'info, T>` (the `Key` trait), so two slots can be compared with `==`.
3. Check the funds before the alias check, and return before you touch any balance when the two
   slots are one account: then both copies are written back unchanged.

## Starter code

Write your code in [`anchor/practice/p1101_anchor1_duplicate_accounts_and_dup/src/lib.rs`](../anchor/practice/p1101_anchor1_duplicate_accounts_and_dup/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1101_anchor1_duplicate_accounts_and_dup/Cargo.toml
cargo test -p p1101_anchor1_duplicate_accounts_and_dup_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("ECBtyUcMjiD5Ghmx7A22Uqvy3WeU9fEcwFhdtr226kke");

#[program]
pub mod p1101_anchor1_duplicate_accounts_and_dup {
    use super::*;

    pub fn open_wallet(ctx: Context<OpenWallet>, balance: u64) -> Result<()> {
        ctx.accounts.wallet.set_inner(Wallet {
            owner: ctx.accounts.owner.key(),
            balance,
        });
        Ok(())
    }

    pub fn transfer(ctx: Context<Transfer>, amount: u64) -> Result<()> {
        let from = &mut ctx.accounts.from;
        let to = &mut ctx.accounts.to;
        todo!("Write your solution here")
    }

    pub fn transfer_allow_self(ctx: Context<TransferAllowSelf>, amount: u64) -> Result<()> {
        let from = &mut ctx.accounts.from;
        let to = &mut ctx.accounts.to;
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct OpenWallet<'info> {
    #[account(init, payer = owner, space = 8 + Wallet::INIT_SPACE)]
    pub wallet: Account<'info, Wallet>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Transfer<'info> {
    #[account(mut, has_one = owner)]
    pub from: Account<'info, Wallet>,
    #[account(mut)]
    pub to: Account<'info, Wallet>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct TransferAllowSelf<'info> {
    #[account(mut, has_one = owner)]
    pub from: Account<'info, Wallet>,
    #[account(mut)]
    pub to: Account<'info, Wallet>,
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Wallet {
    pub owner: Pubkey,
    pub balance: u64,
}

#[error_code]
pub enum WalletError {
    #[msg("the wallet does not hold that much")]
    InsufficientFunds,
    #[msg("the receiving balance overflows")]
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
    use anchor_lang::error::ErrorCode;
    use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;

    fn open_wallet(svm: &mut LiteSVM, owner: &Keypair, balance: u64) -> Pubkey {
        let wallet = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::OpenWallet {
                wallet: wallet.pubkey(),
                owner: owner.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::OpenWallet { balance }.data(),
        };
        send(svm, owner, &[ix], &[&wallet]).expect("open_wallet");
        wallet.pubkey()
    }

    /// The two slots may name the same wallet.
    fn transfer(
        svm: &mut LiteSVM,
        owner: &Keypair,
        from: Pubkey,
        to: Pubkey,
        amount: u64,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Transfer {
                from,
                to,
                owner: owner.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::Transfer { amount }.data(),
        };
        send(svm, owner, &[ix], &[])
    }

    fn transfer_allow_self(
        svm: &mut LiteSVM,
        owner: &Keypair,
        from: Pubkey,
        to: Pubkey,
        amount: u64,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::TransferAllowSelf {
                from,
                to,
                owner: owner.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::TransferAllowSelf { amount }.data(),
        };
        send(svm, owner, &[ix], &[])
    }

    fn balance(svm: &LiteSVM, wallet: Pubkey) -> u64 {
        let account = svm.get_account(&wallet).expect("wallet exists");
        Wallet::try_deserialize(&mut account.data.as_slice())
            .expect("a Wallet")
            .balance
    }

    fn insufficient() -> Option<u32> {
        Some(u32::from(WalletError::InsufficientFunds))
    }

    #[test]
    fn strict_transfer_moves_funds_between_two_wallets() {
        let (mut svm, owner) = test_utils::setup!(ID);
        let a = open_wallet(&mut svm, &owner, 100);
        let b = open_wallet(&mut svm, &owner, 20);
        transfer(&mut svm, &owner, a, b, 30).expect("distinct wallets");
        assert_eq!((balance(&svm, a), balance(&svm, b)), (70, 50));
        transfer(&mut svm, &owner, a, b, 70).expect("the whole balance");
        assert_eq!((balance(&svm, a), balance(&svm, b)), (0, 120));
    }

    #[test]
    fn strict_transfer_checks_funds_before_overflow_and_changes_nothing_on_failure() {
        let (mut svm, owner) = test_utils::setup!(ID);
        let a = open_wallet(&mut svm, &owner, 100);
        let b = open_wallet(&mut svm, &owner, u64::MAX - 10);
        let result = transfer(&mut svm, &owner, a, b, 101);
        assert_eq!(custom_error(&result), insufficient());
        let result = transfer(&mut svm, &owner, a, b, 11);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(WalletError::Overflow))
        );
        assert_eq!(balance(&svm, a), 100);
        assert_eq!(balance(&svm, b), u64::MAX - 10);
        transfer(&mut svm, &owner, a, b, 10).expect("exactly u64::MAX");
        assert_eq!((balance(&svm, a), balance(&svm, b)), (90, u64::MAX));
    }

    #[test]
    fn strict_transfer_rejects_the_same_wallet_in_both_slots_by_default() {
        let (mut svm, owner) = test_utils::setup!(ID);
        let a = open_wallet(&mut svm, &owner, 100);
        let b = open_wallet(&mut svm, &owner, 20);
        transfer(&mut svm, &owner, a, b, 30).expect("two different wallets are fine");
        let result = transfer(&mut svm, &owner, a, a, 30);
        assert_eq!(
            custom_error(&result),
            Some(ErrorCode::ConstraintDuplicateMutableAccount as u32),
            "Anchor 1.x refuses the alias before the handler runs"
        );
        assert_eq!(balance(&svm, a), 70);
        assert_eq!(balance(&svm, b), 50);
    }

    #[test]
    fn dup_lets_a_wallet_pay_itself_without_minting() {
        let (mut svm, owner) = test_utils::setup!(ID);
        let a = open_wallet(&mut svm, &owner, 70);
        transfer_allow_self(&mut svm, &owner, a, a, 30).expect("a self-transfer is allowed here");
        assert_eq!(
            balance(&svm, a),
            70,
            "nothing is debited, nothing is minted"
        );
        transfer_allow_self(&mut svm, &owner, a, a, 0).expect("zero to itself");
        transfer_allow_self(&mut svm, &owner, a, a, 70).expect("the whole balance to itself");
        assert_eq!(balance(&svm, a), 70);
    }

    #[test]
    fn a_self_transfer_still_needs_the_funds() {
        let (mut svm, owner) = test_utils::setup!(ID);
        let a = open_wallet(&mut svm, &owner, 70);
        let b = open_wallet(&mut svm, &owner, 0);
        transfer_allow_self(&mut svm, &owner, a, b, 10).expect("distinct wallets");
        let result = transfer_allow_self(&mut svm, &owner, a, a, 61);
        assert_eq!(custom_error(&result), insufficient());
        transfer_allow_self(&mut svm, &owner, a, a, 60).expect("exactly the balance");
        assert_eq!((balance(&svm, a), balance(&svm, b)), (60, 10));
    }

    #[test]
    fn the_tolerant_transfer_moves_funds_between_distinct_wallets() {
        let (mut svm, owner) = test_utils::setup!(ID);
        let a = open_wallet(&mut svm, &owner, 70);
        let b = open_wallet(&mut svm, &owner, u64::MAX - 40);
        transfer_allow_self(&mut svm, &owner, a, b, 30).expect("ok");
        assert_eq!((balance(&svm, a), balance(&svm, b)), (40, u64::MAX - 10));
        let result = transfer_allow_self(&mut svm, &owner, a, b, 41);
        assert_eq!(custom_error(&result), insufficient());
        let result = transfer_allow_self(&mut svm, &owner, a, b, 11);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(WalletError::Overflow))
        );
        assert_eq!((balance(&svm, a), balance(&svm, b)), (40, u64::MAX - 10));
    }

    #[test]
    fn dup_does_not_lift_the_owner_check() {
        let (mut svm, owner) = test_utils::setup!(ID);
        let a = open_wallet(&mut svm, &owner, 100);
        let b = open_wallet(&mut svm, &owner, 0);
        transfer_allow_self(&mut svm, &owner, a, b, 10).expect("the owner signs");
        let thief = funded_keypair(&mut svm, 1_000_000_000);
        for to in [a, b] {
            let result = transfer_allow_self(&mut svm, &thief, a, to, 10);
            assert_eq!(
                custom_error(&result),
                Some(ErrorCode::ConstraintHasOne as u32),
                "only the owner of `from` may move its funds"
            );
        }
        assert_eq!((balance(&svm, a), balance(&svm, b)), (90, 10));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Two mutable `Account<Wallet>` slots holding the same address are two independent
copies of the same bytes. Anchor 1.x blocks that by default (a `HashSet` of the keys of all
mutable accounts that serialize on exit, built before the constraints run), so `transfer`
needs no guard of its own. The `dup` attribute removes the field from that set. It moves the
duty to the handler: with a self-transfer the debit sits in the `from` copy and the credit in
the `to` copy, and the copy written last (`to`) overwrites the debit, so the wallet gains
`amount` out of thin air. The safe handler validates the funds, returns early when the keys are
equal (both copies are then written back untouched) and only otherwise changes balances. This
is also how the SPL Token program treats a transfer from an account to itself.

Only types that serialize on exit (`Account`, `InterfaceAccount`, `LazyAccount`, `Migration`)
are checked. `UncheckedAccount`, `Signer`, `SystemAccount` and `AccountLoader` are not, because
they do not write a copy back.

**Rust concepts:** `Option::ok_or` with `?`, `checked_add`/`checked_sub`, `&mut` borrows of two
disjoint struct fields, early `return Ok(())`, Anchor's `Key` trait and `require!`. See
[`ConstraintDuplicateMutableAccount`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/prelude/enum.ErrorCode.html)
and [`Key`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/trait.Key.html).

```rust
use anchor_lang::prelude::*;

declare_id!("ECBtyUcMjiD5Ghmx7A22Uqvy3WeU9fEcwFhdtr226kke");

#[program]
pub mod p1101_anchor1_duplicate_accounts_and_dup {
    use super::*;

    pub fn open_wallet(ctx: Context<OpenWallet>, balance: u64) -> Result<()> {
        ctx.accounts.wallet.set_inner(Wallet {
            owner: ctx.accounts.owner.key(),
            balance,
        });
        Ok(())
    }

    pub fn transfer(ctx: Context<Transfer>, amount: u64) -> Result<()> {
        let from = &mut ctx.accounts.from;
        let to = &mut ctx.accounts.to;
        from.balance = from
            .balance
            .checked_sub(amount)
            .ok_or(WalletError::InsufficientFunds)?;
        to.balance = to
            .balance
            .checked_add(amount)
            .ok_or(WalletError::Overflow)?;
        Ok(())
    }

    pub fn transfer_allow_self(ctx: Context<TransferAllowSelf>, amount: u64) -> Result<()> {
        let from = &mut ctx.accounts.from;
        let to = &mut ctx.accounts.to;
        require!(from.balance >= amount, WalletError::InsufficientFunds);
        if from.key() == to.key() {
            return Ok(());
        }
        from.balance -= amount;
        to.balance = to
            .balance
            .checked_add(amount)
            .ok_or(WalletError::Overflow)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct OpenWallet<'info> {
    #[account(init, payer = owner, space = 8 + Wallet::INIT_SPACE)]
    pub wallet: Account<'info, Wallet>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Transfer<'info> {
    #[account(mut, has_one = owner)]
    pub from: Account<'info, Wallet>,
    #[account(mut)]
    pub to: Account<'info, Wallet>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct TransferAllowSelf<'info> {
    #[account(mut, has_one = owner)]
    pub from: Account<'info, Wallet>,
    #[account(mut, dup)]
    pub to: Account<'info, Wallet>,
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Wallet {
    pub owner: Pubkey,
    pub balance: u64,
}

#[error_code]
pub enum WalletError {
    #[msg("the wallet does not hold that much")]
    InsufficientFunds,
    #[msg("the receiving balance overflows")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1101_anchor1_duplicate_accounts_and_dup/src/lib.rs`](../anchor/solutions/p1101_anchor1_duplicate_accounts_and_dup/src/lib.rs)

</details>
