# Problem 0812: Signer Check on a Treasury Withdrawal

- **Difficulty:** Easy
- **Topics:** Anchor, `Signer`, missing signer check, `has_one`, direct lamport transfer, rent-exempt minimum, LiteSVM
- **Source:** Original. Read [Anchor: account types](https://www.anchor-lang.com/docs/references/account-types)
  and [`Signer`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/accounts/signer/struct.Signer.html).

## Real-world context

**From interviews:** The Solana Rust interview notes cover owner checks, PDA vaults, missing
signer checks, the compute budget and CPI routing
([Bobby Interview Notes: Solana Rust interview](https://interview-tpq.pages.dev/solana-rust-interview)).

A withdraw handler that compares the stored authority with the account it was given, but never
asks whether that account signed, lets anyone name the real authority and take the funds. It is
the first thing reviewers look for on every instruction that moves value.

## Problem

A treasury program keeps lamports in a `Treasury { authority }` account that it owns.
`create_treasury` (given) stores the signer as the authority. `withdraw(amount)` moves
lamports from the treasury to a `recipient`, and only the authority may do that.

The `Withdraw` accounts already contain `has_one = authority`, which compares the stored key
with the key of the `authority` account. That is not enough: a transaction can list any public
key as an account without a signature from its owner. In the starter, `authority` is an
`UncheckedAccount`, so nothing verifies the signature. Your job:

1. Make the program require the authority's signature. Use `Signer<'info>` for the field (or
   `#[account(signer)]`); Anchor then rejects the transaction before your handler runs, with
   `ErrorCode::AccountNotSigner` (3010) or `ErrorCode::ConstraintSigner` (2002). The tests
   accept either code.
2. Write the body of `withdraw`: fail with `TreasuryError::InsufficientFunds` unless
   `amount` fits in the treasury's lamports above its rent-exempt minimum
   (`Rent::get()?.minimum_balance(<data length of the treasury>)`), otherwise subtract `amount`
   from the treasury and add it to the recipient with direct lamport arithmetic (the program
   owns the treasury, so it may debit it). Use checked arithmetic on the recipient side and
   fail with `TreasuryError::Overflow`.

The tests run real transactions in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
treasury holds rent minimum + 5_000_000 lamports, authority = A
withdraw(2_000_000), signed by A          -> ok, recipient +2_000_000
withdraw(3_000_001), signed by A          -> error InsufficientFunds (6000)

attacker B builds the instruction with A's public key as `authority`
but does not have A's signature (A's meta is_signer = false)
withdraw(2_000_000)                       -> error AccountNotSigner (3010)

attacker B signs as the authority account with B's own key
withdraw(2_000_000)                       -> error ConstraintHasOne (2001)
```

## Constraints

- Do not change the instruction signatures, the account structs other than the `authority`
  field, or the tests.
- A rejected withdraw must change no balance.

## Hints

1. `Signer<'info>` is an account type whose `try_accounts` fails with `AccountNotSigner` when
   the account's `is_signer` flag is false. Only the field type has to change.
2. `treasury.to_account_info()` gives the `AccountInfo`; `data_len()` and `lamports()` read
   its size and balance, `try_borrow_mut_lamports()?` gives a `RefMut<&mut u64>`.
3. `saturating_sub` avoids underflow when the treasury holds less than the minimum.

## Starter code

Write your code in [`anchor/practice/p0812_signer_check/src/lib.rs`](../anchor/practice/p0812_signer_check/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0812_signer_check/Cargo.toml
cargo test -p p0812_signer_check_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("D3AwR7Lc9tz7KJwfPVLs1yevW7WN3nZayYp32eySp3tn");

#[program]
pub mod p0812_signer_check {
    use super::*;

    pub fn create_treasury(ctx: Context<CreateTreasury>) -> Result<()> {
        ctx.accounts.treasury.set_inner(Treasury {
            authority: ctx.accounts.authority.key(),
        });
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct CreateTreasury<'info> {
    #[account(init, payer = authority, space = 8 + Treasury::INIT_SPACE)]
    pub treasury: Account<'info, Treasury>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, has_one = authority)]
    pub treasury: Account<'info, Treasury>,
    /// CHECK: nothing verifies yet that this account signed the transaction.
    pub authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub recipient: SystemAccount<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Treasury {
    pub authority: Pubkey,
}

#[error_code]
pub enum TreasuryError {
    #[msg("the withdrawal would take the treasury below its rent-exempt minimum")]
    InsufficientFunds,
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

    fn create_treasury(svm: &mut LiteSVM, authority: &Keypair, funds: u64) -> Pubkey {
        let treasury = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreateTreasury {
                treasury: treasury.pubkey(),
                authority: authority.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::CreateTreasury {}.data(),
        };
        send(svm, authority, &[ix], &[&treasury]).expect("create_treasury");
        svm.airdrop(&treasury.pubkey(), funds)
            .expect("fund the treasury");
        treasury.pubkey()
    }

    /// Sends `withdraw` naming `authority` in the account list. The transaction is paid for by
    /// `payer`; the `authority` keypair signs only when `authority_signs` is true.
    fn withdraw(
        svm: &mut LiteSVM,
        payer: &Keypair,
        treasury: Pubkey,
        authority: &Keypair,
        authority_signs: bool,
        recipient: Pubkey,
        amount: u64,
    ) -> TransactionResult {
        let mut accounts = accounts::Withdraw {
            treasury,
            authority: authority.pubkey(),
            recipient,
        }
        .to_account_metas(None);
        accounts[1].is_signer = authority_signs;
        let ix = Instruction {
            program_id: ID,
            accounts,
            data: instruction::Withdraw { amount }.data(),
        };
        let signers: &[&Keypair] = if authority_signs { &[authority] } else { &[] };
        send(svm, payer, &[ix], signers)
    }

    fn balance(svm: &LiteSVM, address: Pubkey) -> u64 {
        svm.get_balance(&address).unwrap_or(0)
    }

    fn rent_minimum(svm: &LiteSVM) -> u64 {
        svm.minimum_balance_for_rent_exemption(8 + Treasury::INIT_SPACE)
    }

    fn is_signer_error(result: &TransactionResult) -> bool {
        let code = custom_error(result);
        code == Some(anchor_lang::error::ErrorCode::AccountNotSigner as u32)
            || code == Some(anchor_lang::error::ErrorCode::ConstraintSigner as u32)
    }

    #[test]
    fn the_authority_withdraws_to_a_recipient() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        let treasury = create_treasury(&mut svm, &authority, 5_000_000);
        let recipient = Pubkey::new_unique();
        withdraw(
            &mut svm, &payer, treasury, &authority, true, recipient, 2_000_000,
        )
        .expect("the authority signed");
        assert_eq!(balance(&svm, recipient), 2_000_000);
        assert_eq!(
            balance(&svm, treasury),
            rent_minimum(&svm) + 3_000_000,
            "the treasury paid exactly the amount"
        );
        let account = svm.get_account(&treasury).expect("treasury");
        let stored = Treasury::try_deserialize(&mut account.data.as_slice()).unwrap();
        assert_eq!(stored.authority, authority.pubkey());
    }

    #[test]
    fn can_take_everything_above_the_rent_minimum_but_not_one_lamport_more() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        let treasury = create_treasury(&mut svm, &authority, 5_000_000);
        let recipient = Pubkey::new_unique();
        let result = withdraw(
            &mut svm, &payer, treasury, &authority, true, recipient, 5_000_001,
        );
        assert_eq!(
            custom_error(&result),
            Some(u32::from(TreasuryError::InsufficientFunds))
        );
        assert_eq!(balance(&svm, recipient), 0);
        withdraw(
            &mut svm, &payer, treasury, &authority, true, recipient, 5_000_000,
        )
        .expect("exactly the lamports above the minimum");
        assert_eq!(balance(&svm, treasury), rent_minimum(&svm));
        assert_eq!(balance(&svm, recipient), 5_000_000);
    }

    #[test]
    fn rejects_a_withdraw_when_the_authority_did_not_sign() {
        let (mut svm, attacker) = test_utils::setup!(ID);
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        let treasury = create_treasury(&mut svm, &authority, 5_000_000);
        let before = balance(&svm, treasury);
        // The attacker pays the fee and names the real authority's public key without its signature.
        let result = withdraw(
            &mut svm,
            &attacker,
            treasury,
            &authority,
            false,
            attacker.pubkey(),
            2_000_000,
        );
        assert!(
            is_signer_error(&result),
            "expected a signer error, got {:?}",
            custom_error(&result)
        );
        assert_eq!(
            balance(&svm, treasury),
            before,
            "no lamports left the treasury"
        );
    }

    #[test]
    fn rejects_a_signer_that_is_not_the_stored_authority() {
        let (mut svm, attacker) = test_utils::setup!(ID);
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        let treasury = create_treasury(&mut svm, &authority, 5_000_000);
        let before = balance(&svm, treasury);
        // The attacker signs as the `authority` account with its own key.
        let result = withdraw(
            &mut svm,
            &attacker,
            treasury,
            &attacker,
            true,
            attacker.pubkey(),
            2_000_000,
        );
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(balance(&svm, treasury), before);
        withdraw(
            &mut svm,
            &attacker,
            treasury,
            &authority,
            true,
            attacker.pubkey(),
            2_000_000,
        )
        .expect("the stored authority can still withdraw");
        assert_eq!(balance(&svm, treasury), before - 2_000_000);
    }

    #[test]
    fn a_missing_signature_is_rejected_even_for_a_zero_amount() {
        let (mut svm, attacker) = test_utils::setup!(ID);
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        let treasury = create_treasury(&mut svm, &authority, 5_000_000);
        let result = withdraw(
            &mut svm,
            &attacker,
            treasury,
            &authority,
            false,
            attacker.pubkey(),
            0,
        );
        assert!(is_signer_error(&result));
        withdraw(
            &mut svm,
            &attacker,
            treasury,
            &authority,
            true,
            attacker.pubkey(),
            0,
        )
        .expect("with the signature a zero withdrawal is a harmless no-op");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** A public key in an instruction proves nothing: the transaction only carries
signatures for the accounts flagged `is_signer`, and the runtime checks those. A program must
ask for the flag. `Signer<'info>` does exactly that, so `has_one = authority` (stored key ==
passed key) combined with `Signer` (the passed key signed) means the stored authority signed.
The withdrawal itself keeps the treasury rent-exempt: only lamports above the minimum for its
data size can leave, and the sum is checked on the receiving side.

**Rust concepts:** Anchor account types as validation (`Signer`, `SystemAccount`,
`UncheckedAccount`), `has_one`, `Rent::get()`, `AccountInfo::try_borrow_mut_lamports`,
`checked_add`, `saturating_sub`, custom `#[error_code]` enums.

```rust
use anchor_lang::prelude::*;

declare_id!("D3AwR7Lc9tz7KJwfPVLs1yevW7WN3nZayYp32eySp3tn");

#[program]
pub mod p0812_signer_check {
    use super::*;

    pub fn create_treasury(ctx: Context<CreateTreasury>) -> Result<()> {
        ctx.accounts.treasury.set_inner(Treasury {
            authority: ctx.accounts.authority.key(),
        });
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let treasury = ctx.accounts.treasury.to_account_info();
        let minimum = Rent::get()?.minimum_balance(treasury.data_len());
        let available = treasury.lamports().saturating_sub(minimum);
        require!(amount <= available, TreasuryError::InsufficientFunds);
        let recipient = ctx.accounts.recipient.to_account_info();
        let credited = recipient
            .lamports()
            .checked_add(amount)
            .ok_or(TreasuryError::Overflow)?;
        **treasury.try_borrow_mut_lamports()? -= amount;
        **recipient.try_borrow_mut_lamports()? = credited;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateTreasury<'info> {
    #[account(init, payer = authority, space = 8 + Treasury::INIT_SPACE)]
    pub treasury: Account<'info, Treasury>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, has_one = authority)]
    pub treasury: Account<'info, Treasury>,
    pub authority: Signer<'info>,
    #[account(mut)]
    pub recipient: SystemAccount<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Treasury {
    pub authority: Pubkey,
}

#[error_code]
pub enum TreasuryError {
    #[msg("the withdrawal would take the treasury below its rent-exempt minimum")]
    InsufficientFunds,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p0812_signer_check/src/lib.rs`](../anchor/solutions/p0812_signer_check/src/lib.rs)

</details>
