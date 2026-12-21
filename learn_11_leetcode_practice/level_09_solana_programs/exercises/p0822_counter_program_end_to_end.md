# Problem 0822: Counter Program, End to End

- **Difficulty:** Hard
- **Topics:** Anchor, account constraints (`init`, `mut`, `has_one`, `close`), signer check, owner and discriminator checks, rent, checked math, instruction dispatch, LiteSVM
- **Source:** Original. Read [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints)
  and [Anchor: account types](https://www.anchor-lang.com/docs/references/account-types).

## Real-world context

**From job descriptions:** An Upwork contract for a Rust and Anchor smart contract engineer asks
for building Solana programs, designing accounts and on-chain state, and reviewing existing code,
and it says that tutorial-level experience is not enough
([Rust & Anchor smart contract engineer](https://www.upwork.com/freelance-jobs/apply/Rust-anchor-smart-contract-engineer_~022113192534295788200/)).

The counter is the first program every Anchor tutorial builds, and it is also a common take-home and
code-review exercise. The difference between the tutorial and a production version is the list of
checks: who may call, which account is accepted, how it is created and closed, what happens at the
limits of the integer.

## Problem

A counter program has one account type, `Counter { authority, count }` (a plain account the
authority creates with a fresh keypair), and four instructions. For each one you write the account
**constraints** (the attribute lines above the fields of the accounts structs) and the handler body.
Every `#[account(mut)]` line above a `counter` field in the starter is a placeholder for the real constraints.

- `initialize()`: creates the counter, paid for by `authority`, with `count = 0` and `authority`
  set to the signer. The account must be allocated for exactly the discriminator plus the fields
  (`8 + Counter::INIT_SPACE` bytes) and funded with the rent-exempt minimum for that size; Anchor's
  `init` constraint does both.
- `increment(by)`: only the counter's authority, who must sign. `count += by`; an overflow fails
  with `CounterError::Overflow`.
- `decrement(by)`: the same rules; going below zero fails with `CounterError::Underflow`.
- `close_counter()`: only the authority, who must sign. It fails with `CounterError::NotZero` unless
  `count == 0`; otherwise the account is closed and all its lamports go to the authority.

The `counter` field of every instruction except `initialize` must be writable and its `authority`
field must equal the `authority` account of the instruction. The `authority` field of the accounts
structs is already a `Signer`, and `counter` is an `Account<Counter>`, so Anchor already rejects an
account owned by another program, an account with another discriminator and a missing signature.
The tests check all of it, plus the instruction data Anchor dispatches on.

The tests build real transactions and run them in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
alice: initialize()              -> counter C: count 0, owned by the program,
                                    lamports = rent-exempt minimum for 8 + 40 bytes
alice: increment(5), increment(3), decrement(2)   -> C.count = 6
alice: decrement(7)              -> error Underflow (6001), C.count stays 6
alice: close_counter()           -> error NotZero (6002): the count is 6
alice: decrement(6), close_counter()  -> C no longer exists, alice got its lamports back

bob signs increment(1) for alice's counter   -> Anchor error ConstraintHasOne (2001)
bob's key as `authority`, not signing         -> Anchor error AccountNotSigner (3010)
```

## Constraints

- Use Anchor's constraints for the checks that exist as constraints; do not re-implement them in the
  handler.
- No arithmetic may overflow or wrap: use checked operations.
- Do not change the account structs' field types, the instruction signatures or the tests.

## Hints

1. `#[account(init, payer = authority, space = 8 + Counter::INIT_SPACE)]` creates and funds the
   account. Fields that change need `mut`: Anchor writes back only accounts marked `mut`.
2. `has_one = authority` compares the `authority` field stored in the counter with the key of the
   account named `authority` in the same struct. `close = authority` closes the account at the end of the
   instruction and sends its lamports there (and then `authority` must be `mut` too).
3. `checked_add(by).ok_or(CounterError::Overflow)?` turns an overflow into your error.

## Starter code

Write your code in [`anchor/practice/p0822_counter_program_end_to_end/src/lib.rs`](../anchor/practice/p0822_counter_program_end_to_end/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0822_counter_program_end_to_end/Cargo.toml
cargo test -p p0822_counter_program_end_to_end_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("F75No9gi7F7D6wEU3g8AQjukrwiuRh9FovNknecZi1xu");

#[program]
pub mod p0822_counter_program_end_to_end {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn increment(ctx: Context<Increment>, by: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn decrement(ctx: Context<Decrement>, by: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn close_counter(ctx: Context<CloseCounter>) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub counter: Account<'info, Counter>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Increment<'info> {
    #[account(mut)]
    pub counter: Account<'info, Counter>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct Decrement<'info> {
    #[account(mut)]
    pub counter: Account<'info, Counter>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct CloseCounter<'info> {
    #[account(mut)]
    pub counter: Account<'info, Counter>,
    #[account(mut)]
    pub authority: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Counter {
    pub authority: Pubkey,
    pub count: u64,
}

#[error_code]
pub enum CounterError {
    #[msg("the counter would exceed u64::MAX")]
    Overflow,
    #[msg("the counter would go below zero")]
    Underflow,
    #[msg("only a counter at zero can be closed")]
    NotZero,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::{AccountDeserialize, Discriminator, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;

    fn initialize_ix(counter: Pubkey, authority: Pubkey) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                counter,
                authority,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize {}.data(),
        }
    }

    fn increment_ix(counter: Pubkey, authority: Pubkey, by: u64) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Increment { counter, authority }.to_account_metas(None),
            data: instruction::Increment { by }.data(),
        }
    }

    fn decrement_ix(counter: Pubkey, authority: Pubkey, by: u64) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Decrement { counter, authority }.to_account_metas(None),
            data: instruction::Decrement { by }.data(),
        }
    }

    fn close_ix(counter: Pubkey, authority: Pubkey) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::CloseCounter { counter, authority }.to_account_metas(None),
            data: instruction::CloseCounter {}.data(),
        }
    }

    /// Creates a counter for `authority` and returns its address.
    fn new_counter(svm: &mut LiteSVM, payer: &Keypair, authority: &Keypair) -> Pubkey {
        let counter = Keypair::new();
        let ix = initialize_ix(counter.pubkey(), authority.pubkey());
        send(svm, payer, &[ix], &[authority, &counter]).expect("initialize");
        counter.pubkey()
    }

    fn count(svm: &LiteSVM, counter: Pubkey) -> u64 {
        let account = svm.get_account(&counter).expect("counter exists");
        Counter::try_deserialize(&mut account.data.as_slice())
            .expect("a Counter")
            .count
    }

    fn code(e: CounterError) -> Option<u32> {
        Some(u32::from(e))
    }

    fn anchor_code(e: anchor_lang::error::ErrorCode) -> Option<u32> {
        Some(e as u32)
    }

    #[test]
    fn initialize_creates_a_rent_exempt_counter_owned_by_the_program() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        let counter = new_counter(&mut svm, &payer, &authority);
        let account = svm.get_account(&counter).unwrap();
        assert_eq!(account.owner, ID);
        assert_eq!(account.data.len(), 8 + Counter::INIT_SPACE);
        assert_eq!(
            account.lamports,
            svm.minimum_balance_for_rent_exemption(account.data.len())
        );
        let stored = Counter::try_deserialize(&mut account.data.as_slice()).unwrap();
        assert_eq!(stored.authority, authority.pubkey());
        assert_eq!(stored.count, 0);
    }

    #[test]
    fn the_authority_can_increment_and_decrement() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        let counter = new_counter(&mut svm, &payer, &authority);
        let inc = |by| increment_ix(counter, authority.pubkey(), by);
        let dec = |by| decrement_ix(counter, authority.pubkey(), by);
        send(&mut svm, &payer, &[inc(5)], &[&authority]).expect("increment 5");
        send(&mut svm, &payer, &[inc(3)], &[&authority]).expect("increment 3");
        send(&mut svm, &payer, &[dec(2)], &[&authority]).expect("decrement 2");
        assert_eq!(count(&svm, counter), 6);
        send(&mut svm, &payer, &[dec(6)], &[&authority]).expect("down to zero");
        assert_eq!(count(&svm, counter), 0);
    }

    #[test]
    fn the_counter_stops_at_both_ends_of_u64() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        let counter = new_counter(&mut svm, &payer, &authority);
        let a = authority.pubkey();
        let r = send(
            &mut svm,
            &payer,
            &[decrement_ix(counter, a, 1)],
            &[&authority],
        );
        assert_eq!(custom_error(&r), code(CounterError::Underflow));
        send(
            &mut svm,
            &payer,
            &[increment_ix(counter, a, u64::MAX)],
            &[&authority],
        )
        .expect("up to u64::MAX");
        let r = send(
            &mut svm,
            &payer,
            &[increment_ix(counter, a, 1)],
            &[&authority],
        );
        assert_eq!(custom_error(&r), code(CounterError::Overflow));
        assert_eq!(count(&svm, counter), u64::MAX);
    }

    #[test]
    fn nobody_but_the_authority_can_change_or_close_the_counter() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let alice = funded_keypair(&mut svm, 1_000_000_000);
        let bob = funded_keypair(&mut svm, 1_000_000_000);
        let counter = new_counter(&mut svm, &payer, &alice);
        send(
            &mut svm,
            &payer,
            &[increment_ix(counter, alice.pubkey(), 10)],
            &[&alice],
        )
        .expect("increment");
        let has_one = anchor_code(anchor_lang::error::ErrorCode::ConstraintHasOne);
        let b = bob.pubkey();
        let r = send(&mut svm, &payer, &[increment_ix(counter, b, 1)], &[&bob]);
        assert_eq!(custom_error(&r), has_one);
        let r = send(&mut svm, &payer, &[decrement_ix(counter, b, 1)], &[&bob]);
        assert_eq!(custom_error(&r), has_one);
        let r = send(&mut svm, &payer, &[close_ix(counter, b)], &[&bob]);
        assert_eq!(custom_error(&r), has_one);
        assert_eq!(count(&svm, counter), 10);
    }

    #[test]
    fn the_authority_must_sign() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let alice = funded_keypair(&mut svm, 1_000_000_000);
        let counter = new_counter(&mut svm, &payer, &alice);
        let signer_error = anchor_code(anchor_lang::error::ErrorCode::AccountNotSigner);
        // Alice's address is passed, but she did not sign: only the payer signs the transaction.
        for mut ix in [
            increment_ix(counter, alice.pubkey(), 1),
            decrement_ix(counter, alice.pubkey(), 1),
            close_ix(counter, alice.pubkey()),
        ] {
            ix.accounts[1].is_signer = false;
            let r = send(&mut svm, &payer, &[ix], &[]);
            assert_eq!(custom_error(&r), signer_error);
        }
        assert_eq!(count(&svm, counter), 0);
        assert!(svm.get_account(&counter).is_some());
    }

    #[test]
    fn rejects_accounts_that_are_not_counters() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let alice = funded_keypair(&mut svm, 1_000_000_000);
        let counter = new_counter(&mut svm, &payer, &alice);
        let real = svm.get_account(&counter).unwrap();

        // Right owner, right layout and authority, but another account type: the discriminator differs.
        let mut cosplay = real.data.clone();
        cosplay[..8].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
        let cosplay_address = Pubkey::new_unique();
        put_account(&mut svm, cosplay_address, ID, cosplay);
        let ix = increment_ix(cosplay_address, alice.pubkey(), 1);
        let r = send(&mut svm, &payer, &[ix], &[&alice]);
        assert_eq!(
            custom_error(&r),
            anchor_code(anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch)
        );

        // A perfect copy of a counter, but owned by another program.
        let foreign_address = Pubkey::new_unique();
        put_account(
            &mut svm,
            foreign_address,
            Pubkey::new_unique(),
            real.data.clone(),
        );
        let ix = increment_ix(foreign_address, alice.pubkey(), 1);
        let r = send(&mut svm, &payer, &[ix], &[&alice]);
        assert_eq!(
            custom_error(&r),
            anchor_code(anchor_lang::error::ErrorCode::AccountOwnedByWrongProgram)
        );
        assert_eq!(count(&svm, counter), 0);
    }

    #[test]
    fn a_counter_cannot_be_initialized_twice() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        let a = authority.pubkey();
        let counter = Keypair::new();
        let ix = initialize_ix(counter.pubkey(), a);
        send(&mut svm, &payer, &[ix], &[&authority, &counter]).expect("initialize");
        send(
            &mut svm,
            &payer,
            &[increment_ix(counter.pubkey(), a, 9)],
            &[&authority],
        )
        .expect("increment");
        // A second initialize would reset the count to zero: the system program refuses to create an
        // account at an address that is already in use (SystemError::AccountAlreadyInUse is Custom(0)).
        let ix = initialize_ix(counter.pubkey(), a);
        let r = send(&mut svm, &payer, &[ix], &[&authority, &counter]);
        assert_eq!(custom_error(&r), Some(0));
        assert_eq!(count(&svm, counter.pubkey()), 9);
    }

    #[test]
    fn close_needs_a_zero_count_and_returns_every_lamport() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        let a = authority.pubkey();
        let counter = new_counter(&mut svm, &payer, &authority);
        send(
            &mut svm,
            &payer,
            &[increment_ix(counter, a, 4)],
            &[&authority],
        )
        .expect("increment");
        let r = send(&mut svm, &payer, &[close_ix(counter, a)], &[&authority]);
        assert_eq!(custom_error(&r), code(CounterError::NotZero));
        assert!(svm.get_account(&counter).is_some());

        send(
            &mut svm,
            &payer,
            &[decrement_ix(counter, a, 4)],
            &[&authority],
        )
        .expect("decrement");
        let locked = svm.get_account(&counter).unwrap().lamports;
        let before = svm.get_balance(&a).unwrap();
        send(&mut svm, &payer, &[close_ix(counter, a)], &[&authority]).expect("close");
        // The payer paid the fee, so the authority gets the counter's lamports exactly.
        assert_eq!(svm.get_balance(&a).unwrap(), before + locked);
        assert!(svm.get_account(&counter).is_none(), "the account is gone");
        let r = send(
            &mut svm,
            &payer,
            &[increment_ix(counter, a, 1)],
            &[&authority],
        );
        assert_eq!(
            custom_error(&r),
            anchor_code(anchor_lang::error::ErrorCode::AccountNotInitialized)
        );
    }

    #[test]
    fn instruction_data_is_dispatched_on_its_discriminator() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        let a = authority.pubkey();
        let counter = new_counter(&mut svm, &payer, &authority);
        let with_data = |data: Vec<u8>| {
            let mut ix = increment_ix(counter, a, 1);
            ix.data = data;
            ix
        };
        // No data at all, a short one, and an unknown discriminator: no handler matches.
        let not_found = anchor_code(anchor_lang::error::ErrorCode::InstructionFallbackNotFound);
        for data in [vec![], vec![1, 2, 3], vec![0; 8]] {
            let r = send(&mut svm, &payer, &[with_data(data)], &[&authority]);
            assert_eq!(custom_error(&r), not_found);
        }
        // A known discriminator whose argument is missing.
        let truncated = instruction::Increment::DISCRIMINATOR.to_vec();
        let r = send(&mut svm, &payer, &[with_data(truncated)], &[&authority]);
        assert_eq!(
            custom_error(&r),
            anchor_code(anchor_lang::error::ErrorCode::InstructionDidNotDeserialize)
        );
        // The same accounts with well-formed data still work, and nothing above changed the count.
        assert_eq!(count(&svm, counter), 0);
        send(
            &mut svm,
            &payer,
            &[increment_ix(counter, a, 1)],
            &[&authority],
        )
        .expect("increment");
        assert_eq!(count(&svm, counter), 1);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Every check has one natural home. Types do the work that never changes: `Signer` means
the account signed, `Account<Counter>` means the owner is this program and the first 8 bytes are
the `Counter` discriminator (so a different account type of the same program cannot pose as a
counter). Attributes express the rules between accounts: `has_one = authority` ties the stored
authority to the signer (a signature alone proves nothing about whose counter this is), `mut`
makes Anchor serialize the changed state, `init` allocates, funds with the rent-exempt minimum
and assigns the owner, and `close` zeroes the data, assigns the account to the system program and
moves the lamports so that the account cannot be revived. The handlers keep only what is left:
business rules with checked arithmetic. Instruction dispatch is automatic: the first 8 bytes of
the instruction data are the discriminator of the handler (a hash of `global:<name>`), and data that
matches no handler, or does not decode as the arguments, is rejected before any of your code runs.

**Rust concepts:** attribute macros and derives (`#[derive(Accounts)]`, `#[account]`), `Result`
and `?`, `Option::ok_or`, `checked_add` / `checked_sub`, `require!`, the
[`close`](https://www.anchor-lang.com/docs/references/account-constraints) constraint.

```rust
use anchor_lang::prelude::*;

declare_id!("F75No9gi7F7D6wEU3g8AQjukrwiuRh9FovNknecZi1xu");

#[program]
pub mod p0822_counter_program_end_to_end {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.counter.set_inner(Counter {
            authority: ctx.accounts.authority.key(),
            count: 0,
        });
        Ok(())
    }

    pub fn increment(ctx: Context<Increment>, by: u64) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.count = counter
            .count
            .checked_add(by)
            .ok_or(CounterError::Overflow)?;
        Ok(())
    }

    pub fn decrement(ctx: Context<Decrement>, by: u64) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.count = counter
            .count
            .checked_sub(by)
            .ok_or(CounterError::Underflow)?;
        Ok(())
    }

    pub fn close_counter(ctx: Context<CloseCounter>) -> Result<()> {
        require!(ctx.accounts.counter.count == 0, CounterError::NotZero);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = authority, space = 8 + Counter::INIT_SPACE)]
    pub counter: Account<'info, Counter>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Increment<'info> {
    #[account(mut, has_one = authority)]
    pub counter: Account<'info, Counter>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct Decrement<'info> {
    #[account(mut, has_one = authority)]
    pub counter: Account<'info, Counter>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct CloseCounter<'info> {
    #[account(mut, has_one = authority, close = authority)]
    pub counter: Account<'info, Counter>,
    #[account(mut)]
    pub authority: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Counter {
    pub authority: Pubkey,
    pub count: u64,
}

#[error_code]
pub enum CounterError {
    #[msg("the counter would exceed u64::MAX")]
    Overflow,
    #[msg("the counter would go below zero")]
    Underflow,
    #[msg("only a counter at zero can be closed")]
    NotZero,
}
```

Full tested solution: [`anchor/solutions/p0822_counter_program_end_to_end/src/lib.rs`](../anchor/solutions/p0822_counter_program_end_to_end/src/lib.rs)

</details>
