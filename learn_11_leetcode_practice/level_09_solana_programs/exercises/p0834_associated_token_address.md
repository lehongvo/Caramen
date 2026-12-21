# Problem 0834: Associated Token Address

- **Difficulty:** Medium
- **Topics:** SPL Token, Token-2022, associated token accounts, PDA derivation, `HashSet`, `Result`
- **Source:** Original · [SPL docs: Associated Token Account Program](https://spl.solana.com/associated-token-account) · [`spl_associated_token_account`](https://docs.rs/spl-associated-token-account/latest/spl_associated_token_account/)

## Real-world context

**From job descriptions:** the Solana Developer role at Solstice Labs asks for spl-token and PDA
experience together with minting and transferring tokens
([Solstice Labs: Solana Developer](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

Wallets, swap aggregators and indexers never ask the chain where a user keeps a token: they
compute the associated token address from the wallet and the mint, then fetch that account.
Sending tokens to someone who has none of them yet means adding a create-account step first.

## Problem

Every token (mint) a wallet holds needs its own **token account**. To make that account easy to
find, the Associated Token Account (ATA) program fixes its address: it is the PDA of the ATA
program with these three seeds, in this order:

```text
seeds = [ wallet (32 bytes), token_program_id (32 bytes), mint (32 bytes) ]
ata   = find_program_address(seeds, ASSOCIATED_TOKEN_PROGRAM_ID).0
```

The token program id is part of the seeds, so the same wallet and mint bytes give a different
token account under Token-2022 than under the classic Token program. The token program that
owns the mint account decides which one applies.

The given code reuses `Pubkey`, `find_program_address` and `pubkey` from problem 0823 and declares
the three program ids (`TOKEN_PROGRAM_ID`, `TOKEN_2022_PROGRAM_ID`,
`ASSOCIATED_TOKEN_PROGRAM_ID`), `AtaError` and `Step`. Implement:

1. `associated_token_address(wallet: &Pubkey, mint: &Pubkey, token_program: &Pubkey) -> Pubkey`.
   Note the argument order, which is not the seed order. A bump is found with probability
   `1 - 2^-255`, so unwrapping the search result with `expect` is fine.
2. `verify_associated_token_address(candidate: &Pubkey, wallet: &Pubkey, mint: &Pubkey,
   token_program: &Pubkey) -> Result<(), AtaError>`: `Ok(())` when `candidate` is the
   associated token address, else `Err(AtaError::AddressMismatch { expected })` with the
   address it should have been (the ATA program does this check on every creation).
3. `plan_transfer(sender, recipient, mint, mint_owner, amount, existing) -> Result<Vec<Step>, AtaError>`:
   the steps a wallet sends to move `amount` tokens of `mint` from the wallet `sender` to the
   wallet `recipient`. `mint_owner` is the owner of the mint account, which names the token
   program. `existing` holds the token account addresses that already exist on chain.
   - If `mint_owner` is neither `TOKEN_PROGRAM_ID` nor `TOKEN_2022_PROGRAM_ID`, return
     `Err(AtaError::UnsupportedTokenProgram)`.
   - The source is the sender's associated token address and the destination is the
     recipient's. If the source is not in `existing`, return
     `Err(AtaError::SourceAccountMissing)`.
   - If the destination is not in `existing`, the first step is
     `Step::CreateAssociatedAccount { payer: sender, wallet: recipient, mint, address: destination }`.
   - The last step is always `Step::Transfer { source, destination, amount }`.
   - The two errors are checked in the order listed: when both apply, the result is
     `UnsupportedTokenProgram`.

The two mints in the examples were created with `spl-token` on a local `solana-test-validator`
(one with `--program-2022`), and the real ATA program created alice's two token accounts at the
addresses the tests expect. Every other address was derived with
`solana find-program-derived-address`.

## Examples

```text
alice = Da7xC9an3sdTFuqUCKH9JEGkfkxg29mrkHSBiccJLi8m
bob   = BTR6PPzqcsxpDBbF6qw1onnuNjZxu2gzaXiLusQ6Qd79
mint  = 7fBgzArxAuD5kUAQB7MKcbMHVFrQgQCtz1bSw86QNkZM         (owned by the Token program)
mint22 = BfY5sF9DRvW46hXbBvv8g4ZBPQgSPegbyW14mNhVxJAE       (owned by Token-2022)

associated_token_address(alice, mint,   TOKEN_PROGRAM_ID)      = F9YGyr6JNWeBQMeCB8y75foTA33RdUvxQQFUHBo7RRRZ
associated_token_address(alice, mint22, TOKEN_2022_PROGRAM_ID) = 9V49vVg6TTRptQc4gTcduL7p1M1DWxonqfESLRnjbfbE
associated_token_address(bob,   mint,   TOKEN_PROGRAM_ID)      = G2bK3C1rNiPd2q7Sp7k7FedsY15JpPQbURKRCMRPy8e2

plan_transfer(alice, bob, mint, TOKEN_PROGRAM_ID, 500, {alice's ATA})
  = [CreateAssociatedAccount { payer: alice, wallet: bob, mint, address: bob's ATA },
     Transfer { source: alice's ATA, destination: bob's ATA, amount: 500 }]
plan_transfer(alice, bob, mint, TOKEN_PROGRAM_ID, 500, {alice's ATA, bob's ATA})
  = [Transfer { ... }]
```

## Constraints

- `amount` is any `u64` (the plan does not check balances).
- `existing` may be empty.

## Hints

1. `find_program_address` takes `&[&[u8]]`: pass `&[wallet, token_program, mint]`, each a
   `&[u8; 32]` that coerces to a slice.
2. Derive the two token account addresses once at the start of `plan_transfer`, after the
   token program check.
3. `HashSet::contains` takes a reference to the key.

## Starter code

Write your code in [`src/practice/p0834_associated_token_address.rs`](../src/practice/p0834_associated_token_address.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0834
```

```rust
use crate::solutions::p0823_find_program_address::{Pubkey, find_program_address, pubkey};
use std::collections::HashSet;

/// The classic SPL Token program.
pub const TOKEN_PROGRAM_ID: Pubkey = pubkey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
/// The Token-2022 (token extensions) program.
pub const TOKEN_2022_PROGRAM_ID: Pubkey = pubkey("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");
/// The program that owns every associated token account address.
pub const ASSOCIATED_TOKEN_PROGRAM_ID: Pubkey =
    pubkey("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtaError {
    /// The candidate is not the associated token address; `expected` is.
    AddressMismatch { expected: Pubkey },
    /// The mint account is owned by a program that is neither Token nor Token-2022.
    UnsupportedTokenProgram,
    /// The sender's associated token account does not exist.
    SourceAccountMissing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    CreateAssociatedAccount {
        payer: Pubkey,
        wallet: Pubkey,
        mint: Pubkey,
        address: Pubkey,
    },
    Transfer {
        source: Pubkey,
        destination: Pubkey,
        amount: u64,
    },
}

pub fn associated_token_address(wallet: &Pubkey, mint: &Pubkey, token_program: &Pubkey) -> Pubkey {
    todo!("Write your solution here")
}

pub fn verify_associated_token_address(
    candidate: &Pubkey,
    wallet: &Pubkey,
    mint: &Pubkey,
    token_program: &Pubkey,
) -> Result<(), AtaError> {
    todo!("Write your solution here")
}

pub fn plan_transfer(
    sender: &Pubkey,
    recipient: &Pubkey,
    mint: &Pubkey,
    mint_owner: &Pubkey,
    amount: u64,
    existing: &HashSet<Pubkey>,
) -> Result<Vec<Step>, AtaError> {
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

    const ALICE: Pubkey = pubkey("Da7xC9an3sdTFuqUCKH9JEGkfkxg29mrkHSBiccJLi8m");
    const BOB: Pubkey = pubkey("BTR6PPzqcsxpDBbF6qw1onnuNjZxu2gzaXiLusQ6Qd79");
    const MINT: Pubkey = pubkey("7fBgzArxAuD5kUAQB7MKcbMHVFrQgQCtz1bSw86QNkZM");
    const MINT_2022: Pubkey = pubkey("BfY5sF9DRvW46hXbBvv8g4ZBPQgSPegbyW14mNhVxJAE");
    const ALICE_ATA: Pubkey = pubkey("F9YGyr6JNWeBQMeCB8y75foTA33RdUvxQQFUHBo7RRRZ");
    const ALICE_ATA_2022: Pubkey = pubkey("9V49vVg6TTRptQc4gTcduL7p1M1DWxonqfESLRnjbfbE");
    const BOB_ATA: Pubkey = pubkey("G2bK3C1rNiPd2q7Sp7k7FedsY15JpPQbURKRCMRPy8e2");
    const BOB_ATA_2022: Pubkey = pubkey("8ZFBsA4Z46dG4CLjvcCnPe7wtaKfkEmbMfZY6ZJnioUZ");
    const SYSTEM_PROGRAM: Pubkey = [0; 32];

    fn accounts(addresses: &[Pubkey]) -> HashSet<Pubkey> {
        addresses.iter().copied().collect()
    }

    #[test]
    fn example_alice_token_account_for_a_mint() {
        assert_eq!(
            associated_token_address(&ALICE, &MINT, &TOKEN_PROGRAM_ID),
            ALICE_ATA
        );
        assert_eq!(
            associated_token_address(&BOB, &MINT, &TOKEN_PROGRAM_ID),
            BOB_ATA
        );
    }

    #[test]
    fn token_2022_gives_a_different_account_for_the_same_wallet() {
        assert_eq!(
            associated_token_address(&ALICE, &MINT_2022, &TOKEN_2022_PROGRAM_ID),
            ALICE_ATA_2022
        );
        // The same wallet and mint under the other token program id derive another address.
        let legacy = associated_token_address(&ALICE, &MINT_2022, &TOKEN_PROGRAM_ID);
        assert_eq!(
            legacy,
            pubkey("Hcm5WJf65fVxKwXfvDmxiNziW8m9yssxNuEpdJCMXJZa")
        );
        assert_ne!(legacy, ALICE_ATA_2022);
    }

    #[test]
    fn seeds_are_wallet_then_token_program_then_mint() {
        let (right, _) = find_program_address(
            &[&ALICE, &TOKEN_PROGRAM_ID, &MINT],
            &ASSOCIATED_TOKEN_PROGRAM_ID,
        )
        .unwrap();
        let (mint_before_program, _) = find_program_address(
            &[&ALICE, &MINT, &TOKEN_PROGRAM_ID],
            &ASSOCIATED_TOKEN_PROGRAM_ID,
        )
        .unwrap();
        let got = associated_token_address(&ALICE, &MINT, &TOKEN_PROGRAM_ID);
        assert_eq!(got, right);
        assert_ne!(got, mint_before_program);
    }

    #[test]
    fn real_usdc_account_of_alice() {
        let usdc = pubkey("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v");
        assert_eq!(
            associated_token_address(&ALICE, &usdc, &TOKEN_PROGRAM_ID),
            pubkey("9UhfAxu5enJzEMg1VdFSwhc5cxzkRtE89rk9VzvGvtWL")
        );
    }

    #[test]
    fn verify_accepts_the_derived_address_only() {
        assert_eq!(
            verify_associated_token_address(&ALICE_ATA, &ALICE, &MINT, &TOKEN_PROGRAM_ID),
            Ok(())
        );
        // Bob's account presented as alice's.
        assert_eq!(
            verify_associated_token_address(&BOB_ATA, &ALICE, &MINT, &TOKEN_PROGRAM_ID),
            Err(AtaError::AddressMismatch {
                expected: ALICE_ATA
            })
        );
        // The Token-2022 account presented for a legacy-program lookup.
        assert_eq!(
            verify_associated_token_address(&ALICE_ATA_2022, &ALICE, &MINT_2022, &TOKEN_PROGRAM_ID),
            Err(AtaError::AddressMismatch {
                expected: pubkey("Hcm5WJf65fVxKwXfvDmxiNziW8m9yssxNuEpdJCMXJZa")
            })
        );
        // The wallet address itself is never its own token account.
        assert!(verify_associated_token_address(&ALICE, &ALICE, &MINT, &TOKEN_PROGRAM_ID).is_err());
    }

    #[test]
    fn plan_creates_the_missing_recipient_account_first() {
        let existing = accounts(&[ALICE_ATA]);
        let steps = plan_transfer(&ALICE, &BOB, &MINT, &TOKEN_PROGRAM_ID, 500, &existing);
        assert_eq!(
            steps,
            Ok(vec![
                Step::CreateAssociatedAccount {
                    payer: ALICE,
                    wallet: BOB,
                    mint: MINT,
                    address: BOB_ATA,
                },
                Step::Transfer {
                    source: ALICE_ATA,
                    destination: BOB_ATA,
                    amount: 500,
                },
            ])
        );
    }

    #[test]
    fn plan_skips_creation_when_the_recipient_account_exists() {
        let existing = accounts(&[ALICE_ATA, BOB_ATA]);
        let steps = plan_transfer(&ALICE, &BOB, &MINT, &TOKEN_PROGRAM_ID, u64::MAX, &existing);
        assert_eq!(
            steps,
            Ok(vec![Step::Transfer {
                source: ALICE_ATA,
                destination: BOB_ATA,
                amount: u64::MAX,
            }])
        );
    }

    #[test]
    fn plan_uses_the_token_program_that_owns_the_mint() {
        // Only the legacy accounts exist, so a Token-2022 plan finds no source account.
        let legacy_only = accounts(&[ALICE_ATA, BOB_ATA]);
        assert_eq!(
            plan_transfer(
                &ALICE,
                &BOB,
                &MINT_2022,
                &TOKEN_2022_PROGRAM_ID,
                1,
                &legacy_only
            ),
            Err(AtaError::SourceAccountMissing)
        );
        let existing = accounts(&[ALICE_ATA_2022]);
        let steps = plan_transfer(
            &ALICE,
            &BOB,
            &MINT_2022,
            &TOKEN_2022_PROGRAM_ID,
            9,
            &existing,
        );
        assert_eq!(
            steps,
            Ok(vec![
                Step::CreateAssociatedAccount {
                    payer: ALICE,
                    wallet: BOB,
                    mint: MINT_2022,
                    address: BOB_ATA_2022,
                },
                Step::Transfer {
                    source: ALICE_ATA_2022,
                    destination: BOB_ATA_2022,
                    amount: 9,
                },
            ])
        );
    }

    #[test]
    fn plan_errors_and_their_priority() {
        let existing = accounts(&[ALICE_ATA, BOB_ATA]);
        // A mint owned by the system program is not a token mint, even though accounts exist.
        assert_eq!(
            plan_transfer(&ALICE, &BOB, &MINT, &SYSTEM_PROGRAM, 1, &existing),
            Err(AtaError::UnsupportedTokenProgram)
        );
        // The sender has no token account for this mint: nothing to send from.
        let only_bob = accounts(&[BOB_ATA]);
        assert_eq!(
            plan_transfer(&ALICE, &BOB, &MINT, &TOKEN_PROGRAM_ID, 1, &only_bob),
            Err(AtaError::SourceAccountMissing)
        );
        // Both problems at once: the token program check comes first.
        assert_eq!(
            plan_transfer(&ALICE, &BOB, &MINT, &SYSTEM_PROGRAM, 1, &HashSet::new()),
            Err(AtaError::UnsupportedTokenProgram)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the ATA is one `find_program_address` call with the seeds in the order wallet, token
program, mint. `verify_*` recomputes it and compares. `plan_transfer` validates the token
program, derives source and destination, and adds a create step only when the destination is
missing.

**Rust concepts:**
- [`Option::expect`](https://doc.rust-lang.org/std/option/enum.Option.html#method.expect)
  documents an invariant instead of a silent `unwrap`. Here the invariant is that 255 bump
  attempts cannot all fail in practice.
- [`matches!`](https://doc.rust-lang.org/std/macro.matches.html) tests the token program in one
  expression, and `?`/early `return Err(..)` keeps the error priority as the statement says.
- [`HashSet::contains`](https://doc.rust-lang.org/std/collections/struct.HashSet.html#method.contains)
  answers "does this account already exist" in `O(1)`.
- The wallet pays for the new account (rent), which is why `payer` is the sender. Real code
  uses the idempotent create instruction so that two clients racing to create the same ATA do
  not fail.

```rust
use crate::solutions::p0823_find_program_address::{Pubkey, find_program_address, pubkey};
use std::collections::HashSet;

/// The classic SPL Token program.
pub const TOKEN_PROGRAM_ID: Pubkey = pubkey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
/// The Token-2022 (token extensions) program.
pub const TOKEN_2022_PROGRAM_ID: Pubkey = pubkey("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");
/// The program that owns every associated token account address.
pub const ASSOCIATED_TOKEN_PROGRAM_ID: Pubkey =
    pubkey("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtaError {
    /// The candidate is not the associated token address; `expected` is.
    AddressMismatch { expected: Pubkey },
    /// The mint account is owned by a program that is neither Token nor Token-2022.
    UnsupportedTokenProgram,
    /// The sender's associated token account does not exist.
    SourceAccountMissing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    CreateAssociatedAccount {
        payer: Pubkey,
        wallet: Pubkey,
        mint: Pubkey,
        address: Pubkey,
    },
    Transfer {
        source: Pubkey,
        destination: Pubkey,
        amount: u64,
    },
}

pub fn associated_token_address(wallet: &Pubkey, mint: &Pubkey, token_program: &Pubkey) -> Pubkey {
    find_program_address(&[wallet, token_program, mint], &ASSOCIATED_TOKEN_PROGRAM_ID)
        .map(|(address, _bump)| address)
        .expect("a bump is found: 255 attempts all failing has probability 2^-255")
}

pub fn verify_associated_token_address(
    candidate: &Pubkey,
    wallet: &Pubkey,
    mint: &Pubkey,
    token_program: &Pubkey,
) -> Result<(), AtaError> {
    let expected = associated_token_address(wallet, mint, token_program);
    if *candidate == expected {
        Ok(())
    } else {
        Err(AtaError::AddressMismatch { expected })
    }
}

pub fn plan_transfer(
    sender: &Pubkey,
    recipient: &Pubkey,
    mint: &Pubkey,
    mint_owner: &Pubkey,
    amount: u64,
    existing: &HashSet<Pubkey>,
) -> Result<Vec<Step>, AtaError> {
    if !matches!(*mint_owner, TOKEN_PROGRAM_ID | TOKEN_2022_PROGRAM_ID) {
        return Err(AtaError::UnsupportedTokenProgram);
    }
    let source = associated_token_address(sender, mint, mint_owner);
    if !existing.contains(&source) {
        return Err(AtaError::SourceAccountMissing);
    }
    let destination = associated_token_address(recipient, mint, mint_owner);
    let mut steps = Vec::new();
    if !existing.contains(&destination) {
        steps.push(Step::CreateAssociatedAccount {
            payer: *sender,
            wallet: *recipient,
            mint: *mint,
            address: destination,
        });
    }
    steps.push(Step::Transfer {
        source,
        destination,
        amount,
    });
    Ok(steps)
}
```

Full tested solution: [`src/solutions/p0834_associated_token_address.rs`](../src/solutions/p0834_associated_token_address.rs)

</details>
