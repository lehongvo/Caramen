# Problem 0813: Writable Check on a Credit Transfer

- **Difficulty:** Easy
- **Topics:** Anchor, `#[account(mut)]`, writable accounts, `ConstraintMut`, checked arithmetic, LiteSVM
- **Source:** Original. Read [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints)
  and [`Account`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/accounts/account/struct.Account.html).

## Real-world context

**From job descriptions:** The Asymmetric Research posting for a Rust security tooling engineer
asks for Anchor experience with "PDAs, CPI, account constraints" and for knowledge of attack
vectors ([Asymmetric Research: Rust Security Tooling/Automation Engineer](https://jobs.solana.com/companies/asymmetric-research-2/jobs/55491829-rust-security-tooling-automation-engineer)).

`#[account(mut)]` is the account constraint that is easiest to forget, and the failure is quiet:
the handler runs and the transaction succeeds, but Anchor never saves the changes of an account
that is not marked `mut`. Reviewers read every `Accounts` struct for the accounts that the
handler writes and for the ones a caller passes as read-only.

## Problem

A game keeps internal credits in `Wallet { owner, balance }` accounts. `open_wallet` (given)
creates a wallet with an opening balance; a real program would fund it from a deposit, here it
keeps the exercise small. `transfer(amount)` moves `amount` credits from the `from` wallet to
the `to` wallet; the owner of `from` signs (`has_one = owner`, given).

In the starter the `Transfer` accounts carry no `mut`. Your job:

1. Mark both wallets as writable with `#[account(mut)]`. Anchor then rejects a transaction that
   passes either wallet as read-only, with `ErrorCode::ConstraintMut` (2000), and it saves both
   wallets after the handler returns. Without `mut` on `to`, a transfer would succeed while the
   credit was silently dropped, and the credits would vanish.
2. Write the body of `transfer`, in this order of checks:
   - `amount == 0` fails with `WalletError::ZeroAmount`;
   - an `amount` above the `from` balance fails with `WalletError::InsufficientBalance`;
   - a credit that would overflow the `to` balance fails with `WalletError::Overflow`;
   - otherwise subtract the amount from `from` and add it to `to`.

The tests run real transactions in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against your compiled
program. An attacker (or a buggy client) flips the writable flag of an account in the
instruction; the tests do that to check your constraints.

## Examples

```text
from.balance = 100, to.balance = 40
transfer(30)                               -> ok, from = 70, to = 70
transfer(101)                              -> error InsufficientBalance (6001)
transfer(0)                                -> error ZeroAmount (6000)

to.balance = u64::MAX - 5, transfer(10)    -> error Overflow (6002), nothing changes

the instruction lists `to` as read-only    -> error ConstraintMut (2000), nothing changes
```

## Constraints

- Do not change the instruction signatures, the account structs other than the `mut`
  attributes, or the tests.
- A rejected transfer must change no balance.

## Hints

1. `#[account(mut, has_one = owner)]` combines constraints: they are comma-separated inside one
   attribute.
2. `Account<'info, Wallet>` derefs to the `Wallet`: `ctx.accounts.from.balance` reads it and
   `ctx.accounts.from.balance = ...` writes it. Anchor serializes the data back when the
   instruction ends, but only for accounts marked `mut`.
3. `checked_sub(..).ok_or(WalletError::InsufficientBalance)?` turns an underflow into your
   error.

## Starter code

Write your code in [`anchor/practice/p0813_writable_check/src/lib.rs`](../anchor/practice/p0813_writable_check/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0813_writable_check/Cargo.toml
cargo test -p p0813_writable_check_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("H1q7V1yjDYFAe4j9fWHfnxYNEuSw1w9r4Lw7c219q5K2");

#[program]
pub mod p0813_writable_check {
    use super::*;

    pub fn open_wallet(ctx: Context<OpenWallet>, balance: u64) -> Result<()> {
        ctx.accounts.wallet.set_inner(Wallet {
            owner: ctx.accounts.owner.key(),
            balance,
        });
        Ok(())
    }

    pub fn transfer(ctx: Context<Transfer>, amount: u64) -> Result<()> {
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
    #[account(has_one = owner)]
    pub from: Account<'info, Wallet>,
    // TODO: the handler credits this wallet.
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
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("the sender does not have enough credits")]
    InsufficientBalance,
    #[msg("the receiving balance would overflow")]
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

    /// Sends `transfer`; `read_only` lists the account positions (0 = from, 1 = to) whose writable
    /// flag is cleared in the instruction, as a careless client or an attacker could do.
    fn transfer_with(
        svm: &mut LiteSVM,
        owner: &Keypair,
        from: Pubkey,
        to: Pubkey,
        amount: u64,
        read_only: &[usize],
    ) -> TransactionResult {
        let mut accounts = accounts::Transfer {
            from,
            to,
            owner: owner.pubkey(),
        }
        .to_account_metas(None);
        for &i in read_only {
            accounts[i].is_writable = false;
        }
        let ix = Instruction {
            program_id: ID,
            accounts,
            data: instruction::Transfer { amount }.data(),
        };
        send(svm, owner, &[ix], &[])
    }

    fn transfer(
        svm: &mut LiteSVM,
        owner: &Keypair,
        from: Pubkey,
        to: Pubkey,
        amount: u64,
    ) -> TransactionResult {
        transfer_with(svm, owner, from, to, amount, &[])
    }

    fn balance(svm: &LiteSVM, wallet: Pubkey) -> u64 {
        let account = svm.get_account(&wallet).expect("wallet exists");
        Wallet::try_deserialize(&mut account.data.as_slice())
            .expect("a Wallet")
            .balance
    }

    #[test]
    fn a_transfer_saves_both_wallets() {
        let (mut svm, user) = test_utils::setup!(ID);
        let from = open_wallet(&mut svm, &user, 100);
        let to = open_wallet(&mut svm, &user, 40);
        transfer(&mut svm, &user, from, to, 30).expect("transfer");
        assert_eq!(balance(&svm, from), 70, "the debit is saved");
        assert_eq!(balance(&svm, to), 70, "the credit is saved");
        transfer(&mut svm, &user, from, to, 70).expect("the whole balance");
        assert_eq!(balance(&svm, from), 0);
        assert_eq!(balance(&svm, to), 140);
    }

    #[test]
    fn rejects_a_read_only_destination() {
        let (mut svm, user) = test_utils::setup!(ID);
        let from = open_wallet(&mut svm, &user, 100);
        let to = open_wallet(&mut svm, &user, 40);
        let result = transfer_with(&mut svm, &user, from, to, 30, &[1]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintMut as u32)
        );
        assert_eq!(balance(&svm, from), 100);
        assert_eq!(balance(&svm, to), 40);
    }

    #[test]
    fn rejects_a_read_only_source() {
        let (mut svm, user) = test_utils::setup!(ID);
        let from = open_wallet(&mut svm, &user, 100);
        let to = open_wallet(&mut svm, &user, 40);
        let result = transfer_with(&mut svm, &user, from, to, 30, &[0]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintMut as u32)
        );
        assert_eq!(balance(&svm, from), 100);
        assert_eq!(balance(&svm, to), 40);
    }

    #[test]
    fn rejects_an_amount_above_the_balance() {
        let (mut svm, user) = test_utils::setup!(ID);
        let from = open_wallet(&mut svm, &user, 100);
        let to = open_wallet(&mut svm, &user, 40);
        let result = transfer(&mut svm, &user, from, to, 101);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(WalletError::InsufficientBalance))
        );
        assert_eq!(balance(&svm, from), 100);
        assert_eq!(balance(&svm, to), 40);
    }

    #[test]
    fn rejects_a_zero_amount() {
        let (mut svm, user) = test_utils::setup!(ID);
        let from = open_wallet(&mut svm, &user, 100);
        let to = open_wallet(&mut svm, &user, 40);
        let result = transfer(&mut svm, &user, from, to, 0);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(WalletError::ZeroAmount))
        );
        let broke = open_wallet(&mut svm, &user, 0);
        let result = transfer(&mut svm, &user, broke, to, 0);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(WalletError::ZeroAmount)),
            "zero is checked before the balance"
        );
    }

    #[test]
    fn rejects_a_credit_that_overflows_and_changes_nothing() {
        let (mut svm, user) = test_utils::setup!(ID);
        let from = open_wallet(&mut svm, &user, 100);
        let to = open_wallet(&mut svm, &user, u64::MAX - 5);
        let result = transfer(&mut svm, &user, from, to, 10);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(WalletError::Overflow))
        );
        assert_eq!(balance(&svm, from), 100);
        assert_eq!(balance(&svm, to), u64::MAX - 5);
        transfer(&mut svm, &user, from, to, 5).expect("exactly up to u64::MAX");
        assert_eq!(balance(&svm, to), u64::MAX);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** An account has a writable flag in the transaction, and the runtime rejects changes to
read-only accounts that touch lamports or data owned by the program. Anchor goes further:
`#[account(mut)]` makes the program check the flag up front (a clear `ConstraintMut` instead
of a late runtime failure) and it is also what makes Anchor write the account back in its
`exit` step. A field without `mut` is deserialized into a local copy that is dropped, so the
handler can change it without any effect and without any error. Marking every account the
handler writes with `mut` (and only those) is part of the contract of the instruction.

**Rust concepts:** attribute macros on struct fields (`#[account(...)]`), `Deref`/`DerefMut`
on `Account<T>`, `Option::ok_or` with `?`, `checked_add`/`checked_sub`, custom
`#[error_code]` enums.

```rust
use anchor_lang::prelude::*;

declare_id!("H1q7V1yjDYFAe4j9fWHfnxYNEuSw1w9r4Lw7c219q5K2");

#[program]
pub mod p0813_writable_check {
    use super::*;

    pub fn open_wallet(ctx: Context<OpenWallet>, balance: u64) -> Result<()> {
        ctx.accounts.wallet.set_inner(Wallet {
            owner: ctx.accounts.owner.key(),
            balance,
        });
        Ok(())
    }

    pub fn transfer(ctx: Context<Transfer>, amount: u64) -> Result<()> {
        require!(amount > 0, WalletError::ZeroAmount);
        let from = &mut ctx.accounts.from;
        let to = &mut ctx.accounts.to;
        let debited = from
            .balance
            .checked_sub(amount)
            .ok_or(WalletError::InsufficientBalance)?;
        let credited = to
            .balance
            .checked_add(amount)
            .ok_or(WalletError::Overflow)?;
        from.balance = debited;
        to.balance = credited;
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

#[account]
#[derive(InitSpace)]
pub struct Wallet {
    pub owner: Pubkey,
    pub balance: u64,
}

#[error_code]
pub enum WalletError {
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("the sender does not have enough credits")]
    InsufficientBalance,
    #[msg("the receiving balance would overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p0813_writable_check/src/lib.rs`](../anchor/solutions/p0813_writable_check/src/lib.rs)

</details>
