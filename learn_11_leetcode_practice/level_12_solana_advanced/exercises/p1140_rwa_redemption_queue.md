# Problem 1140: A Tokenised Fund's Redemption Queue

- **Difficulty:** Hard
- **Topics:** Anchor, SPL Token CPI, escrow, FIFO queue, NAV pricing, rounding, `close`, PDA signer, liquidity, LiteSVM
- **Source:** Original · [Anchor: CPIs](https://www.anchor-lang.com/docs/basics/cpi) · [`anchor_spl::token`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token/index.html)

## Real-world context

**From job descriptions:** R3's Senior Engineer, Solana role is to "Design and build Solana programs (Rust/Anchor) for vaults, lending markets, or related liquidity infrastructure." ([R3: Senior Engineer, Solana](https://careers.r3.com/jobs/8433229-senior-engineer-solana)).

Tokenised funds and money-market products on Solana let holders redeem shares for cash at a net
asset value (NAV) that the operator posts, and they cannot pay everybody at once, so redemptions
wait in a queue. The code that escrows shares, prices them at the posted NAV, burns them and pays
in order is the part of such a program that auditors read line by line.

## Problem

A fund has a **shares mint** and a **cash mint** (both SPL Token, any decimals; the NAV is quoted
in cash base units per `SHARE_UNIT` = 1_000_000 share base units). `Fund { operator, shares_mint,
cash_mint, nav, head, tail, bump }` (given) is the PDA `["fund", shares_mint]`. It owns two token
accounts, created by the given `initialize_fund`: the **escrow** (PDA `["escrow", fund]`, holds
shares waiting to be redeemed) and the **vault** (PDA `["vault", fund]`, holds the cash; the
operator funds it by minting or transferring cash into it). A redemption is a
`Request { fund, index, holder, payout_to, shares, bump }`, the PDA `["request", fund, index]`;
`tail` is the index the next request gets and `head` the index that is settled next. Four things
are yours:

- `payout_amount(shares, nav)`: `floor(shares * nav / SHARE_UNIT)` computed in `u128`;
  `FundError::Overflow` when the result does not fit in a `u64`.
- `post_nav(nav)` (operator signs, `has_one = operator` is given): `InvalidNav` when `nav` is 0;
  otherwise store it. A fund starts with `nav = 0`, "not posted".
- `request_redemption(shares)` (a holder signs): `ZeroAmount` when `shares` is 0. Move `shares` from
  the holder's share account into the escrow with a `transfer_checked` CPI, store the `Request` with
  `index = tail` and the holder's `payout_to` cash account (the given constraints already tie the
  accounts to the holder), and advance `tail` (`Overflow` if it cannot).
- `settle_next` (operator signs): settle the request that is passed in, at the **current** NAV, in
  this order: `NavNotPosted` when `nav` is 0; `OutOfOrder` unless `request.index == fund.head`;
  compute the payout; `InsufficientLiquidity` when the vault holds less than the payout. Then
  burn the request's `shares` from the escrow, pay the payout from the vault to `payout_to`
  (both with the fund PDA signing, `transfer_checked` for the cash) and advance `head`. The given
  `close = holder` returns the rent of the request account to the holder.

The queue is strict: a request that cannot be paid blocks the ones behind it. The tests run the
program in [LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) with two classic
SPL Token mints.

## Examples

```text
shares and cash have 6 decimals; NAV posted = 1_250_000 (1.25 cash per share)
payout_amount(100_000_000, 1_250_000) = 125_000_000      (100 shares -> 125 cash)
payout_amount(1, 999_999)             = 0                (rounds down)
payout_amount(u64::MAX, u64::MAX)     -> error Overflow (6005)

alice requests 100 shares, bob requests 50 shares        -> indexes 0 and 1, tail = 2
settle bob's request first                               -> error OutOfOrder (6003)
settle alice's request                                   -> escrow -100, supply -100 shares,
                                                            vault -125, alice +125 cash, head = 1
settle alice's request again                             -> the account is closed: error 3012
vault holds less than bob's payout                       -> error InsufficientLiquidity (6004),
                                                            nothing moves; works after a top-up
```

## Constraints

- Do not change the account structs, the instruction signatures or the tests.
- Round down: the fund never pays out more than `shares * nav / SHARE_UNIT`.
- A failed instruction changes nothing, and `settle_next` pays at the NAV in force when it runs,
  not the NAV of the day the request was made.

## Hints

1. `u128::from(shares) * u128::from(nav) / u128::from(SHARE_UNIT)` cannot overflow;
   `u64::try_from(x).map_err(|_| error!(FundError::Overflow))` brings it back.
2. `anchor_spl::token::{transfer_checked, burn, TransferChecked, Burn}`; in Anchor 1.x
   `CpiContext::new(program_id, accounts)` takes the token program's `Pubkey`
   (`token_program.key()`). The fund PDA signs with `&[b"fund", shares_mint_key.as_ref(), &[bump]]`
   through `CpiContext::new_with_signer`.
3. Run the three checks of `settle_next` before the first CPI, so that a rejected settlement
   never reaches the Token program.

## Starter code

Write your code in [`anchor/practice/p1140_rwa_redemption_queue/src/lib.rs`](../anchor/practice/p1140_rwa_redemption_queue/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1140_rwa_redemption_queue/Cargo.toml
cargo test -p p1140_rwa_redemption_queue_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::token::{burn, transfer_checked, Burn, Mint, Token, TokenAccount, TransferChecked};

declare_id!("BApkqixp7Z3o6b8fwPeykaUDufMuUkyZxrhndYMm6i9a");

/// The NAV is quoted in cash base units per this many share base units.
pub const SHARE_UNIT: u64 = 1_000_000;

#[program]
pub mod p1140_rwa_redemption_queue {
    use super::*;

    pub fn initialize_fund(ctx: Context<InitializeFund>) -> Result<()> {
        ctx.accounts.fund.set_inner(Fund {
            operator: ctx.accounts.operator.key(),
            shares_mint: ctx.accounts.shares_mint.key(),
            cash_mint: ctx.accounts.cash_mint.key(),
            nav: 0,
            head: 0,
            tail: 0,
            bump: ctx.bumps.fund,
        });
        Ok(())
    }

    pub fn post_nav(ctx: Context<PostNav>, nav: u64) -> Result<()> {
        let fund = &mut ctx.accounts.fund;
        todo!("Write your solution here")
    }

    pub fn request_redemption(ctx: Context<RequestRedemption>, shares: u64) -> Result<()> {
        let fund = &mut ctx.accounts.fund;
        let request = &mut ctx.accounts.request;
        todo!("Write your solution here")
    }

    pub fn settle_next(ctx: Context<SettleNext>) -> Result<()> {
        let fund = &mut ctx.accounts.fund;
        let request = &ctx.accounts.request;
        todo!("Write your solution here")
    }
}

/// `floor(shares * nav / SHARE_UNIT)`, or `Overflow` when that does not fit in a `u64`.
pub fn payout_amount(shares: u64, nav: u64) -> Result<u64> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct InitializeFund<'info> {
    #[account(
        init,
        payer = operator,
        space = 8 + Fund::INIT_SPACE,
        seeds = [b"fund", shares_mint.key().as_ref()],
        bump
    )]
    pub fund: Account<'info, Fund>,
    #[account(
        init,
        payer = operator,
        token::mint = shares_mint,
        token::authority = fund,
        seeds = [b"escrow", fund.key().as_ref()],
        bump
    )]
    pub escrow: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = operator,
        token::mint = cash_mint,
        token::authority = fund,
        seeds = [b"vault", fund.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, TokenAccount>,
    pub shares_mint: Account<'info, Mint>,
    pub cash_mint: Account<'info, Mint>,
    #[account(mut)]
    pub operator: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct PostNav<'info> {
    #[account(
        mut,
        seeds = [b"fund", fund.shares_mint.as_ref()],
        bump = fund.bump,
        has_one = operator
    )]
    pub fund: Account<'info, Fund>,
    pub operator: Signer<'info>,
}

#[derive(Accounts)]
pub struct RequestRedemption<'info> {
    #[account(
        mut,
        seeds = [b"fund", shares_mint.key().as_ref()],
        bump = fund.bump,
        has_one = shares_mint,
        has_one = cash_mint
    )]
    pub fund: Account<'info, Fund>,
    #[account(
        init,
        payer = holder,
        space = 8 + Request::INIT_SPACE,
        seeds = [b"request", fund.key().as_ref(), &fund.tail.to_le_bytes()],
        bump
    )]
    pub request: Account<'info, Request>,
    #[account(mut)]
    pub holder: Signer<'info>,
    #[account(mut, token::mint = shares_mint, token::authority = holder)]
    pub holder_shares: Account<'info, TokenAccount>,
    /// Where the cash goes at settlement: a cash account of the holder.
    #[account(token::mint = cash_mint, token::authority = holder)]
    pub payout_to: Account<'info, TokenAccount>,
    #[account(mut, seeds = [b"escrow", fund.key().as_ref()], bump)]
    pub escrow: Account<'info, TokenAccount>,
    pub shares_mint: Account<'info, Mint>,
    pub cash_mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SettleNext<'info> {
    #[account(
        mut,
        seeds = [b"fund", shares_mint.key().as_ref()],
        bump = fund.bump,
        has_one = operator,
        has_one = shares_mint,
        has_one = cash_mint
    )]
    pub fund: Account<'info, Fund>,
    #[account(
        mut,
        close = holder,
        has_one = fund,
        has_one = holder,
        has_one = payout_to,
        seeds = [b"request", fund.key().as_ref(), &request.index.to_le_bytes()],
        bump = request.bump
    )]
    pub request: Account<'info, Request>,
    /// Gets the rent of the closed request back.
    #[account(mut)]
    pub holder: SystemAccount<'info>,
    #[account(mut)]
    pub payout_to: Account<'info, TokenAccount>,
    #[account(mut, seeds = [b"escrow", fund.key().as_ref()], bump)]
    pub escrow: Account<'info, TokenAccount>,
    #[account(mut, seeds = [b"vault", fund.key().as_ref()], bump)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut)]
    pub shares_mint: Account<'info, Mint>,
    pub cash_mint: Account<'info, Mint>,
    pub operator: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Fund {
    pub operator: Pubkey,
    pub shares_mint: Pubkey,
    pub cash_mint: Pubkey,
    /// Cash base units per `SHARE_UNIT` share base units; 0 means not posted.
    pub nav: u64,
    /// The index of the request that is settled next.
    pub head: u64,
    /// The index the next request gets.
    pub tail: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Request {
    pub fund: Pubkey,
    pub index: u64,
    pub holder: Pubkey,
    /// The holder's cash token account that is paid at settlement.
    pub payout_to: Pubkey,
    pub shares: u64,
    pub bump: u8,
}

#[error_code]
pub enum FundError {
    #[msg("the amount must be positive")]
    ZeroAmount,
    #[msg("a NAV of zero cannot be posted")]
    InvalidNav,
    #[msg("no NAV has been posted yet")]
    NavNotPosted,
    #[msg("this request is not the head of the queue")]
    OutOfOrder,
    #[msg("the vault does not hold enough cash for this payout")]
    InsufficientLiquidity,
    #[msg("an amount overflows")]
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
    use test_utils::token::spl_token::state::{Account as SplAccount, Mint as SplMint};
    use test_utils::token::{get_spl_account, CreateAccount, CreateMint, MintTo};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const TOKEN: Pubkey = anchor_spl::token::ID;
    const SHARES: u64 = 1_000_000;
    const NAV: u64 = 1_250_000;

    struct Fixture {
        svm: LiteSVM,
        operator: Keypair,
        shares_mint: Pubkey,
        cash_mint: Pubkey,
        fund: Pubkey,
        escrow: Pubkey,
        vault: Pubkey,
        alice: Holder,
        bob: Holder,
    }

    /// A holder with a funded wallet, a share account and a cash account.
    struct Holder {
        keypair: Keypair,
        shares: Pubkey,
        cash: Pubkey,
    }

    impl Holder {
        fn duplicate(&self) -> Holder {
            Holder {
                keypair: self.keypair.insecure_clone(),
                shares: self.shares,
                cash: self.cash,
            }
        }
    }

    fn pda(seeds: &[&[u8]]) -> Pubkey {
        Pubkey::find_program_address(seeds, &ID).0
    }

    fn code(error: FundError) -> Option<u32> {
        Some(u32::from(error))
    }

    fn token_account(
        svm: &mut LiteSVM,
        operator: &Keypair,
        mint: &Pubkey,
        owner: &Pubkey,
    ) -> Pubkey {
        CreateAccount::new(svm, operator, mint)
            .owner(owner)
            .send()
            .expect("token account")
    }

    /// A fund with a posted NAV of 1.25, a vault holding 1_000 cash, and two holders with 1_000
    /// shares each.
    fn setup() -> Fixture {
        let mut f = setup_without_nav();
        f.post_nav(NAV).expect("post_nav");
        f
    }

    fn setup_without_nav() -> Fixture {
        let (mut svm, operator) = test_utils::setup!(ID);
        let shares_mint = CreateMint::new(&mut svm, &operator)
            .decimals(6)
            .send()
            .expect("shares mint");
        let cash_mint = CreateMint::new(&mut svm, &operator)
            .decimals(6)
            .send()
            .expect("cash mint");
        let fund = pda(&[b"fund", shares_mint.as_ref()]);
        let escrow = pda(&[b"escrow", fund.as_ref()]);
        let vault = pda(&[b"vault", fund.as_ref()]);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::InitializeFund {
                fund,
                escrow,
                vault,
                shares_mint,
                cash_mint,
                operator: operator.pubkey(),
                token_program: TOKEN,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitializeFund {}.data(),
        };
        send(&mut svm, &operator, &[ix], &[]).expect("initialize_fund");
        MintTo::new(&mut svm, &operator, &cash_mint, &vault, 1_000 * SHARES)
            .send()
            .expect("fund the vault");
        let holder = |svm: &mut LiteSVM| {
            let keypair = funded_keypair(svm, 10_000_000_000);
            let shares = token_account(svm, &operator, &shares_mint, &keypair.pubkey());
            let cash = token_account(svm, &operator, &cash_mint, &keypair.pubkey());
            MintTo::new(svm, &operator, &shares_mint, &shares, 1_000 * SHARES)
                .send()
                .expect("mint shares");
            Holder {
                keypair,
                shares,
                cash,
            }
        };
        let alice = holder(&mut svm);
        let bob = holder(&mut svm);
        Fixture {
            svm,
            operator,
            shares_mint,
            cash_mint,
            fund,
            escrow,
            vault,
            alice,
            bob,
        }
    }

    impl Fixture {
        fn post_nav(&mut self, nav: u64) -> TransactionResult {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::PostNav {
                    fund: self.fund,
                    operator: self.operator.pubkey(),
                }
                .to_account_metas(None),
                data: instruction::PostNav { nav }.data(),
            };
            send(&mut self.svm, &self.operator, &[ix], &[])
        }

        /// `who` requests the redemption of `shares` base units; the request gets index `tail`.
        fn request(&mut self, who: &Holder, shares: u64) -> TransactionResult {
            let tail = self.fund_state().tail;
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::RequestRedemption {
                    fund: self.fund,
                    request: self.request_address(tail),
                    holder: who.keypair.pubkey(),
                    holder_shares: who.shares,
                    payout_to: who.cash,
                    escrow: self.escrow,
                    shares_mint: self.shares_mint,
                    cash_mint: self.cash_mint,
                    token_program: TOKEN,
                    system_program: SYSTEM,
                }
                .to_account_metas(None),
                data: instruction::RequestRedemption { shares }.data(),
            };
            send(&mut self.svm, &who.keypair, &[ix], &[])
        }

        fn request_address(&self, index: u64) -> Pubkey {
            pda(&[b"request", self.fund.as_ref(), &index.to_le_bytes()])
        }

        /// Settles request `index` (which must exist) with `payout_to` as the cash destination.
        fn settle_with(
            &mut self,
            index: u64,
            holder: &Pubkey,
            payout_to: &Pubkey,
        ) -> TransactionResult {
            let ix = Instruction {
                program_id: ID,
                accounts: accounts::SettleNext {
                    fund: self.fund,
                    request: self.request_address(index),
                    holder: *holder,
                    payout_to: *payout_to,
                    escrow: self.escrow,
                    vault: self.vault,
                    shares_mint: self.shares_mint,
                    cash_mint: self.cash_mint,
                    operator: self.operator.pubkey(),
                    token_program: TOKEN,
                }
                .to_account_metas(None),
                data: instruction::SettleNext {}.data(),
            };
            send(&mut self.svm, &self.operator, &[ix], &[])
        }

        /// Settles request `index` of alice (0) or bob (1) with their own accounts.
        fn settle(&mut self, index: u64, alice: bool) -> TransactionResult {
            let (holder, cash) = if alice {
                (self.alice.keypair.pubkey(), self.alice.cash)
            } else {
                (self.bob.keypair.pubkey(), self.bob.cash)
            };
            self.settle_with(index, &holder, &cash)
        }

        fn fund_state(&self) -> Fund {
            let account = self.svm.get_account(&self.fund).expect("fund");
            Fund::try_deserialize(&mut account.data.as_slice()).expect("a Fund")
        }

        fn request_state(&self, index: u64) -> Request {
            let account = self
                .svm
                .get_account(&self.request_address(index))
                .expect("request");
            Request::try_deserialize(&mut account.data.as_slice()).expect("a Request")
        }

        fn tokens(&self, account: &Pubkey) -> u64 {
            get_spl_account::<SplAccount>(&self.svm, account)
                .expect("token account")
                .amount
        }

        fn supply(&self) -> u64 {
            get_spl_account::<SplMint>(&self.svm, &self.shares_mint)
                .expect("mint")
                .supply
        }
    }

    fn error_number(result: Result<u64>) -> u32 {
        match result {
            Err(Error::AnchorError(e)) => e.error_code_number,
            other => panic!("expected an Anchor error, got {other:?}"),
        }
    }

    #[test]
    fn payout_is_floor_of_shares_times_nav_over_the_share_unit() {
        assert_eq!(payout_amount(100 * SHARES, NAV).unwrap(), 125 * SHARES);
        assert_eq!(payout_amount(1, 999_999).unwrap(), 0, "rounds down");
        assert_eq!(payout_amount(3, 333_333).unwrap(), 0);
        assert_eq!(payout_amount(7, 1_500_000).unwrap(), 10);
        assert_eq!(payout_amount(0, NAV).unwrap(), 0);
        // shares * nav = 5e24 does not fit in a u64, the quotient does.
        assert_eq!(
            payout_amount(1_000_000_000_000_000_000, 5_000_000).unwrap(),
            5_000_000_000_000_000_000
        );
    }

    #[test]
    fn a_payout_that_does_not_fit_in_a_u64_is_an_overflow() {
        let overflow = u32::from(FundError::Overflow);
        assert_eq!(error_number(payout_amount(u64::MAX, u64::MAX)), overflow);
        assert_eq!(
            error_number(payout_amount(u64::MAX, 2 * SHARE_UNIT)),
            overflow
        );
        assert_eq!(
            payout_amount(u64::MAX, SHARE_UNIT).unwrap(),
            u64::MAX,
            "NAV of exactly 1.0 returns the share amount"
        );
    }

    #[test]
    fn requests_escrow_the_shares_and_take_the_next_place_in_line() {
        let mut f = setup();
        let (alice, bob) = (f.alice.duplicate(), f.bob.duplicate());
        f.request(&alice, 100 * SHARES).expect("alice");
        f.request(&bob, 50 * SHARES).expect("bob");
        assert_eq!(f.tokens(&alice.shares), 900 * SHARES);
        assert_eq!(f.tokens(&bob.shares), 950 * SHARES);
        assert_eq!(f.tokens(&f.escrow), 150 * SHARES);
        let first = f.request_state(0);
        assert_eq!(first.index, 0);
        assert_eq!(first.holder, alice.keypair.pubkey());
        assert_eq!(first.payout_to, alice.cash);
        assert_eq!(first.shares, 100 * SHARES);
        assert_eq!(f.request_state(1).holder, bob.keypair.pubkey());
        let fund = f.fund_state();
        assert_eq!((fund.head, fund.tail), (0, 2));
        assert_eq!(f.supply(), 2_000 * SHARES, "nothing is burned yet");
    }

    #[test]
    fn a_request_needs_shares_and_a_positive_amount() {
        let mut f = setup();
        let alice = f.alice.duplicate();
        let zero = f.request(&alice, 0);
        assert_eq!(custom_error(&zero), code(FundError::ZeroAmount));
        let too_many = f.request(&alice, 1_001 * SHARES);
        assert_eq!(
            instruction_error(&too_many),
            Some(InstructionError::Custom(1)),
            "SPL Token error InsufficientFunds"
        );
        assert_eq!(f.fund_state().tail, 0);
        assert_eq!(f.tokens(&f.escrow), 0);
        f.request(&alice, 1_000 * SHARES).expect("all of them");
    }

    #[test]
    fn settling_burns_the_shares_pays_the_nav_and_closes_the_request() {
        let mut f = setup();
        let alice = f.alice.duplicate();
        f.request(&alice, 100 * SHARES).expect("request");
        let rent = f
            .svm
            .minimum_balance_for_rent_exemption(8 + Request::INIT_SPACE);
        let before = f.svm.get_balance(&alice.keypair.pubkey()).unwrap();
        f.settle(0, true).expect("settle");
        assert_eq!(f.tokens(&f.escrow), 0);
        assert_eq!(f.supply(), 1_900 * SHARES, "the redeemed shares are burned");
        assert_eq!(f.tokens(&alice.cash), 125 * SHARES);
        assert_eq!(f.tokens(&f.vault), 875 * SHARES);
        assert_eq!(f.fund_state().head, 1);
        assert!(f.svm.get_account(&f.request_address(0)).is_none());
        let after = f.svm.get_balance(&alice.keypair.pubkey()).unwrap();
        assert_eq!(after - before, rent, "the rent goes back to the holder");
    }

    #[test]
    fn the_queue_is_first_in_first_out_and_a_request_settles_once() {
        let mut f = setup();
        let (alice, bob) = (f.alice.duplicate(), f.bob.duplicate());
        f.request(&alice, 100 * SHARES).expect("alice");
        f.request(&bob, 50 * SHARES).expect("bob");
        let jump = f.settle(1, false);
        assert_eq!(custom_error(&jump), code(FundError::OutOfOrder));
        assert_eq!(f.fund_state().head, 0);
        assert_eq!(f.tokens(&bob.cash), 0);
        f.settle(0, true).expect("alice first");
        f.settle(1, false).expect("then bob");
        assert_eq!(f.tokens(&bob.cash), 62_500_000);
        assert_eq!(f.fund_state().head, 2);
        let again = f.settle(0, true);
        assert_eq!(
            custom_error(&again),
            Some(anchor_lang::error::ErrorCode::AccountNotInitialized as u32),
            "the request account is gone"
        );
        assert_eq!(f.tokens(&f.vault), 812 * SHARES + 500_000);
    }

    #[test]
    fn settlement_waits_for_a_posted_nav_and_uses_the_nav_of_the_day() {
        let mut f = setup_without_nav();
        let alice = f.alice.duplicate();
        let result = f.post_nav(0);
        assert_eq!(custom_error(&result), code(FundError::InvalidNav));
        f.request(&alice, 100 * SHARES)
            .expect("requests need no NAV");
        let result = f.settle(0, true);
        assert_eq!(custom_error(&result), code(FundError::NavNotPosted));
        f.post_nav(NAV).expect("post 1.25");
        f.post_nav(1_100_000).expect("repost 1.10 before settling");
        f.settle(0, true).expect("settle");
        assert_eq!(
            f.tokens(&alice.cash),
            110 * SHARES,
            "paid at 1.10, not 1.25"
        );
    }

    #[test]
    fn an_underfunded_vault_blocks_the_head_and_everyone_behind_it() {
        let mut f = setup();
        let (alice, bob) = (f.alice.duplicate(), f.bob.duplicate());
        f.request(&alice, 900 * SHARES)
            .expect("alice: pays 1_125 cash");
        f.request(&bob, 10 * SHARES).expect("bob: pays 12.5 cash");
        let blocked = f.settle(0, true);
        assert_eq!(
            custom_error(&blocked),
            code(FundError::InsufficientLiquidity)
        );
        let behind = f.settle(1, false);
        assert_eq!(
            custom_error(&behind),
            code(FundError::OutOfOrder),
            "bob could be paid, but may not jump the queue"
        );
        assert_eq!(
            f.tokens(&f.escrow),
            910 * SHARES,
            "a failed settlement moves nothing"
        );
        assert_eq!(f.tokens(&f.vault), 1_000 * SHARES);
        MintTo::new(
            &mut f.svm,
            &f.operator,
            &f.cash_mint,
            &f.vault,
            125 * SHARES,
        )
        .send()
        .expect("top up");
        f.settle(0, true).expect("exactly enough now");
        assert_eq!(f.tokens(&f.vault), 0);
        assert_eq!(f.tokens(&alice.cash), 1_125 * SHARES);
        let empty = f.settle(1, false);
        assert_eq!(custom_error(&empty), code(FundError::InsufficientLiquidity));
    }

    #[test]
    fn only_the_operator_posts_nav_or_settles_and_the_payout_goes_to_the_requested_account() {
        let mut f = setup();
        let (alice, bob) = (f.alice.duplicate(), f.bob.duplicate());
        f.request(&alice, 100 * SHARES).expect("request");
        let has_one = anchor_lang::error::ErrorCode::ConstraintHasOne as u32;
        // Bob tries to post a NAV of 100 and to settle alice's request.
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::PostNav {
                fund: f.fund,
                operator: bob.keypair.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::PostNav {
                nav: 100 * SHARE_UNIT,
            }
            .data(),
        };
        let result = send(&mut f.svm, &bob.keypair, &[ix], &[]);
        assert_eq!(custom_error(&result), Some(has_one));
        assert_eq!(f.fund_state().nav, NAV);
        // The operator, but with bob's cash account instead of alice's.
        let result = f.settle_with(0, &alice.keypair.pubkey(), &bob.cash);
        assert_eq!(custom_error(&result), Some(has_one));
        assert_eq!(f.tokens(&bob.cash), 0);
        // And with the right account but another holder as the rent receiver.
        let result = f.settle_with(0, &bob.keypair.pubkey(), &alice.cash);
        assert_eq!(custom_error(&result), Some(has_one));
        f.settle(0, true).expect("the real settlement");
        assert_eq!(f.tokens(&alice.cash), 125 * SHARES);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Shares are escrowed at request time and burned at settlement, so the supply only
shrinks when cash really leaves, and a holder cannot sell shares that are queued for
redemption. The price is read at settlement, which is how funds with a posted NAV work (forward
pricing): the operator posts the NAV, then settles the queue. FIFO is enforced by comparing
the request's own index with `head`, and the request PDA is derived from that index, so the
caller cannot pass a request of another fund or invent an index. Rounding down is the safe
direction for the fund; the conversion goes through `u128` because `shares * nav` can exceed
`u64` long before the quotient does. Closing the request account both prevents a second
settlement and returns its rent to the person who paid it.

The strict queue has a known weakness, which production programs address with a cancel or a
skip path: a head request that cannot be paid (a closed payout account, a vault that stays
short) blocks everyone behind it, and the operator is the only one who can move the queue.

**Rust concepts:** `u128` intermediate arithmetic, `u64::try_from`, Anchor `Account<TokenAccount>`
and `Account<Mint>`, `CpiContext::new_with_signer`, `close`, `has_one`. See
[`transfer_checked`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token/fn.transfer_checked.html) and
[`burn`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token/fn.burn.html).

```rust
use anchor_lang::prelude::*;
use anchor_spl::token::{burn, transfer_checked, Burn, Mint, Token, TokenAccount, TransferChecked};

declare_id!("BApkqixp7Z3o6b8fwPeykaUDufMuUkyZxrhndYMm6i9a");

/// The NAV is quoted in cash base units per this many share base units.
pub const SHARE_UNIT: u64 = 1_000_000;

#[program]
pub mod p1140_rwa_redemption_queue {
    use super::*;

    pub fn initialize_fund(ctx: Context<InitializeFund>) -> Result<()> {
        ctx.accounts.fund.set_inner(Fund {
            operator: ctx.accounts.operator.key(),
            shares_mint: ctx.accounts.shares_mint.key(),
            cash_mint: ctx.accounts.cash_mint.key(),
            nav: 0,
            head: 0,
            tail: 0,
            bump: ctx.bumps.fund,
        });
        Ok(())
    }

    pub fn post_nav(ctx: Context<PostNav>, nav: u64) -> Result<()> {
        let fund = &mut ctx.accounts.fund;
        require!(nav > 0, FundError::InvalidNav);
        fund.nav = nav;
        Ok(())
    }

    pub fn request_redemption(ctx: Context<RequestRedemption>, shares: u64) -> Result<()> {
        let fund = &mut ctx.accounts.fund;
        let request = &mut ctx.accounts.request;
        require!(shares > 0, FundError::ZeroAmount);
        transfer_checked(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                TransferChecked {
                    from: ctx.accounts.holder_shares.to_account_info(),
                    mint: ctx.accounts.shares_mint.to_account_info(),
                    to: ctx.accounts.escrow.to_account_info(),
                    authority: ctx.accounts.holder.to_account_info(),
                },
            ),
            shares,
            ctx.accounts.shares_mint.decimals,
        )?;
        request.set_inner(Request {
            fund: fund.key(),
            index: fund.tail,
            holder: ctx.accounts.holder.key(),
            payout_to: ctx.accounts.payout_to.key(),
            shares,
            bump: ctx.bumps.request,
        });
        fund.tail = fund.tail.checked_add(1).ok_or(FundError::Overflow)?;
        Ok(())
    }

    pub fn settle_next(ctx: Context<SettleNext>) -> Result<()> {
        let fund = &mut ctx.accounts.fund;
        let request = &ctx.accounts.request;
        require!(fund.nav > 0, FundError::NavNotPosted);
        require!(request.index == fund.head, FundError::OutOfOrder);
        let payout = payout_amount(request.shares, fund.nav)?;
        require!(
            ctx.accounts.vault.amount >= payout,
            FundError::InsufficientLiquidity
        );
        let shares_mint = fund.shares_mint;
        let seeds: &[&[u8]] = &[b"fund", shares_mint.as_ref(), &[fund.bump]];
        burn(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.key(),
                Burn {
                    mint: ctx.accounts.shares_mint.to_account_info(),
                    from: ctx.accounts.escrow.to_account_info(),
                    authority: fund.to_account_info(),
                },
                &[seeds],
            ),
            request.shares,
        )?;
        transfer_checked(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.key(),
                TransferChecked {
                    from: ctx.accounts.vault.to_account_info(),
                    mint: ctx.accounts.cash_mint.to_account_info(),
                    to: ctx.accounts.payout_to.to_account_info(),
                    authority: fund.to_account_info(),
                },
                &[seeds],
            ),
            payout,
            ctx.accounts.cash_mint.decimals,
        )?;
        fund.head = fund.head.checked_add(1).ok_or(FundError::Overflow)?;
        Ok(())
    }
}

/// `floor(shares * nav / SHARE_UNIT)`, or `Overflow` when that does not fit in a `u64`.
pub fn payout_amount(shares: u64, nav: u64) -> Result<u64> {
    let cash = u128::from(shares) * u128::from(nav) / u128::from(SHARE_UNIT);
    u64::try_from(cash).map_err(|_| error!(FundError::Overflow))
}

#[derive(Accounts)]
pub struct InitializeFund<'info> {
    #[account(
        init,
        payer = operator,
        space = 8 + Fund::INIT_SPACE,
        seeds = [b"fund", shares_mint.key().as_ref()],
        bump
    )]
    pub fund: Account<'info, Fund>,
    #[account(
        init,
        payer = operator,
        token::mint = shares_mint,
        token::authority = fund,
        seeds = [b"escrow", fund.key().as_ref()],
        bump
    )]
    pub escrow: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = operator,
        token::mint = cash_mint,
        token::authority = fund,
        seeds = [b"vault", fund.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, TokenAccount>,
    pub shares_mint: Account<'info, Mint>,
    pub cash_mint: Account<'info, Mint>,
    #[account(mut)]
    pub operator: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct PostNav<'info> {
    #[account(
        mut,
        seeds = [b"fund", fund.shares_mint.as_ref()],
        bump = fund.bump,
        has_one = operator
    )]
    pub fund: Account<'info, Fund>,
    pub operator: Signer<'info>,
}

#[derive(Accounts)]
pub struct RequestRedemption<'info> {
    #[account(
        mut,
        seeds = [b"fund", shares_mint.key().as_ref()],
        bump = fund.bump,
        has_one = shares_mint,
        has_one = cash_mint
    )]
    pub fund: Account<'info, Fund>,
    #[account(
        init,
        payer = holder,
        space = 8 + Request::INIT_SPACE,
        seeds = [b"request", fund.key().as_ref(), &fund.tail.to_le_bytes()],
        bump
    )]
    pub request: Account<'info, Request>,
    #[account(mut)]
    pub holder: Signer<'info>,
    #[account(mut, token::mint = shares_mint, token::authority = holder)]
    pub holder_shares: Account<'info, TokenAccount>,
    /// Where the cash goes at settlement: a cash account of the holder.
    #[account(token::mint = cash_mint, token::authority = holder)]
    pub payout_to: Account<'info, TokenAccount>,
    #[account(mut, seeds = [b"escrow", fund.key().as_ref()], bump)]
    pub escrow: Account<'info, TokenAccount>,
    pub shares_mint: Account<'info, Mint>,
    pub cash_mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SettleNext<'info> {
    #[account(
        mut,
        seeds = [b"fund", shares_mint.key().as_ref()],
        bump = fund.bump,
        has_one = operator,
        has_one = shares_mint,
        has_one = cash_mint
    )]
    pub fund: Account<'info, Fund>,
    #[account(
        mut,
        close = holder,
        has_one = fund,
        has_one = holder,
        has_one = payout_to,
        seeds = [b"request", fund.key().as_ref(), &request.index.to_le_bytes()],
        bump = request.bump
    )]
    pub request: Account<'info, Request>,
    /// Gets the rent of the closed request back.
    #[account(mut)]
    pub holder: SystemAccount<'info>,
    #[account(mut)]
    pub payout_to: Account<'info, TokenAccount>,
    #[account(mut, seeds = [b"escrow", fund.key().as_ref()], bump)]
    pub escrow: Account<'info, TokenAccount>,
    #[account(mut, seeds = [b"vault", fund.key().as_ref()], bump)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut)]
    pub shares_mint: Account<'info, Mint>,
    pub cash_mint: Account<'info, Mint>,
    pub operator: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[account]
#[derive(InitSpace)]
pub struct Fund {
    pub operator: Pubkey,
    pub shares_mint: Pubkey,
    pub cash_mint: Pubkey,
    /// Cash base units per `SHARE_UNIT` share base units; 0 means not posted.
    pub nav: u64,
    /// The index of the request that is settled next.
    pub head: u64,
    /// The index the next request gets.
    pub tail: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Request {
    pub fund: Pubkey,
    pub index: u64,
    pub holder: Pubkey,
    /// The holder's cash token account that is paid at settlement.
    pub payout_to: Pubkey,
    pub shares: u64,
    pub bump: u8,
}

#[error_code]
pub enum FundError {
    #[msg("the amount must be positive")]
    ZeroAmount,
    #[msg("a NAV of zero cannot be posted")]
    InvalidNav,
    #[msg("no NAV has been posted yet")]
    NavNotPosted,
    #[msg("this request is not the head of the queue")]
    OutOfOrder,
    #[msg("the vault does not hold enough cash for this payout")]
    InsufficientLiquidity,
    #[msg("an amount overflows")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1140_rwa_redemption_queue/src/lib.rs`](../anchor/solutions/p1140_rwa_redemption_queue/src/lib.rs)

</details>
