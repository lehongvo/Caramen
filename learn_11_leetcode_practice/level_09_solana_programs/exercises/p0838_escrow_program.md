# Problem 0838: Escrow Program

- **Difficulty:** Medium
- **Topics:** Anchor, escrow, PDA vault, SPL token CPI, `invoke_signed`, `has_one`, `close`, LiteSVM
- **Source:** Original. Read [Anchor: CPIs](https://www.anchor-lang.com/docs/basics/cpi),
  [Anchor: PDAs](https://www.anchor-lang.com/docs/basics/pda) and
  [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints).

## Real-world context

**From job descriptions:** An Upwork listing for a Rust blockchain engineer on a verification and
escrow marketplace asks for "Strong Rust programming skills, including ownership, borrowing, and lifetimes"
([Upwork: Rust Blockchain Engineer, Verification/Escrow Marketplace](https://www.upwork.com/freelance-jobs/apply/Rust-Blockchain-Engineer-Verification-Escrow-Marketplace_~022113633810982208774/)).

An escrow is the classic first DeFi program in Anchor interviews and take-home assessments: two token
transfers that must happen together, a PDA that owns the locked funds, and accounts that must be
closed. Reviewers check that a wrong maker, a wrong mint or a replay cannot redirect the funds.

## Problem

A maker locks `deposit` tokens of mint A in an escrow and asks for `receive` tokens of mint B in
return. Any taker can accept the offer; the maker can cancel it at any time before. Accounts:

- `Escrow { maker, mint_a, mint_b, seed, receive, bump }`: a PDA with seeds
  `[b"escrow", maker, seed.to_le_bytes()]`. The `seed` lets one maker have many open offers.
- the vault: the associated token account of the `escrow` PDA for mint A. It holds the deposit.

The Accounts structs are given (token accounts are checked with `associated_token::...`
constraints, and every token account of the exchange must already exist). You write:

1. `initialize(seed, deposit, receive)`: fail with `EscrowError::SameMint` when `mint_a` equals
   `mint_b`, then with `EscrowError::ZeroAmount` when `deposit` or `receive` is 0. Otherwise store
   the `Escrow` (including the bump Anchor found) and move `deposit` tokens from `maker_ata_a` to
   the vault.
2. `exchange()`: the taker pays exactly `escrow.receive` tokens of mint B from `taker_ata_b` to
   `maker_ata_b`, then receives **everything that is in the vault** (not a stored amount) in
   `taker_ata_a`. The vault token account is then closed, its rent going to the maker. The escrow
   account is closed to the maker by Anchor.
3. `cancel()`: send everything in the vault back to `maker_ata_a`, close the vault (rent to the
   maker); Anchor closes the escrow to the maker.
4. In the starter, the `escrow` field of `Exchange` and `Cancel` has only `#[account(mut)]`. Declare
   the real constraints: `close = maker`, `has_one = maker`, `has_one = mint_a` (and
   `has_one = mint_b` in `Exchange`), and the PDA check `seeds = [...], bump = escrow.bump`. Use
   `escrow.maker` (the stored key, not the `maker` account passed in) as the seed, so that a wrong
   maker is reported by `has_one` alone: `anchor_lang::error::ErrorCode::ConstraintHasOne`.

The tests build real transactions and run them in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
maker has 1_000 A, taker has 500 B.
initialize(seed = 1, deposit = 400, receive = 100)
    -> maker 600 A, vault 400 A
exchange()
    -> taker 400 A and 400 B (500 minus the 100 paid), maker 100 B, vault and escrow closed
(instead) cancel()
    -> maker 1_000 A again, vault and escrow closed

someone else signs `cancel` for the maker's escrow  -> error ConstraintHasOne (2001)
taker holds only 50 B                               -> token error InsufficientFunds (1), nothing moves
initialize(.., deposit = 0, ..)                     -> error ZeroAmount (6001)
```

## Constraints

- Anyone can send tokens to the vault (it is a public associated token address). A donation must
  not block `exchange` or `cancel`, so never assume the vault holds exactly the deposit.
- A failed instruction must leave every balance and account as it was.
- Do not change the account structs (except the two `escrow` attribute lines), the instruction
  signatures or the tests.

## Hints

1. Use `token::transfer(CpiContext::new(token_program.key(), Transfer { from, to, authority }), amount)`
   for transfers the user signs, and `CpiContext::new_with_signer(..., signer_seeds)` when the
   escrow PDA is the authority.
2. The signer seeds are `&[&[b"escrow", escrow.maker.as_ref(), &escrow.seed.to_le_bytes(), &[escrow.bump]]]`.
   Build the `seed.to_le_bytes()` array in a local variable so that it lives long enough.
3. `token::close_account` needs the vault as `account`, the maker as `destination` and the escrow
   as `authority`. A token account can only be closed when its balance is 0.

## Starter code

Write your code in [`anchor/practice/p0838_escrow_program/src/lib.rs`](../anchor/practice/p0838_escrow_program/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0838_escrow_program/Cargo.toml
cargo test -p p0838_escrow_program_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, CloseAccount, Mint, Token, TokenAccount, Transfer};

declare_id!("8LSwRGMjpx2du47RF9C1SgbApWwBHZnHMtrrcPkpbsU2");

#[program]
pub mod p0838_escrow_program {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        seed: u64,
        deposit: u64,
        receive: u64,
    ) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn exchange(ctx: Context<Exchange>) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn cancel(ctx: Context<Cancel>) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
#[instruction(seed: u64)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub maker: Signer<'info>,
    pub mint_a: Account<'info, Mint>,
    pub mint_b: Account<'info, Mint>,
    #[account(mut, associated_token::mint = mint_a, associated_token::authority = maker)]
    pub maker_ata_a: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = maker,
        space = 8 + Escrow::INIT_SPACE,
        seeds = [b"escrow", maker.key().as_ref(), seed.to_le_bytes().as_ref()],
        bump
    )]
    pub escrow: Account<'info, Escrow>,
    #[account(
        init,
        payer = maker,
        associated_token::mint = mint_a,
        associated_token::authority = escrow
    )]
    pub vault: Account<'info, TokenAccount>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Exchange<'info> {
    #[account(mut)]
    pub taker: Signer<'info>,
    #[account(mut)]
    pub maker: SystemAccount<'info>,
    pub mint_a: Account<'info, Mint>,
    pub mint_b: Account<'info, Mint>,
    #[account(mut)]
    pub escrow: Account<'info, Escrow>,
    #[account(mut, associated_token::mint = mint_a, associated_token::authority = escrow)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, associated_token::mint = mint_a, associated_token::authority = taker)]
    pub taker_ata_a: Account<'info, TokenAccount>,
    #[account(mut, associated_token::mint = mint_b, associated_token::authority = taker)]
    pub taker_ata_b: Account<'info, TokenAccount>,
    #[account(mut, associated_token::mint = mint_b, associated_token::authority = maker)]
    pub maker_ata_b: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Cancel<'info> {
    #[account(mut)]
    pub maker: Signer<'info>,
    pub mint_a: Account<'info, Mint>,
    #[account(mut)]
    pub escrow: Account<'info, Escrow>,
    #[account(mut, associated_token::mint = mint_a, associated_token::authority = escrow)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, associated_token::mint = mint_a, associated_token::authority = maker)]
    pub maker_ata_a: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Escrow {
    pub maker: Pubkey,
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    pub seed: u64,
    /// Tokens of mint B the maker wants.
    pub receive: u64,
    pub bump: u8,
}

#[error_code]
pub enum EscrowError {
    #[msg("the two mints of an offer must differ")]
    SameMint,
    #[msg("deposit and receive amounts must be greater than zero")]
    ZeroAmount,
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
    use anchor_spl::associated_token::get_associated_token_address;
    use test_utils::token::{
        get_spl_account, spl_token::state::Account as SplAccount, CreateAssociatedTokenAccount,
        CreateMint, MintTo,
    };
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const SPL_TOKEN: Pubkey = anchor_spl::token::ID;
    const ATA_PROGRAM: Pubkey = anchor_spl::associated_token::ID;

    /// Two mints, a maker with 1_000 of mint A and a taker with 500 of mint B; every token
    /// account exists. `payer` is the mint authority of both mints.
    struct Market {
        payer: Keypair,
        maker: Keypair,
        taker: Keypair,
        mint_a: Pubkey,
        mint_b: Pubkey,
    }

    fn ata(owner: &Pubkey, mint: &Pubkey) -> Pubkey {
        get_associated_token_address(owner, mint)
    }

    fn balance(svm: &LiteSVM, token_account: Pubkey) -> u64 {
        get_spl_account::<SplAccount>(svm, &token_account)
            .expect("a token account")
            .amount
    }

    fn lamports(svm: &LiteSVM, address: &Pubkey) -> u64 {
        svm.get_account(address).map_or(0, |a| a.lamports)
    }

    fn create_ata(svm: &mut LiteSVM, payer: &Keypair, owner: &Pubkey, mint: &Pubkey) {
        CreateAssociatedTokenAccount::new(svm, payer, mint)
            .owner(owner)
            .send()
            .expect("create ata");
    }

    fn mint_to(svm: &mut LiteSVM, m: &Market, mint: &Pubkey, owner: &Pubkey, amount: u64) {
        MintTo::new(svm, &m.payer, mint, &ata(owner, mint), amount)
            .send()
            .expect("mint_to");
    }

    fn market() -> (LiteSVM, Market) {
        let (mut svm, payer) = test_utils::setup!(ID);
        let mint_a = CreateMint::new(&mut svm, &payer)
            .decimals(6)
            .send()
            .expect("mint a");
        let mint_b = CreateMint::new(&mut svm, &payer)
            .decimals(6)
            .send()
            .expect("mint b");
        let maker = funded_keypair(&mut svm, 10_000_000_000);
        let taker = funded_keypair(&mut svm, 10_000_000_000);
        for owner in [maker.pubkey(), taker.pubkey()] {
            create_ata(&mut svm, &payer, &owner, &mint_a);
            create_ata(&mut svm, &payer, &owner, &mint_b);
        }
        let m = Market {
            payer,
            maker,
            taker,
            mint_a,
            mint_b,
        };
        mint_to(&mut svm, &m, &mint_a, &m.maker.pubkey(), 1_000);
        mint_to(&mut svm, &m, &mint_b, &m.taker.pubkey(), 500);
        (svm, m)
    }

    fn escrow_address(maker: &Pubkey, seed: u64) -> Pubkey {
        Pubkey::find_program_address(&[b"escrow", maker.as_ref(), &seed.to_le_bytes()], &ID).0
    }

    fn initialize(
        svm: &mut LiteSVM,
        m: &Market,
        seed: u64,
        deposit: u64,
        receive: u64,
    ) -> TransactionResult {
        initialize_with(svm, m, seed, deposit, receive, m.mint_a, m.mint_b)
    }

    fn initialize_with(
        svm: &mut LiteSVM,
        m: &Market,
        seed: u64,
        deposit: u64,
        receive: u64,
        mint_a: Pubkey,
        mint_b: Pubkey,
    ) -> TransactionResult {
        let maker = m.maker.pubkey();
        let escrow = escrow_address(&maker, seed);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                maker,
                mint_a,
                mint_b,
                maker_ata_a: ata(&maker, &mint_a),
                escrow,
                vault: ata(&escrow, &mint_a),
                associated_token_program: ATA_PROGRAM,
                token_program: SPL_TOKEN,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize {
                seed,
                deposit,
                receive,
            }
            .data(),
        };
        send(svm, &m.maker, &[ix], &[])
    }

    /// The accounts of an honest `exchange` of the maker's offer `seed` by `taker`.
    fn exchange_accounts(m: &Market, taker: &Pubkey, seed: u64) -> accounts::Exchange {
        let maker = m.maker.pubkey();
        let escrow = escrow_address(&maker, seed);
        accounts::Exchange {
            taker: *taker,
            maker,
            mint_a: m.mint_a,
            mint_b: m.mint_b,
            escrow,
            vault: ata(&escrow, &m.mint_a),
            taker_ata_a: ata(taker, &m.mint_a),
            taker_ata_b: ata(taker, &m.mint_b),
            maker_ata_b: ata(&maker, &m.mint_b),
            token_program: SPL_TOKEN,
        }
    }

    fn exchange(
        svm: &mut LiteSVM,
        taker: &Keypair,
        accounts: accounts::Exchange,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts.to_account_metas(None),
            data: instruction::Exchange {}.data(),
        };
        send(svm, taker, &[ix], &[])
    }

    /// The accounts of a `cancel` signed by `signer` for the offer `seed` of `maker`.
    fn cancel_accounts(m: &Market, signer: &Pubkey, maker: &Pubkey, seed: u64) -> accounts::Cancel {
        let escrow = escrow_address(maker, seed);
        accounts::Cancel {
            maker: *signer,
            mint_a: m.mint_a,
            escrow,
            vault: ata(&escrow, &m.mint_a),
            maker_ata_a: ata(signer, &m.mint_a),
            token_program: SPL_TOKEN,
        }
    }

    fn cancel(
        svm: &mut LiteSVM,
        signer: &Keypair,
        accounts: accounts::Cancel,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts.to_account_metas(None),
            data: instruction::Cancel {}.data(),
        };
        send(svm, signer, &[ix], &[])
    }

    /// A funded wallet with token accounts for both mints, holding 500 of mint B.
    fn attacker(svm: &mut LiteSVM, m: &Market) -> Keypair {
        let attacker = funded_keypair(svm, 1_000_000_000);
        create_ata(svm, &m.payer, &attacker.pubkey(), &m.mint_a);
        create_ata(svm, &m.payer, &attacker.pubkey(), &m.mint_b);
        mint_to(svm, m, &m.mint_b, &attacker.pubkey(), 500);
        attacker
    }

    #[test]
    fn initialize_locks_the_deposit_in_the_vault() {
        let (mut svm, m) = market();
        initialize(&mut svm, &m, 1, 400, 100).expect("initialize");
        let maker = m.maker.pubkey();
        let (escrow, bump) =
            Pubkey::find_program_address(&[b"escrow", maker.as_ref(), &1u64.to_le_bytes()], &ID);
        assert_eq!(balance(&svm, ata(&maker, &m.mint_a)), 600);
        assert_eq!(balance(&svm, ata(&escrow, &m.mint_a)), 400);
        let data = svm.get_account(&escrow).expect("escrow account").data;
        let state = Escrow::try_deserialize(&mut data.as_slice()).expect("an Escrow");
        assert_eq!(state.maker, maker);
        assert_eq!(state.mint_a, m.mint_a);
        assert_eq!(state.mint_b, m.mint_b);
        assert_eq!((state.seed, state.receive, state.bump), (1, 100, bump));
    }

    #[test]
    fn exchange_swaps_both_sides_and_closes_everything() {
        let (mut svm, m) = market();
        initialize(&mut svm, &m, 1, 400, 100).expect("initialize");
        let maker = m.maker.pubkey();
        let taker = m.taker.pubkey();
        let escrow = escrow_address(&maker, 1);
        let vault = ata(&escrow, &m.mint_a);
        let rent_back = lamports(&svm, &escrow) + lamports(&svm, &vault);
        let maker_before = lamports(&svm, &maker);

        let accounts = exchange_accounts(&m, &taker, 1);
        exchange(&mut svm, &m.taker, accounts).expect("exchange");

        assert_eq!(balance(&svm, ata(&taker, &m.mint_a)), 400);
        assert_eq!(balance(&svm, ata(&taker, &m.mint_b)), 400);
        assert_eq!(balance(&svm, ata(&maker, &m.mint_b)), 100);
        assert_eq!(balance(&svm, ata(&maker, &m.mint_a)), 600);
        assert!(svm.get_account(&escrow).is_none(), "escrow closed");
        assert!(svm.get_account(&vault).is_none(), "vault closed");
        assert_eq!(
            lamports(&svm, &maker) - maker_before,
            rent_back,
            "the maker gets the rent of both accounts back (the taker paid the fee)"
        );
    }

    #[test]
    fn cancel_returns_the_deposit_and_closes_everything() {
        let (mut svm, m) = market();
        initialize(&mut svm, &m, 7, 1_000, 100).expect("initialize");
        let maker = m.maker.pubkey();
        let escrow = escrow_address(&maker, 7);
        let vault = ata(&escrow, &m.mint_a);
        assert_eq!(balance(&svm, ata(&maker, &m.mint_a)), 0);
        let rent_back = lamports(&svm, &escrow) + lamports(&svm, &vault);
        let before = lamports(&svm, &maker);

        let accounts = cancel_accounts(&m, &maker, &maker, 7);
        cancel(&mut svm, &m.maker, accounts).expect("cancel");

        assert_eq!(balance(&svm, ata(&maker, &m.mint_a)), 1_000);
        assert!(svm.get_account(&escrow).is_none(), "escrow closed");
        assert!(svm.get_account(&vault).is_none(), "vault closed");
        // The maker paid the fee of the transaction (one signature: 5_000 lamports).
        assert_eq!(lamports(&svm, &maker) + 5_000, before + rent_back);
    }

    #[test]
    fn a_closed_offer_cannot_be_exchanged_again() {
        let (mut svm, m) = market();
        initialize(&mut svm, &m, 1, 400, 100).expect("initialize");
        let taker = m.taker.pubkey();
        exchange(&mut svm, &m.taker, exchange_accounts(&m, &taker, 1)).expect("first exchange");
        let replay = exchange(&mut svm, &m.taker, exchange_accounts(&m, &taker, 1));
        assert_eq!(
            custom_error(&replay),
            Some(anchor_lang::error::ErrorCode::AccountNotInitialized as u32)
        );
        assert_eq!(balance(&svm, ata(&taker, &m.mint_b)), 400);
    }

    #[test]
    fn only_the_maker_can_cancel() {
        let (mut svm, m) = market();
        initialize(&mut svm, &m, 1, 400, 100).expect("initialize");
        let maker = m.maker.pubkey();
        let thief = funded_keypair(&mut svm, 1_000_000_000);
        create_ata(&mut svm, &m.payer, &thief.pubkey(), &m.mint_a);
        // The thief signs in the `maker` position of the real escrow and asks for the tokens in their wallet.
        let accounts = cancel_accounts(&m, &thief.pubkey(), &maker, 1);
        let result = cancel(&mut svm, &thief, accounts);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(
            balance(&svm, ata(&escrow_address(&maker, 1), &m.mint_a)),
            400
        );
        assert_eq!(balance(&svm, ata(&thief.pubkey(), &m.mint_a)), 0);
    }

    #[test]
    fn exchange_rejects_a_fake_maker_that_would_collect_the_payment() {
        let (mut svm, m) = market();
        initialize(&mut svm, &m, 1, 400, 100).expect("initialize");
        let attacker = attacker(&mut svm, &m);
        // The attacker names themselves as the maker, so the 100 B they pay come back to them.
        let mut accounts = exchange_accounts(&m, &attacker.pubkey(), 1);
        accounts.maker = attacker.pubkey();
        accounts.maker_ata_b = ata(&attacker.pubkey(), &m.mint_b);
        let result = exchange(&mut svm, &attacker, accounts);
        // The attacker's token account for B now sits in two mutable slots, so Anchor 1.x rejects
        // the duplicate (2040) before `has_one` runs (2001). Either error stops the attack.
        let has_one = anchor_lang::error::ErrorCode::ConstraintHasOne as u32;
        let duplicate = anchor_lang::error::ErrorCode::ConstraintDuplicateMutableAccount as u32;
        let code = custom_error(&result);
        assert!(
            code == Some(has_one) || code == Some(duplicate),
            "expected {has_one} or {duplicate}, got {code:?}"
        );
        assert_eq!(
            balance(&svm, ata(&escrow_address(&m.maker.pubkey(), 1), &m.mint_a)),
            400
        );
        assert_eq!(balance(&svm, ata(&attacker.pubkey(), &m.mint_a)), 0);
    }

    #[test]
    fn exchange_rejects_a_different_mint_b() {
        let (mut svm, m) = market();
        initialize(&mut svm, &m, 1, 400, 100).expect("initialize");
        let junk = CreateMint::new(&mut svm, &m.payer)
            .send()
            .expect("junk mint");
        let (taker, maker) = (m.taker.pubkey(), m.maker.pubkey());
        create_ata(&mut svm, &m.payer, &taker, &junk);
        create_ata(&mut svm, &m.payer, &maker, &junk);
        mint_to(&mut svm, &m, &junk, &taker, 500);
        // Pay with a worthless token instead of mint B.
        let mut accounts = exchange_accounts(&m, &taker, 1);
        accounts.mint_b = junk;
        accounts.taker_ata_b = ata(&taker, &junk);
        accounts.maker_ata_b = ata(&maker, &junk);
        let result = exchange(&mut svm, &m.taker, accounts);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
    }

    #[test]
    fn a_failed_payment_leaves_everything_untouched() {
        let (mut svm, m) = market();
        initialize(&mut svm, &m, 1, 400, 600).expect("initialize");
        // The taker holds 500 B but the maker wants 600.
        let taker = m.taker.pubkey();
        let result = exchange(&mut svm, &m.taker, exchange_accounts(&m, &taker, 1));
        assert_eq!(
            custom_error(&result),
            Some(1),
            "SPL Token: InsufficientFunds"
        );
        let escrow = escrow_address(&m.maker.pubkey(), 1);
        assert_eq!(balance(&svm, ata(&escrow, &m.mint_a)), 400);
        assert_eq!(balance(&svm, ata(&taker, &m.mint_b)), 500);
        assert_eq!(balance(&svm, ata(&taker, &m.mint_a)), 0);
        assert!(svm.get_account(&escrow).is_some());
    }

    #[test]
    fn a_donation_to_the_vault_cannot_block_exchange_or_cancel() {
        let (mut svm, m) = market();
        let maker = m.maker.pubkey();
        initialize(&mut svm, &m, 1, 400, 100).expect("first offer");
        initialize(&mut svm, &m, 2, 100, 50).expect("second offer");
        for seed in [1, 2] {
            mint_to(&mut svm, &m, &m.mint_a, &escrow_address(&maker, seed), 7);
        }
        let taker = m.taker.pubkey();
        exchange(&mut svm, &m.taker, exchange_accounts(&m, &taker, 1))
            .expect("exchange despite the donation");
        assert_eq!(balance(&svm, ata(&taker, &m.mint_a)), 407);

        let accounts = cancel_accounts(&m, &maker, &maker, 2);
        cancel(&mut svm, &m.maker, accounts).expect("cancel despite the donation");
        assert_eq!(balance(&svm, ata(&maker, &m.mint_a)), 500 + 107);
    }

    #[test]
    fn one_maker_can_keep_several_offers_open() {
        let (mut svm, m) = market();
        let (maker, taker) = (m.maker.pubkey(), m.taker.pubkey());
        initialize(&mut svm, &m, 1, 300, 10).expect("offer 1");
        initialize(&mut svm, &m, 2, 200, 20).expect("offer 2");
        assert_ne!(escrow_address(&maker, 1), escrow_address(&maker, 2));
        exchange(&mut svm, &m.taker, exchange_accounts(&m, &taker, 2)).expect("take offer 2");
        assert_eq!(balance(&svm, ata(&taker, &m.mint_a)), 200);
        assert_eq!(balance(&svm, ata(&taker, &m.mint_b)), 480);
        assert_eq!(
            balance(&svm, ata(&escrow_address(&maker, 1), &m.mint_a)),
            300
        );
    }

    #[test]
    fn rejects_zero_amounts_and_identical_mints() {
        let (mut svm, m) = market();
        let result = initialize(&mut svm, &m, 1, 0, 100);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(EscrowError::ZeroAmount))
        );
        let result = initialize(&mut svm, &m, 1, 100, 0);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(EscrowError::ZeroAmount))
        );
        let result = initialize_with(&mut svm, &m, 1, 100, 100, m.mint_a, m.mint_a);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(EscrowError::SameMint))
        );
        assert!(svm
            .get_account(&escrow_address(&m.maker.pubkey(), 1))
            .is_none());
        assert_eq!(balance(&svm, ata(&m.maker.pubkey(), &m.mint_a)), 1_000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The vault belongs to the escrow PDA, so only this program can move the funds, by signing
with the PDA's seeds. `exchange` is two transfers and a close in one instruction, so either
everything happens or the whole transaction is rolled back (the failed-payment test shows it).
The `has_one` constraints bind the escrow to its maker and mints: without `has_one = maker` a
taker could pass their own wallet as the "maker" and pay themselves. The seeds use the key stored
in the escrow, so a wrong maker fails exactly one check. The vault is drained with `vault.amount`
rather than a stored number: a donation of one token would otherwise leave the vault non-empty and
make `close_account` fail forever (a griefing attack).

**Rust concepts:** `CpiContext` and signer seeds (`&[&[&[u8]]]`), temporaries and lifetimes of
`to_le_bytes()`, `set_inner`, Anchor `Result`/`require!`, account constraints as the first line of
defence.

```rust
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, CloseAccount, Mint, Token, TokenAccount, Transfer};

declare_id!("8LSwRGMjpx2du47RF9C1SgbApWwBHZnHMtrrcPkpbsU2");

#[program]
pub mod p0838_escrow_program {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        seed: u64,
        deposit: u64,
        receive: u64,
    ) -> Result<()> {
        require_keys_neq!(
            ctx.accounts.mint_a.key(),
            ctx.accounts.mint_b.key(),
            EscrowError::SameMint
        );
        require!(deposit > 0 && receive > 0, EscrowError::ZeroAmount);
        ctx.accounts.escrow.set_inner(Escrow {
            maker: ctx.accounts.maker.key(),
            mint_a: ctx.accounts.mint_a.key(),
            mint_b: ctx.accounts.mint_b.key(),
            seed,
            receive,
            bump: ctx.bumps.escrow,
        });
        token::transfer(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                Transfer {
                    from: ctx.accounts.maker_ata_a.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                    authority: ctx.accounts.maker.to_account_info(),
                },
            ),
            deposit,
        )
    }

    pub fn exchange(ctx: Context<Exchange>) -> Result<()> {
        let escrow = &ctx.accounts.escrow;
        let seed = escrow.seed.to_le_bytes();
        let signer_seeds: &[&[&[u8]]] =
            &[&[b"escrow", escrow.maker.as_ref(), &seed, &[escrow.bump]]];

        token::transfer(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                Transfer {
                    from: ctx.accounts.taker_ata_b.to_account_info(),
                    to: ctx.accounts.maker_ata_b.to_account_info(),
                    authority: ctx.accounts.taker.to_account_info(),
                },
            ),
            escrow.receive,
        )?;
        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.key(),
                Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.taker_ata_a.to_account_info(),
                    authority: ctx.accounts.escrow.to_account_info(),
                },
                signer_seeds,
            ),
            ctx.accounts.vault.amount,
        )?;
        token::close_account(CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            CloseAccount {
                account: ctx.accounts.vault.to_account_info(),
                destination: ctx.accounts.maker.to_account_info(),
                authority: ctx.accounts.escrow.to_account_info(),
            },
            signer_seeds,
        ))
    }

    pub fn cancel(ctx: Context<Cancel>) -> Result<()> {
        let escrow = &ctx.accounts.escrow;
        let seed = escrow.seed.to_le_bytes();
        let signer_seeds: &[&[&[u8]]] =
            &[&[b"escrow", escrow.maker.as_ref(), &seed, &[escrow.bump]]];

        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.key(),
                Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.maker_ata_a.to_account_info(),
                    authority: ctx.accounts.escrow.to_account_info(),
                },
                signer_seeds,
            ),
            ctx.accounts.vault.amount,
        )?;
        token::close_account(CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            CloseAccount {
                account: ctx.accounts.vault.to_account_info(),
                destination: ctx.accounts.maker.to_account_info(),
                authority: ctx.accounts.escrow.to_account_info(),
            },
            signer_seeds,
        ))
    }
}

#[derive(Accounts)]
#[instruction(seed: u64)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub maker: Signer<'info>,
    pub mint_a: Account<'info, Mint>,
    pub mint_b: Account<'info, Mint>,
    #[account(mut, associated_token::mint = mint_a, associated_token::authority = maker)]
    pub maker_ata_a: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = maker,
        space = 8 + Escrow::INIT_SPACE,
        seeds = [b"escrow", maker.key().as_ref(), seed.to_le_bytes().as_ref()],
        bump
    )]
    pub escrow: Account<'info, Escrow>,
    #[account(
        init,
        payer = maker,
        associated_token::mint = mint_a,
        associated_token::authority = escrow
    )]
    pub vault: Account<'info, TokenAccount>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Exchange<'info> {
    #[account(mut)]
    pub taker: Signer<'info>,
    #[account(mut)]
    pub maker: SystemAccount<'info>,
    pub mint_a: Account<'info, Mint>,
    pub mint_b: Account<'info, Mint>,
    #[account(
        mut,
        close = maker,
        has_one = maker,
        has_one = mint_a,
        has_one = mint_b,
        seeds = [b"escrow", escrow.maker.as_ref(), escrow.seed.to_le_bytes().as_ref()],
        bump = escrow.bump
    )]
    pub escrow: Account<'info, Escrow>,
    #[account(mut, associated_token::mint = mint_a, associated_token::authority = escrow)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, associated_token::mint = mint_a, associated_token::authority = taker)]
    pub taker_ata_a: Account<'info, TokenAccount>,
    #[account(mut, associated_token::mint = mint_b, associated_token::authority = taker)]
    pub taker_ata_b: Account<'info, TokenAccount>,
    #[account(mut, associated_token::mint = mint_b, associated_token::authority = maker)]
    pub maker_ata_b: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Cancel<'info> {
    #[account(mut)]
    pub maker: Signer<'info>,
    pub mint_a: Account<'info, Mint>,
    #[account(
        mut,
        close = maker,
        has_one = maker,
        has_one = mint_a,
        seeds = [b"escrow", escrow.maker.as_ref(), escrow.seed.to_le_bytes().as_ref()],
        bump = escrow.bump
    )]
    pub escrow: Account<'info, Escrow>,
    #[account(mut, associated_token::mint = mint_a, associated_token::authority = escrow)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, associated_token::mint = mint_a, associated_token::authority = maker)]
    pub maker_ata_a: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Escrow {
    pub maker: Pubkey,
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    pub seed: u64,
    /// Tokens of mint B the maker wants.
    pub receive: u64,
    pub bump: u8,
}

#[error_code]
pub enum EscrowError {
    #[msg("the two mints of an offer must differ")]
    SameMint,
    #[msg("deposit and receive amounts must be greater than zero")]
    ZeroAmount,
}
```

Full tested solution: [`anchor/solutions/p0838_escrow_program/src/lib.rs`](../anchor/solutions/p0838_escrow_program/src/lib.rs)

</details>
