# Problem 1122: Create a Profile PDA With a Signed System CPI

- **Difficulty:** Hard
- **Topics:** Pinocchio, PDA, canonical bump, `invoke_signed`, System program CPI, rent exemption, pre-funded address, LiteSVM
- **Source:** Original · [`CreateAccount`](https://docs.rs/pinocchio-system/0.7.1/pinocchio_system/instructions/struct.CreateAccount.html),
  [`Signer`](https://docs.rs/pinocchio/0.12.0/pinocchio/cpi/struct.Signer.html) and
  [`CreateAccountAllowPrefund`](https://docs.rs/pinocchio-system/0.7.1/pinocchio_system/instructions/struct.CreateAccountAllowPrefund.html)

## Real-world context

**From job descriptions:** Asymmetric Research's Rust security tooling role lists "PDAs, CPI, account constraints" ([Asymmetric Research: Rust Security Tooling/Automation Engineer](https://jobs.solana.com/companies/asymmetric-research-2/jobs/55491829-rust-security-tooling-automation-engineer)).

Creating a program-owned account at a derived address is the first thing almost every program
does, and it is where audits find the classic bugs: a bump taken from the client, an address that
was never derived, and a creation that anyone can block by sending a few lamports to the
address first. Anchor's `init` hides all of it; a Pinocchio program writes every step.

## Problem

A program gives every wallet a **profile account** at the program derived address (PDA) with
seeds `[b"profile", owner_address]` (and the canonical bump). You write the whole handler
`process_instruction(program_id, accounts, data)` of the `create_profile` instruction; the
entrypoint, the constants and the layout are given.

**Profile layout (`PROFILE_LEN = 33` bytes):** bytes `0..32` hold the owner's address and byte
`32` the bump of the PDA.

**Accounts:** `[0]` payer (writable, signer: pays the rent), `[1]` owner (read-only; the wallet
the profile belongs to, it does not have to sign), `[2]` profile (writable, the PDA), `[3]` the
System program. The instruction data is empty and ignored. Extra accounts are ignored.

**Behaviour, in this order. The first failing check is returned:**

```text
1. fewer than 4 accounts                    -> ProgramError::NotEnoughAccountKeys
2. accounts[0] did not sign                 -> ProgramError::MissingRequiredSignature
3. accounts[2] is not the canonical PDA of
   [b"profile", owner] for this program     -> ProgramError::InvalidSeeds
4. accounts[2] is already owned by this
   program (the profile exists)             -> ProgramError::AccountAlreadyInitialized
```

Then create the account:

- It must end up with `PROFILE_LEN` bytes of data, owned by **this program**, holding at least
  the rent-exempt minimum for that size (`Rent::get()?.try_minimum_balance(PROFILE_LEN)`).
- The payer pays exactly what is missing: the minimum, or the minimum minus the lamports the
  address already holds, and nothing if it already holds the minimum or more. Lamports already at
  the address stay there.
- **The address may already hold lamports.** Anyone can send lamports to any address, and the
  System program's `CreateAccount` refuses an address that has a non-zero balance ("already in
  use"), so a program that always calls `CreateAccount` can be blocked for good by one
  transfer. Your handler must create the profile in that case too.
- The PDA signs with the seeds `[b"profile", owner_address, bump]`: use `Seed` and `Signer` and
  the `invoke_signed` method of the instruction helpers from `pinocchio-system`.

Finally write the data: the owner's address in `0..32` and the canonical bump in byte `32`.

The tests send transactions to the compiled program in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html): build it first with
`cargo build-sbf --manifest-path solutions/p1122_pinocchio_create_pda_account/Cargo.toml`, then
run `cargo test -p p1122_pinocchio_create_pda_account` inside `anchor/`.

## Examples

```text
rent = Rent::minimum_balance(33)
(pda, bump) = find_program_address([b"profile", owner], program_id)

fresh address:  accounts [payer (signer), owner, pda, system program]
  -> Ok. pda: 33 bytes, owner = this program, lamports = rent,
     data = [owner (32 bytes)][bump]; the payer paid exactly `rent`

the same call again          -> Err(AccountAlreadyInitialized); nothing changes
profile = some other address -> Err(InvalidSeeds)
profile = PDA of ANOTHER owner, or a PDA of the same seeds with a smaller (non-canonical) bump
                             -> Err(InvalidSeeds): only the canonical address is accepted
payer not signing            -> Err(MissingRequiredSignature)

an attacker first sends `e` lamports to the PDA, with `e` just enough for an empty account
(e < rent): the call still succeeds; pda lamports = rent, the payer paid rent - e
an attacker sends 10 * rent to the PDA: the call succeeds; pda lamports stay 10 * rent and the
payer paid nothing
```

## Constraints

- The bump comes from `Address::find_program_address` inside the program, never from the client.
- The program id of every CPI is the real System program: do not build the instruction by hand
  with a program id read from an account.
- A failed call must leave every account as it was (the transaction is atomic, so this holds when
  you return the error).
- Do not change the entrypoint, the constants or the tests.

## Hints

1. `Address::find_program_address(&[SEED_PREFIX, owner.address().as_ref()], program_id)` returns
   the canonical address and bump. Compare it with `profile.address()`.
2. The seeds for the CPI signature are `[Seed::from(SEED_PREFIX), Seed::from(owner_address_bytes),
   Seed::from(&bump_bytes)]` where `bump_bytes` is `[bump]`; `Signer::from(&seeds)` wraps them.
3. For an address without lamports, one `CreateAccount` does everything. For an address with
   lamports, do three steps: `Transfer` the missing lamports (if any) from the payer, `Allocate`
   the space, `Assign` the account to your program; the last two are signed by the PDA.

## Starter code

Write your code in [`anchor/practice/p1122_pinocchio_create_pda_account/src/lib.rs`](../anchor/practice/p1122_pinocchio_create_pda_account/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1122_pinocchio_create_pda_account/Cargo.toml
cargo test -p p1122_pinocchio_create_pda_account_practice
```

```rust
use pinocchio::{
    cpi::{Seed, Signer},
    entrypoint,
    error::ProgramError,
    sysvars::{rent::Rent, Sysvar},
    AccountView, Address, ProgramResult,
};
use pinocchio_system::instructions::{Allocate, Assign, CreateAccount, Transfer};

solana_address::declare_id!("Gz1tbbGwuvcF1gFVnVg3rwQdz5dMYaPBThxh6fVuFLZB");

entrypoint!(process_instruction);

/// The first seed of every profile address.
pub const SEED_PREFIX: &[u8] = b"profile";
/// Byte length of a profile account: the owner's address (32 bytes) and the bump (1 byte).
pub const PROFILE_LEN: usize = 33;

/// The `create_profile` instruction. See the problem statement for the account list, the order of
/// the checks and the creation rules.
pub fn process_instruction(
    program_id: &Address,
    accounts: &mut [AccountView],
    _data: &[u8],
) -> ProgramResult {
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

    const SYSTEM_PROGRAM: Pubkey = Pubkey::new_from_array([0; 32]);

    fn program() -> Pubkey {
        Pubkey::new_from_array(ID.to_bytes())
    }

    fn profile_of(owner: &Pubkey) -> (Pubkey, u8) {
        Pubkey::find_program_address(&[SEED_PREFIX, owner.as_ref()], &program())
    }

    /// An owner whose canonical bump is below 255, so a program that assumes bump 255 gets it wrong.
    fn owner_with_bump_below_255() -> Pubkey {
        (1..=255u8)
            .map(|i| Pubkey::new_from_array([i; 32]))
            .find(|owner| profile_of(owner).1 < 255)
            .expect("some owner has a canonical bump below 255")
    }

    /// An owner for whom a smaller bump than the canonical one also gives a valid (off-curve)
    /// address: returns `(owner, that non-canonical address)`.
    fn owner_with_a_second_valid_bump() -> (Pubkey, Pubkey) {
        (1..=255u8)
            .find_map(|i| {
                let owner = Pubkey::new_from_array([i; 32]);
                (0..profile_of(&owner).1).rev().find_map(|bump| {
                    Pubkey::create_program_address(
                        &[SEED_PREFIX, owner.as_ref(), &[bump]],
                        &program(),
                    )
                    .ok()
                    .map(|other| (owner, other))
                })
            })
            .expect("some owner has two valid bumps")
    }

    fn create_ix(payer: Pubkey, payer_signs: bool, owner: Pubkey, profile: Pubkey) -> Instruction {
        Instruction::new_with_bytes(
            program(),
            &[],
            vec![
                AccountMeta::new(payer, payer_signs),
                AccountMeta::new_readonly(owner, false),
                AccountMeta::new(profile, false),
                AccountMeta::new_readonly(SYSTEM_PROGRAM, false),
            ],
        )
    }

    /// Sends `create_profile`; `funder` pays the rent, `fee_payer` pays the transaction fee, so the
    /// funder's balance changes by the rent only.
    fn create(
        svm: &mut LiteSVM,
        fee_payer: &Keypair,
        funder: &Keypair,
        owner: Pubkey,
        profile: Pubkey,
    ) -> TransactionResult {
        let ix = create_ix(funder.pubkey(), true, owner, profile);
        send(svm, fee_payer, &[ix], &[funder])
    }

    fn balance(svm: &LiteSVM, address: &Pubkey) -> u64 {
        svm.get_balance(address).unwrap_or(0)
    }

    fn rent(svm: &LiteSVM) -> u64 {
        svm.minimum_balance_for_rent_exemption(PROFILE_LEN)
    }

    #[test]
    fn creates_the_profile_at_the_canonical_pda_owned_by_the_program() {
        let (mut svm, fee_payer) = test_utils::setup!(program());
        let funder = funded_keypair(&mut svm, 10_000_000_000);
        let owner = owner_with_bump_below_255();
        let (profile, bump) = profile_of(&owner);

        create(&mut svm, &fee_payer, &funder, owner, profile).expect("create_profile");

        let account = svm.get_account(&profile).expect("the profile exists");
        assert_eq!(account.owner, program());
        assert_eq!(account.data.len(), PROFILE_LEN);
        assert_eq!(account.data[..32], owner.to_bytes());
        assert_eq!(account.data[32], bump);
    }

    #[test]
    fn the_payer_funds_exactly_the_rent_exempt_minimum() {
        let (mut svm, fee_payer) = test_utils::setup!(program());
        let funder = funded_keypair(&mut svm, 10_000_000_000);
        let owner = Pubkey::new_unique();
        let (profile, _) = profile_of(&owner);
        let before = balance(&svm, &funder.pubkey());

        create(&mut svm, &fee_payer, &funder, owner, profile).expect("create_profile");

        let minimum = rent(&svm);
        assert!(minimum > 0);
        assert_eq!(balance(&svm, &profile), minimum, "rent exempt, no more");
        assert_eq!(
            before - balance(&svm, &funder.pubkey()),
            minimum,
            "the payer paid the rent and nothing else"
        );
    }

    #[test]
    fn every_owner_gets_its_own_profile() {
        let (mut svm, fee_payer) = test_utils::setup!(program());
        let funder = funded_keypair(&mut svm, 10_000_000_000);
        let owners = [Pubkey::new_unique(), Pubkey::new_unique()];
        let profiles = owners.map(|owner| profile_of(&owner).0);
        assert_ne!(profiles[0], profiles[1]);
        for (owner, profile) in owners.iter().zip(profiles) {
            create(&mut svm, &fee_payer, &funder, *owner, profile).expect("create_profile");
        }
        for (owner, profile) in owners.iter().zip(profiles) {
            let account = svm.get_account(&profile).expect("the profile exists");
            assert_eq!(account.data[..32], owner.to_bytes());
        }
    }

    #[test]
    fn rejects_every_address_but_the_canonical_pda() {
        let (mut svm, fee_payer) = test_utils::setup!(program());
        let funder = funded_keypair(&mut svm, 10_000_000_000);
        let (owner, non_canonical) = owner_with_a_second_valid_bump();
        let (canonical_pda, _) = profile_of(&owner);
        assert_ne!(non_canonical, canonical_pda);
        let other_owner = Pubkey::new_unique();
        let wrong_addresses = [
            ("a random address", Pubkey::new_unique()),
            ("the owner's own wallet", owner),
            ("the PDA of another owner", profile_of(&other_owner).0),
            ("a PDA of the same seeds with a smaller bump", non_canonical),
        ];
        for (what, address) in wrong_addresses {
            let result = create(&mut svm, &fee_payer, &funder, owner, address);
            assert_eq!(
                instruction_error(&result),
                Some(InstructionError::InvalidSeeds),
                "{what}"
            );
            assert!(
                svm.get_account(&address).is_none(),
                "{what}: nothing created"
            );
        }
        create(&mut svm, &fee_payer, &funder, owner, canonical_pda).expect("the canonical PDA");
    }

    #[test]
    fn a_second_call_cannot_touch_an_existing_profile() {
        let (mut svm, fee_payer) = test_utils::setup!(program());
        let funder = funded_keypair(&mut svm, 10_000_000_000);
        let owner = Pubkey::new_unique();
        let (profile, _) = profile_of(&owner);
        create(&mut svm, &fee_payer, &funder, owner, profile).expect("create_profile");
        let before = svm.get_account(&profile).expect("the profile exists");
        let funder_before = balance(&svm, &funder.pubkey());

        let result = create(&mut svm, &fee_payer, &funder, owner, profile);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::AccountAlreadyInitialized)
        );
        assert_eq!(svm.get_account(&profile).expect("still there"), before);
        assert_eq!(balance(&svm, &funder.pubkey()), funder_before);
    }

    #[test]
    fn a_pda_that_was_funded_in_advance_is_still_created() {
        let (mut svm, fee_payer) = test_utils::setup!(program());
        let funder = funded_keypair(&mut svm, 10_000_000_000);
        let owner = Pubkey::new_unique();
        let (profile, bump) = profile_of(&owner);
        // The least lamports an unused address can receive: the rent-exempt minimum of an empty account.
        let griefing = svm.minimum_balance_for_rent_exemption(0);
        assert!(
            griefing < rent(&svm),
            "the prefund is below the profile's rent"
        );
        svm.airdrop(&profile, griefing)
            .expect("a transfer to the address");
        let before = balance(&svm, &funder.pubkey());

        create(&mut svm, &fee_payer, &funder, owner, profile).expect("create over a prefund");

        let account = svm.get_account(&profile).expect("the profile exists");
        assert_eq!(account.owner, program());
        assert_eq!(account.data.len(), PROFILE_LEN);
        assert_eq!(account.data[..32], owner.to_bytes());
        assert_eq!(account.data[32], bump);
        assert_eq!(account.lamports, rent(&svm));
        assert_eq!(
            before - balance(&svm, &funder.pubkey()),
            rent(&svm) - griefing,
            "the payer tops up only what is missing"
        );
    }

    #[test]
    fn a_pda_funded_above_the_minimum_keeps_its_lamports_and_costs_the_payer_nothing() {
        let (mut svm, fee_payer) = test_utils::setup!(program());
        let funder = funded_keypair(&mut svm, 10_000_000_000);
        let owner = Pubkey::new_unique();
        let (profile, _) = profile_of(&owner);
        let prefund = 10 * rent(&svm);
        svm.airdrop(&profile, prefund)
            .expect("a transfer to the address");
        let before = balance(&svm, &funder.pubkey());

        create(&mut svm, &fee_payer, &funder, owner, profile).expect("create over a big prefund");

        let account = svm.get_account(&profile).expect("the profile exists");
        assert_eq!(account.owner, program());
        assert_eq!(account.data.len(), PROFILE_LEN);
        assert_eq!(
            account.lamports, prefund,
            "the lamports stay at the address"
        );
        assert_eq!(balance(&svm, &funder.pubkey()), before);
    }

    #[test]
    fn rejects_a_payer_that_did_not_sign() {
        let (mut svm, fee_payer) = test_utils::setup!(program());
        let funder = funded_keypair(&mut svm, 10_000_000_000);
        let owner = Pubkey::new_unique();
        let (profile, _) = profile_of(&owner);
        let ix = create_ix(funder.pubkey(), false, owner, profile);
        let result = send(&mut svm, &fee_payer, &[ix], &[]);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::MissingRequiredSignature)
        );
        assert!(svm.get_account(&profile).is_none());
    }

    #[test]
    #[allow(deprecated)] // the runtime still reports `NotEnoughAccountKeys` as this variant
    fn rejects_an_account_list_without_the_system_program() {
        let (mut svm, fee_payer) = test_utils::setup!(program());
        let funder = funded_keypair(&mut svm, 10_000_000_000);
        let owner = Pubkey::new_unique();
        let (profile, _) = profile_of(&owner);
        let mut ix = create_ix(funder.pubkey(), true, owner, profile);
        ix.accounts.truncate(3);
        let result = send(&mut svm, &fee_payer, &[ix], &[&funder]);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::NotEnoughAccountKeys)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the profile address is a function of the owner, and the program is the only one that can
sign for it, so the program re-derives the address and refuses any other (a bump supplied by the
client would allow several valid profile addresses per owner). The canonical derivation also
gives the bump to store, so later instructions can skip the search. Creation is the three-way split
that Anchor's `init` also uses: an address with no lamports is created with one `CreateAccount`;
an address that somebody funded in advance cannot be created that way, so the program tops it up
to the rent-exempt minimum if needed and then allocates and assigns it, both signed by the PDA.
The profile is initialized only after the CPIs, and the `AccountAlreadyInitialized` check keeps a
second call from touching it.

A newer System instruction, `CreateAccountAllowPrefund`
([SIMD-0312](https://github.com/solana-foundation/solana-improvement-documents/blob/main/proposals/0312-create-account-allow-prefund.md)),
does the same in one CPI and `pinocchio-system` has a helper for it. It needs a feature of the
cluster that must be active, so the three-step version works everywhere.

**Rust concepts:**
- `let ... else` with a slice pattern to take the accounts;
- `Seed` and `Signer` hold borrowed byte slices (a lifetime per seed), so the bump must live in a
  local array that outlives the `Signer`;
- `core::slice::from_ref(&signer)` lends one `Signer` to a CPI as a one-element slice, so the same
  `Signer` can sign several CPIs without cloning;
- `Result` and `?` for `ProgramError`;
- a mutable borrow of account data (`try_borrow_mut`) must be taken after the CPIs: a CPI
  fails with `AccountBorrowFailed` while the data is borrowed.

```rust
use pinocchio::{
    cpi::{Seed, Signer},
    entrypoint,
    error::ProgramError,
    sysvars::{rent::Rent, Sysvar},
    AccountView, Address, ProgramResult,
};
use pinocchio_system::instructions::{Allocate, Assign, CreateAccount, Transfer};

solana_address::declare_id!("Gz1tbbGwuvcF1gFVnVg3rwQdz5dMYaPBThxh6fVuFLZB");

entrypoint!(process_instruction);

/// The first seed of every profile address.
pub const SEED_PREFIX: &[u8] = b"profile";
/// Byte length of a profile account: the owner's address (32 bytes) and the bump (1 byte).
pub const PROFILE_LEN: usize = 33;

/// The `create_profile` instruction. See the problem statement for the account list, the order of
/// the checks and the creation rules.
pub fn process_instruction(
    program_id: &Address,
    accounts: &mut [AccountView],
    _data: &[u8],
) -> ProgramResult {
    let [payer, owner, profile, _system_program, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if !payer.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }
    let (expected, bump) =
        Address::find_program_address(&[SEED_PREFIX, owner.address().as_ref()], program_id);
    if profile.address() != &expected {
        return Err(ProgramError::InvalidSeeds);
    }
    if profile.owned_by(program_id) {
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    let bump_seed = [bump];
    let seeds = [
        Seed::from(SEED_PREFIX),
        Seed::from(owner.address().as_ref()),
        Seed::from(&bump_seed),
    ];
    let signer = Signer::from(&seeds);
    let space = PROFILE_LEN as u64;
    let minimum = Rent::get()?.try_minimum_balance(PROFILE_LEN)?;
    if profile.lamports() == 0 {
        CreateAccount {
            from: payer,
            to: profile,
            lamports: minimum,
            space,
            owner: program_id,
        }
        .invoke_signed(&[signer])?;
    } else {
        // Somebody sent lamports to the address first: CreateAccount would fail.
        let missing = minimum.saturating_sub(profile.lamports());
        if missing > 0 {
            Transfer {
                from: payer,
                to: profile,
                lamports: missing,
            }
            .invoke()?;
        }
        Allocate {
            account: profile,
            space,
        }
        .invoke_signed(core::slice::from_ref(&signer))?;
        Assign {
            account: profile,
            owner: program_id,
        }
        .invoke_signed(&[signer])?;
    }

    let mut data = profile.try_borrow_mut()?;
    data[..32].copy_from_slice(owner.address().as_ref());
    data[32] = bump;
    Ok(())
}
```

Full tested solution: [`anchor/solutions/p1122_pinocchio_create_pda_account/src/lib.rs`](../anchor/solutions/p1122_pinocchio_create_pda_account/src/lib.rs)

</details>
