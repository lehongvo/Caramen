# Problem 1117: Pay a Merchant Whose Account Requires a Memo

- **Difficulty:** Medium
- **Topics:** Anchor 1.x, Token-2022 `MemoTransfer` account extension, `reallocate`, Memo program CPI, instruction order, PDA signing, LiteSVM
- **Source:** Original · [`MemoTransfer`](https://docs.rs/spl-token-2022-interface/2.1.0/spl_token_2022_interface/extension/memo_transfer/struct.MemoTransfer.html),
  [`build_memo`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/memo/fn.build_memo.html)
  and [Anchor: token extensions](https://www.anchor-lang.com/docs/tokens/extensions)

## Real-world context

**From job descriptions:** the Zama posting for a Solana program engineer expects experience with "SPL Token and Token-2022, associated token accounts, and mint and freeze authorities"
([Zama: Solana Program Engineer](https://web3.career/solana-program-engineer-zama/156736)).

Payment programs that settle in Token-2022 stablecoins can require a memo on every incoming transfer, so
that each payment carries an invoice reference that accountants and indexers read from the transaction
logs. The merchant side is the `MemoTransfer` account extension; the payer side is a memo placed right
before the transfer, which a checkout program has to do itself through a CPI.

## Problem

A checkout program lets merchants receive Token-2022 payments that carry a reference (an invoice
number). Its accounts (given):

- `Merchant { owner, mint, treasury, payments, received, bump }`: a PDA with seeds
  `["merchant", owner, mint]`. `payments` counts the payments and `received` sums their amounts.
- `treasury`: the associated token account of the `Merchant` PDA for `mint`. The PDA owns it, so only
  this program can move the funds out later.

You write two instruction bodies:

1. `register_merchant()`: the given code creates the `Merchant` record and the `treasury` account and
   stores the record. You make the treasury refuse incoming transfers that have no memo. The
   treasury was created without the `MemoTransfer` extension, so first (a) `reallocate` it to make room
   for that extension (the `owner` signer pays the extra rent), then (b) enable required transfer
   memos on it. Both CPIs are signed by the `Merchant` PDA, which owns the treasury.
2. `pay(amount, reference)`: a customer pays `amount` base units from `payer_tokens` into the
   treasury. In this order:
   1. An empty `reference` fails with `PayError::EmptyReference`; one longer than `MAX_REFERENCE_LEN`
      (64 bytes, counted in bytes, not characters) fails with `PayError::ReferenceTooLong`.
   2. A CPI to the Memo program whose memo is the bytes of `reference`, with the payer as its signer.
   3. A Token-2022 `transfer_checked` of `amount` from `payer_tokens` to the treasury (use the mint's
      decimals), signed by the payer.
   4. `payments` grows by 1 and `received` by `amount`; an overflow of either fails with
      `PayError::Overflow`.

   Token-2022 accepts a transfer into an account that requires memos only when the instruction
   processed immediately before it, at the same call level, belongs to the Memo program. A memo at the
   top level of the transaction does not help a transfer that your program makes by CPI, and an
   instruction in between breaks the rule. A failed instruction changes nothing.

The tests create a real Token-2022 mint and customers, send real transactions and run them in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
register_merchant()                     -> treasury owner = the Merchant PDA, MemoTransfer extension present
                                           with require_incoming_transfer_memos = true
Token-2022 transfer_checked, alice -> treasury, no memo        -> Token-2022 error NoMemo
pay(250_000, "INV-2027-0042")           -> ok. Logs: "Program log: Memo (len 13)" then
                                           "Program log: INV-2027-0042", after a line naming alice as signer.
                                           alice -250_000, treasury +250_000, payments = 1, received = 250_000
pay(300_000, "INV-1") then pay(1, "INV-3")  -> payments = 3 in total, received adds up
pay(10, "")                             -> EmptyReference (6000)
pay(10, 65 bytes)                       -> ReferenceTooLong (6001)
pay(10, 64 bytes)                       -> ok
pay with the treasury of another merchant -> Anchor ConstraintHasOne (2001), nothing moves
```

## Constraints

- The memo instruction must come right before the transfer: make no other CPI between them.
- The memo text is exactly `reference`, with no prefix or suffix.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. `anchor_spl::token_2022::reallocate` takes the extension types to add (`ExtensionType::MemoTransfer`);
   its accounts are the token account, the payer of the extra rent, the System program and the account's
   owner. `anchor_spl::token_interface::memo_transfer_initialize` enables the requirement.
2. A PDA signs a CPI with `CpiContext::new_with_signer(program_id, accounts, &[&[b"merchant", owner, mint, &[bump]]])`.
3. `anchor_spl::memo::build_memo(ctx, bytes)` turns the `remaining_accounts` of its context into the signers
   of the memo: `CpiContext::new(memo_program, BuildMemo {}).with_remaining_accounts(vec![payer_info])`.

## Starter code

Write your code in [`anchor/practice/p1117_memo_required_incoming_payments/src/lib.rs`](../anchor/practice/p1117_memo_required_incoming_payments/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1117_memo_required_incoming_payments/Cargo.toml
cargo test -p p1117_memo_required_incoming_payments_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::memo::{self, BuildMemo, Memo};
use anchor_spl::token_2022::spl_token_2022::extension::ExtensionType;
use anchor_spl::token_2022::{self, Token2022};
use anchor_spl::token_interface::{
    memo_transfer_initialize, MemoTransfer, Mint, TokenAccount, TransferChecked,
};

declare_id!("66FggBYvdMEWDz8xTaW38RMBkg6pyUUA3WV2CUKHq5fr");

/// The longest payment reference, in bytes.
pub const MAX_REFERENCE_LEN: usize = 64;

#[program]
pub mod p1117_memo_required_incoming_payments {
    use super::*;

    pub fn register_merchant(ctx: Context<RegisterMerchant>) -> Result<()> {
        let a = ctx.accounts;
        a.merchant.set_inner(Merchant {
            owner: a.owner.key(),
            mint: a.mint.key(),
            treasury: a.treasury.key(),
            payments: 0,
            received: 0,
            bump: ctx.bumps.merchant,
        });
        todo!("Write your solution here")
    }

    pub fn pay(ctx: Context<Pay>, amount: u64, reference: String) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct RegisterMerchant<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = 8 + Merchant::INIT_SPACE,
        seeds = [b"merchant", owner.key().as_ref(), mint.key().as_ref()],
        bump
    )]
    pub merchant: Account<'info, Merchant>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    /// The merchant's associated token account: owned by the `merchant` PDA.
    #[account(
        init,
        payer = owner,
        associated_token::mint = mint,
        associated_token::authority = merchant,
        associated_token::token_program = token_program
    )]
    pub treasury: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Program<'info, Token2022>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Pay<'info> {
    pub payer: Signer<'info>,
    #[account(mut, has_one = mint, has_one = treasury)]
    pub merchant: Account<'info, Merchant>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = payer,
        token::token_program = token_program
    )]
    pub payer_tokens: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub treasury: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Program<'info, Token2022>,
    pub memo_program: Program<'info, Memo>,
}

#[account]
#[derive(InitSpace)]
pub struct Merchant {
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub treasury: Pubkey,
    /// Number of payments received.
    pub payments: u64,
    /// Total received, in base units of the mint.
    pub received: u64,
    pub bump: u8,
}

#[error_code]
pub enum PayError {
    #[msg("a payment needs a reference")]
    EmptyReference,
    #[msg("the reference is longer than MAX_REFERENCE_LEN bytes")]
    ReferenceTooLong,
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
    use anchor_spl::associated_token::get_associated_token_address_with_program_id;
    use anchor_spl::associated_token::spl_associated_token_account::instruction::create_associated_token_account;
    use anchor_spl::token_2022::spl_token_2022::error::TokenError;
    use anchor_spl::token_2022::spl_token_2022::extension::memo_transfer::MemoTransfer as MemoTransferState;
    use anchor_spl::token_2022::spl_token_2022::extension::{
        BaseStateWithExtensions, ExtensionType, StateWithExtensions,
    };
    use anchor_spl::token_2022::spl_token_2022::instruction::{
        initialize_mint2, mint_to, transfer_checked,
    };
    use anchor_spl::token_2022::spl_token_2022::state::{Account as TokenState, Mint as MintState};
    use anchor_spl::token_2022::ID as TOKEN_2022;
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const DECIMALS: u8 = 6;

    struct World {
        svm: LiteSVM,
        /// Pays the fees and the rent of everything the tests set up.
        payer: Keypair,
        mint: Pubkey,
        merchant_owner: Keypair,
        merchant: Pubkey,
        treasury: Pubkey,
    }

    fn merchant_address(owner: &Pubkey, mint: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"merchant", owner.as_ref(), mint.as_ref()], &ID).0
    }

    fn token_account(wallet: &Pubkey, mint: &Pubkey) -> Pubkey {
        get_associated_token_address_with_program_id(wallet, mint, &TOKEN_2022)
    }

    fn create_mint(svm: &mut LiteSVM, payer: &Keypair) -> Pubkey {
        let mint = Keypair::new();
        let len = ExtensionType::try_calculate_account_len::<MintState>(&[]).expect("mint size");
        let create = anchor_lang::solana_program::system_instruction::create_account(
            &payer.pubkey(),
            &mint.pubkey(),
            svm.minimum_balance_for_rent_exemption(len),
            len as u64,
            &TOKEN_2022,
        );
        let init = initialize_mint2(&TOKEN_2022, &mint.pubkey(), &payer.pubkey(), None, DECIMALS)
            .expect("InitializeMint2");
        send(svm, payer, &[create, init], &[&mint]).expect("create the mint");
        mint.pubkey()
    }

    fn register_ix(owner: &Pubkey, mint: &Pubkey) -> Instruction {
        let merchant = merchant_address(owner, mint);
        Instruction {
            program_id: ID,
            accounts: accounts::RegisterMerchant {
                owner: *owner,
                merchant,
                mint: *mint,
                treasury: token_account(&merchant, mint),
                token_program: TOKEN_2022,
                associated_token_program: anchor_spl::associated_token::ID,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::RegisterMerchant {}.data(),
        }
    }

    fn register(svm: &mut LiteSVM, payer: &Keypair, owner: &Keypair, mint: &Pubkey) -> Pubkey {
        let ix = register_ix(&owner.pubkey(), mint);
        send(svm, payer, &[ix], &[owner]).expect("register_merchant");
        merchant_address(&owner.pubkey(), mint)
    }

    fn world() -> World {
        let (mut svm, payer) = test_utils::setup!(ID);
        let mint = create_mint(&mut svm, &payer);
        let merchant_owner = funded_keypair(&mut svm, 1_000_000_000);
        let merchant = register(&mut svm, &payer, &merchant_owner, &mint);
        World {
            svm,
            mint,
            merchant_owner,
            merchant,
            treasury: token_account(&merchant, &mint),
            payer,
        }
    }

    /// A customer wallet with a token account holding `amount` tokens.
    fn customer(w: &mut World, amount: u64) -> (Keypair, Pubkey) {
        let wallet = funded_keypair(&mut w.svm, 1_000_000_000);
        let account = token_account(&wallet.pubkey(), &w.mint);
        let create = create_associated_token_account(
            &w.payer.pubkey(),
            &wallet.pubkey(),
            &w.mint,
            &TOKEN_2022,
        );
        let fund = mint_to(
            &TOKEN_2022,
            &w.mint,
            &account,
            &w.payer.pubkey(),
            &[],
            amount,
        )
        .expect("mint_to");
        send(&mut w.svm, &w.payer, &[create, fund], &[]).expect("fund the customer");
        (wallet, account)
    }

    fn pay_ix(
        w: &World,
        payer: &Pubkey,
        payer_tokens: Pubkey,
        amount: u64,
        reference: &str,
    ) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Pay {
                payer: *payer,
                merchant: w.merchant,
                mint: w.mint,
                payer_tokens,
                treasury: w.treasury,
                token_program: TOKEN_2022,
                memo_program: anchor_spl::memo::ID,
            }
            .to_account_metas(None),
            data: instruction::Pay {
                amount,
                reference: reference.to_string(),
            }
            .data(),
        }
    }

    fn pay(
        w: &mut World,
        wallet: &Keypair,
        payer_tokens: Pubkey,
        amount: u64,
        reference: &str,
    ) -> TransactionResult {
        let ix = pay_ix(w, &wallet.pubkey(), payer_tokens, amount, reference);
        send(&mut w.svm, &w.payer, &[ix], &[wallet])
    }

    fn token_balance(w: &World, account: &Pubkey) -> u64 {
        let data = w.svm.get_account(account).expect("token account").data;
        StateWithExtensions::<TokenState>::unpack(&data)
            .expect("a token account")
            .base
            .amount
    }

    fn merchant_record(w: &World) -> Merchant {
        let account = w.svm.get_account(&w.merchant).expect("merchant exists");
        Merchant::try_deserialize(&mut account.data.as_slice()).expect("a Merchant")
    }

    /// A plain Token-2022 `TransferChecked` from `from` into the treasury (no program involved).
    fn direct_transfer(w: &World, wallet: &Keypair, from: Pubkey, amount: u64) -> Instruction {
        transfer_checked(
            &TOKEN_2022,
            &from,
            &w.mint,
            &w.treasury,
            &wallet.pubkey(),
            &[],
            amount,
            DECIMALS,
        )
        .expect("transfer_checked")
    }

    #[test]
    fn registering_a_merchant_requires_memos_on_its_treasury() {
        let w = world();
        let data = w.svm.get_account(&w.treasury).expect("treasury").data;
        let state = StateWithExtensions::<TokenState>::unpack(&data).expect("a token account");
        assert_eq!(state.base.owner, w.merchant, "the merchant PDA owns it");
        let memo = state
            .get_extension::<MemoTransferState>()
            .expect("the MemoTransfer extension");
        assert!(bool::from(memo.require_incoming_transfer_memos));
        let record = merchant_record(&w);
        assert_eq!(record.owner, w.merchant_owner.pubkey());
        assert_eq!(record.treasury, w.treasury);
        assert_eq!((record.payments, record.received), (0, 0));
    }

    #[test]
    fn a_plain_transfer_without_a_memo_is_refused() {
        let mut w = world();
        let (wallet, account) = customer(&mut w, 1_000_000);
        let ix = direct_transfer(&w, &wallet, account, 250_000);
        let result = send(&mut w.svm, &w.payer, &[ix], &[&wallet]);
        assert_eq!(custom_error(&result), Some(TokenError::NoMemo as u32));
        assert_eq!(token_balance(&w, &w.treasury), 0);
    }

    #[test]
    fn pay_writes_the_memo_and_moves_the_tokens() {
        let mut w = world();
        let (wallet, account) = customer(&mut w, 1_000_000);
        let result = pay(&mut w, &wallet, account, 250_000, "INV-2027-0042");
        result.as_ref().expect("pay");
        // The Memo program logs the signers, then the length and the text of the memo.
        let log = logs(&result);
        let memo_line = log
            .iter()
            .position(|line| line == "Program log: Memo (len 13)")
            .expect("the Memo program logged the length");
        assert_eq!(log[memo_line + 1], "Program log: INV-2027-0042");
        assert!(log[..memo_line].contains(&format!("Program log: {}", wallet.pubkey())));
        assert_eq!(token_balance(&w, &account), 750_000);
        assert_eq!(token_balance(&w, &w.treasury), 250_000);
        let record = merchant_record(&w);
        assert_eq!((record.payments, record.received), (1, 250_000));
    }

    #[test]
    fn payments_accumulate_in_the_merchant_record() {
        let mut w = world();
        let (alice, alice_tokens) = customer(&mut w, 1_000_000);
        let (bob, bob_tokens) = customer(&mut w, 500_000);
        pay(&mut w, &alice, alice_tokens, 300_000, "INV-1").expect("alice pays");
        pay(&mut w, &bob, bob_tokens, 500_000, "INV-2").expect("bob pays all he has");
        pay(&mut w, &alice, alice_tokens, 1, "INV-3").expect("alice pays again");
        let record = merchant_record(&w);
        assert_eq!((record.payments, record.received), (3, 800_001));
        assert_eq!(token_balance(&w, &w.treasury), 800_001);
        assert_eq!(token_balance(&w, &bob_tokens), 0);
    }

    #[test]
    fn a_payment_needs_a_reference_of_at_most_64_bytes() {
        let mut w = world();
        let (wallet, account) = customer(&mut w, 1_000_000);
        let empty = pay(&mut w, &wallet, account, 10, "");
        assert_eq!(
            custom_error(&empty),
            Some(u32::from(PayError::EmptyReference))
        );
        let long = "x".repeat(MAX_REFERENCE_LEN + 1);
        let too_long = pay(&mut w, &wallet, account, 10, &long);
        assert_eq!(
            custom_error(&too_long),
            Some(u32::from(PayError::ReferenceTooLong))
        );
        let exact = "y".repeat(MAX_REFERENCE_LEN);
        pay(&mut w, &wallet, account, 10, &exact).expect("64 bytes are fine");
        assert_eq!(token_balance(&w, &w.treasury), 10);
    }

    #[test]
    fn the_memo_must_be_the_instruction_right_before_the_transfer() {
        let mut w = world();
        let (wallet, account) = customer(&mut w, 1_000_000);
        let memo = anchor_spl::memo::spl_memo::build_memo(
            &anchor_spl::memo::ID,
            b"INV-7",
            &[&wallet.pubkey()],
        );
        let transfer = direct_transfer(&w, &wallet, account, 100);
        // Something else between the memo and the transfer: the memo no longer counts.
        let filler = anchor_lang::solana_program::system_instruction::transfer(
            &w.payer.pubkey(),
            &wallet.pubkey(),
            1,
        );
        let result = send(
            &mut w.svm,
            &w.payer,
            &[memo.clone(), filler, transfer.clone()],
            &[&wallet],
        );
        assert_eq!(custom_error(&result), Some(TokenError::NoMemo as u32));
        // Memo first, transfer second: accepted.
        send(&mut w.svm, &w.payer, &[memo, transfer], &[&wallet]).expect("memo then transfer");
        assert_eq!(token_balance(&w, &w.treasury), 100);
    }

    #[test]
    fn payments_go_only_to_the_treasury_of_the_named_merchant() {
        let mut w = world();
        let (wallet, account) = customer(&mut w, 1_000_000);
        // A second merchant, with its own treasury.
        let other_owner = funded_keypair(&mut w.svm, 1_000_000_000);
        let other = register(&mut w.svm, &w.payer, &other_owner, &w.mint);
        let mut ix = pay_ix(&w, &wallet.pubkey(), account, 10, "INV-9");
        ix.accounts[4].pubkey = token_account(&other, &w.mint);
        let result = send(&mut w.svm, &w.payer, &[ix], &[&wallet]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(token_balance(&w, &token_account(&other, &w.mint)), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `MemoTransfer` does not read a memo from the transfer; it looks at the instruction that the
runtime processed just before (`get_processed_sibling_instruction`), so what counts is the order of the
CPIs your program makes. The program therefore writes the memo itself, then transfers, and validates the
reference first so that a bad reference fails before any CPI. Enabling the extension needs two steps because
an associated token account is created without it: `reallocate` grows the account, then the owner (here a
PDA, so the program signs) switches the requirement on. The memo program logs the reference, which is
what indexers read; the payer signs the memo, so the log names who attached the reference.

**Rust concepts:** Anchor CPI contexts (`CpiContext::new`, `new_with_signer`, `with_remaining_accounts`),
[`reallocate`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token_2022/fn.reallocate.html) and
[`transfer_checked`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token_2022/fn.transfer_checked.html) from `anchor_spl::token_2022`,
`checked_add` with `ok_or`, `String::len` counts bytes.

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::memo::{self, BuildMemo, Memo};
use anchor_spl::token_2022::spl_token_2022::extension::ExtensionType;
use anchor_spl::token_2022::{self, Token2022};
use anchor_spl::token_interface::{
    memo_transfer_initialize, MemoTransfer, Mint, TokenAccount, TransferChecked,
};

declare_id!("66FggBYvdMEWDz8xTaW38RMBkg6pyUUA3WV2CUKHq5fr");

/// The longest payment reference, in bytes.
pub const MAX_REFERENCE_LEN: usize = 64;

#[program]
pub mod p1117_memo_required_incoming_payments {
    use super::*;

    pub fn register_merchant(ctx: Context<RegisterMerchant>) -> Result<()> {
        let a = ctx.accounts;
        a.merchant.set_inner(Merchant {
            owner: a.owner.key(),
            mint: a.mint.key(),
            treasury: a.treasury.key(),
            payments: 0,
            received: 0,
            bump: ctx.bumps.merchant,
        });
        let owner = a.owner.key();
        let mint = a.mint.key();
        let signer_seeds: &[&[u8]] = &[
            b"merchant",
            owner.as_ref(),
            mint.as_ref(),
            &[a.merchant.bump],
        ];
        token_2022::reallocate(
            CpiContext::new_with_signer(
                a.token_program.key(),
                token_2022::Reallocate {
                    account: a.treasury.to_account_info(),
                    payer: a.owner.to_account_info(),
                    system_program: a.system_program.to_account_info(),
                    authority: a.merchant.to_account_info(),
                },
                &[signer_seeds],
            ),
            &[ExtensionType::MemoTransfer],
        )?;
        memo_transfer_initialize(CpiContext::new_with_signer(
            a.token_program.key(),
            MemoTransfer {
                token_program_id: a.token_program.to_account_info(),
                account: a.treasury.to_account_info(),
                owner: a.merchant.to_account_info(),
            },
            &[signer_seeds],
        ))
    }

    pub fn pay(ctx: Context<Pay>, amount: u64, reference: String) -> Result<()> {
        require!(!reference.is_empty(), PayError::EmptyReference);
        require!(
            reference.len() <= MAX_REFERENCE_LEN,
            PayError::ReferenceTooLong
        );
        let a = ctx.accounts;
        memo::build_memo(
            CpiContext::new(a.memo_program.key(), BuildMemo {})
                .with_remaining_accounts(vec![a.payer.to_account_info()]),
            reference.as_bytes(),
        )?;
        token_2022::transfer_checked(
            CpiContext::new(
                a.token_program.key(),
                TransferChecked {
                    from: a.payer_tokens.to_account_info(),
                    mint: a.mint.to_account_info(),
                    to: a.treasury.to_account_info(),
                    authority: a.payer.to_account_info(),
                },
            ),
            amount,
            a.mint.decimals,
        )?;
        a.merchant.payments = a
            .merchant
            .payments
            .checked_add(1)
            .ok_or(PayError::Overflow)?;
        a.merchant.received = a
            .merchant
            .received
            .checked_add(amount)
            .ok_or(PayError::Overflow)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct RegisterMerchant<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = 8 + Merchant::INIT_SPACE,
        seeds = [b"merchant", owner.key().as_ref(), mint.key().as_ref()],
        bump
    )]
    pub merchant: Account<'info, Merchant>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    /// The merchant's associated token account: owned by the `merchant` PDA.
    #[account(
        init,
        payer = owner,
        associated_token::mint = mint,
        associated_token::authority = merchant,
        associated_token::token_program = token_program
    )]
    pub treasury: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Program<'info, Token2022>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Pay<'info> {
    pub payer: Signer<'info>,
    #[account(mut, has_one = mint, has_one = treasury)]
    pub merchant: Account<'info, Merchant>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = payer,
        token::token_program = token_program
    )]
    pub payer_tokens: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub treasury: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Program<'info, Token2022>,
    pub memo_program: Program<'info, Memo>,
}

#[account]
#[derive(InitSpace)]
pub struct Merchant {
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub treasury: Pubkey,
    /// Number of payments received.
    pub payments: u64,
    /// Total received, in base units of the mint.
    pub received: u64,
    pub bump: u8,
}

#[error_code]
pub enum PayError {
    #[msg("a payment needs a reference")]
    EmptyReference,
    #[msg("the reference is longer than MAX_REFERENCE_LEN bytes")]
    ReferenceTooLong,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1117_memo_required_incoming_payments/src/lib.rs`](../anchor/solutions/p1117_memo_required_incoming_payments/src/lib.rs)

</details>
