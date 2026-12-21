# Problem 1105: Events That Log Truncation Cannot Drop: `emit_cpi!`

- **Difficulty:** Hard
- **Topics:** Anchor 1.x, `emit_cpi!`, `#[event_cpi]`, `emit!` vs self-CPI events, event authority PDA, inner instructions, `Program data:` logs, log truncation, Borsh event decoding, LiteSVM
- **Source:** Original · [Anchor: events](https://www.anchor-lang.com/docs/features/events) · [`emit_cpi!`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/macro.emit_cpi.html)

## Real-world context

**From job descriptions:** The Solana Foundation's Rust engineer role lists experience with Solana
"RPCs, Parsing, Indexing and code generation" frameworks as desired background
([Solana Rust Engineer – Solana Foundation](https://jobs.solana.com/companies/solana-foundation-2/jobs/49622807-solana-rust-engineer)).

Indexers build order books, fill histories and accounting from the events a program emits. The
node keeps only the first 10_000 bytes of a transaction's logs, so a busy transaction (a
router with several hops, a batch settlement) loses events that were written with `emit!`.
Events written with `emit_cpi!` live in the inner instructions of the transaction, which are
stored whole, and the indexer must parse them and reject look-alikes.

## Problem

A settlement program emits a `TradeSettled` event for every trade it settles in a batch:
`market`, `trader`, `seq`, `price`, `qty` and a 32-byte `client_tag`. `trade(market, trader, seq)`
(given) builds the deterministic event number `seq` of a batch. Two instructions settle a
batch of `count` trades:

- `settle_logged(market, count)` (given) emits each event with `emit!`, which writes a
  `Program data: <base64>` log line;
- `settle(market, count)` must emit the same events with `emit_cpi!`: one self-CPI per event
  whose instruction data is `EVENT_IX_TAG_LE` (8 bytes) + the 8-byte event discriminator + the
  Borsh fields, signed by the `event_authority` PDA (seeds `["__event_authority"]`).

Your job:

1. Add `#[event_cpi]` to the `Settle` accounts (it appends the two accounts `event_authority`
   and `program` that `emit_cpi!` needs; the program crate already enables the `event-cpi`
   feature of `anchor-lang`).
2. The body of `settle`: for `seq` in `0..count`, emit `trade(market, trader, seq)` with
   `emit_cpi!`.
3. `decode_cpi_events(program_id, calls)`: the reader an indexer needs. `calls` are the inner
   instructions of a transaction (`InnerCall`, given: program id, accounts and data already
   resolved to keys and bytes). Return, in order, the `TradeSettled` events of the calls that
   pass every one of these tests, and ignore all other calls (never panic, never fail):
   - the call's program is `program_id`;
   - its first account is the event authority (`crate::EVENT_AUTHORITY_AND_BUMP.0`);
   - its data starts with `EVENT_IX_TAG_LE`, then the discriminator of `TradeSettled`;
   - the rest decodes as a `TradeSettled` and nothing is left over.

The tests run real transactions in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled
program, which keeps 10_000 bytes of logs as a node does.

## Examples

```text
settle(market, 3)
  -> 3 inner instructions to this program, no `Program data:` log line,
     decode_cpi_events(..) = [trade(market, trader, 0), trade(.., 1), trade(.., 2)]

one transaction with settle_logged(market, 30) twice
  -> the log ends with "Log truncated"; only 53 of the 60 `Program data:` lines survive
one transaction with settle(market, 30) twice
  -> decode_cpi_events returns all 60 events, in order (seq 0..=29, then 0..=29 again)

a call to another program with a valid-looking payload  -> ignored
a call whose first account is not the event authority   -> ignored
a call with the right tag but a cut-off payload         -> ignored
```

## Constraints

- Do not change the event, `trade`, `settle_logged`, the other account structs, the
  instruction signatures or the tests.
- `decode_cpi_events` must not panic on any input.

## Hints

1. `emit_cpi!` reads `ctx` from the scope it is used in, so call it inside the handler.
   `#[event_cpi]` goes above `#[derive(Accounts)]`.
2. `slice.strip_prefix(prefix)` returns `None` when the prefix is not there. The tag is
   `anchor_lang::event::EVENT_IX_TAG_LE` and the discriminator is `TradeSettled::DISCRIMINATOR`
   (trait `Discriminator`).
3. `TradeSettled::try_from_slice(bytes)` (Borsh) fails when bytes are missing or left over.

## Starter code

Write your code in [`anchor/practice/p1105_emit_cpi_event_log/src/lib.rs`](../anchor/practice/p1105_emit_cpi_event_log/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1105_emit_cpi_event_log/Cargo.toml
cargo test -p p1105_emit_cpi_event_log_practice
```

```rust
use anchor_lang::event::EVENT_IX_TAG_LE;
use anchor_lang::prelude::*;

declare_id!("6XvbWLYdARWgV7Zrq32RB6sdSupmEydvLsgqR2KQ8Svw");

#[program]
pub mod p1105_emit_cpi_event_log {
    use super::*;

    pub fn settle_logged(ctx: Context<SettleLogged>, market: Pubkey, count: u8) -> Result<()> {
        for seq in 0..u32::from(count) {
            emit!(trade(market, ctx.accounts.trader.key(), seq));
        }
        Ok(())
    }

    pub fn settle(ctx: Context<Settle>, market: Pubkey, count: u8) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// The event number `seq` of a batch settled by `trader` in `market`.
pub fn trade(market: Pubkey, trader: Pubkey, seq: u32) -> TradeSettled {
    TradeSettled {
        market,
        trader,
        seq,
        price: 1_000 + u64::from(seq),
        qty: 10 * (u64::from(seq) + 1),
        client_tag: [(seq & 0xff) as u8; 32],
    }
}

/// An inner instruction with its program id and accounts resolved to keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InnerCall {
    pub program_id: Pubkey,
    pub accounts: Vec<Pubkey>,
    pub data: Vec<u8>,
}

/// The `TradeSettled` events that `program_id` emitted with `emit_cpi!` among `calls`, in order.
pub fn decode_cpi_events(program_id: &Pubkey, calls: &[InnerCall]) -> Vec<TradeSettled> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct SettleLogged<'info> {
    pub trader: Signer<'info>,
}

#[derive(Accounts)]
pub struct Settle<'info> {
    pub trader: Signer<'info>,
}

#[event]
pub struct TradeSettled {
    pub market: Pubkey,
    pub trader: Pubkey,
    pub seq: u32,
    /// Price in ticks.
    pub price: u64,
    /// Quantity in lots.
    pub qty: u64,
    pub client_tag: [u8; 32],
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::{Discriminator, Event, InstructionData};
    use test_utils::*;

    const AUTHORITY: Pubkey = crate::EVENT_AUTHORITY_AND_BUMP.0;
    /// Events per instruction. Two such instructions in one transaction write 60 log lines of 182
    /// bytes, more than the 10_000 bytes of logs a node keeps.
    const HALF: u8 = 30;

    /// The result of a transaction and its inner calls with the keys resolved.
    struct Sent {
        result: TransactionResult,
        calls: Vec<InnerCall>,
    }

    fn market() -> Pubkey {
        Pubkey::new_from_array([7; 32])
    }

    /// The accounts of `settle`: the trader and the two accounts `#[event_cpi]` appends.
    fn settle_metas(trader: &Pubkey) -> Vec<AccountMeta> {
        vec![
            AccountMeta::new_readonly(*trader, true),
            AccountMeta::new_readonly(AUTHORITY, false),
            AccountMeta::new_readonly(ID, false),
        ]
    }

    /// Sends `ixs` like `test_utils::send`, but also resolves the inner instructions.
    fn send_resolved(svm: &mut LiteSVM, payer: &Keypair, ixs: &[Instruction]) -> Sent {
        let message = Message::new(ixs, Some(&payer.pubkey()));
        let keys = message.account_keys.clone();
        let tx = Transaction::new(&[payer], message, svm.latest_blockhash());
        let result = svm.send_transaction(tx);
        svm.expire_blockhash();
        let meta = match &result {
            Ok(meta) => meta,
            Err(failed) => &failed.meta,
        };
        let calls = meta
            .inner_instructions
            .iter()
            .flatten()
            .map(|inner| InnerCall {
                program_id: keys[usize::from(inner.instruction.program_id_index)],
                accounts: inner
                    .instruction
                    .accounts
                    .iter()
                    .map(|i| keys[usize::from(*i)])
                    .collect(),
                data: inner.instruction.data.clone(),
            })
            .collect();
        Sent { result, calls }
    }

    fn settle_ix(payer: &Pubkey, count: u8) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: settle_metas(payer),
            data: instruction::Settle {
                market: market(),
                count,
            }
            .data(),
        }
    }

    fn settle_logged_ix(payer: &Pubkey, count: u8) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: vec![AccountMeta::new_readonly(*payer, true)],
            data: instruction::SettleLogged {
                market: market(),
                count,
            }
            .data(),
        }
    }

    fn settle(svm: &mut LiteSVM, payer: &Keypair, count: u8) -> Sent {
        send_resolved(svm, payer, &[settle_ix(&payer.pubkey(), count)])
    }

    fn expected(trader: Pubkey, count: u32) -> Vec<TradeSettled> {
        (0..count).map(|seq| trade(market(), trader, seq)).collect()
    }

    fn event_call(event: &TradeSettled) -> InnerCall {
        InnerCall {
            program_id: ID,
            accounts: vec![AUTHORITY],
            data: [EVENT_IX_TAG_LE, &event.data()].concat(),
        }
    }

    fn data_lines(logs: &[String]) -> usize {
        logs.iter()
            .filter(|line| line.starts_with("Program data: "))
            .count()
    }

    /// Compares through Borsh: `TradeSettled` has no `PartialEq`.
    fn same(a: &[TradeSettled], b: &[TradeSettled]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.data() == y.data())
    }

    #[test]
    fn settle_writes_events_into_inner_instructions_and_not_into_the_logs() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let sent = settle(&mut svm, &payer, 3);
        let meta = sent.result.as_ref().expect("settle");
        assert_eq!(sent.calls.len(), 3, "one self-CPI per event");
        assert!(sent.calls.iter().all(|call| call.program_id == ID));
        assert_eq!(data_lines(&meta.logs), 0, "emit_cpi! writes no log line");
        let events = decode_cpi_events(&ID, &sent.calls);
        assert!(same(&events, &expected(payer.pubkey(), 3)));
        assert_eq!(events[2].price, 1_002);
        assert_eq!(events[2].qty, 30);
    }

    #[test]
    fn a_batch_that_overflows_the_log_still_yields_every_cpi_event() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let me = payer.pubkey();
        let logged = [settle_logged_ix(&me, HALF), settle_logged_ix(&me, HALF)];
        let logged = send(&mut svm, &payer, &logged, &[]).expect("settle_logged");
        assert!(
            logged.logs.iter().any(|line| line == "Log truncated"),
            "the node cut the log"
        );
        let survivors = data_lines(&logged.logs);
        assert!(
            survivors < 2 * usize::from(HALF),
            "{survivors} of {} log events survived",
            2 * HALF
        );

        let batch = [settle_ix(&me, HALF), settle_ix(&me, HALF)];
        let sent = send_resolved(&mut svm, &payer, &batch);
        assert!(sent.result.is_ok(), "{:?}", sent.result);
        let events = decode_cpi_events(&ID, &sent.calls);
        let mut want = expected(me, u32::from(HALF));
        want.extend(expected(me, u32::from(HALF)));
        assert!(same(&events, &want), "all 60 events, in order");
    }

    #[test]
    fn the_decoder_ignores_calls_that_are_not_this_programs_events() {
        let good = trade(market(), Pubkey::new_unique(), 5);
        let good_call = event_call(&good);

        let other_program = InnerCall {
            program_id: Pubkey::new_unique(),
            ..good_call.clone()
        };
        let wrong_authority = InnerCall {
            accounts: vec![Pubkey::new_unique()],
            ..good_call.clone()
        };
        let no_accounts = InnerCall {
            accounts: vec![],
            ..good_call.clone()
        };
        let plain_instruction = InnerCall {
            data: instruction::Settle {
                market: market(),
                count: 1,
            }
            .data(),
            ..good_call.clone()
        };
        let mut other_event = good_call.clone();
        other_event.data[8..16].copy_from_slice(&[9; 8]);
        let mut cut_off = good_call.clone();
        cut_off.data.truncate(good_call.data.len() - 1);
        let mut trailing = good_call.clone();
        trailing.data.push(0);
        let tag_only = InnerCall {
            data: EVENT_IX_TAG_LE.to_vec(),
            ..good_call.clone()
        };
        let empty = InnerCall {
            data: vec![],
            ..good_call.clone()
        };

        let second = trade(market(), Pubkey::new_unique(), 6);
        let calls = [
            other_program,
            event_call(&second),
            wrong_authority,
            no_accounts,
            plain_instruction,
            other_event,
            cut_off,
            trailing,
            tag_only,
            empty,
            good_call,
        ];
        let events = decode_cpi_events(&ID, &calls);
        assert!(same(&events, &[second, good]), "order of the calls is kept");
        assert!(decode_cpi_events(&ID, &[]).is_empty());
    }

    #[test]
    fn the_program_only_accepts_event_instructions_signed_by_its_authority() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let sent = settle(&mut svm, &payer, 1);
        assert!(sent.result.is_ok(), "{:?}", sent.result);

        let forged = event_call(&trade(market(), payer.pubkey(), 0)).data;
        let unsigned = Instruction {
            program_id: ID,
            accounts: vec![AccountMeta::new_readonly(AUTHORITY, false)],
            data: forged.clone(),
        };
        let result = send(&mut svm, &payer, &[unsigned], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintSigner as u32),
            "nobody can sign for the event authority from outside"
        );
        let impostor = Instruction {
            program_id: ID,
            accounts: vec![AccountMeta::new_readonly(payer.pubkey(), true)],
            data: forged,
        };
        let result = send(&mut svm, &payer, &[impostor], &[]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintSeeds as u32),
            "a signer that is not the event authority PDA is rejected"
        );
    }

    #[test]
    fn settle_requires_the_real_event_authority() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let sent = settle(&mut svm, &payer, 2);
        assert!(sent.result.is_ok(), "{:?}", sent.result);
        let mut metas = settle_metas(&payer.pubkey());
        metas[1] = AccountMeta::new_readonly(Pubkey::new_unique(), false);
        let ix = Instruction {
            program_id: ID,
            accounts: metas,
            data: instruction::Settle {
                market: market(),
                count: 2,
            }
            .data(),
        };
        let sent = send_resolved(&mut svm, &payer, &[ix]);
        assert_eq!(
            custom_error(&sent.result),
            Some(anchor_lang::error::ErrorCode::ConstraintAddress as u32)
        );
        assert!(sent.calls.is_empty());
    }

    #[test]
    fn events_keep_their_wire_layout() {
        assert_eq!(
            Pubkey::find_program_address(&[b"__event_authority"], &ID).0,
            AUTHORITY,
            "the event authority is the PDA with the seed __event_authority"
        );
        let event = trade(market(), Pubkey::new_from_array([9; 32]), 4);
        let call = event_call(&event);
        assert_eq!(&call.data[..8], 0x1d9a_cb51_2ea5_45e4_u64.to_le_bytes());
        assert_eq!(&call.data[8..16], TradeSettled::DISCRIMINATOR);
        assert_eq!(call.data.len(), 16 + 32 + 32 + 4 + 8 + 8 + 32);
        let decoded = decode_cpi_events(&ID, &[call]);
        assert_eq!(decoded.len(), 1);
        assert_eq!(
            (decoded[0].seq, decoded[0].price, decoded[0].qty),
            (4, 1_004, 50)
        );
        assert_eq!(decoded[0].client_tag, [4; 32]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** A log line is an unreliable channel: the validator keeps only the first 10_000 bytes
of a transaction's logs, so events written after that point are lost (the node appends
`Log truncated`). An `emit_cpi!` event is the data of a CPI from the program to itself, and
inner instructions are stored with the transaction without that limit. The price is one CPI per
event (about 2_800 compute units each in the tests) and heap: every `emit_cpi!` allocates a
few hundred bytes on the 32 KB bump heap, which is never freed, so one instruction can emit
about 58 events; the tests spread 60 events over two instructions. Because anybody can write a
similar-looking instruction, the reader must check where it came from: the program id, and the
event authority account, a PDA that only this program can sign for with `invoke_signed`. The
program's own entrypoint rejects a top-level call with the event tag unless the authority
signed (error 2002) and is the right PDA (error 2006), so a call that succeeded with this tag
and this first account was made by the program itself. Decoding with `try_from_slice` rejects
short and over-long payloads.

**Rust concepts:** `slice::strip_prefix`, `Iterator::filter_map` with `?` inside the closure,
Borsh `try_from_slice`, the `Discriminator` trait, attribute macros that add fields. See
[`Event`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/trait.Event.html).

```rust
use anchor_lang::event::EVENT_IX_TAG_LE;
use anchor_lang::prelude::*;

declare_id!("6XvbWLYdARWgV7Zrq32RB6sdSupmEydvLsgqR2KQ8Svw");

#[program]
pub mod p1105_emit_cpi_event_log {
    use super::*;

    pub fn settle_logged(ctx: Context<SettleLogged>, market: Pubkey, count: u8) -> Result<()> {
        for seq in 0..u32::from(count) {
            emit!(trade(market, ctx.accounts.trader.key(), seq));
        }
        Ok(())
    }

    pub fn settle(ctx: Context<Settle>, market: Pubkey, count: u8) -> Result<()> {
        for seq in 0..u32::from(count) {
            emit_cpi!(trade(market, ctx.accounts.trader.key(), seq));
        }
        Ok(())
    }
}

/// The event number `seq` of a batch settled by `trader` in `market`.
pub fn trade(market: Pubkey, trader: Pubkey, seq: u32) -> TradeSettled {
    TradeSettled {
        market,
        trader,
        seq,
        price: 1_000 + u64::from(seq),
        qty: 10 * (u64::from(seq) + 1),
        client_tag: [(seq & 0xff) as u8; 32],
    }
}

/// An inner instruction with its program id and accounts resolved to keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InnerCall {
    pub program_id: Pubkey,
    pub accounts: Vec<Pubkey>,
    pub data: Vec<u8>,
}

/// The `TradeSettled` events that `program_id` emitted with `emit_cpi!` among `calls`, in order.
pub fn decode_cpi_events(program_id: &Pubkey, calls: &[InnerCall]) -> Vec<TradeSettled> {
    calls
        .iter()
        .filter_map(|call| {
            if call.program_id != *program_id
                || call.accounts.first() != Some(&crate::EVENT_AUTHORITY_AND_BUMP.0)
            {
                return None;
            }
            let payload = call.data.strip_prefix(EVENT_IX_TAG_LE)?;
            let body = payload.strip_prefix(TradeSettled::DISCRIMINATOR)?;
            TradeSettled::try_from_slice(body).ok()
        })
        .collect()
}

#[derive(Accounts)]
pub struct SettleLogged<'info> {
    pub trader: Signer<'info>,
}

#[event_cpi]
#[derive(Accounts)]
pub struct Settle<'info> {
    pub trader: Signer<'info>,
}

#[event]
pub struct TradeSettled {
    pub market: Pubkey,
    pub trader: Pubkey,
    pub seq: u32,
    /// Price in ticks.
    pub price: u64,
    /// Quantity in lots.
    pub qty: u64,
    pub client_tag: [u8; 32],
}
```

Full tested solution: [`anchor/solutions/p1105_emit_cpi_event_log/src/lib.rs`](../anchor/solutions/p1105_emit_cpi_event_log/src/lib.rs)

</details>
