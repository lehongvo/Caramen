# Problem 1125: Lazy Entrypoint Hot Path

- **Difficulty:** Hard
- **Topics:** Pinocchio, `lazy_program_entrypoint!`, `InstructionContext`, duplicate accounts, no allocation, compute-unit ceilings, LiteSVM
- **Source:** Original · [`lazy_program_entrypoint!`](https://docs.rs/pinocchio/0.12.0/pinocchio/macro.lazy_program_entrypoint.html) ·
  [`InstructionContext`](https://docs.rs/pinocchio/0.12.0/pinocchio/entrypoint/lazy/struct.InstructionContext.html) ·
  [`MaybeAccount`](https://docs.rs/pinocchio/0.12.0/pinocchio/entrypoint/lazy/enum.MaybeAccount.html)

## Real-world context

**From job descriptions:** Baton (pump.fun) asks for "Design and implement high-performance Solana programs in Rust that handle significant transaction volume" ([Baton: Staff Solana Program Engineer](https://jobs.ashbyhq.com/batoncorporation/1b2ef7c1-b5a4-40e0-8bad-40f3ca790ed6)).

Oracle publishers, crank bots and order-book matchers call one instruction thousands of times a minute. For such programs the cost of parsing the input before the first line of business logic is visible, which is why Pinocchio offers an entrypoint that parses nothing until the program asks.

## Problem

An oracle program has exactly one instruction: a publisher pushes a new price into a feed account. Publishers send the instruction with a long account list, because the same list is reused for other instructions of their bundle: the feed, the publisher, and then up to dozens of accounts this instruction never looks at. The standard `entrypoint!` parses every account before `process` starts and pays for all of them. The lazy entrypoint does not.

The program is declared with `lazy_program_entrypoint!(process)`. Its `process` receives an `InstructionContext` and reads from it on demand: `next_account()` yields the next account as a `MaybeAccount` (either `Account(view)`, or `Duplicated(index)` when the transaction listed the same account twice), `instruction_data()` and `program_id()` read the rest of the input. Write the body of `process`.

**Feed account** (`FEED_LEN` = 48 bytes, owned by this program):

| Bytes | Field |
|-------|-------|
| 0..32 | `publisher`: the only address allowed to update the feed |
| 32..40 | `price`, `u64` little endian |
| 40..48 | `seq`, `u64` little endian: how many updates the feed has received |

**Instruction:** accounts `[feed (writable), publisher (signer), ...any number of unused accounts]`, data = the new `price` as 8 bytes little endian. The first failing rule is returned:

1. Fewer than two accounts: `NotEnoughAccountKeys`.
2. The second account is the same account as the first (`MaybeAccount::Duplicated`): `InvalidArgument`.
3. Instruction data that is not exactly 8 bytes: `InvalidInstructionData`.
4. `feed` is not owned by this program: `IncorrectProgramId`. Not writable: `Immutable`.
5. `publisher` did not sign: `MissingRequiredSignature`.
6. `feed` data is not `FEED_LEN` bytes: `InvalidAccountData`.
7. The `publisher` field of the feed differs from the address of the signer: `ProgramError::Custom(WRONG_PUBLISHER)`.
8. `seq` is `u64::MAX`: `ArithmeticOverflow`, nothing is written.
9. Otherwise store the new `price` and set `seq` to `seq + 1`.

**Compute-unit ceilings**, asserted by the tests on the units a transaction reports:

| Case | Ceiling |
|------|---------|
| a successful update, and every rejection | 100 CU |
| the same successful update with 2 accounts and with 26 accounts | within 4 CU of each other |

For scale: the same logic behind the standard entrypoint takes about 95 CU with 2 accounts and about 450 CU with 26, because it parses every account. The unused accounts must cost the lazy program nothing.

## Examples

```text
feed = { publisher: P, price: 0, seq: 0 }
accounts [feed, P (signs)], data = 42_000u64      -> price 42_000, seq 1, <= 100 CU
accounts [feed, P (signs), 24 unused accounts]    -> price 42_000, seq 2, <= 100 CU, same cost
accounts [feed, feed]                             -> InvalidArgument (the second account is a duplicate)
accounts [feed, Q (signs)] where Q != P           -> Custom(6000)
accounts [feed]                                   -> NotEnoughAccountKeys
```

## Constraints

- Read exactly two accounts from the context; never loop over all of them.
- No heap allocation: the program declares `no_allocator!()`, so any allocation panics.
- Keep the layout, the error of every rule and the order of the rules. Do not change the entrypoint lines or the tests.

## Hints

1. `let MaybeAccount::Account(mut feed) = ctx.next_account()? else { ... }` reads the first account. `next_account` fails with `NotEnoughAccountKeys` by itself when none is left. Reading a duplicate is not an error of the context: the program decides what a duplicate means.
2. `instruction_data()` and `program_id()` read straight from the input buffer and cost almost nothing, so call them after the accounts. `AccountView::owned_by`, `is_writable`, `is_signer` and `data_len` read fields of the runtime's own account record.
3. `feed.try_borrow_mut()?` hands out the account data and records the borrow. Take it only after the checks that do not need the data.

## Starter code

Write your code in [`anchor/practice/p1125_lazy_entrypoint_hot_path/src/lib.rs`](../anchor/practice/p1125_lazy_entrypoint_hot_path/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1125_lazy_entrypoint_hot_path/Cargo.toml
cargo test -p p1125_lazy_entrypoint_hot_path_practice
```

```rust
use pinocchio::{
    default_panic_handler,
    entrypoint::{InstructionContext, MaybeAccount},
    error::ProgramError,
    lazy_program_entrypoint, no_allocator, ProgramResult,
};

solana_address::declare_id!("Ggfv2BVUnJZgAJ9GgPbULG9AvpVMdsRGvV8uVZMgbp4P");

lazy_program_entrypoint!(process);
no_allocator!();
default_panic_handler!();

/// Size of a feed account in bytes.
pub const FEED_LEN: usize = 48;
/// The error code of rule 7 (`ProgramError::Custom(WRONG_PUBLISHER)`).
pub const WRONG_PUBLISHER: u32 = 6000;
const PRICE_AT: usize = 32;
const SEQ_AT: usize = 40;

/// The only instruction of the program: publish a new price.
fn process(mut ctx: InstructionContext) -> ProgramResult {
    todo!("Write your solution here")
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use test_utils::*;

    const CEILING: u64 = 100;
    const TAIL_TOLERANCE: u64 = 4;

    fn program() -> Pubkey {
        Pubkey::new_from_array(ID.to_bytes())
    }

    fn feed_bytes(publisher: &Pubkey, price: u64, seq: u64) -> Vec<u8> {
        let mut data = Vec::with_capacity(FEED_LEN);
        data.extend_from_slice(publisher.as_ref());
        data.extend_from_slice(&price.to_le_bytes());
        data.extend_from_slice(&seq.to_le_bytes());
        data
    }

    fn feed_state(svm: &LiteSVM, feed: &Pubkey) -> (u64, u64) {
        let data = svm.get_account(feed).expect("feed exists").data;
        let word = |at: usize| u64::from_le_bytes(data[at..at + 8].try_into().unwrap());
        (word(PRICE_AT), word(SEQ_AT))
    }

    fn plant_feed(svm: &mut LiteSVM, publisher: &Pubkey, price: u64, seq: u64) -> Pubkey {
        let feed = Pubkey::new_unique();
        put_account(svm, feed, program(), feed_bytes(publisher, price, seq));
        feed
    }

    /// `[feed (writable), publisher (signer), tail unused accounts]` carrying `price`.
    fn publish(feed: Pubkey, publisher: &Pubkey, tail: usize, price: u64) -> Instruction {
        let mut metas = vec![
            AccountMeta::new(feed, false),
            AccountMeta::new_readonly(*publisher, true),
        ];
        metas.extend((0..tail).map(|_| AccountMeta::new_readonly(Pubkey::new_unique(), false)));
        Instruction::new_with_bytes(program(), &price.to_le_bytes(), metas)
    }

    fn used(result: &TransactionResult) -> u64 {
        match result {
            Ok(meta) => meta.compute_units_consumed,
            Err(failed) => failed.meta.compute_units_consumed,
        }
    }

    /// Sends one instruction and fails the test when it used more than `CEILING` compute units.
    fn run(
        svm: &mut LiteSVM,
        payer: &Keypair,
        signers: &[&Keypair],
        ix: Instruction,
    ) -> TransactionResult {
        let result = send(svm, payer, &[ix], signers);
        let cu = used(&result);
        assert!(cu <= CEILING, "used {cu} CU, the ceiling is {CEILING} CU");
        result
    }

    #[test]
    fn publishes_a_price_within_the_ceiling() {
        let (mut svm, payer) = test_utils::setup!(program());
        let publisher = Keypair::new();
        let feed = plant_feed(&mut svm, &publisher.pubkey(), 0, 0);
        for (price, seq) in [(42_000, 1), (41_950, 2)] {
            let ix = publish(feed, &publisher.pubkey(), 0, price);
            run(&mut svm, &payer, &[&publisher], ix).expect("publish");
            assert_eq!(feed_state(&svm, &feed), (price, seq));
        }
    }

    #[test]
    fn unused_accounts_cost_nothing() {
        let (mut svm, payer) = test_utils::setup!(program());
        let publisher = Keypair::new();
        let feed = plant_feed(&mut svm, &publisher.pubkey(), 0, 0);
        let mut costs = Vec::new();
        for tail in [0, 24] {
            let ix = publish(feed, &publisher.pubkey(), tail, 42_000);
            let result = run(&mut svm, &payer, &[&publisher], ix);
            result.as_ref().expect("publish");
            costs.push(used(&result));
        }
        assert_eq!(feed_state(&svm, &feed), (42_000, 2));
        assert!(
            costs[0].abs_diff(costs[1]) <= TAIL_TOLERANCE,
            "2 accounts cost {} CU, 26 accounts cost {} CU",
            costs[0],
            costs[1]
        );
    }

    #[test]
    fn a_repeated_account_is_rejected() {
        let (mut svm, payer) = test_utils::setup!(program());
        let publisher = Keypair::new();
        let feed = plant_feed(&mut svm, &publisher.pubkey(), 7, 3);
        // The same address twice: the runtime serializes the second one as a duplicate of the first.
        let ix = Instruction::new_with_bytes(
            program(),
            &1u64.to_le_bytes(),
            vec![AccountMeta::new(feed, false), AccountMeta::new(feed, false)],
        );
        let result = run(&mut svm, &payer, &[], ix);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::InvalidArgument)
        );
        assert_eq!(feed_state(&svm, &feed), (7, 3));
    }

    #[test]
    fn a_publisher_other_than_the_stored_one_is_rejected() {
        let (mut svm, payer) = test_utils::setup!(program());
        let publisher = Keypair::new();
        let feed = plant_feed(&mut svm, &publisher.pubkey(), 7, 3);
        let impostor = Keypair::new();
        let ix = publish(feed, &impostor.pubkey(), 0, 1);
        let result = run(&mut svm, &payer, &[&impostor], ix);
        assert_eq!(custom_error(&result), Some(WRONG_PUBLISHER));
        assert_eq!(feed_state(&svm, &feed), (7, 3));
    }

    #[test]
    fn bad_accounts_are_rejected_with_the_documented_errors() {
        let (mut svm, payer) = test_utils::setup!(program());
        let publisher = Keypair::new();
        let key = publisher.pubkey();

        // The publisher account is listed but does not sign.
        let feed = plant_feed(&mut svm, &key, 7, 3);
        let mut unsigned = publish(feed, &key, 0, 1);
        unsigned.accounts[1] = AccountMeta::new_readonly(key, false);
        let result = run(&mut svm, &payer, &[], unsigned);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::MissingRequiredSignature)
        );

        // The feed belongs to another program.
        let foreign = Pubkey::new_unique();
        put_account(
            &mut svm,
            foreign,
            Pubkey::new_unique(),
            feed_bytes(&key, 7, 3),
        );
        let result = run(
            &mut svm,
            &payer,
            &[&publisher],
            publish(foreign, &key, 0, 1),
        );
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::IncorrectProgramId)
        );

        // The feed is passed read-only.
        let mut read_only = publish(feed, &key, 0, 1);
        read_only.accounts[0] = AccountMeta::new_readonly(feed, false);
        let result = run(&mut svm, &payer, &[&publisher], read_only);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::Immutable)
        );

        // The feed has the wrong size.
        let short = Pubkey::new_unique();
        put_account(
            &mut svm,
            short,
            program(),
            feed_bytes(&key, 7, 3)[..FEED_LEN - 1].to_vec(),
        );
        let result = run(&mut svm, &payer, &[&publisher], publish(short, &key, 0, 1));
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::InvalidAccountData)
        );
        assert_eq!(feed_state(&svm, &feed), (7, 3));
    }

    #[test]
    fn malformed_instruction_data_is_rejected() {
        let (mut svm, payer) = test_utils::setup!(program());
        let publisher = Keypair::new();
        let feed = plant_feed(&mut svm, &publisher.pubkey(), 7, 3);
        for data in [vec![], vec![1; 7], vec![1; 9]] {
            let mut ix = publish(feed, &publisher.pubkey(), 0, 1);
            ix.data = data;
            let result = run(&mut svm, &payer, &[&publisher], ix);
            assert_eq!(
                instruction_error(&result),
                Some(InstructionError::InvalidInstructionData)
            );
        }
    }

    #[test]
    #[allow(deprecated)] // the runtime still reports `ProgramError::NotEnoughAccountKeys` under this name
    fn fewer_than_two_accounts_is_an_error() {
        let (mut svm, payer) = test_utils::setup!(program());
        let publisher = Keypair::new();
        let feed = plant_feed(&mut svm, &publisher.pubkey(), 7, 3);
        for keep in [0, 1] {
            let mut ix = publish(feed, &publisher.pubkey(), 0, 1);
            ix.accounts.truncate(keep);
            let result = run(&mut svm, &payer, &[], ix);
            assert_eq!(
                instruction_error(&result),
                Some(InstructionError::NotEnoughAccountKeys)
            );
        }
    }

    #[test]
    fn a_full_sequence_counter_is_an_error_and_writes_nothing() {
        let (mut svm, payer) = test_utils::setup!(program());
        let publisher = Keypair::new();
        let feed = plant_feed(&mut svm, &publisher.pubkey(), 7, u64::MAX);
        let ix = publish(feed, &publisher.pubkey(), 0, 1);
        let result = run(&mut svm, &payer, &[&publisher], ix);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::ArithmeticOverflow)
        );
        assert_eq!(feed_state(&svm, &feed), (7, u64::MAX));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The standard entrypoint walks the whole serialized input, creates an `AccountView` for every account and stores them in an array before `process` runs, which costs about 15 CU per account whether or not the program uses it. The lazy entrypoint only wraps the input pointer: `next_account()` parses one account (and moves the pointer past its data), so a program that calls it twice pays for two accounts, however many the transaction lists. The price is that the program does the bookkeeping itself: a repeated account arrives as `Duplicated(index)` and must be handled, and the program must set up the allocator and the panic handler (`no_allocator!` and `default_panic_handler!`).

The order of the rules keeps the hot path short: account flags are cheap field reads, the data borrow comes last.

**Rust concepts:** `let ... else` with enum patterns, `?` on `Result<MaybeAccount, ProgramError>`, early returns, `from_le_bytes` with `try_into`, slices of account data through `RefMut` ([Rust Book: let-else](https://doc.rust-lang.org/book/ch19-01-all-the-places-for-patterns.html)).

```rust
use pinocchio::{
    default_panic_handler,
    entrypoint::{InstructionContext, MaybeAccount},
    error::ProgramError,
    lazy_program_entrypoint, no_allocator, ProgramResult,
};

solana_address::declare_id!("Ggfv2BVUnJZgAJ9GgPbULG9AvpVMdsRGvV8uVZMgbp4P");

lazy_program_entrypoint!(process);
no_allocator!();
default_panic_handler!();

/// Size of a feed account in bytes.
pub const FEED_LEN: usize = 48;
/// The error code of rule 7 (`ProgramError::Custom(WRONG_PUBLISHER)`).
pub const WRONG_PUBLISHER: u32 = 6000;
const PRICE_AT: usize = 32;
const SEQ_AT: usize = 40;

/// The only instruction of the program: publish a new price.
fn process(mut ctx: InstructionContext) -> ProgramResult {
    let MaybeAccount::Account(mut feed) = ctx.next_account()? else {
        return Err(ProgramError::InvalidArgument);
    };
    let MaybeAccount::Account(publisher) = ctx.next_account()? else {
        return Err(ProgramError::InvalidArgument);
    };
    let price = <[u8; 8]>::try_from(ctx.instruction_data())
        .map_err(|_| ProgramError::InvalidInstructionData)?;
    if !feed.owned_by(ctx.program_id()) {
        return Err(ProgramError::IncorrectProgramId);
    }
    if !feed.is_writable() {
        return Err(ProgramError::Immutable);
    }
    if !publisher.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }
    if feed.data_len() != FEED_LEN {
        return Err(ProgramError::InvalidAccountData);
    }
    let mut state = feed.try_borrow_mut()?;
    if state[..PRICE_AT] != *publisher.address().as_ref() {
        return Err(ProgramError::Custom(WRONG_PUBLISHER));
    }
    let seq = u64::from_le_bytes(
        state[SEQ_AT..FEED_LEN]
            .try_into()
            .map_err(|_| ProgramError::InvalidAccountData)?,
    )
    .checked_add(1)
    .ok_or(ProgramError::ArithmeticOverflow)?;
    state[PRICE_AT..SEQ_AT].copy_from_slice(&price);
    state[SEQ_AT..FEED_LEN].copy_from_slice(&seq.to_le_bytes());
    Ok(())
}
```

Full tested solution: [`anchor/solutions/p1125_lazy_entrypoint_hot_path/src/lib.rs`](../anchor/solutions/p1125_lazy_entrypoint_hot_path/src/lib.rs)

</details>
