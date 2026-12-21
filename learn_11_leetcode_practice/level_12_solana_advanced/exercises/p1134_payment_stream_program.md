# Problem 1134: Linear Payment Streams With Deposit, Withdraw and Cancel

- **Difficulty:** Medium
- **Topics:** Anchor 1.x, token vault PDA, `transfer_checked` CPI with PDA signer seeds, linear accrual, `Clock`, `emit!` events, `dup` accounts, LiteSVM
- **Source:** Original. Read [`emit!`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/macro.emit.html),
  [Anchor: PDAs](https://www.anchor-lang.com/docs/basics/pda) and
  [`transfer_checked`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token_2022/fn.transfer_checked.html).

## Real-world context

**From job descriptions:** Zama's Solana program-engineer opening lists "PDAs and seeds, account validation, CPIs and signer privileges, rent, and upgrade authority" among what the engineer must know ([Solana Program Engineer: Zama](https://web3.career/solana-program-engineer-zama/156736)).

Payroll, vesting and subscription products stream tokens by the second instead of paying in
lumps: the funds sit in a vault that only a PDA can move, and every withdrawal is a CPI signed
with that PDA's seeds. Reviewers check the accrual rounding, who may call each instruction, and
that cancelling pays both sides exactly once. Indexers and wallets follow the events, so the
names and fields below are fixed (later TypeScript problems of this level call this program).

## Problem

A stream locks `deposit` tokens of one mint. Nothing has accrued up to `start_time`; from then on
the accrued part grows linearly and reaches the whole deposit at `end_time` (Unix timestamps from
`Clock::get()?.unix_timestamp`). The recipient withdraws what has accrued; either party may cancel
and split what is left.

```text
Stream { sender, recipient, mint: Pubkey, id: u64, deposit: u64, withdrawn: u64,
         start_time: i64, end_time: i64, canceled: bool, bump: u8 }
    // PDA, seeds [b"stream", sender, id as 8 little-endian bytes]; `id` lets one sender open many
    // streams (the given `init` fails when an `id` is used twice)
vault: the token account with seeds [b"vault", stream], owned (as a token account) by the Stream PDA
event StreamCreated { stream, sender, recipient, mint: Pubkey, id: u64, deposit: u64, start_time: i64, end_time: i64 }
event Withdrawn { stream, recipient: Pubkey, amount: u64, total_withdrawn: u64 }
```

The account structs, the events and the errors are given (the constraints check seeds, mints and
token owners). You write four pieces:

1. `accrued(deposit, start_time, end_time, now)`: `0` when `now <= start_time`, `deposit` when
   `now >= end_time`, otherwise `deposit * (now - start_time) / (end_time - start_time)` rounded
   down. It must not overflow for any `u64` deposit and any `i64` times.
2. `create_stream(id, deposit, start_time, end_time)`: fail with `StreamError::ZeroDeposit` if
   `deposit == 0`, then with `InvalidTimeRange` if `end_time <= start_time`. Store the `Stream`
   (`withdrawn = 0`, `canceled = false`, the bump of the PDA), move `deposit` from the sender's
   token account to the vault with `transfer_checked` (the sender signs) and emit `StreamCreated`.
3. `withdraw(amount)`: only the recipient may sign (given constraint, error `Unauthorized`). Check
   in this order: the stream is not canceled (`StreamCanceled`), `amount > 0` (`ZeroAmount`),
   `amount <= accrued - withdrawn` (`ExceedsAvailable`). Add `amount` to `withdrawn`, move it from
   the vault to the recipient's token account with a CPI signed by the Stream PDA and emit
   `Withdrawn` with the new `total_withdrawn`.
4. `cancel()`: the signer must be the sender or the recipient (`Unauthorized`); then the stream
   must not be canceled (`StreamCanceled`). With `earned = accrued(..)` at the current time, pay
   the recipient `earned - withdrawn` and the sender `deposit - earned` out of the vault (both
   CPIs signed by the Stream PDA; the constraints already force each token account to belong to
   the right party), set `withdrawn = earned` and `canceled = true`. After that the vault is
   empty and the `Stream` stays as a receipt. `cancel` emits no event.

A stream from a wallet to itself is allowed. Then `cancel` receives the same token account as
`sender_token` and as `recipient_token`; Anchor 1.x rejects a mutable account that is passed twice
unless the field says `dup`, which the given `Cancel` struct does for `recipient_token`.

The tests build real transactions and run them in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
accrued(1_000_000, 1_000, 2_000, now):  now = 999 -> 0,  1_000 -> 0,  1_001 -> 1_000,
                                        1_333 -> 333_000,  1_500 -> 500_000,  2_000 -> 1_000_000
accrued(10, 0, 3, now):                 now = 1 -> 3 (3.33 rounds down),  2 -> 6,  3 -> 10

create_stream(id 1, 1_000_000, 1_000, 2_000): the vault holds 1_000_000, the sender 1_000_000 less
at t = 1_250   withdraw(100_000)  -> ok, withdrawn 100_000, event Withdrawn { amount 100_000, total_withdrawn 100_000 }
               withdraw(150_001)  -> error ExceedsAvailable (6003): only 250_000 - 100_000 = 150_000 are available
               withdraw(150_000)  -> ok, total_withdrawn 250_000
at t = 1_400   the sender cancels -> earned 400_000: the recipient gets 400_000 - 250_000 = 150_000,
               the sender gets 600_000 back, the vault is empty, canceled = true, withdrawn = 400_000
any later withdraw or cancel      -> error StreamCanceled (6004)
create_stream(.., deposit 0, ..)  -> error ZeroDeposit (6000);  end_time <= start_time -> InvalidTimeRange (6001)
```

## Constraints

- The signer seeds of the Stream PDA are `[b"stream", sender, &id.to_le_bytes(), &[bump]]`.
- No arithmetic may overflow: use `u128` and checked operations.
- Do not change the account structs, the events, the errors, the instruction signatures or the tests.

## Hints

1. `now.abs_diff(start_time)` is the (non-negative) distance of two `i64` as a `u64`, so it cannot
   overflow; multiply in `u128`.
2. In Anchor 1.x `CpiContext::new` and `new_with_signer` take the program id
   (`ctx.accounts.token_program.key()`). Copy what you need from `stream` (sender, id, bump) into
   locals before you borrow the account again for the CPI.
3. In `cancel` read the clock once and compute `earned` once; both payouts follow from `earned`,
   `withdrawn` and `deposit`.

## Starter code

Write your code in [`anchor/practice/p1134_payment_stream_program/src/lib.rs`](../anchor/practice/p1134_payment_stream_program/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1134_payment_stream_program/Cargo.toml
cargo test -p p1134_payment_stream_program_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

declare_id!("BQt1Kw6LEKogfebsciAKybTJzikDWSPcjGuTaF9KbURM");

#[program]
pub mod p1134_payment_stream_program {
    use super::*;

    pub fn create_stream(
        ctx: Context<CreateStream>,
        id: u64,
        deposit: u64,
        start_time: i64,
        end_time: i64,
    ) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn cancel(ctx: Context<Cancel>) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// The part of `deposit` that has accrued at `now`: nothing up to `start_time`, everything from
/// `end_time` on, and in between `deposit * (now - start_time) / (end_time - start_time)` rounded down.
pub fn accrued(deposit: u64, start_time: i64, end_time: i64, now: i64) -> Result<u64> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct CreateStream<'info> {
    #[account(mut)]
    pub sender: Signer<'info>,
    /// CHECK: only its address is stored; the recipient does not sign.
    pub recipient: UncheckedAccount<'info>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = sender,
        token::token_program = token_program
    )]
    pub sender_token: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init,
        payer = sender,
        space = 8 + Stream::INIT_SPACE,
        seeds = [b"stream", sender.key().as_ref(), &id.to_le_bytes()],
        bump
    )]
    pub stream: Account<'info, Stream>,
    #[account(
        init,
        payer = sender,
        seeds = [b"vault", stream.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = stream,
        token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    pub recipient: Signer<'info>,
    #[account(
        mut,
        seeds = [b"stream", stream.sender.as_ref(), &stream.id.to_le_bytes()],
        bump = stream.bump,
        has_one = recipient @ StreamError::Unauthorized,
        has_one = mint
    )]
    pub stream: Account<'info, Stream>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        seeds = [b"vault", stream.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = stream,
        token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = recipient,
        token::token_program = token_program
    )]
    pub recipient_token: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct Cancel<'info> {
    pub canceler: Signer<'info>,
    #[account(
        mut,
        seeds = [b"stream", stream.sender.as_ref(), &stream.id.to_le_bytes()],
        bump = stream.bump,
        has_one = mint
    )]
    pub stream: Account<'info, Stream>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        seeds = [b"vault", stream.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = stream,
        token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = stream.sender,
        token::token_program = token_program
    )]
    pub sender_token: InterfaceAccount<'info, TokenAccount>,
    // `dup`: a stream from a wallet to itself passes the same token account twice.
    #[account(
        mut,
        dup,
        token::mint = mint,
        token::authority = stream.recipient,
        token::token_program = token_program
    )]
    pub recipient_token: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[account]
#[derive(InitSpace)]
pub struct Stream {
    pub sender: Pubkey,
    pub recipient: Pubkey,
    pub mint: Pubkey,
    pub id: u64,
    /// Tokens locked in the vault when the stream was created.
    pub deposit: u64,
    /// Tokens the recipient has received so far (after `cancel`: everything the recipient got).
    pub withdrawn: u64,
    pub start_time: i64,
    pub end_time: i64,
    pub canceled: bool,
    pub bump: u8,
}

#[event]
pub struct StreamCreated {
    pub stream: Pubkey,
    pub sender: Pubkey,
    pub recipient: Pubkey,
    pub mint: Pubkey,
    pub id: u64,
    pub deposit: u64,
    pub start_time: i64,
    pub end_time: i64,
}

#[event]
pub struct Withdrawn {
    pub stream: Pubkey,
    pub recipient: Pubkey,
    pub amount: u64,
    pub total_withdrawn: u64,
}

#[error_code]
pub enum StreamError {
    #[msg("the deposit must be greater than zero")]
    ZeroDeposit,
    #[msg("the end time must be after the start time")]
    InvalidTimeRange,
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("the amount is above what has accrued and not yet been withdrawn")]
    ExceedsAvailable,
    #[msg("the stream was canceled")]
    StreamCanceled,
    #[msg("only the recipient (or, for cancel, the sender or recipient) may do this")]
    Unauthorized,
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
    use anchor_lang::{AccountDeserialize, Event, InstructionData, ToAccountMetas};
    use test_utils::token::{
        get_spl_account, spl_token, CreateAssociatedTokenAccount, CreateMint, MintTo, TOKEN_ID,
    };
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const START: i64 = 1_000;
    const END: i64 = 2_000;
    const DEPOSIT: u64 = 1_000_000;
    const SENDER_FUNDS: u64 = 10_000_000;

    struct World {
        svm: LiteSVM,
        sender: Keypair,
        recipient: Keypair,
        mint: Pubkey,
        sender_token: Pubkey,
        recipient_token: Pubkey,
    }

    /// Alice (sender) holds 10_000_000 base units of a 6-decimals mint; Bob (recipient) holds 0.
    /// The clock starts at 500, before every stream of these tests begins.
    fn world() -> World {
        let (mut svm, sender) = test_utils::setup!(ID);
        let recipient = funded_keypair(&mut svm, 1_000_000_000);
        let mint = CreateMint::new(&mut svm, &sender)
            .decimals(6)
            .send()
            .expect("mint");
        let sender_token = CreateAssociatedTokenAccount::new(&mut svm, &sender, &mint)
            .send()
            .expect("sender token account");
        MintTo::new(&mut svm, &sender, &mint, &sender_token, SENDER_FUNDS)
            .send()
            .expect("fund the sender");
        let recipient_token = CreateAssociatedTokenAccount::new(&mut svm, &sender, &mint)
            .owner(&recipient.pubkey())
            .send()
            .expect("recipient token account");
        let mut w = World {
            svm,
            sender,
            recipient,
            mint,
            sender_token,
            recipient_token,
        };
        set_time(&mut w, 500);
        w
    }

    fn set_time(w: &mut World, unix_timestamp: i64) {
        let mut clock = w.svm.get_sysvar::<Clock>();
        clock.unix_timestamp = unix_timestamp;
        w.svm.set_sysvar(&clock);
    }

    fn stream_address(w: &World, id: u64) -> Pubkey {
        let sender = w.sender.pubkey();
        let seeds: &[&[u8]] = &[b"stream", sender.as_ref(), &id.to_le_bytes()];
        Pubkey::find_program_address(seeds, &ID).0
    }

    fn vault_address(stream: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"vault", stream.as_ref()], &ID).0
    }

    fn create_ix(w: &World, id: u64, deposit: u64, start_time: i64, end_time: i64) -> Instruction {
        let stream = stream_address(w, id);
        Instruction {
            program_id: ID,
            accounts: accounts::CreateStream {
                sender: w.sender.pubkey(),
                recipient: w.recipient.pubkey(),
                mint: w.mint,
                sender_token: w.sender_token,
                stream,
                vault: vault_address(&stream),
                token_program: TOKEN_ID,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::CreateStream {
                id,
                deposit,
                start_time,
                end_time,
            }
            .data(),
        }
    }

    fn withdraw_ix(w: &World, id: u64, signer: &Pubkey, to: &Pubkey, amount: u64) -> Instruction {
        let stream = stream_address(w, id);
        Instruction {
            program_id: ID,
            accounts: accounts::Withdraw {
                recipient: *signer,
                stream,
                mint: w.mint,
                vault: vault_address(&stream),
                recipient_token: *to,
                token_program: TOKEN_ID,
            }
            .to_account_metas(None),
            data: instruction::Withdraw { amount }.data(),
        }
    }

    fn cancel_ix(
        w: &World,
        id: u64,
        signer: &Pubkey,
        sender_token: &Pubkey,
        recipient_token: &Pubkey,
    ) -> Instruction {
        let stream = stream_address(w, id);
        Instruction {
            program_id: ID,
            accounts: accounts::Cancel {
                canceler: *signer,
                stream,
                mint: w.mint,
                vault: vault_address(&stream),
                sender_token: *sender_token,
                recipient_token: *recipient_token,
                token_program: TOKEN_ID,
            }
            .to_account_metas(None),
            data: instruction::Cancel {}.data(),
        }
    }

    /// Alice creates stream `id` with the standard terms (1_000_000 over 1_000..2_000).
    fn create(w: &mut World, id: u64) {
        let ix = create_ix(w, id, DEPOSIT, START, END);
        send(&mut w.svm, &w.sender, &[ix], &[]).expect("create_stream");
    }

    /// Bob withdraws `amount` from stream `id` into his own token account.
    fn withdraw(w: &mut World, id: u64, amount: u64) -> TransactionResult {
        let ix = withdraw_ix(w, id, &w.recipient.pubkey(), &w.recipient_token, amount);
        send(&mut w.svm, &w.sender, &[ix], &[&w.recipient])
    }

    fn balance(w: &World, account: &Pubkey) -> u64 {
        get_spl_account::<spl_token::state::Account>(&w.svm, account)
            .expect("a token account")
            .amount
    }

    fn stream_state(w: &World, id: u64) -> Stream {
        let account = w.svm.get_account(&stream_address(w, id)).expect("Stream");
        Stream::try_deserialize(&mut account.data.as_slice()).expect("a Stream")
    }

    fn base64_decode(text: &str) -> Vec<u8> {
        let value = |c: u8| match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => panic!("not a base64 character"),
        };
        let (mut out, mut acc, mut bits) = (Vec::new(), 0u32, 0u32);
        for c in text.bytes().filter(|&c| c != b'=') {
            acc = (acc << 6) | u32::from(value(c));
            bits += 6;
            if bits >= 8 {
                bits -= 8;
                out.push((acc >> bits) as u8);
                acc &= (1 << bits) - 1;
            }
        }
        out
    }

    /// Every event of type `E` that the transaction emitted (`Program data:` log lines).
    fn events<E: Event>(result: &TransactionResult) -> Vec<E> {
        logs(result)
            .iter()
            .filter_map(|line| line.strip_prefix("Program data: "))
            .map(base64_decode)
            .filter_map(|bytes| bytes.strip_prefix(E::DISCRIMINATOR).map(<[u8]>::to_vec))
            .map(|body| E::try_from_slice(&body).expect("a well-formed event"))
            .collect()
    }

    fn program_error(e: StreamError) -> Option<u32> {
        Some(u32::from(e))
    }

    #[test]
    fn accrued_is_linear_rounded_down_and_clamped() {
        let at = |now| accrued(1_000_000, 1_000, 2_000, now).expect("accrued");
        assert_eq!(at(i64::MIN), 0);
        assert_eq!(at(999), 0);
        assert_eq!(at(1_000), 0);
        assert_eq!(at(1_001), 1_000);
        assert_eq!(at(1_333), 333_000);
        assert_eq!(at(1_500), 500_000);
        assert_eq!(at(1_999), 999_000);
        assert_eq!(at(2_000), 1_000_000);
        assert_eq!(at(i64::MAX), 1_000_000);
        // 10 tokens over 3 seconds: 3.33 and 6.67 round down.
        assert_eq!(accrued(10, 0, 3, 1).unwrap(), 3);
        assert_eq!(accrued(10, 0, 3, 2).unwrap(), 6);
        assert_eq!(accrued(10, 0, 3, 3).unwrap(), 10);
    }

    #[test]
    fn accrued_does_not_overflow_on_extreme_inputs() {
        // deposit == duration == 2^64 - 1, so the accrued part is exactly the elapsed seconds.
        let half = accrued(u64::MAX, i64::MIN, i64::MAX, 0).unwrap();
        assert_eq!(half, 1u64 << 63);
        assert_eq!(
            accrued(u64::MAX, i64::MIN, i64::MAX, i64::MAX).unwrap(),
            u64::MAX
        );
        assert_eq!(accrued(u64::MAX, i64::MIN, i64::MAX, i64::MIN).unwrap(), 0);
        assert_eq!(
            accrued(u64::MAX, 0, i64::MAX, i64::MAX - 1).unwrap(),
            18_446_744_073_709_551_612
        );
    }

    #[test]
    fn create_stream_locks_the_deposit_in_a_pda_vault_and_emits_an_event() {
        let mut w = world();
        let ix = create_ix(&w, 7, DEPOSIT, START, END);
        let result = send(&mut w.svm, &w.sender, &[ix], &[]);
        assert!(result.is_ok(), "create_stream failed: {result:?}");
        let stream = stream_state(&w, 7);
        let address = stream_address(&w, 7);
        // 8 bytes of discriminator, 3 keys, 5 numbers of 8 bytes, the `canceled` flag and the bump.
        let data = w.svm.get_account(&address).expect("Stream").data;
        assert_eq!(data.len(), 8 + 3 * 32 + 5 * 8 + 1 + 1);
        assert_eq!(stream.sender, w.sender.pubkey());
        assert_eq!(stream.recipient, w.recipient.pubkey());
        assert_eq!(stream.mint, w.mint);
        assert_eq!(
            (stream.id, stream.deposit, stream.withdrawn),
            (7, DEPOSIT, 0)
        );
        assert_eq!((stream.start_time, stream.end_time), (START, END));
        assert!(!stream.canceled);
        assert_eq!(
            stream.bump,
            Pubkey::find_program_address(
                &[b"stream", w.sender.pubkey().as_ref(), &7u64.to_le_bytes()],
                &ID
            )
            .1
        );
        let vault = vault_address(&address);
        assert_eq!(balance(&w, &vault), DEPOSIT);
        assert_eq!(balance(&w, &w.sender_token), SENDER_FUNDS - DEPOSIT);
        let vault_state = get_spl_account::<spl_token::state::Account>(&w.svm, &vault).unwrap();
        assert_eq!(vault_state.owner, address, "the Stream PDA owns the vault");
        assert_eq!(vault_state.mint, w.mint);
        let created = events::<StreamCreated>(&result);
        assert_eq!(created.len(), 1);
        let event = &created[0];
        assert_eq!(event.stream, address);
        assert_eq!(event.sender, w.sender.pubkey());
        assert_eq!(event.recipient, w.recipient.pubkey());
        assert_eq!(event.mint, w.mint);
        assert_eq!((event.id, event.deposit), (7, DEPOSIT));
        assert_eq!((event.start_time, event.end_time), (START, END));
    }

    #[test]
    fn create_stream_rejects_an_empty_deposit_and_a_bad_time_range() {
        let mut w = world();
        let ix = create_ix(&w, 1, 0, START, END);
        let result = send(&mut w.svm, &w.sender, &[ix], &[]);
        assert_eq!(
            custom_error(&result),
            program_error(StreamError::ZeroDeposit)
        );
        for (start, end) in [(START, START), (END, START)] {
            let ix = create_ix(&w, 1, DEPOSIT, start, end);
            let result = send(&mut w.svm, &w.sender, &[ix], &[]);
            assert_eq!(
                custom_error(&result),
                program_error(StreamError::InvalidTimeRange)
            );
        }
        // The deposit is checked first.
        let ix = create_ix(&w, 1, 0, END, START);
        let result = send(&mut w.svm, &w.sender, &[ix], &[]);
        assert_eq!(
            custom_error(&result),
            program_error(StreamError::ZeroDeposit)
        );
        assert!(w.svm.get_account(&stream_address(&w, 1)).is_none());
        assert_eq!(balance(&w, &w.sender_token), SENDER_FUNDS);
        create(&mut w, 1);
    }

    #[test]
    fn streams_with_different_ids_have_their_own_vaults() {
        let mut w = world();
        create(&mut w, 1);
        create(&mut w, 2);
        assert_ne!(stream_address(&w, 1), stream_address(&w, 2));
        assert_eq!(balance(&w, &vault_address(&stream_address(&w, 1))), DEPOSIT);
        assert_eq!(balance(&w, &vault_address(&stream_address(&w, 2))), DEPOSIT);
        assert_eq!(balance(&w, &w.sender_token), SENDER_FUNDS - 2 * DEPOSIT);
        // The same id cannot be created twice.
        let ix = create_ix(&w, 1, DEPOSIT, START, END);
        assert!(send(&mut w.svm, &w.sender, &[ix], &[]).is_err());
    }

    #[test]
    fn withdraw_pays_out_what_has_accrued_and_emits_an_event() {
        let mut w = world();
        create(&mut w, 1);
        set_time(&mut w, 1_250);
        let result = withdraw(&mut w, 1, 100_000);
        assert!(result.is_ok(), "withdraw failed: {result:?}");
        assert_eq!(balance(&w, &w.recipient_token), 100_000);
        assert_eq!(balance(&w, &vault_address(&stream_address(&w, 1))), 900_000);
        assert_eq!(stream_state(&w, 1).withdrawn, 100_000);
        let withdrawn = events::<Withdrawn>(&result);
        assert_eq!(withdrawn.len(), 1);
        assert_eq!(withdrawn[0].stream, stream_address(&w, 1));
        assert_eq!(withdrawn[0].recipient, w.recipient.pubkey());
        assert_eq!(
            (withdrawn[0].amount, withdrawn[0].total_withdrawn),
            (100_000, 100_000)
        );

        // 250_000 have accrued, 100_000 were taken: 150_000 are left.
        let result = withdraw(&mut w, 1, 150_001);
        assert_eq!(
            custom_error(&result),
            program_error(StreamError::ExceedsAvailable)
        );
        let result = withdraw(&mut w, 1, 150_000);
        assert_eq!(events::<Withdrawn>(&result)[0].total_withdrawn, 250_000);
        let result = withdraw(&mut w, 1, 1);
        assert_eq!(
            custom_error(&result),
            program_error(StreamError::ExceedsAvailable)
        );
        set_time(&mut w, 1_500);
        withdraw(&mut w, 1, 250_000).expect("the next quarter");
        assert_eq!(balance(&w, &w.recipient_token), 500_000);
        assert_eq!(stream_state(&w, 1).withdrawn, 500_000);
    }

    #[test]
    fn nothing_accrues_before_the_start_and_the_deposit_caps_after_the_end() {
        let mut w = world();
        create(&mut w, 1);
        for now in [500, START] {
            set_time(&mut w, now);
            let result = withdraw(&mut w, 1, 1);
            assert_eq!(
                custom_error(&result),
                program_error(StreamError::ExceedsAvailable)
            );
        }
        set_time(&mut w, 1_001);
        withdraw(&mut w, 1, 1_000).expect("one second of accrual");
        set_time(&mut w, END + 3_600);
        let result = withdraw(&mut w, 1, DEPOSIT - 1_000 + 1);
        assert_eq!(
            custom_error(&result),
            program_error(StreamError::ExceedsAvailable)
        );
        withdraw(&mut w, 1, DEPOSIT - 1_000).expect("the rest, an hour after the end");
        assert_eq!(balance(&w, &w.recipient_token), DEPOSIT);
        assert_eq!(balance(&w, &vault_address(&stream_address(&w, 1))), 0);
    }

    #[test]
    fn accrual_rounds_down_so_the_vault_keeps_the_remainder() {
        let mut w = world();
        let ix = create_ix(&w, 1, 10, 1_000, 1_003);
        send(&mut w.svm, &w.sender, &[ix], &[]).expect("10 tokens over 3 seconds");
        set_time(&mut w, 1_001);
        let result = withdraw(&mut w, 1, 4);
        assert_eq!(
            custom_error(&result),
            program_error(StreamError::ExceedsAvailable)
        );
        withdraw(&mut w, 1, 3).expect("3 of 3.33");
        set_time(&mut w, 1_002);
        withdraw(&mut w, 1, 3).expect("6 of 6.67 in total");
        let result = withdraw(&mut w, 1, 1);
        assert_eq!(
            custom_error(&result),
            program_error(StreamError::ExceedsAvailable)
        );
        set_time(&mut w, 1_003);
        withdraw(&mut w, 1, 4).expect("the last 4");
        assert_eq!(balance(&w, &w.recipient_token), 10);
    }

    #[test]
    fn only_the_recipient_withdraws_and_only_into_its_own_token_account() {
        let mut w = world();
        create(&mut w, 1);
        set_time(&mut w, 1_500);
        withdraw(&mut w, 1, 1).expect("the recipient withdraws");
        let stranger = funded_keypair(&mut w.svm, 1_000_000_000);
        for who in [&w.sender, &stranger] {
            let ix = withdraw_ix(&w, 1, &who.pubkey(), &w.recipient_token, 1);
            let result = send(&mut w.svm, &w.sender, &[ix], &[who]);
            assert_eq!(
                custom_error(&result),
                program_error(StreamError::Unauthorized)
            );
        }
        // The recipient cannot send the tokens to somebody else's account either.
        let ix = withdraw_ix(&w, 1, &w.recipient.pubkey(), &w.sender_token, 1);
        let result = send(&mut w.svm, &w.sender, &[ix], &[&w.recipient]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintTokenOwner as u32)
        );
        let result = withdraw(&mut w, 1, 0);
        assert_eq!(
            custom_error(&result),
            program_error(StreamError::ZeroAmount)
        );
        assert_eq!(balance(&w, &w.recipient_token), 1);
    }

    #[test]
    fn cancel_splits_the_vault_between_recipient_and_sender() {
        let mut w = world();
        create(&mut w, 1);
        set_time(&mut w, 1_250);
        withdraw(&mut w, 1, 100_000).expect("an early withdrawal");
        let result = withdraw(&mut w, 1, 150_001);
        assert_eq!(
            custom_error(&result),
            program_error(StreamError::ExceedsAvailable)
        );
        withdraw(&mut w, 1, 150_000).expect("the rest of the first quarter");
        set_time(&mut w, 1_400);
        let ix = cancel_ix(
            &w,
            1,
            &w.sender.pubkey(),
            &w.sender_token,
            &w.recipient_token,
        );
        send(&mut w.svm, &w.sender, &[ix], &[]).expect("the sender cancels");
        // 400_000 accrued in total: 250_000 were paid before, 150_000 are paid now, 600_000 go back.
        assert_eq!(balance(&w, &w.recipient_token), 400_000);
        assert_eq!(
            balance(&w, &w.sender_token),
            SENDER_FUNDS - DEPOSIT + 600_000
        );
        assert_eq!(balance(&w, &vault_address(&stream_address(&w, 1))), 0);
        let stream = stream_state(&w, 1);
        assert!(stream.canceled);
        assert_eq!((stream.deposit, stream.withdrawn), (DEPOSIT, 400_000));
    }

    #[test]
    fn the_recipient_may_cancel_too_but_a_stranger_may_not() {
        let mut w = world();
        create(&mut w, 1);
        set_time(&mut w, 1_500);
        let stranger = funded_keypair(&mut w.svm, 1_000_000_000);
        let ix = cancel_ix(
            &w,
            1,
            &stranger.pubkey(),
            &w.sender_token,
            &w.recipient_token,
        );
        let result = send(&mut w.svm, &w.sender, &[ix], &[&stranger]);
        assert_eq!(
            custom_error(&result),
            program_error(StreamError::Unauthorized)
        );
        assert!(!stream_state(&w, 1).canceled);
        // Refund and payout must reach the stream's own parties, whoever signs.
        let other = CreateAssociatedTokenAccount::new(&mut w.svm, &w.sender, &w.mint)
            .owner(&stranger.pubkey())
            .send()
            .expect("a stranger's token account");
        let ix = cancel_ix(&w, 1, &w.recipient.pubkey(), &other, &w.recipient_token);
        let result = send(&mut w.svm, &w.sender, &[ix], &[&w.recipient]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintTokenOwner as u32)
        );
        let ix = cancel_ix(
            &w,
            1,
            &w.recipient.pubkey(),
            &w.sender_token,
            &w.recipient_token,
        );
        send(&mut w.svm, &w.sender, &[ix], &[&w.recipient]).expect("the recipient cancels");
        assert_eq!(balance(&w, &w.recipient_token), 500_000);
        assert_eq!(
            balance(&w, &w.sender_token),
            SENDER_FUNDS - DEPOSIT + 500_000
        );
    }

    #[test]
    fn cancel_before_the_start_refunds_all_and_after_the_end_pays_all() {
        let mut w = world();
        create(&mut w, 1);
        create(&mut w, 2);
        let ix = cancel_ix(
            &w,
            1,
            &w.sender.pubkey(),
            &w.sender_token,
            &w.recipient_token,
        );
        send(&mut w.svm, &w.sender, &[ix], &[]).expect("cancel before the start");
        assert_eq!(balance(&w, &w.recipient_token), 0);
        assert_eq!(
            balance(&w, &w.sender_token),
            SENDER_FUNDS - 2 * DEPOSIT + DEPOSIT
        );
        assert_eq!(stream_state(&w, 1).withdrawn, 0);
        set_time(&mut w, END + 1);
        let ix = cancel_ix(
            &w,
            2,
            &w.sender.pubkey(),
            &w.sender_token,
            &w.recipient_token,
        );
        send(&mut w.svm, &w.sender, &[ix], &[]).expect("cancel after the end");
        assert_eq!(balance(&w, &w.recipient_token), DEPOSIT);
        assert_eq!(balance(&w, &w.sender_token), SENDER_FUNDS - DEPOSIT);
        assert_eq!(stream_state(&w, 2).withdrawn, DEPOSIT);
    }

    #[test]
    fn a_stream_to_oneself_can_be_canceled_with_one_token_account_twice() {
        let mut w = world();
        let mut ix = create_ix(&w, 1, DEPOSIT, START, END);
        ix.accounts[1].pubkey = w.sender.pubkey(); // the recipient is the sender
        send(&mut w.svm, &w.sender, &[ix], &[]).expect("a stream to oneself");
        assert_eq!(balance(&w, &w.sender_token), SENDER_FUNDS - DEPOSIT);
        set_time(&mut w, 1_500);
        let ix = cancel_ix(&w, 1, &w.sender.pubkey(), &w.sender_token, &w.sender_token);
        let result = send(&mut w.svm, &w.sender, &[ix], &[]);
        assert!(result.is_ok(), "cancel failed: {result:?}");
        assert_eq!(balance(&w, &w.sender_token), SENDER_FUNDS);
        assert_eq!(balance(&w, &vault_address(&stream_address(&w, 1))), 0);
    }

    #[test]
    fn a_canceled_stream_accepts_no_more_withdrawals_or_cancels() {
        let mut w = world();
        create(&mut w, 1);
        set_time(&mut w, 1_500);
        let ix = cancel_ix(
            &w,
            1,
            &w.sender.pubkey(),
            &w.sender_token,
            &w.recipient_token,
        );
        send(&mut w.svm, &w.sender, std::slice::from_ref(&ix), &[]).expect("cancel");
        for amount in [1, 0] {
            let result = withdraw(&mut w, 1, amount);
            assert_eq!(
                custom_error(&result),
                program_error(StreamError::StreamCanceled)
            );
        }
        let result = send(&mut w.svm, &w.sender, &[ix], &[]);
        assert_eq!(
            custom_error(&result),
            program_error(StreamError::StreamCanceled)
        );
        assert_eq!(balance(&w, &w.recipient_token), 500_000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The vault holds the whole deposit from the first second, so the program never has to trust
a promise: accrual is a pure function of the clock, and every payout is bounded by it. Rounding the
accrued part down means the recipient can never be paid more than the exact linear amount; the rest
(at most one base unit more than the exact share) stays with the sender, and after `end_time` the
deposit is paid in full. Cancel pays the part the recipient has earned but not yet taken, and refunds
the rest, so `withdrawn + refund == deposit` and the vault ends at zero. The `canceled` flag, not
closing the account, stops every later call, and the `Stream` stays readable as a receipt. The PDA owns
the vault, so no key can move the tokens; the seeds in the signer list are the proof of ownership.

**Rust concepts:** `u128` widening with `abs_diff` and `u64::try_from`,
[`CpiContext::new_with_signer`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/context/struct.CpiContext.html),
signer seeds from copies of account fields, `emit!`,
[`saturating_sub`](https://doc.rust-lang.org/std/primitive.u64.html#method.saturating_sub).

```rust
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

declare_id!("BQt1Kw6LEKogfebsciAKybTJzikDWSPcjGuTaF9KbURM");

#[program]
pub mod p1134_payment_stream_program {
    use super::*;

    pub fn create_stream(
        ctx: Context<CreateStream>,
        id: u64,
        deposit: u64,
        start_time: i64,
        end_time: i64,
    ) -> Result<()> {
        require!(deposit > 0, StreamError::ZeroDeposit);
        require!(end_time > start_time, StreamError::InvalidTimeRange);
        ctx.accounts.stream.set_inner(Stream {
            sender: ctx.accounts.sender.key(),
            recipient: ctx.accounts.recipient.key(),
            mint: ctx.accounts.mint.key(),
            id,
            deposit,
            withdrawn: 0,
            start_time,
            end_time,
            canceled: false,
            bump: ctx.bumps.stream,
        });
        token_interface::transfer_checked(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                TransferChecked {
                    from: ctx.accounts.sender_token.to_account_info(),
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                    authority: ctx.accounts.sender.to_account_info(),
                },
            ),
            deposit,
            ctx.accounts.mint.decimals,
        )?;
        emit!(StreamCreated {
            stream: ctx.accounts.stream.key(),
            sender: ctx.accounts.sender.key(),
            recipient: ctx.accounts.recipient.key(),
            mint: ctx.accounts.mint.key(),
            id,
            deposit,
            start_time,
            end_time,
        });
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let stream = &mut ctx.accounts.stream;
        require!(!stream.canceled, StreamError::StreamCanceled);
        require!(amount > 0, StreamError::ZeroAmount);
        let now = Clock::get()?.unix_timestamp;
        let earned = accrued(stream.deposit, stream.start_time, stream.end_time, now)?;
        require!(
            amount <= earned.saturating_sub(stream.withdrawn),
            StreamError::ExceedsAvailable
        );
        stream.withdrawn = stream
            .withdrawn
            .checked_add(amount)
            .ok_or(StreamError::Overflow)?;
        let total_withdrawn = stream.withdrawn;
        let (sender, id, bump) = (stream.sender, stream.id.to_le_bytes(), [stream.bump]);
        let seeds: &[&[u8]] = &[b"stream", sender.as_ref(), &id, &bump];
        token_interface::transfer_checked(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.key(),
                TransferChecked {
                    from: ctx.accounts.vault.to_account_info(),
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.recipient_token.to_account_info(),
                    authority: ctx.accounts.stream.to_account_info(),
                },
                &[seeds],
            ),
            amount,
            ctx.accounts.mint.decimals,
        )?;
        emit!(Withdrawn {
            stream: ctx.accounts.stream.key(),
            recipient: ctx.accounts.recipient.key(),
            amount,
            total_withdrawn,
        });
        Ok(())
    }

    pub fn cancel(ctx: Context<Cancel>) -> Result<()> {
        let stream = &mut ctx.accounts.stream;
        let canceler = ctx.accounts.canceler.key();
        require!(
            canceler == stream.sender || canceler == stream.recipient,
            StreamError::Unauthorized
        );
        require!(!stream.canceled, StreamError::StreamCanceled);
        let now = Clock::get()?.unix_timestamp;
        let earned = accrued(stream.deposit, stream.start_time, stream.end_time, now)?;
        let to_recipient = earned.saturating_sub(stream.withdrawn);
        let to_sender = stream.deposit.saturating_sub(earned);
        stream.withdrawn = earned;
        stream.canceled = true;
        let (sender, id, bump) = (stream.sender, stream.id.to_le_bytes(), [stream.bump]);
        let seeds: &[&[u8]] = &[b"stream", sender.as_ref(), &id, &bump];
        for (to, amount) in [
            (&ctx.accounts.recipient_token, to_recipient),
            (&ctx.accounts.sender_token, to_sender),
        ] {
            token_interface::transfer_checked(
                CpiContext::new_with_signer(
                    ctx.accounts.token_program.key(),
                    TransferChecked {
                        from: ctx.accounts.vault.to_account_info(),
                        mint: ctx.accounts.mint.to_account_info(),
                        to: to.to_account_info(),
                        authority: ctx.accounts.stream.to_account_info(),
                    },
                    &[seeds],
                ),
                amount,
                ctx.accounts.mint.decimals,
            )?;
        }
        Ok(())
    }
}

/// The part of `deposit` that has accrued at `now`: nothing up to `start_time`, everything from
/// `end_time` on, and in between `deposit * (now - start_time) / (end_time - start_time)` rounded down.
pub fn accrued(deposit: u64, start_time: i64, end_time: i64, now: i64) -> Result<u64> {
    if now <= start_time {
        return Ok(0);
    }
    if now >= end_time {
        return Ok(deposit);
    }
    let elapsed = u128::from(now.abs_diff(start_time));
    let duration = u128::from(end_time.abs_diff(start_time));
    u64::try_from(u128::from(deposit) * elapsed / duration)
        .map_err(|_| error!(StreamError::Overflow))
}

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct CreateStream<'info> {
    #[account(mut)]
    pub sender: Signer<'info>,
    /// CHECK: only its address is stored; the recipient does not sign.
    pub recipient: UncheckedAccount<'info>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = sender,
        token::token_program = token_program
    )]
    pub sender_token: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init,
        payer = sender,
        space = 8 + Stream::INIT_SPACE,
        seeds = [b"stream", sender.key().as_ref(), &id.to_le_bytes()],
        bump
    )]
    pub stream: Account<'info, Stream>,
    #[account(
        init,
        payer = sender,
        seeds = [b"vault", stream.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = stream,
        token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    pub recipient: Signer<'info>,
    #[account(
        mut,
        seeds = [b"stream", stream.sender.as_ref(), &stream.id.to_le_bytes()],
        bump = stream.bump,
        has_one = recipient @ StreamError::Unauthorized,
        has_one = mint
    )]
    pub stream: Account<'info, Stream>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        seeds = [b"vault", stream.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = stream,
        token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = recipient,
        token::token_program = token_program
    )]
    pub recipient_token: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct Cancel<'info> {
    pub canceler: Signer<'info>,
    #[account(
        mut,
        seeds = [b"stream", stream.sender.as_ref(), &stream.id.to_le_bytes()],
        bump = stream.bump,
        has_one = mint
    )]
    pub stream: Account<'info, Stream>,
    #[account(mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        seeds = [b"vault", stream.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = stream,
        token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = stream.sender,
        token::token_program = token_program
    )]
    pub sender_token: InterfaceAccount<'info, TokenAccount>,
    // `dup`: a stream from a wallet to itself passes the same token account twice.
    #[account(
        mut,
        dup,
        token::mint = mint,
        token::authority = stream.recipient,
        token::token_program = token_program
    )]
    pub recipient_token: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[account]
#[derive(InitSpace)]
pub struct Stream {
    pub sender: Pubkey,
    pub recipient: Pubkey,
    pub mint: Pubkey,
    pub id: u64,
    /// Tokens locked in the vault when the stream was created.
    pub deposit: u64,
    /// Tokens the recipient has received so far (after `cancel`: everything the recipient got).
    pub withdrawn: u64,
    pub start_time: i64,
    pub end_time: i64,
    pub canceled: bool,
    pub bump: u8,
}

#[event]
pub struct StreamCreated {
    pub stream: Pubkey,
    pub sender: Pubkey,
    pub recipient: Pubkey,
    pub mint: Pubkey,
    pub id: u64,
    pub deposit: u64,
    pub start_time: i64,
    pub end_time: i64,
}

#[event]
pub struct Withdrawn {
    pub stream: Pubkey,
    pub recipient: Pubkey,
    pub amount: u64,
    pub total_withdrawn: u64,
}

#[error_code]
pub enum StreamError {
    #[msg("the deposit must be greater than zero")]
    ZeroDeposit,
    #[msg("the end time must be after the start time")]
    InvalidTimeRange,
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
    #[msg("the amount is above what has accrued and not yet been withdrawn")]
    ExceedsAvailable,
    #[msg("the stream was canceled")]
    StreamCanceled,
    #[msg("only the recipient (or, for cancel, the sender or recipient) may do this")]
    Unauthorized,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1134_payment_stream_program/src/lib.rs`](../anchor/solutions/p1134_payment_stream_program/src/lib.rs)

</details>
