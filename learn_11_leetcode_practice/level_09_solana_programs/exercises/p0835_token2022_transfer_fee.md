# Problem 0835: Token-2022 Transfer-Fee Math and Exact-Net Payments

- **Difficulty:** Hard
- **Topics:** Anchor, Token-2022, transfer-fee extension, round-up fee math, `u128` arithmetic, fee schedule by epoch, `transfer_checked_with_fee`, LiteSVM
- **Source:** Original. Read [`TransferFee`](https://docs.rs/spl-token-2022/8.0.1/spl_token_2022/extension/transfer_fee/struct.TransferFee.html)
  and [`get_mint_extension_data`](https://docs.rs/anchor-spl/0.32.1/anchor_spl/token_interface/fn.get_mint_extension_data.html).

## Real-world context

**From job descriptions:** A freelance posting for a Rust developer on a Solana NFT contract asks for token
fee mechanics, such as reflection and a percentage for the dev wallet
([Rust Developer: Solana Network (NFT Contract)](https://www.upwork.com/freelance-jobs/apply/Rust-Developer-Solana-Network-NFT-Contract_~019f6de68d28be6071/)).

Token-2022's transfer-fee extension is the built-in way to take such a cut, and a checkout or payout
program that moves such a token must state the fee exactly: the Token program rejects a transfer whose
stated fee is off by one base unit. Merchants also ask to be paid an exact amount, so the program has to
gross the payment up for the fee.

## Problem

A checkout program moves a Token-2022 token that has the **transfer-fee extension**. The mint stores two
fee entries, `older` and `newer`, each with an `epoch`, a fee rate in basis points (`bps`, 1 bps = 0.01%,
at most 10_000) and a `max_fee` in base units. The `newer` entry applies from its `epoch` on; before that
the `older` entry applies. (When a fee is changed, the new entry starts two epochs later, so holders
have time to react.)

**The fee on a transfer of `amount`:** `ceil(amount * bps / 10_000)`, capped at `max_fee`; it is `0` when
`amount` or `bps` is `0`. The destination receives `amount - fee`; the fee stays in the destination token
account as *withheld* until it is harvested. The sender must pass the fee the program is going to charge to
`transfer_checked_with_fee`, and the Token program fails the transfer if it differs.

You write four things:

1. `fee_on(amount, bps, max_fee) -> Option<u64>`: the fee above. `None` when `bps > 10_000`. Compute in
   `u128` so that `amount * bps` cannot overflow.
2. `gross_for_net(net, bps, max_fee) -> Option<u64>`: the **smallest** `gross` such that
   `gross - fee_on(gross) == net`, so that a merchant receives exactly `net`. `None` when `bps > 10_000`
   or when no such `u64` exists (it does not fit). (Several amounts can give the same net because of
   rounding; take the smallest. At 100% the fee is `max_fee`, so `gross = net + max_fee`, except that
   `net == 0` needs `gross == 0`.)
3. `terms_at(config, epoch) -> FeeTerms`: the entry of the mint's `TransferFeeConfig` in force in `epoch`
   (`newer` when `epoch >= newer.epoch`, otherwise `older`), as `FeeTerms { bps, max_fee }`.
4. The bodies of the two instructions. Both read the mint's `TransferFeeConfig`
   (`get_mint_extension_data`), take the terms in force in the current epoch (`Clock::get()?.epoch`), and
   call the given helper `transfer_with_fee(ctx.accounts, gross, fee)`, which does the Token-2022 CPI:
   - `pay(amount)`: the payer sends `amount`; `fee = fee_on(amount, ..)`.
   - `pay_exact(net)`: the merchant must receive exactly `net`; `gross = gross_for_net(net, ..)` and
     `fee = gross - net` (checked).

   When a computation returns `None`, fail with `FeeError::Math`.

The given code defines the accounts; the tests build a real Token-2022 mint with the extension, send real
transactions and run them in [LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against
your compiled program.

## Examples

```text
fee_on(150, 100, 1_000_000)       -> Some(2)      (1.5 rounded up)
fee_on(100_000, 500, 1_000)       -> Some(1_000)  (5_000 capped at max_fee)
fee_on(1, 1, 10)                  -> Some(1)      (0.0001 rounded up)
fee_on(0, 500, 10)                -> Some(0)
fee_on(10, 10_001, 10)            -> None

gross_for_net(1_000, 100, u64::MAX) -> Some(1_011)   (1_010 would net 999; 1_011 nets 1_000)
gross_for_net(0, 5_000, 10)         -> Some(0)
gross_for_net(u64::MAX, 1, 5)       -> None          (does not fit in a u64)

mint: 100 bps, max_fee 10_000; pay(150) -> payer -150, merchant +148, 2 withheld
pay_exact(1_000)                         -> merchant +1_000, payer -1_011, 11 withheld
fee set to 500 bps in epoch 0: it applies from epoch 2; in epoch 1 pay still uses 100 bps
```

## Constraints

- No arithmetic may overflow: use `u128` and checked operations, never `as` casts that can wrap.
- The result of `pay`/`pay_exact` must be what the Token program accepts, so match its rounding exactly.
- Do not change the account structs, the helper, the instruction signatures or the tests.

## Hints

1. `u128::div_ceil(denominator)` is `ceil(a / b)`. `ceil(x * bps / 10_000)` never exceeds `x`, so it fits
   back into a `u64`.
2. To gross up: `ceil(net * 10_000 / (10_000 - bps))` is the raw amount, assuming no cap. If that raw
   amount minus `net` is already `>= max_fee`, the cap applies and the answer is `net + max_fee`.
   Handle `bps == 0`, `net == 0` and `bps == 10_000` (division by zero) before the general case.
3. `TransferFeeConfig` has `older_transfer_fee` and `newer_transfer_fee`; each has the fields `epoch`,
   `maximum_fee` (both `PodU64`) and `transfer_fee_basis_points` (`PodU16`), which convert with
   `u64::from(..)` and `u16::from(..)`.

## Starter code

Write your code in [`anchor/practice/p0835_token2022_transfer_fee/src/lib.rs`](../anchor/practice/p0835_token2022_transfer_fee/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0835_token2022_transfer_fee/Cargo.toml
cargo test -p p0835_token2022_transfer_fee_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke;
use anchor_spl::token_2022::spl_token_2022::extension::transfer_fee::instruction::transfer_checked_with_fee;
use anchor_spl::token_2022::spl_token_2022::extension::transfer_fee::TransferFeeConfig;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{get_mint_extension_data, Mint, TokenAccount};

declare_id!("E7Z975fozNLs2Zb31mWkrKrnTzPWzExMjMfXcGcDNWLo");

/// 100% in basis points.
pub const MAX_BPS: u16 = 10_000;

/// A fee entry as this program uses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeeTerms {
    /// Fee rate in basis points (1 bps = 0.01%).
    pub bps: u16,
    /// The fee never exceeds this many base units.
    pub max_fee: u64,
}

/// The fee on a transfer of `amount`: `ceil(amount * bps / 10_000)`, capped at `max_fee`.
pub fn fee_on(amount: u64, bps: u16, max_fee: u64) -> Option<u64> {
    todo!("Write your solution here")
}

/// The smallest `gross` with `gross - fee_on(gross, bps, max_fee) == net`, if it fits in a `u64`.
pub fn gross_for_net(net: u64, bps: u16, max_fee: u64) -> Option<u64> {
    todo!("Write your solution here")
}

/// The fee entry of `config` in force during `epoch`.
pub fn terms_at(config: &TransferFeeConfig, epoch: u64) -> FeeTerms {
    todo!("Write your solution here")
}

#[program]
pub mod p0835_token2022_transfer_fee {
    use super::*;

    pub fn pay(ctx: Context<Pay>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn pay_exact(ctx: Context<Pay>, net: u64) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// CPI to Token-2022's `TransferCheckedWithFee`: moves `amount` from the payer's account to the merchant's;
/// `fee` is the fee the Token program must find when it computes it itself.
pub fn transfer_with_fee(a: &Pay<'_>, amount: u64, fee: u64) -> Result<()> {
    let ix = transfer_checked_with_fee(
        a.token_program.key,
        &a.payer_account.key(),
        &a.mint.key(),
        &a.merchant_account.key(),
        &a.payer.key(),
        &[],
        amount,
        a.mint.decimals,
        fee,
    )?;
    invoke(
        &ix,
        &[
            a.payer_account.to_account_info(),
            a.mint.to_account_info(),
            a.merchant_account.to_account_info(),
            a.payer.to_account_info(),
        ],
    )
    .map_err(Into::into)
}

#[derive(Accounts)]
pub struct Pay<'info> {
    #[account(mut, token::mint = mint, token::authority = payer)]
    pub payer_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut, token::mint = mint)]
    pub merchant_account: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    pub payer: Signer<'info>,
    pub token_program: Program<'info, Token2022>,
}

#[error_code]
pub enum FeeError {
    #[msg("the fee cannot be computed: basis points above 10_000 or the amount does not fit")]
    Math,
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
    use anchor_spl::associated_token::spl_associated_token_account::instruction::create_associated_token_account;
    use anchor_spl::token_2022::spl_token_2022::extension::transfer_fee::instruction::{
        initialize_transfer_fee_config, set_transfer_fee,
    };
    use anchor_spl::token_2022::spl_token_2022::extension::transfer_fee::{
        TransferFee, TransferFeeAmount,
    };
    use anchor_spl::token_2022::spl_token_2022::extension::{
        BaseStateWithExtensions, ExtensionType, StateWithExtensions,
    };
    use anchor_spl::token_2022::spl_token_2022::instruction::{initialize_mint2, mint_to};
    use anchor_spl::token_2022::spl_token_2022::state::{Account as TokenState, Mint as MintState};
    use anchor_spl::token_2022::ID as TOKEN_2022;
    use test_utils::*;

    /// A starting balance that no test comes close to using up.
    const PAYER_TOKENS: u64 = 1_000_000_000_000;

    struct World {
        svm: LiteSVM,
        payer: Keypair,
        mint: Pubkey,
        payer_ata: Pubkey,
        merchant_ata: Pubkey,
    }

    fn ata(svm: &mut LiteSVM, payer: &Keypair, owner: &Pubkey, mint: &Pubkey) -> Pubkey {
        let ix = create_associated_token_account(&payer.pubkey(), owner, mint, &TOKEN_2022);
        send(svm, payer, &[ix], &[]).expect("create the token account");
        anchor_spl::associated_token::get_associated_token_address_with_program_id(
            owner,
            mint,
            &TOKEN_2022,
        )
    }

    /// A Token-2022 mint (9 decimals) with the transfer-fee extension at `bps` and `max_fee`; the payer is
    /// the mint authority and the fee-config authority, holds `PAYER_TOKENS`, and a merchant has an
    /// empty account.
    fn world(bps: u16, max_fee: u64) -> World {
        let (mut svm, payer) = test_utils::setup!(ID);
        let mint = Keypair::new();
        let len = ExtensionType::try_calculate_account_len::<MintState>(&[
            ExtensionType::TransferFeeConfig,
        ])
        .expect("mint size");
        let create = anchor_lang::solana_program::system_instruction::create_account(
            &payer.pubkey(),
            &mint.pubkey(),
            svm.minimum_balance_for_rent_exemption(len),
            len as u64,
            &TOKEN_2022,
        );
        let init_fee = initialize_transfer_fee_config(
            &TOKEN_2022,
            &mint.pubkey(),
            Some(&payer.pubkey()),
            Some(&payer.pubkey()),
            bps,
            max_fee,
        )
        .expect("InitializeTransferFeeConfig");
        let init_mint =
            initialize_mint2(&TOKEN_2022, &mint.pubkey(), &payer.pubkey(), None, 9).expect("mint");
        send(&mut svm, &payer, &[create, init_fee, init_mint], &[&mint]).expect("create the mint");
        let mint = mint.pubkey();
        let payer_ata = ata(&mut svm, &payer, &payer.pubkey(), &mint);
        let merchant_ata = ata(&mut svm, &payer, &Pubkey::new_unique(), &mint);
        let fund = mint_to(
            &TOKEN_2022,
            &mint,
            &payer_ata,
            &payer.pubkey(),
            &[],
            PAYER_TOKENS,
        )
        .expect("MintTo");
        send(&mut svm, &payer, &[fund], &[]).expect("fund the payer");
        World {
            svm,
            payer,
            mint,
            payer_ata,
            merchant_ata,
        }
    }

    fn set_epoch(w: &mut World, epoch: u64) {
        let mut clock: Clock = w.svm.get_sysvar();
        clock.epoch = epoch;
        w.svm.set_sysvar(&clock);
    }

    /// The fee-config authority (the payer) schedules a new fee; it takes effect two epochs later.
    fn schedule_fee(w: &mut World, bps: u16, max_fee: u64) {
        let ix = set_transfer_fee(&TOKEN_2022, &w.mint, &w.payer.pubkey(), &[], bps, max_fee)
            .expect("SetTransferFee");
        send(&mut w.svm, &w.payer, &[ix], &[]).expect("set_transfer_fee");
    }

    fn pay_accounts(w: &World) -> Vec<AccountMeta> {
        accounts::Pay {
            payer_account: w.payer_ata,
            merchant_account: w.merchant_ata,
            mint: w.mint,
            payer: w.payer.pubkey(),
            token_program: TOKEN_2022,
        }
        .to_account_metas(None)
    }

    fn pay(w: &mut World, amount: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: pay_accounts(w),
            data: instruction::Pay { amount }.data(),
        };
        send(&mut w.svm, &w.payer, &[ix], &[])
    }

    fn pay_exact(w: &mut World, net: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: pay_accounts(w),
            data: instruction::PayExact { net }.data(),
        };
        send(&mut w.svm, &w.payer, &[ix], &[])
    }

    /// `(balance, withheld fee)` of a Token-2022 account that has the transfer-fee extension.
    fn balance_and_withheld(w: &World, address: &Pubkey) -> (u64, u64) {
        let account = w.svm.get_account(address).expect("a token account");
        let state = StateWithExtensions::<TokenState>::unpack(&account.data).expect("token state");
        let withheld = state
            .get_extension::<TransferFeeAmount>()
            .expect("the account has the extension")
            .withheld_amount;
        (state.base.amount, u64::from(withheld))
    }

    fn config_with(older: (u64, u16, u64), newer: (u64, u16, u64)) -> TransferFeeConfig {
        let entry = |(epoch, bps, max_fee): (u64, u16, u64)| TransferFee {
            epoch: epoch.into(),
            maximum_fee: max_fee.into(),
            transfer_fee_basis_points: bps.into(),
        };
        TransferFeeConfig {
            older_transfer_fee: entry(older),
            newer_transfer_fee: entry(newer),
            ..TransferFeeConfig::default()
        }
    }

    /// The Token-2022 implementation, for cross-checking.
    fn token_2022_fee(bps: u16, max_fee: u64) -> TransferFee {
        TransferFee {
            epoch: 0u64.into(),
            maximum_fee: max_fee.into(),
            transfer_fee_basis_points: bps.into(),
        }
    }

    #[test]
    fn the_fee_rounds_up_and_is_capped() {
        // (amount, bps, max_fee, expected fee); expected values computed with Python integers.
        let cases = [
            (150, 100, 1_000_000, Some(2)),
            (1, 1, 10, Some(1)),
            (10_000, 100, 1_000_000, Some(100)),
            (10_001, 100, 1_000_000, Some(101)),
            (100_000, 500, 1_000, Some(1_000)),
            (0, 500, 10, Some(0)),
            (999, 0, 10, Some(0)),
            (777, 10_000, 1_000, Some(777)),
            (777, 10_000, 100, Some(100)),
            (u64::MAX, 1, u64::MAX, Some(1_844_674_407_370_956)),
            (u64::MAX, 10_000, u64::MAX, Some(u64::MAX)),
            (10, 10_001, 10, None),
            (10, u16::MAX, 10, None),
        ];
        for (amount, bps, max_fee, expected) in cases {
            assert_eq!(
                fee_on(amount, bps, max_fee),
                expected,
                "{amount} at {bps} bps"
            );
        }
    }

    #[test]
    fn the_fee_matches_token_2022_on_a_grid() {
        let amounts = [
            0,
            1,
            2,
            9,
            10,
            11,
            99,
            100,
            101,
            12_345,
            1_000_000,
            u64::MAX / 3,
        ];
        for bps in [0, 1, 25, 100, 333, 5_000, 9_999, 10_000] {
            for max_fee in [0, 1, 7, 1_000, u64::MAX] {
                for amount in amounts {
                    assert_eq!(
                        fee_on(amount, bps, max_fee),
                        token_2022_fee(bps, max_fee).calculate_fee(amount),
                        "{amount} at {bps} bps, cap {max_fee}"
                    );
                }
            }
        }
    }

    #[test]
    fn grossing_up_finds_the_smallest_amount_that_nets_out() {
        // (net, bps, max_fee, expected gross); computed with a brute-force search in Python.
        let cases = [
            (1_000, 100, u64::MAX, Some(1_011)),
            (9, 1_000, u64::MAX, Some(10)),
            (1, 5_000, 10, Some(2)),
            (0, 5_000, 10, Some(0)),
            (500, 0, 10, Some(500)),
            (500, 10_000, 40, Some(540)),
            (0, 10_000, 40, Some(0)),
            (100_000, 500, 1_000, Some(101_000)),
            (95_000, 500, 1_000, Some(96_000)),
            (u64::MAX, 1, 5, None),
            (u64::MAX, 0, 5, Some(u64::MAX)),
            (10, 10_001, 10, None),
        ];
        for (net, bps, max_fee, expected) in cases {
            assert_eq!(
                gross_for_net(net, bps, max_fee),
                expected,
                "{net} net at {bps} bps, cap {max_fee}"
            );
        }
    }

    #[test]
    fn grossing_up_is_exact_and_minimal() {
        for bps in [1, 7, 100, 999, 5_000, 9_999, 10_000] {
            for max_fee in [0, 1, 3, 50, 1_000] {
                for net in 0..300 {
                    let gross = gross_for_net(net, bps, max_fee).expect("small numbers fit");
                    let fee = fee_on(gross, bps, max_fee).unwrap();
                    assert_eq!(gross - fee, net, "{net} net at {bps} bps, cap {max_fee}");
                    if gross > 0 {
                        let fee_below = fee_on(gross - 1, bps, max_fee).unwrap();
                        assert_ne!(
                            gross - 1 - fee_below,
                            net,
                            "{gross} is not the smallest for {net} at {bps} bps, cap {max_fee}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn grossing_up_matches_token_2022_on_a_grid() {
        let nets = [
            0,
            1,
            2,
            9,
            99,
            1_000,
            12_345,
            1_000_000,
            u64::MAX / 2,
            u64::MAX - 1,
            u64::MAX,
        ];
        for bps in [0, 1, 25, 100, 333, 5_000, 9_999, 10_000] {
            for max_fee in [0, 1, 7, 1_000, u64::MAX] {
                for net in nets {
                    assert_eq!(
                        gross_for_net(net, bps, max_fee),
                        token_2022_fee(bps, max_fee).calculate_pre_fee_amount(net),
                        "{net} net at {bps} bps, cap {max_fee}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_newer_entry_applies_from_its_epoch() {
        let config = config_with((0, 100, 10), (7, 500, 1_000));
        let older = FeeTerms {
            bps: 100,
            max_fee: 10,
        };
        let newer = FeeTerms {
            bps: 500,
            max_fee: 1_000,
        };
        assert_eq!(terms_at(&config, 0), older);
        assert_eq!(terms_at(&config, 6), older);
        assert_eq!(terms_at(&config, 7), newer);
        assert_eq!(terms_at(&config, 8), newer);
        assert_eq!(terms_at(&config, u64::MAX), newer);
    }

    #[test]
    fn pay_withholds_a_fee_rounded_up() {
        let mut w = world(100, 10_000);
        pay(&mut w, 150).expect("pay 150");
        assert_eq!(balance_and_withheld(&w, &w.payer_ata).0, PAYER_TOKENS - 150);
        assert_eq!(balance_and_withheld(&w, &w.merchant_ata), (148, 2));
        pay(&mut w, 1_000_000).expect("pay 1_000_000");
        assert_eq!(
            balance_and_withheld(&w, &w.merchant_ata),
            (148 + 990_000, 2 + 10_000)
        );
    }

    #[test]
    fn pay_caps_the_fee() {
        let mut w = world(500, 1_000);
        pay(&mut w, 100_000).expect("pay 100_000");
        assert_eq!(balance_and_withheld(&w, &w.merchant_ata), (99_000, 1_000));
    }

    #[test]
    fn a_mint_without_a_fee_charges_nothing() {
        let mut w = world(0, 0);
        pay(&mut w, 12_345).expect("pay");
        assert_eq!(balance_and_withheld(&w, &w.merchant_ata), (12_345, 0));
        pay_exact(&mut w, 55).expect("pay exactly");
        assert_eq!(balance_and_withheld(&w, &w.merchant_ata), (12_400, 0));
    }

    #[test]
    fn pay_exact_delivers_the_net_amount() {
        let mut w = world(100, u64::MAX);
        pay_exact(&mut w, 1_000).expect("pay_exact 1_000");
        assert_eq!(balance_and_withheld(&w, &w.merchant_ata), (1_000, 11));
        assert_eq!(
            balance_and_withheld(&w, &w.payer_ata).0,
            PAYER_TOKENS - 1_011
        );
        pay_exact(&mut w, 0).expect("nothing to deliver");
        assert_eq!(balance_and_withheld(&w, &w.merchant_ata), (1_000, 11));
    }

    #[test]
    fn pay_exact_respects_the_cap() {
        let mut w = world(500, 1_000);
        pay_exact(&mut w, 95_000).expect("pay_exact 95_000");
        // The uncapped fee on 100_000 would be 5_000; the cap makes 96_000 enough (fee 1_000).
        assert_eq!(balance_and_withheld(&w, &w.merchant_ata), (95_000, 1_000));
        assert_eq!(
            balance_and_withheld(&w, &w.payer_ata).0,
            PAYER_TOKENS - 96_000
        );
    }

    #[test]
    fn a_scheduled_fee_applies_from_its_epoch() {
        let mut w = world(100, 10_000);
        // Epoch 0: schedule 500 bps. It starts in epoch 2.
        schedule_fee(&mut w, 500, 1_000_000);
        pay(&mut w, 10_000).expect("epoch 0 uses the old fee");
        assert_eq!(balance_and_withheld(&w, &w.merchant_ata), (9_900, 100));
        set_epoch(&mut w, 1);
        pay(&mut w, 10_000).expect("epoch 1 still uses the old fee");
        assert_eq!(balance_and_withheld(&w, &w.merchant_ata), (19_800, 200));
        set_epoch(&mut w, 2);
        pay(&mut w, 10_000).expect("epoch 2 uses the new fee");
        assert_eq!(balance_and_withheld(&w, &w.merchant_ata), (29_300, 700));
        pay_exact(&mut w, 9_500).expect("pay_exact uses the new fee too");
        assert_eq!(balance_and_withheld(&w, &w.merchant_ata), (38_800, 1_200));
    }

    #[test]
    fn pay_exact_rejects_an_amount_that_cannot_be_grossed_up() {
        let mut w = world(100, 10_000);
        let result = pay_exact(&mut w, u64::MAX);
        assert_eq!(custom_error(&result), Some(u32::from(FeeError::Math)));
        assert_eq!(balance_and_withheld(&w, &w.merchant_ata), (0, 0));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Rounding must go the way the Token program rounds, in favour of the fee (up), or the stated fee
is rejected. Grossing up inverts `net = gross - fee(gross)`: without the cap, `gross - ceil(gross * b)` is
non-decreasing in `gross` and grows by 0 or 1 per unit, so every net is reachable and the smallest `gross`
is `ceil(net * 10_000 / (10_000 - bps))`. With the cap, once the uncapped fee would be `>= max_fee` the fee
is flat, so `gross = net + max_fee`. All intermediate products live in `u128`; the final `u64`
conversion is the only place where an answer can fail to exist. The epoch rule matters because fee
changes are scheduled: reading the wrong entry produces a fee the Token program rejects.

**Rust concepts:** `u128::div_ceil`, `u64::try_from` and `?` on `Option`, `checked_add`/`checked_sub`,
`match` on integers, `Pod` integer wrappers converted with `From`, `Clock::get`. See
[`u128::div_ceil`](https://doc.rust-lang.org/std/primitive.u128.html#method.div_ceil).

```rust
use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke;
use anchor_spl::token_2022::spl_token_2022::extension::transfer_fee::instruction::transfer_checked_with_fee;
use anchor_spl::token_2022::spl_token_2022::extension::transfer_fee::TransferFeeConfig;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{get_mint_extension_data, Mint, TokenAccount};

declare_id!("E7Z975fozNLs2Zb31mWkrKrnTzPWzExMjMfXcGcDNWLo");

/// 100% in basis points.
pub const MAX_BPS: u16 = 10_000;

/// A fee entry as this program uses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeeTerms {
    /// Fee rate in basis points (1 bps = 0.01%).
    pub bps: u16,
    /// The fee never exceeds this many base units.
    pub max_fee: u64,
}

/// The fee on a transfer of `amount`: `ceil(amount * bps / 10_000)`, capped at `max_fee`.
pub fn fee_on(amount: u64, bps: u16, max_fee: u64) -> Option<u64> {
    if bps > MAX_BPS {
        return None;
    }
    let raw = (u128::from(amount) * u128::from(bps)).div_ceil(u128::from(MAX_BPS));
    Some(u64::try_from(raw).ok()?.min(max_fee))
}

/// The smallest `gross` with `gross - fee_on(gross, bps, max_fee) == net`, if it fits in a `u64`.
pub fn gross_for_net(net: u64, bps: u16, max_fee: u64) -> Option<u64> {
    if bps > MAX_BPS {
        return None;
    }
    if net == 0 {
        return Some(0);
    }
    match bps {
        0 => Some(net),
        MAX_BPS => max_fee.checked_add(net),
        _ => {
            let raw = (u128::from(net) * u128::from(MAX_BPS)).div_ceil(u128::from(MAX_BPS - bps));
            if raw - u128::from(net) >= u128::from(max_fee) {
                net.checked_add(max_fee)
            } else {
                u64::try_from(raw).ok()
            }
        }
    }
}

/// The fee entry of `config` in force during `epoch`.
pub fn terms_at(config: &TransferFeeConfig, epoch: u64) -> FeeTerms {
    let entry = if epoch >= u64::from(config.newer_transfer_fee.epoch) {
        &config.newer_transfer_fee
    } else {
        &config.older_transfer_fee
    };
    FeeTerms {
        bps: u16::from(entry.transfer_fee_basis_points),
        max_fee: u64::from(entry.maximum_fee),
    }
}

#[program]
pub mod p0835_token2022_transfer_fee {
    use super::*;

    pub fn pay(ctx: Context<Pay>, amount: u64) -> Result<()> {
        let config =
            get_mint_extension_data::<TransferFeeConfig>(&ctx.accounts.mint.to_account_info())?;
        let terms = terms_at(&config, Clock::get()?.epoch);
        let fee = fee_on(amount, terms.bps, terms.max_fee).ok_or(FeeError::Math)?;
        transfer_with_fee(ctx.accounts, amount, fee)
    }

    pub fn pay_exact(ctx: Context<Pay>, net: u64) -> Result<()> {
        let config =
            get_mint_extension_data::<TransferFeeConfig>(&ctx.accounts.mint.to_account_info())?;
        let terms = terms_at(&config, Clock::get()?.epoch);
        let gross = gross_for_net(net, terms.bps, terms.max_fee).ok_or(FeeError::Math)?;
        let fee = gross.checked_sub(net).ok_or(FeeError::Math)?;
        transfer_with_fee(ctx.accounts, gross, fee)
    }
}

/// CPI to Token-2022's `TransferCheckedWithFee`: moves `amount` from the payer's account to the merchant's;
/// `fee` is the fee the Token program must find when it computes it itself.
pub fn transfer_with_fee(a: &Pay<'_>, amount: u64, fee: u64) -> Result<()> {
    let ix = transfer_checked_with_fee(
        a.token_program.key,
        &a.payer_account.key(),
        &a.mint.key(),
        &a.merchant_account.key(),
        &a.payer.key(),
        &[],
        amount,
        a.mint.decimals,
        fee,
    )?;
    invoke(
        &ix,
        &[
            a.payer_account.to_account_info(),
            a.mint.to_account_info(),
            a.merchant_account.to_account_info(),
            a.payer.to_account_info(),
        ],
    )
    .map_err(Into::into)
}

#[derive(Accounts)]
pub struct Pay<'info> {
    #[account(mut, token::mint = mint, token::authority = payer)]
    pub payer_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut, token::mint = mint)]
    pub merchant_account: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    pub payer: Signer<'info>,
    pub token_program: Program<'info, Token2022>,
}

#[error_code]
pub enum FeeError {
    #[msg("the fee cannot be computed: basis points above 10_000 or the amount does not fit")]
    Math,
}
```

Full tested solution: [`anchor/solutions/p0835_token2022_transfer_fee/src/lib.rs`](../anchor/solutions/p0835_token2022_transfer_fee/src/lib.rs)

</details>
