# Problem 0827: CPI Program ID Check

- **Difficulty:** Medium
- **Topics:** Anchor, cross-program invocation (CPI), arbitrary CPI, program id check, hand-built SPL Token `Transfer` instruction, `UncheckedAccount`, SPL Token accounts, LiteSVM
- **Source:** Original. Read [Anchor: CPI](https://www.anchor-lang.com/docs/basics/cpi)
  and [`Program`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/accounts/program/struct.Program.html).

## Real-world context

**From job descriptions:** Asymmetric Research's posting for a Rust security tooling engineer for
Solana on-chain programs asks for "PDAs, CPI, account constraints" and mentions attack vectors
([Rust Security Tooling/Automation Engineer](https://jobs.solana.com/companies/asymmetric-research-2/jobs/55491829-rust-security-tooling-automation-engineer)).

An arbitrary-CPI bug is a classic finding in Solana audits: a program calls the token program that
the transaction hands it, so a caller supplies a program of their own and the program records a
payment that never happened. Routers, escrows and payment programs all invoke other programs, and
reviewers check what the program id of every invoke comes from.

## Problem

A merchant program lets a merchant open invoices that a payer then settles in SPL tokens:

- `Invoice { payer, merchant_token, amount, paid }`: created by `create_invoice` (given).
- `pay_invoice()`: the payer moves `invoice.amount` tokens from `payer_token` to `merchant_token`
  with a CPI to the token program and marks the invoice paid. The given accounts struct already
  checks the invoice, the payer's signature and the two token accounts. The token program arrives
  as an `UncheckedAccount` named `token_program`, so **Anchor does not check which program it is**.

You write two functions:

1. `invoke_transfer(token_program, from, to, authority, amount)`: sends an SPL Token `Transfer`
   instruction **built by hand**, to the program whose id is `token_program.key()` (the way
   hand-rolled and Pinocchio-style programs do it). The instruction has these accounts, in this order:
   `from` (writable), `to` (writable), `authority` (signer, read-only); its data is the byte `3`
   followed by `amount` as 8 little-endian bytes. Invoke it with `invoke`, passing the account
   infos the callee needs and the program account.
2. the body of `pay_invoice`, with these steps in this order, each failing with its own error:
   1. `token_program` must be the SPL Token program (`anchor_spl::token::ID`), else
      `PayError::WrongTokenProgram`; nothing else may happen before this check;
   2. the invoice must not be paid yet, else `PayError::AlreadyPaid`;
   3. transfer `invoice.amount` from `payer_token` to `merchant_token`, the payer being the authority;
   4. set `invoice.paid = true`.

The tests build real transactions, including ones that pass other programs as `token_program`, and run
them in [LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against your compiled
program.

## Examples

```text
payer_token holds 1_000 tokens, invoice.amount = 250
pay_invoice() with the SPL Token program   -> payer_token 750, merchant_token 250, paid = true
pay_invoice() again                        -> error AlreadyPaid (6001)

attacker passes the Compute Budget program (it accepts any instruction and does nothing) as
`token_program`:
pay_invoice()                              -> error WrongTokenProgram (6000); no tokens move,
                                              the invoice stays unpaid
```

## Constraints

- The program id you invoke must be proven to be the SPL Token program before the invoke, not after.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. `require_keys_eq!(a, b, err)` returns `err` when the keys differ. The constant to compare with is
   `anchor_spl::token::ID`.
2. `Instruction { program_id, accounts, data }` with `AccountMeta::new(key, false)` (writable),
   `AccountMeta::new_readonly(key, true)` (read-only signer) and `[&[3u8][..], &amount.to_le_bytes()].concat()`.
3. `anchor_lang::solana_program::program::invoke(&ix, &[...account infos...])`. The payer already
   signed the transaction, so a plain `invoke` is enough: the signature is passed on to the callee.

## Starter code

Write your code in [`anchor/practice/p0827_cpi_program_id_check/src/lib.rs`](../anchor/practice/p0827_cpi_program_id_check/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0827_cpi_program_id_check/Cargo.toml
cargo test -p p0827_cpi_program_id_check_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::{AccountMeta, Instruction};
use anchor_lang::solana_program::program::invoke;
use anchor_spl::token::TokenAccount;

declare_id!("87hZuLNrFMuZ2jXoAQYuvghqrzx9ocgsKWLvupq6B1PV");

#[program]
pub mod p0827_cpi_program_id_check {
    use super::*;

    pub fn create_invoice(ctx: Context<CreateInvoice>, amount: u64) -> Result<()> {
        ctx.accounts.invoice.set_inner(Invoice {
            payer: ctx.accounts.payer.key(),
            merchant_token: ctx.accounts.merchant_token.key(),
            amount,
            paid: false,
        });
        Ok(())
    }

    pub fn pay_invoice(ctx: Context<PayInvoice>) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// Invokes the `Transfer` instruction of the program at `token_program.key()`: it trusts the account it is
/// given, so callers must have checked which program it is.
pub fn invoke_transfer<'info>(
    token_program: &AccountInfo<'info>,
    from: &AccountInfo<'info>,
    to: &AccountInfo<'info>,
    authority: &AccountInfo<'info>,
    amount: u64,
) -> Result<()> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct CreateInvoice<'info> {
    #[account(init, payer = merchant, space = 8 + Invoice::INIT_SPACE)]
    pub invoice: Account<'info, Invoice>,
    #[account(mut)]
    pub merchant: Signer<'info>,
    #[account(token::authority = merchant)]
    pub merchant_token: Account<'info, TokenAccount>,
    /// CHECK: only the address is stored; the payer signs later, in `pay_invoice`.
    pub payer: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct PayInvoice<'info> {
    #[account(mut, has_one = payer, has_one = merchant_token)]
    pub invoice: Account<'info, Invoice>,
    pub payer: Signer<'info>,
    #[account(mut, token::authority = payer, token::mint = merchant_token.mint)]
    pub payer_token: Account<'info, TokenAccount>,
    #[account(mut)]
    pub merchant_token: Account<'info, TokenAccount>,
    /// CHECK: `pay_invoice` must verify that this is the SPL Token program before invoking it.
    pub token_program: UncheckedAccount<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Invoice {
    pub payer: Pubkey,
    /// The token account that receives the payment.
    pub merchant_token: Pubkey,
    /// In token atoms.
    pub amount: u64,
    pub paid: bool,
}

#[error_code]
pub enum PayError {
    #[msg("the token program account is not the SPL Token program")]
    WrongTokenProgram,
    #[msg("the invoice is already paid")]
    AlreadyPaid,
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
    use test_utils::token::{CreateAccount, CreateMint, MintTo};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    /// A builtin program that accepts any instruction and does nothing: a stand-in for an attacker's program.
    const COMPUTE_BUDGET: Pubkey = pubkey!("ComputeBudget111111111111111111111111111111");
    const MEMO: Pubkey = pubkey!("MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr");

    struct World {
        svm: LiteSVM,
        admin: Keypair,
        payer: Keypair,
        payer_token: Pubkey,
        merchant_token: Pubkey,
        invoice: Pubkey,
    }

    /// A payer holding 1_000 tokens and an invoice of 250 tokens from the merchant.
    fn world() -> World {
        let (mut svm, admin) = test_utils::setup!(ID);
        let merchant = funded_keypair(&mut svm, 1_000_000_000);
        let payer = funded_keypair(&mut svm, 1_000_000_000);
        let mint = CreateMint::new(&mut svm, &admin)
            .decimals(6)
            .send()
            .expect("mint");
        let payer_token = CreateAccount::new(&mut svm, &admin, &mint)
            .owner(&payer.pubkey())
            .send()
            .expect("payer token account");
        let merchant_token = CreateAccount::new(&mut svm, &admin, &mint)
            .owner(&merchant.pubkey())
            .send()
            .expect("merchant token account");
        MintTo::new(&mut svm, &admin, &mint, &payer_token, 1_000)
            .send()
            .expect("mint to payer");
        let invoice = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreateInvoice {
                invoice: invoice.pubkey(),
                merchant: merchant.pubkey(),
                merchant_token,
                payer: payer.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::CreateInvoice { amount: 250 }.data(),
        };
        send(&mut svm, &admin, &[ix], &[&merchant, &invoice]).expect("create_invoice");
        World {
            svm,
            admin,
            payer,
            payer_token,
            merchant_token,
            invoice: invoice.pubkey(),
        }
    }

    fn pay(w: &mut World, token_program: Pubkey) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::PayInvoice {
                invoice: w.invoice,
                payer: w.payer.pubkey(),
                payer_token: w.payer_token,
                merchant_token: w.merchant_token,
                token_program,
            }
            .to_account_metas(None),
            data: instruction::PayInvoice {}.data(),
        };
        send(&mut w.svm, &w.admin, &[ix], &[&w.payer])
    }

    fn balance(svm: &LiteSVM, token_account: Pubkey) -> u64 {
        let account = svm.get_account(&token_account).expect("token account");
        TokenAccount::try_deserialize(&mut account.data.as_slice())
            .expect("a token account")
            .amount
    }

    fn is_paid(svm: &LiteSVM, invoice: Pubkey) -> bool {
        let account = svm.get_account(&invoice).expect("invoice");
        Invoice::try_deserialize(&mut account.data.as_slice())
            .expect("an Invoice")
            .paid
    }

    fn wrong_program() -> Option<u32> {
        Some(u32::from(PayError::WrongTokenProgram))
    }

    #[test]
    fn pays_an_invoice_through_the_real_token_program() {
        let mut w = world();
        pay(&mut w, anchor_spl::token::ID).expect("pay_invoice");
        assert_eq!(balance(&w.svm, w.payer_token), 750);
        assert_eq!(balance(&w.svm, w.merchant_token), 250);
        assert!(is_paid(&w.svm, w.invoice));
    }

    #[test]
    fn a_program_that_does_nothing_cannot_stand_in_for_the_token_program() {
        let mut w = world();
        // Invoking this program with a Transfer instruction "succeeds" and moves nothing.
        let result = pay(&mut w, COMPUTE_BUDGET);
        assert_eq!(custom_error(&result), wrong_program());
        assert_eq!(balance(&w.svm, w.payer_token), 1_000);
        assert_eq!(balance(&w.svm, w.merchant_token), 0);
        assert!(!is_paid(&w.svm, w.invoice), "the invoice must stay unpaid");
        // The honest payment still works afterwards.
        pay(&mut w, anchor_spl::token::ID).expect("pay_invoice");
        assert_eq!(balance(&w.svm, w.merchant_token), 250);
    }

    #[test]
    fn rejects_an_unknown_program_id() {
        let mut w = world();
        let result = pay(&mut w, Pubkey::new_unique());
        assert_eq!(custom_error(&result), wrong_program());
        assert!(!is_paid(&w.svm, w.invoice));
        assert_eq!(balance(&w.svm, w.payer_token), 1_000);
    }

    #[test]
    fn rejects_other_real_programs_too() {
        let mut w = world();
        for program in [
            anchor_spl::token_2022::ID,
            anchor_spl::associated_token::ID,
            MEMO,
            SYSTEM,
            ID,
        ] {
            let result = pay(&mut w, program);
            assert_eq!(custom_error(&result), wrong_program(), "program {program}");
        }
        assert_eq!(balance(&w.svm, w.merchant_token), 0);
        assert!(!is_paid(&w.svm, w.invoice));
    }

    #[test]
    fn an_invoice_is_paid_only_once() {
        let mut w = world();
        pay(&mut w, anchor_spl::token::ID).expect("first payment");
        let result = pay(&mut w, anchor_spl::token::ID);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(PayError::AlreadyPaid))
        );
        assert_eq!(balance(&w.svm, w.payer_token), 750);
        assert_eq!(balance(&w.svm, w.merchant_token), 250);
    }

    #[test]
    fn the_program_check_comes_before_the_paid_check() {
        let mut w = world();
        pay(&mut w, anchor_spl::token::ID).expect("first payment");
        let result = pay(&mut w, COMPUTE_BUDGET);
        assert_eq!(custom_error(&result), wrong_program());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** A CPI hands the callee the accounts and the privileges of the caller (here the payer's signature
as the token authority). Whoever chooses the callee chooses what runs with those privileges, and what
"succeeds". If the program id comes from an account the caller passes, the caller can pick a program that
accepts any instruction and returns success: the transfer silently does not happen, but the invoice is marked
paid. In the test validator the Compute Budget builtin is such a program: it accepts any instruction and
does nothing. The fix is a check of the id against a constant before the invoke. In Anchor you rarely write it by hand:
`Program<'info, Token>` (and `Interface<'info, TokenInterface>` when Token-2022 is allowed too) compares the
address and the executable flag for you, and `anchor_spl::token::transfer` builds the instruction for the real
program id. Hand-built instructions are where the check must be written out, and the check comes first, even
before the `AlreadyPaid` rule, so that an account that is not the Token program is rejected before any
other logic runs.

**Rust concepts:** `Instruction` and `AccountMeta`, slices and `Vec::concat`, `u64::to_le_bytes`,
[`invoke`](https://docs.rs/solana-program/2.3.0/solana_program/program/fn.invoke.html), `require_keys_eq!`,
`Result` and `?`, `Account::to_account_info`.

```rust
use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::{AccountMeta, Instruction};
use anchor_lang::solana_program::program::invoke;
use anchor_spl::token::TokenAccount;

declare_id!("87hZuLNrFMuZ2jXoAQYuvghqrzx9ocgsKWLvupq6B1PV");

#[program]
pub mod p0827_cpi_program_id_check {
    use super::*;

    pub fn create_invoice(ctx: Context<CreateInvoice>, amount: u64) -> Result<()> {
        ctx.accounts.invoice.set_inner(Invoice {
            payer: ctx.accounts.payer.key(),
            merchant_token: ctx.accounts.merchant_token.key(),
            amount,
            paid: false,
        });
        Ok(())
    }

    pub fn pay_invoice(ctx: Context<PayInvoice>) -> Result<()> {
        let token_program = ctx.accounts.token_program.to_account_info();
        require_keys_eq!(
            token_program.key(),
            anchor_spl::token::ID,
            PayError::WrongTokenProgram
        );
        let invoice = &mut ctx.accounts.invoice;
        require!(!invoice.paid, PayError::AlreadyPaid);
        invoke_transfer(
            &token_program,
            &ctx.accounts.payer_token.to_account_info(),
            &ctx.accounts.merchant_token.to_account_info(),
            &ctx.accounts.payer.to_account_info(),
            invoice.amount,
        )?;
        invoice.paid = true;
        Ok(())
    }
}

/// Invokes the `Transfer` instruction of the program at `token_program.key()`: it trusts the account it is
/// given, so callers must have checked which program it is.
pub fn invoke_transfer<'info>(
    token_program: &AccountInfo<'info>,
    from: &AccountInfo<'info>,
    to: &AccountInfo<'info>,
    authority: &AccountInfo<'info>,
    amount: u64,
) -> Result<()> {
    let ix = Instruction {
        program_id: token_program.key(),
        accounts: vec![
            AccountMeta::new(from.key(), false),
            AccountMeta::new(to.key(), false),
            AccountMeta::new_readonly(authority.key(), true),
        ],
        data: [&[3u8][..], &amount.to_le_bytes()].concat(),
    };
    invoke(
        &ix,
        &[
            from.clone(),
            to.clone(),
            authority.clone(),
            token_program.clone(),
        ],
    )?;
    Ok(())
}

#[derive(Accounts)]
pub struct CreateInvoice<'info> {
    #[account(init, payer = merchant, space = 8 + Invoice::INIT_SPACE)]
    pub invoice: Account<'info, Invoice>,
    #[account(mut)]
    pub merchant: Signer<'info>,
    #[account(token::authority = merchant)]
    pub merchant_token: Account<'info, TokenAccount>,
    /// CHECK: only the address is stored; the payer signs later, in `pay_invoice`.
    pub payer: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct PayInvoice<'info> {
    #[account(mut, has_one = payer, has_one = merchant_token)]
    pub invoice: Account<'info, Invoice>,
    pub payer: Signer<'info>,
    #[account(mut, token::authority = payer, token::mint = merchant_token.mint)]
    pub payer_token: Account<'info, TokenAccount>,
    #[account(mut)]
    pub merchant_token: Account<'info, TokenAccount>,
    /// CHECK: `pay_invoice` must verify that this is the SPL Token program before invoking it.
    pub token_program: UncheckedAccount<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Invoice {
    pub payer: Pubkey,
    /// The token account that receives the payment.
    pub merchant_token: Pubkey,
    /// In token atoms.
    pub amount: u64,
    pub paid: bool,
}

#[error_code]
pub enum PayError {
    #[msg("the token program account is not the SPL Token program")]
    WrongTokenProgram,
    #[msg("the invoice is already paid")]
    AlreadyPaid,
}
```

Full tested solution: [`anchor/solutions/p0827_cpi_program_id_check/src/lib.rs`](../anchor/solutions/p0827_cpi_program_id_check/src/lib.rs)

</details>
