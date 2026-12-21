# Problem 1135: Reading a Pyth Price Account Safely

- **Difficulty:** Hard
- **Topics:** Anchor 1.x, `UncheckedAccount`, hand-written byte layout (Pyth `PriceUpdateV2`), owner check, verification level, staleness, confidence interval, decimal exponent scaling, return data, LiteSVM
- **Source:** Original. Read [Pyth: best practices](https://docs.pyth.network/price-feeds/core/best-practices) and
  [`PriceUpdateV2`](https://docs.rs/pyth-solana-receiver-sdk/latest/pyth_solana_receiver_sdk/price_update/struct.PriceUpdateV2.html)
  of the `pyth-solana-receiver-sdk` crate, whose account layout this problem reads by hand.

## Real-world context

**From job descriptions:** The Solana Foundation's program-engineer opening lists oracles and liquidation among the DeFi systems the role covers ([Solana Program Engineer: Solana Foundation](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

A lending or perps program asks an oracle for a price on every borrow, withdrawal and liquidation,
and a bad price drains the protocol. The usual review findings are the same few: the price account
was not owned by the oracle program, the price was old, the confidence interval was huge, the
update was for another asset, and the decimals were mixed up. This problem reads the account by
hand so that each of those checks is visible.

## Problem

A market (`Market`, given) values one token in dollars with one Pyth feed. A price lives in a
`PriceUpdateV2` account owned by the Pyth Solana Receiver program (`PYTH_RECEIVER_ID`, given). Its
data is, in Borsh order with little-endian integers (this follows the SDK; `PriceUpdateV2::LEN` is
134 bytes, which leaves one unused byte after a `Full` level):

```text
offset  bytes  field
0       8      discriminator: 34 241 35 99 157 126 244 205 (PRICE_UPDATE_DISCRIMINATOR)
8       32     write_authority
40      1      verification level: 1 = Full, 0 = Partial (any other value is invalid)
41      1      num_signatures, present ONLY when the level is Partial
P       32     feed_id               P = 41 for Full, 42 for Partial
P+32    8      price: i64            the real price is price * 10^exponent dollars
P+40    8      conf: u64             same scale as price
P+48    4      exponent: i32
P+52    8      publish_time: i64     Unix seconds
P+60    8      prev_publish_time: i64
P+68    8      ema_price: i64
P+76    8      ema_conf: u64         (P+84 holds posted_slot: u64, which you do not read)
```

`Market { admin, feed_id, max_age_secs, max_conf_bps, token_decimals, bump }` is created by
`init_market` (given). The instruction `quote(amount)` returns the dollar value of `amount` base
units of the market's token, in micro-dollars (10^-6 dollar), as return data. You write four pieces:

1. `decode_price_update(data)`: read the fields of `PriceUpdate` (given struct) from the bytes. Fail
   with `OracleError::MalformedAccount` when the data does not start with the discriminator, when
   the level byte is missing or not 0 or 1, or when the data is shorter than `P + 84` bytes (the
   whole price message must be present). Longer data is fine.
2. `validated_price(update, market, now)`: return the price as a positive `u64`, or fail with the
   first failing check of this list, in this order:
   `NotFullyVerified` (the level is Partial), `FeedMismatch` (`update.feed_id != market.feed_id`),
   `StalePrice` (`publish_time + max_age_secs < now`; a price published exactly `max_age_secs`
   ago is still fresh, and a `publish_time` after `now` is fresh), `NonPositivePrice` (`price <= 0`),
   `ConfidenceTooWide` (`conf / price > max_conf_bps / 10_000`; equality is accepted).
3. `usd_value(amount, price, exponent, token_decimals)`: `amount * price * 10^exponent / 10^token_decimals`
   dollars, expressed in micro-dollars, rounded down once at the end. In other words multiply
   `amount * price` by `10^shift` with `shift = exponent + 6 - token_decimals` (divide when `shift`
   is negative). Fail with `OracleError::Overflow` when `|shift| > 38` or when the result does not
   fit in a `u64`.
4. The body of `quote`: the price account must be owned by `PYTH_RECEIVER_ID` (`WrongOwner`, checked
   first, before the data is read); decode it, read `now` from the `Clock` sysvar, validate the price
   and return `usd_value(..)`.

The tests build real transactions and run them in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled program,
with price accounts written by hand into the test chain.

## Examples

```text
market: SOL/USD feed, max_age_secs 60, max_conf_bps 100 (1%), token_decimals 9
update: Full, price 15_025_000_000, conf 15_025_000, exponent -8 (150.25 dollars), publish_time 1_000_000

now = 1_000_030, quote(2_000_000_000)   -> 300_500_000  (2 SOL = 300.50 dollars)
now = 1_000_060                         -> still fresh;  now = 1_000_061 -> error StalePrice (6004)
conf = 150_250_000 (exactly 1%)         -> ok;  conf = 150_250_001 -> error ConfidenceTooWide (6006)
the same bytes in an account owned by the System program or by this program -> error WrongOwner (6000)
level byte 0 (Partial)                  -> error NotFullyVerified (6002); other feed_id -> FeedMismatch (6003)

usd_value(1_000_000, 99_980_000, -8, 6) -> 999_800     (1 USDC at 0.9998 dollars)
usd_value(5, 3, 2, 0)                   -> 1_500_000_000 (5 tokens at 300 dollars)
usd_value(1_999, 1, -8, 0)              -> 19            (19.99 rounds down)
usd_value(100, 1, -45, 0)               -> error Overflow (6007): shift = -39
```

## Constraints

- Never panic on bad account data: every out-of-range access must become an `OracleError`.
- Use `u128` or `i128` for every intermediate value that can exceed 64 bits; no `as` casts that can wrap.
- Do not change the account structs, the constants, the instruction signatures or the tests.

## Hints

1. The level byte at offset 40 decides where the message starts, so read it before the fields.
   `data.get(a..b)` returns `None` instead of panicking when the data is too short.
2. Compare ages as `i128` (`publish_time + max_age_secs >= now`) and confidence without division
   (`conf * 10_000 <= price * max_conf_bps`, both sides in `u128`).
3. For `usd_value`, work out `shift` in `i64`, compute `10u128.pow(shift.unsigned_abs())` only after
   checking the range, multiply or divide `amount * price` (it fits in a `u128`), and convert back
   with `u64::try_from`.

## Starter code

Write your code in [`anchor/practice/p1135_oracle_staleness_and_confidence/src/lib.rs`](../anchor/practice/p1135_oracle_staleness_and_confidence/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1135_oracle_staleness_and_confidence/Cargo.toml
cargo test -p p1135_oracle_staleness_and_confidence_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("64bsXYPtxpGdtbVEuzdLRmyrriXPoZVKjojFLsZSm64m");

/// The program that owns real Pyth price update accounts (the Pyth Solana Receiver).
pub const PYTH_RECEIVER_ID: Pubkey = pubkey!("rec5EKMGg6MxZYaMdyBfgwp4d5rB9T1VQH5pJv5LtFJ");

/// The first 8 bytes of every `PriceUpdateV2` account.
pub const PRICE_UPDATE_DISCRIMINATOR: [u8; 8] = [34, 241, 35, 99, 157, 126, 244, 205];

#[program]
pub mod p1135_oracle_staleness_and_confidence {
    use super::*;

    pub fn init_market(
        ctx: Context<InitMarket>,
        feed_id: [u8; 32],
        max_age_secs: u64,
        max_conf_bps: u16,
        token_decimals: u8,
    ) -> Result<()> {
        ctx.accounts.market.set_inner(Market {
            admin: ctx.accounts.admin.key(),
            feed_id,
            max_age_secs,
            max_conf_bps,
            token_decimals,
            bump: ctx.bumps.market,
        });
        Ok(())
    }

    /// The value, in micro-dollars, of `amount` base units of the market's token. The value is
    /// returned as the instruction's return data (a little-endian `u64`).
    pub fn quote(ctx: Context<Quote>, amount: u64) -> Result<u64> {
        todo!("Write your solution here")
    }
}

/// The fields of a `PriceUpdateV2` account that the program uses.
#[derive(Clone, Debug, PartialEq)]
pub struct PriceUpdate {
    /// `true` when the verification level is `Full`, `false` for `Partial`.
    pub full: bool,
    pub feed_id: [u8; 32],
    pub price: i64,
    pub conf: u64,
    pub exponent: i32,
    pub publish_time: i64,
}

/// Decodes the bytes of a `PriceUpdateV2` account (see the layout in the statement).
pub fn decode_price_update(data: &[u8]) -> Result<PriceUpdate> {
    todo!("Write your solution here")
}

/// Returns the price of `update` as a positive `u64` if it may be used at time `now`.
pub fn validated_price(update: &PriceUpdate, market: &Market, now: i64) -> Result<u64> {
    todo!("Write your solution here")
}

/// `amount * price * 10^exponent / 10^token_decimals`, in micro-dollars (10^-6 dollar).
pub fn usd_value(amount: u64, price: u64, exponent: i32, token_decimals: u8) -> Result<u64> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
#[instruction(feed_id: [u8; 32])]
pub struct InitMarket<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + Market::INIT_SPACE,
        seeds = [b"market", feed_id.as_ref()],
        bump
    )]
    pub market: Account<'info, Market>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Quote<'info> {
    #[account(seeds = [b"market", market.feed_id.as_ref()], bump = market.bump)]
    pub market: Account<'info, Market>,
    /// CHECK: `quote` checks the owner, the layout, the feed and the freshness before using the data.
    pub price_update: UncheckedAccount<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Market {
    pub admin: Pubkey,
    /// The Pyth feed this market prices its token with.
    pub feed_id: [u8; 32],
    /// A price older than this many seconds is stale.
    pub max_age_secs: u64,
    /// The largest accepted confidence, as basis points of the price.
    pub max_conf_bps: u16,
    /// Decimals of the market's token (9 for SOL).
    pub token_decimals: u8,
    pub bump: u8,
}

#[error_code]
pub enum OracleError {
    #[msg("the price account is not owned by the Pyth receiver program")]
    WrongOwner,
    #[msg("the price account is too short or has the wrong discriminator or layout")]
    MalformedAccount,
    #[msg("the price update is not fully verified")]
    NotFullyVerified,
    #[msg("the price update is for another feed")]
    FeedMismatch,
    #[msg("the price is older than the maximum age")]
    StalePrice,
    #[msg("the price is not positive")]
    NonPositivePrice,
    #[msg("the confidence interval is too wide for the price")]
    ConfidenceTooWide,
    #[msg("arithmetic overflow or unsupported exponent")]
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
    /// The feed id of Pyth's Crypto.SOL/USD price feed.
    const SOL_USD: [u8; 32] = [
        0xef, 0x0d, 0x8b, 0x6f, 0xda, 0x2c, 0xeb, 0xa4, 0x1d, 0xa1, 0x5d, 0x40, 0x95, 0xd1, 0xda,
        0x39, 0x2a, 0x0d, 0x2f, 0x8e, 0xd0, 0xc6, 0xc7, 0xbc, 0x0f, 0x4c, 0xfa, 0xc8, 0xc2, 0x80,
        0xb5, 0x6d,
    ];
    const OTHER_FEED: [u8; 32] = [0x11; 32];
    /// 150.25 dollars with exponent -8.
    const PRICE: i64 = 15_025_000_000;
    const PUBLISHED: i64 = 1_000_000;

    fn market(max_age_secs: u64, max_conf_bps: u16) -> Market {
        Market {
            admin: Pubkey::new_unique(),
            feed_id: SOL_USD,
            max_age_secs,
            max_conf_bps,
            token_decimals: 9,
            bump: 255,
        }
    }

    fn update() -> PriceUpdate {
        PriceUpdate {
            full: true,
            feed_id: SOL_USD,
            price: PRICE,
            conf: 15_025_000,
            exponent: -8,
            publish_time: PUBLISHED,
        }
    }

    /// The bytes of a `PriceUpdateV2` account, 134 bytes long as `PriceUpdateV2::LEN` says. The
    /// fields the program does not read hold values that differ from the ones it does read.
    fn price_update_bytes(u: &PriceUpdate) -> Vec<u8> {
        let mut data = vec![34, 241, 35, 99, 157, 126, 244, 205];
        data.extend_from_slice(&[7; 32]); // write_authority
        if u.full {
            data.push(1);
        } else {
            data.extend_from_slice(&[0, 13]); // Partial { num_signatures: 13 }
        }
        data.extend_from_slice(&u.feed_id);
        data.extend_from_slice(&u.price.to_le_bytes());
        data.extend_from_slice(&u.conf.to_le_bytes());
        data.extend_from_slice(&u.exponent.to_le_bytes());
        data.extend_from_slice(&u.publish_time.to_le_bytes());
        data.extend_from_slice(&(u.publish_time - 1).to_le_bytes()); // prev_publish_time
        data.extend_from_slice(&777_777i64.to_le_bytes()); // ema_price
        data.extend_from_slice(&555u64.to_le_bytes()); // ema_conf
        data.extend_from_slice(&123u64.to_le_bytes()); // posted_slot
        data.resize(134, 0);
        data
    }

    fn oracle_error(e: OracleError) -> Option<u32> {
        Some(u32::from(e))
    }

    fn error_code(result: Result<impl std::fmt::Debug>) -> u32 {
        match result {
            Err(Error::AnchorError(e)) => e.error_code_number,
            other => panic!("expected an Anchor error, got {other:?}"),
        }
    }

    #[test]
    fn decode_reads_a_full_update_at_the_documented_offsets() {
        let data = price_update_bytes(&update());
        assert_eq!(data.len(), 134);
        assert_eq!(decode_price_update(&data).expect("a Full update"), update());
        // Only the bytes up to the end of the price message are needed.
        let exact = &data[..41 + 84];
        assert_eq!(
            decode_price_update(exact).expect("exactly enough"),
            update()
        );
    }

    #[test]
    fn decode_shifts_every_field_by_one_byte_for_a_partial_update() {
        let partial = PriceUpdate {
            full: false,
            ..update()
        };
        let data = price_update_bytes(&partial);
        assert_eq!(
            decode_price_update(&data).expect("a Partial update"),
            partial
        );
        let exact = &data[..42 + 84];
        assert_eq!(decode_price_update(exact).expect("exactly enough"), partial);
        let negative = PriceUpdate {
            price: -5,
            exponent: -300,
            publish_time: -9,
            ..update()
        };
        let decoded = decode_price_update(&price_update_bytes(&negative)).expect("signed fields");
        assert_eq!(decoded, negative);
    }

    #[test]
    fn decode_rejects_short_data_a_wrong_discriminator_and_an_unknown_level() {
        let good = price_update_bytes(&update());
        let malformed = u32::from(OracleError::MalformedAccount);
        assert_eq!(decode_price_update(&good).expect("good"), update());
        assert_eq!(error_code(decode_price_update(&[])), malformed);
        assert_eq!(error_code(decode_price_update(&good[..40])), malformed);
        assert_eq!(error_code(decode_price_update(&good[..41])), malformed);
        assert_eq!(error_code(decode_price_update(&good[..41 + 83])), malformed);
        let mut wrong_type = good.clone();
        wrong_type[0] ^= 1;
        assert_eq!(error_code(decode_price_update(&wrong_type)), malformed);
        let mut unknown_level = good.clone();
        unknown_level[40] = 2;
        assert_eq!(error_code(decode_price_update(&unknown_level)), malformed);
        assert_eq!(error_code(decode_price_update(&[0; 134])), malformed);
        // A Partial update needs one more byte than a Full one.
        let partial = price_update_bytes(&PriceUpdate {
            full: false,
            ..update()
        });
        assert_eq!(
            error_code(decode_price_update(&partial[..42 + 83])),
            malformed
        );
    }

    #[test]
    fn a_good_price_passes_and_the_checks_run_in_the_documented_order() {
        let m = market(60, 100);
        let now = PUBLISHED + 30;
        assert_eq!(
            validated_price(&update(), &m, now).expect("valid"),
            15_025_000_000
        );
        let order = |u: PriceUpdate| error_code(validated_price(&u, &m, PUBLISHED + 1_000));
        let code = |e: OracleError| u32::from(e);
        let bad = PriceUpdate {
            full: false,
            feed_id: OTHER_FEED,
            price: 0,
            conf: u64::MAX,
            ..update()
        };
        assert_eq!(order(bad.clone()), code(OracleError::NotFullyVerified));
        let bad = PriceUpdate { full: true, ..bad };
        assert_eq!(order(bad.clone()), code(OracleError::FeedMismatch));
        let bad = PriceUpdate {
            feed_id: SOL_USD,
            ..bad
        };
        assert_eq!(order(bad.clone()), code(OracleError::StalePrice));
        let fresh = PriceUpdate {
            publish_time: PUBLISHED + 1_000,
            ..bad
        };
        assert_eq!(order(fresh.clone()), code(OracleError::NonPositivePrice));
        let negative = PriceUpdate {
            price: -1,
            ..fresh.clone()
        };
        assert_eq!(order(negative), code(OracleError::NonPositivePrice));
        let wide = PriceUpdate {
            price: PRICE,
            ..fresh
        };
        assert_eq!(order(wide), code(OracleError::ConfidenceTooWide));
    }

    #[test]
    fn a_price_is_fresh_up_to_and_including_the_maximum_age_and_a_future_price_is_fresh() {
        let m = market(60, 100);
        let at = |now| validated_price(&update(), &m, now);
        assert!(at(PUBLISHED).is_ok());
        assert!(at(PUBLISHED + 60).is_ok(), "exactly max_age old is fresh");
        assert_eq!(
            error_code(at(PUBLISHED + 61)),
            u32::from(OracleError::StalePrice)
        );
        assert!(at(PUBLISHED - 500).is_ok(), "published after `now`");
        assert!(at(i64::MIN).is_ok());
        assert_eq!(error_code(at(i64::MAX)), u32::from(OracleError::StalePrice));
        // No overflow with the largest age.
        let forever = market(u64::MAX, 100);
        let u = PriceUpdate {
            publish_time: i64::MAX,
            ..update()
        };
        assert!(validated_price(&u, &forever, i64::MAX).is_ok());
        let u = PriceUpdate {
            publish_time: i64::MIN,
            ..update()
        };
        assert!(validated_price(&u, &forever, i64::MAX).is_ok());
        assert!(validated_price(&u, &market(0, 100), i64::MIN).is_ok());
    }

    #[test]
    fn the_confidence_limit_is_a_share_of_the_price_and_inclusive() {
        // 1% of 150.25 dollars is 1.5025 dollars: conf 150_250_000 at exponent -8.
        let m = market(60, 100);
        let with_conf = |conf| PriceUpdate { conf, ..update() };
        let check = |conf| validated_price(&with_conf(conf), &m, PUBLISHED);
        assert!(check(0).is_ok());
        assert!(check(150_250_000).is_ok());
        assert_eq!(
            error_code(check(150_250_001)),
            u32::from(OracleError::ConfidenceTooWide)
        );
        // 0 bps accepts no uncertainty at all; 10_000 bps accepts a confidence equal to the price.
        assert!(validated_price(&with_conf(0), &market(60, 0), PUBLISHED).is_ok());
        assert_eq!(
            error_code(validated_price(&with_conf(1), &market(60, 0), PUBLISHED)),
            u32::from(OracleError::ConfidenceTooWide)
        );
        assert!(validated_price(&with_conf(PRICE as u64), &market(60, 10_000), PUBLISHED).is_ok());
        // The product conf * 10_000 does not fit in 64 bits.
        let huge = PriceUpdate {
            price: i64::MAX,
            conf: u64::MAX / 2,
            ..update()
        };
        assert!(validated_price(&huge, &market(60, 10_000), PUBLISHED).is_ok());
        assert_eq!(
            error_code(validated_price(&huge, &market(60, 100), PUBLISHED)),
            u32::from(OracleError::ConfidenceTooWide)
        );
    }

    #[test]
    fn usd_value_scales_by_the_exponent_and_the_token_decimals() {
        // 2 SOL (9 decimals) at 150.25 dollars (exponent -8) is 300.50 dollars = 300_500_000 micro-dollars.
        assert_eq!(
            usd_value(2_000_000_000, 15_025_000_000, -8, 9).unwrap(),
            300_500_000
        );
        // 1 USDC (6 decimals) at 0.9998 dollars.
        assert_eq!(usd_value(1_000_000, 99_980_000, -8, 6).unwrap(), 999_800);
        // A positive exponent multiplies: 5 whole tokens at 3 * 10^2 dollars is 1_500 dollars.
        assert_eq!(usd_value(5, 3, 2, 0).unwrap(), 1_500_000_000);
        assert_eq!(usd_value(0, 15_025_000_000, -8, 9).unwrap(), 0);
        // 7 whole tokens of a 6-decimals token at 0.012345 dollars (exponent -6), then at
        // 0.0012345 dollars (exponent -7): 86_415 and 8_641.5 micro-dollars, rounded down.
        assert_eq!(usd_value(7_000_000, 12_345, -6, 6).unwrap(), 86_415);
        assert_eq!(usd_value(7_000_000, 12_345, -7, 6).unwrap(), 8_641);
    }

    #[test]
    fn usd_value_rounds_down_once_and_rejects_overflow_and_unsupported_exponents() {
        let overflow = u32::from(OracleError::Overflow);
        // 1 lamport is worth 0.00000015 dollars: below one micro-dollar.
        assert_eq!(usd_value(1, 15_025_000_000, -8, 9).unwrap(), 0);
        // One division at the end: 1_999 / 100 = 19, not 20.
        assert_eq!(usd_value(1_999, 1, -8, 0).unwrap(), 19);
        assert_eq!(
            usd_value(10_000_000_000_000, 1, 0, 0).unwrap(),
            10_000_000_000_000_000_000
        );
        assert_eq!(error_code(usd_value(20_000_000_000_000, 1, 0, 0)), overflow);
        assert_eq!(error_code(usd_value(u64::MAX, 1, 0, 0)), overflow);
        // The product amount * price (1.8e21) does not fit in 64 bits, but the value does.
        assert_eq!(usd_value(u64::MAX, 100, -8, 6).unwrap(), 18_446_744_073_709);
        assert_eq!(error_code(usd_value(u64::MAX, u64::MAX, -8, 0)), overflow);
        // Only shifts between -38 and 38 are supported.
        assert_eq!(usd_value(100, 1, -44, 0).unwrap(), 0);
        assert_eq!(error_code(usd_value(100, 1, -45, 0)), overflow);
        assert_eq!(error_code(usd_value(100, 1, 33, 0)), overflow);
        assert_eq!(error_code(usd_value(1, 1, 32, 0)), overflow);
        assert_eq!(error_code(usd_value(1, 1, i32::MAX, 0)), overflow);
        assert_eq!(error_code(usd_value(1, 1, i32::MIN, 255)), overflow);
    }

    struct World {
        svm: LiteSVM,
        payer: Keypair,
        market: Pubkey,
    }

    /// A market for the SOL/USD feed (maximum age 60 seconds, maximum confidence 1%, a 9-decimals
    /// token) and a clock at 1_000_030, thirty seconds after the price was published.
    fn world() -> World {
        let (mut svm, payer) = test_utils::setup!(ID);
        let market = Pubkey::find_program_address(&[b"market", SOL_USD.as_ref()], &ID).0;
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::InitMarket {
                market,
                admin: payer.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitMarket {
                feed_id: SOL_USD,
                max_age_secs: 60,
                max_conf_bps: 100,
                token_decimals: 9,
            }
            .data(),
        };
        send(&mut svm, &payer, &[ix], &[]).expect("init_market");
        let mut w = World { svm, payer, market };
        set_time(&mut w, PUBLISHED + 30);
        w
    }

    fn set_time(w: &mut World, unix_timestamp: i64) {
        let mut clock = w.svm.get_sysvar::<Clock>();
        clock.unix_timestamp = unix_timestamp;
        w.svm.set_sysvar(&clock);
    }

    /// Writes a price account with `data`, owned by `owner`, and returns its address.
    fn plant(w: &mut World, owner: Pubkey, data: Vec<u8>) -> Pubkey {
        let address = Pubkey::new_unique();
        put_account(&mut w.svm, address, owner, data);
        address
    }

    fn plant_real(w: &mut World, u: &PriceUpdate) -> Pubkey {
        plant(w, PYTH_RECEIVER_ID, price_update_bytes(u))
    }

    fn quote(w: &mut World, price_update: Pubkey, amount: u64) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Quote {
                market: w.market,
                price_update,
            }
            .to_account_metas(None),
            data: instruction::Quote { amount }.data(),
        };
        send(&mut w.svm, &w.payer, &[ix], &[])
    }

    /// The `u64` the program returned.
    fn quoted(result: &TransactionResult) -> u64 {
        let meta = result.as_ref().expect("the quote succeeded");
        assert_eq!(meta.return_data.program_id, ID);
        u64::from_le_bytes(
            meta.return_data
                .data
                .as_slice()
                .try_into()
                .expect("8 bytes"),
        )
    }

    #[test]
    fn quote_returns_the_value_in_micro_dollars_as_return_data() {
        let mut w = world();
        let feed = plant_real(&mut w, &update());
        assert_eq!(quoted(&quote(&mut w, feed, 2_000_000_000)), 300_500_000);
        assert_eq!(quoted(&quote(&mut w, feed, 1_000_000_000)), 150_250_000);
        assert_eq!(quoted(&quote(&mut w, feed, 1)), 0);
        let market = w.svm.get_account(&w.market).expect("Market");
        let stored = Market::try_deserialize(&mut market.data.as_slice()).expect("a Market");
        assert_eq!(stored.feed_id, SOL_USD);
    }

    #[test]
    fn quote_reads_the_price_from_a_price_account_of_the_pyth_receiver_only() {
        let mut w = world();
        let genuine = plant_real(&mut w, &update());
        assert_eq!(quoted(&quote(&mut w, genuine, 1_000_000_000)), 150_250_000);
        // The same bytes, planted by an attacker with a price 100 times higher.
        let forged = PriceUpdate {
            price: PRICE * 100,
            conf: 1,
            ..update()
        };
        for owner in [SYSTEM, Pubkey::new_unique(), ID] {
            let feed = plant(&mut w, owner, price_update_bytes(&forged));
            let result = quote(&mut w, feed, 1_000_000_000);
            assert_eq!(custom_error(&result), oracle_error(OracleError::WrongOwner));
        }
    }

    #[test]
    fn quote_rejects_stale_prices_and_follows_the_clock() {
        let mut w = world();
        let feed = plant_real(&mut w, &update());
        quoted(&quote(&mut w, feed, 1_000_000_000));
        set_time(&mut w, PUBLISHED + 60);
        quoted(&quote(&mut w, feed, 1_000_000_000));
        set_time(&mut w, PUBLISHED + 61);
        let result = quote(&mut w, feed, 1_000_000_000);
        assert_eq!(custom_error(&result), oracle_error(OracleError::StalePrice));
        // A fresher update in another account is accepted at the same time.
        let newer = PriceUpdate {
            publish_time: PUBLISHED + 55,
            price: PRICE + 100_000_000,
            ..update()
        };
        let feed = plant_real(&mut w, &newer);
        assert_eq!(quoted(&quote(&mut w, feed, 1_000_000_000)), 151_250_000);
    }

    #[test]
    fn quote_rejects_wide_confidence_partial_verification_and_other_feeds() {
        let mut w = world();
        let good = plant_real(&mut w, &update());
        quoted(&quote(&mut w, good, 1_000_000_000));
        let cases = [
            (
                PriceUpdate {
                    conf: 150_250_001,
                    ..update()
                },
                OracleError::ConfidenceTooWide,
            ),
            (
                PriceUpdate {
                    full: false,
                    ..update()
                },
                OracleError::NotFullyVerified,
            ),
            (
                PriceUpdate {
                    feed_id: OTHER_FEED,
                    ..update()
                },
                OracleError::FeedMismatch,
            ),
            (
                PriceUpdate {
                    price: -PRICE,
                    ..update()
                },
                OracleError::NonPositivePrice,
            ),
        ];
        for (u, expected) in cases {
            let feed = plant_real(&mut w, &u);
            let result = quote(&mut w, feed, 1_000_000_000);
            assert_eq!(custom_error(&result), oracle_error(expected));
        }
    }

    #[test]
    fn quote_rejects_garbage_data_and_overflowing_values() {
        let mut w = world();
        let good = plant_real(&mut w, &update());
        quoted(&quote(&mut w, good, 1_000_000_000));
        let garbage = plant(&mut w, PYTH_RECEIVER_ID, vec![0; 134]);
        let result = quote(&mut w, garbage, 1);
        assert_eq!(
            custom_error(&result),
            oracle_error(OracleError::MalformedAccount)
        );
        let truncated = plant(
            &mut w,
            PYTH_RECEIVER_ID,
            price_update_bytes(&update())[..100].to_vec(),
        );
        let result = quote(&mut w, truncated, 1);
        assert_eq!(
            custom_error(&result),
            oracle_error(OracleError::MalformedAccount)
        );
        // A huge price times a huge amount does not fit in a u64 of micro-dollars.
        let huge = PriceUpdate {
            price: i64::MAX,
            conf: 0,
            ..update()
        };
        let huge = plant_real(&mut w, &huge);
        let result = quote(&mut w, huge, u64::MAX);
        assert_eq!(custom_error(&result), oracle_error(OracleError::Overflow));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Each check closes one way to feed the program a wrong price. The owner check comes first
because every other byte of an account is attacker-controlled when the attacker owns it: anybody can
create an account with these exact bytes and a price 100 times higher. The level check matters
because a `Partial` update carries fewer verified signatures, and the official SDK's
`get_price_no_older_than` also demands `Full`. The feed check stops a valid update for another asset
(a stablecoin price used for SOL). Staleness is `publish_time + max_age >= now` in `i128`, which is
how the SDK compares (and, like the SDK, it does not reject a price published after `now`; a
stricter program could add an upper bound). The confidence check is a ratio, written as a product to
avoid division and rounding. Finally the exponent turns the integer price into dollars: the value
is `amount * price` scaled by a single power of ten, so the program rounds once, at the end, in
favour of the protocol (down).

**Rust concepts:** hand-written little-endian decoding with `from_le_bytes` over slices obtained
from `get`, `i128` and `u128` widening, `checked_mul`, `u64::try_from`,
[`i64::unsigned_abs`](https://doc.rust-lang.org/std/primitive.i64.html#method.unsigned_abs),
[`Clock::get`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/prelude/struct.Clock.html), a handler
that returns a value (Anchor stores it as return data).

```rust
use anchor_lang::prelude::*;

declare_id!("64bsXYPtxpGdtbVEuzdLRmyrriXPoZVKjojFLsZSm64m");

/// The program that owns real Pyth price update accounts (the Pyth Solana Receiver).
pub const PYTH_RECEIVER_ID: Pubkey = pubkey!("rec5EKMGg6MxZYaMdyBfgwp4d5rB9T1VQH5pJv5LtFJ");

/// The first 8 bytes of every `PriceUpdateV2` account.
pub const PRICE_UPDATE_DISCRIMINATOR: [u8; 8] = [34, 241, 35, 99, 157, 126, 244, 205];

#[program]
pub mod p1135_oracle_staleness_and_confidence {
    use super::*;

    pub fn init_market(
        ctx: Context<InitMarket>,
        feed_id: [u8; 32],
        max_age_secs: u64,
        max_conf_bps: u16,
        token_decimals: u8,
    ) -> Result<()> {
        ctx.accounts.market.set_inner(Market {
            admin: ctx.accounts.admin.key(),
            feed_id,
            max_age_secs,
            max_conf_bps,
            token_decimals,
            bump: ctx.bumps.market,
        });
        Ok(())
    }

    /// The value, in micro-dollars, of `amount` base units of the market's token. The value is
    /// returned as the instruction's return data (a little-endian `u64`).
    pub fn quote(ctx: Context<Quote>, amount: u64) -> Result<u64> {
        let feed = &ctx.accounts.price_update;
        require_keys_eq!(*feed.owner, PYTH_RECEIVER_ID, OracleError::WrongOwner);
        let update = decode_price_update(&feed.try_borrow_data()?)?;
        let now = Clock::get()?.unix_timestamp;
        let price = validated_price(&update, &ctx.accounts.market, now)?;
        usd_value(
            amount,
            price,
            update.exponent,
            ctx.accounts.market.token_decimals,
        )
    }
}

/// The fields of a `PriceUpdateV2` account that the program uses.
#[derive(Clone, Debug, PartialEq)]
pub struct PriceUpdate {
    /// `true` when the verification level is `Full`, `false` for `Partial`.
    pub full: bool,
    pub feed_id: [u8; 32],
    pub price: i64,
    pub conf: u64,
    pub exponent: i32,
    pub publish_time: i64,
}

/// Decodes the bytes of a `PriceUpdateV2` account (see the layout in the statement).
pub fn decode_price_update(data: &[u8]) -> Result<PriceUpdate> {
    let malformed = || error!(OracleError::MalformedAccount);
    require!(
        data.starts_with(&PRICE_UPDATE_DISCRIMINATOR),
        OracleError::MalformedAccount
    );
    let (start, full) = match data.get(40) {
        Some(0) => (42, false),
        Some(1) => (41, true),
        _ => return Err(malformed()),
    };
    let body = data.get(start..start + 84).ok_or_else(malformed)?;
    fn le<const N: usize>(body: &[u8], at: usize) -> [u8; N] {
        let mut out = [0u8; N];
        out.copy_from_slice(&body[at..at + N]);
        out
    }
    Ok(PriceUpdate {
        full,
        feed_id: le(body, 0),
        price: i64::from_le_bytes(le(body, 32)),
        conf: u64::from_le_bytes(le(body, 40)),
        exponent: i32::from_le_bytes(le(body, 48)),
        publish_time: i64::from_le_bytes(le(body, 52)),
    })
}

/// Returns the price of `update` as a positive `u64` if it may be used at time `now`.
pub fn validated_price(update: &PriceUpdate, market: &Market, now: i64) -> Result<u64> {
    require!(update.full, OracleError::NotFullyVerified);
    require!(update.feed_id == market.feed_id, OracleError::FeedMismatch);
    let fresh_until = i128::from(update.publish_time) + i128::from(market.max_age_secs);
    require!(fresh_until >= i128::from(now), OracleError::StalePrice);
    let price = u64::try_from(update.price)
        .ok()
        .filter(|price| *price > 0)
        .ok_or(OracleError::NonPositivePrice)?;
    require!(
        u128::from(update.conf) * 10_000 <= u128::from(price) * u128::from(market.max_conf_bps),
        OracleError::ConfidenceTooWide
    );
    Ok(price)
}

/// `amount * price * 10^exponent / 10^token_decimals`, in micro-dollars (10^-6 dollar).
pub fn usd_value(amount: u64, price: u64, exponent: i32, token_decimals: u8) -> Result<u64> {
    let shift = i64::from(exponent) + 6 - i64::from(token_decimals);
    let power = u32::try_from(shift.unsigned_abs())
        .ok()
        .filter(|power| *power <= 38)
        .ok_or(OracleError::Overflow)?;
    let scale = 10u128.pow(power);
    let product = u128::from(amount) * u128::from(price);
    let value = if shift >= 0 {
        product.checked_mul(scale).ok_or(OracleError::Overflow)?
    } else {
        product / scale
    };
    u64::try_from(value).map_err(|_| error!(OracleError::Overflow))
}

#[derive(Accounts)]
#[instruction(feed_id: [u8; 32])]
pub struct InitMarket<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + Market::INIT_SPACE,
        seeds = [b"market", feed_id.as_ref()],
        bump
    )]
    pub market: Account<'info, Market>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Quote<'info> {
    #[account(seeds = [b"market", market.feed_id.as_ref()], bump = market.bump)]
    pub market: Account<'info, Market>,
    /// CHECK: `quote` checks the owner, the layout, the feed and the freshness before using the data.
    pub price_update: UncheckedAccount<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Market {
    pub admin: Pubkey,
    /// The Pyth feed this market prices its token with.
    pub feed_id: [u8; 32],
    /// A price older than this many seconds is stale.
    pub max_age_secs: u64,
    /// The largest accepted confidence, as basis points of the price.
    pub max_conf_bps: u16,
    /// Decimals of the market's token (9 for SOL).
    pub token_decimals: u8,
    pub bump: u8,
}

#[error_code]
pub enum OracleError {
    #[msg("the price account is not owned by the Pyth receiver program")]
    WrongOwner,
    #[msg("the price account is too short or has the wrong discriminator or layout")]
    MalformedAccount,
    #[msg("the price update is not fully verified")]
    NotFullyVerified,
    #[msg("the price update is for another feed")]
    FeedMismatch,
    #[msg("the price is older than the maximum age")]
    StalePrice,
    #[msg("the price is not positive")]
    NonPositivePrice,
    #[msg("the confidence interval is too wide for the price")]
    ConfidenceTooWide,
    #[msg("arithmetic overflow or unsupported exponent")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1135_oracle_staleness_and_confidence/src/lib.rs`](../anchor/solutions/p1135_oracle_staleness_and_confidence/src/lib.rs)

</details>
