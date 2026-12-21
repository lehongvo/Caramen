# Problem 1123: Pinocchio Token Vault Transfer

- **Difficulty:** Medium
- **Topics:** Pinocchio, SPL Token and Token-2022, PDA token authority, `TransferChecked` CPI, `invoke_signed`, borrow rules, LiteSVM
- **Source:** Original · [Pinocchio 0.12](https://docs.rs/pinocchio/0.12.0/pinocchio/) ·
  [`TransferChecked` in pinocchio-token](https://docs.rs/pinocchio-token/0.9.0/pinocchio_token/instructions/type.TransferChecked.html) ·
  [`pinocchio::cpi::Signer`](https://docs.rs/pinocchio/0.12.0/pinocchio/cpi/struct.Signer.html)

## Real-world context

**From job descriptions:** Ellipsis Labs asks for "Experience building, deploying, and maintaining SVM smart contracts in production, with and without Anchor" ([Ellipsis Labs: Senior Smart Contract Engineer (SVM)](https://jobs.ashbyhq.com/ellipsislabs/35aad59f-fa9d-4624-9efd-71c6a4f3fd15)).

A custody or escrow program written without Anchor repeats this routine on every withdrawal: decide which accounts the caller may touch, rebuild the PDA seeds, and sign the token program's `TransferChecked` for a vault that only the program controls.

## Problem

A custody program keeps every user's tokens in a **vault**: a token account whose token authority is a program derived address (PDA) that only this program can sign for. The vault of `owner` is controlled by the PDA `find_program_address([b"vault", owner], program_id)`. The program has one instruction, `withdraw`, that lets the owner move tokens from the vault to any token account of the same mint. You write its body: `process`, the function behind the entrypoint.

**Instruction data:** `amount` as 8 bytes, little endian, and nothing else.

**Accounts**, in this order (accounts after the sixth are ignored):

| # | Account | Notes |
|---|---------|-------|
| 0 | `owner` | must sign |
| 1 | `vault` | writable token account, the source |
| 2 | `mint` | the token mint |
| 3 | `destination` | writable token account that receives the tokens |
| 4 | `authority` | the PDA `["vault", owner]`, token authority of the vault, signs through the program |
| 5 | `token_program` | SPL Token or Token-2022 |

**Rules.** Check them in this order and return the first failure:

1. Fewer than six accounts: `ProgramError::NotEnoughAccountKeys`.
2. Instruction data that is not exactly 8 bytes: `ProgramError::InvalidInstructionData`.
3. `owner` did not sign: `ProgramError::MissingRequiredSignature`.
4. `authority` is not the PDA `["vault", owner]` of this program: `ProgramError::InvalidSeeds`.
5. `vault` is not a valid token account of SPL Token or Token-2022: the error that `pinocchio_token::state::Account::from_account_view` returns (`IncorrectProgramId` when another program owns it).
6. The token authority stored in `vault` is not `authority`: `VaultError::WrongVaultAuthority`.
7. The mint stored in `vault` is not `mint`: `VaultError::MintMismatch`.
8. `destination` is not a valid token account (same error as rule 5), or its mint is not `mint`: `VaultError::MintMismatch`.
9. `amount` is more than the vault holds: `ProgramError::InsufficientFunds`. The token program must not even be called.
10. Otherwise transfer `amount` from `vault` to `destination` with a `TransferChecked` CPI signed by the PDA. The `decimals` argument comes from the `mint` account, never from the caller. The CPI goes to the `token_program` account and uses `pinocchio-token`'s own program check, so an account that is neither SPL Token nor Token-2022 fails with `ProgramError::IncorrectProgramId`.

`VaultError` codes start at 6000, so they cannot be confused with the token program's own errors (for example `InsufficientFunds` is 1 there). The given tests build real transactions and run them in [LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
mint decimals = 6, Alice's vault holds 1_000_000 (token authority = PDA["vault", Alice])
Alice signs withdraw(400_000)      -> ok: vault 600_000, destination 400_000
Alice signs withdraw(600_001)      -> InsufficientFunds (the token program is never invoked)

Mallory signs as owner and passes Alice's vault:
  authority = PDA["vault", Alice]    -> InvalidSeeds (that is not Mallory's PDA)
  authority = PDA["vault", Mallory]  -> WrongVaultAuthority 6000 (Alice's vault is not controlled by it)

token_program = an account that is not a token program -> IncorrectProgramId
the same instruction with a Token-2022 mint, vault and destination works too
```

## Constraints

- No allocation: the program has no heap use.
- Do not change the entrypoint, `VaultError`, the seed constant or the tests.
- Amounts are `u64`; do not cast or compute anything on them besides comparing.

## Hints

1. `pinocchio_token::instructions::TransferChecked` has a `Program` type parameter: `TransferChecked::new(from, mint, to, authority, amount, decimals)`. `invoke_signed_with_program(&[signer], program_address)` verifies the program address, then calls the token program.
2. A PDA signer is a list of `Seed`s: the constant seed, the owner's address bytes and the one-byte bump, wrapped with `Signer::from(&seeds)`. `Address::find_program_address` returns the bump.
3. `Account::from_account_view` and `Mint::from_account_view` hand back a `Ref` that borrows the account data. The CPI helper fails with `AccountBorrowFailed` while the `Ref` of `vault` or `destination` is alive, so read what you need inside a block and let the `Ref` drop before the CPI.

## Starter code

Write your code in [`anchor/practice/p1123_pinocchio_token_vault_transfer/src/lib.rs`](../anchor/practice/p1123_pinocchio_token_vault_transfer/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1123_pinocchio_token_vault_transfer/Cargo.toml
cargo test -p p1123_pinocchio_token_vault_transfer_practice
```

```rust
use pinocchio::{
    cpi::{Seed, Signer},
    entrypoint,
    error::ProgramError,
    AccountView, Address, ProgramResult,
};
use pinocchio_token::{
    instructions::TransferChecked,
    state::{Account as TokenAccount, Mint},
};

solana_address::declare_id!("9kWLCviZd8GpY6tXXzUE5WDWQhPjkiXEPXafthdgRurK");

entrypoint!(process);

/// The first seed of every vault authority PDA; the second seed is the owner's address.
pub const VAULT_SEED: &[u8] = b"vault";

/// Errors of this program, returned as `ProgramError::Custom(code)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum VaultError {
    /// The vault is not controlled by the `authority` account.
    WrongVaultAuthority = 6000,
    /// A token account does not belong to the `mint` account.
    MintMismatch = 6001,
}

impl From<VaultError> for ProgramError {
    fn from(e: VaultError) -> Self {
        ProgramError::Custom(e as u32)
    }
}

/// The `withdraw` instruction (the program has no other).
fn process(program_id: &Address, accounts: &mut [AccountView], data: &[u8]) -> ProgramResult {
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

    const TOKEN: Pubkey = Pubkey::from_str_const("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
    const TOKEN_2022: Pubkey =
        Pubkey::from_str_const("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");

    fn program() -> Pubkey {
        Pubkey::new_from_array(ID.to_bytes())
    }

    fn authority_of(owner: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[VAULT_SEED, owner.as_ref()], &program()).0
    }

    /// A vault controlled by the PDA of its owner, an empty destination account and their mint, all
    /// owned by `token_program`.
    struct Vault {
        mint: Pubkey,
        vault: Pubkey,
        destination: Pubkey,
        authority: Pubkey,
        token_program: Pubkey,
    }

    /// Plants a mint in the SPL Token layout (82 bytes) that both token programs share.
    fn plant_mint(svm: &mut LiteSVM, token_program: &Pubkey, decimals: u8) -> Pubkey {
        let mut data = vec![0u8; 82];
        data[0] = 1; // mint authority: Some(...), left as 32 zero bytes
        data[44] = decimals;
        data[45] = 1; // is_initialized
        let mint = Pubkey::new_unique();
        put_account(svm, mint, *token_program, data);
        mint
    }

    /// Plants an initialized token account (165 bytes) with the given authority and balance.
    fn plant_token_account(
        svm: &mut LiteSVM,
        token_program: &Pubkey,
        mint: &Pubkey,
        authority: &Pubkey,
        amount: u64,
    ) -> Pubkey {
        let mut data = vec![0u8; 165];
        data[0..32].copy_from_slice(mint.as_ref());
        data[32..64].copy_from_slice(authority.as_ref());
        data[64..72].copy_from_slice(&amount.to_le_bytes());
        data[108] = 1; // state: Initialized
        let account = Pubkey::new_unique();
        put_account(svm, account, *token_program, data);
        account
    }

    fn vault_for(svm: &mut LiteSVM, owner: &Pubkey, token_program: Pubkey, amount: u64) -> Vault {
        vault_with_decimals(svm, owner, token_program, amount, 6)
    }

    fn vault_with_decimals(
        svm: &mut LiteSVM,
        owner: &Pubkey,
        token_program: Pubkey,
        amount: u64,
        decimals: u8,
    ) -> Vault {
        let mint = plant_mint(svm, &token_program, decimals);
        let authority = authority_of(owner);
        let vault = plant_token_account(svm, &token_program, &mint, &authority, amount);
        let destination = plant_token_account(svm, &token_program, &mint, owner, 0);
        Vault {
            mint,
            vault,
            destination,
            authority,
            token_program,
        }
    }

    fn withdraw_ix(owner: &Pubkey, signs: bool, v: &Vault, amount: u64) -> Instruction {
        Instruction::new_with_bytes(
            program(),
            &amount.to_le_bytes(),
            vec![
                AccountMeta::new_readonly(*owner, signs),
                AccountMeta::new(v.vault, false),
                AccountMeta::new_readonly(v.mint, false),
                AccountMeta::new(v.destination, false),
                AccountMeta::new_readonly(v.authority, false),
                AccountMeta::new_readonly(v.token_program, false),
            ],
        )
    }

    fn balance(svm: &LiteSVM, account: &Pubkey) -> u64 {
        token::get_spl_account::<token::spl_token::state::Account>(svm, account)
            .expect("a token account")
            .amount
    }

    fn setup() -> (LiteSVM, Keypair, Keypair, Vault) {
        let (mut svm, payer) = test_utils::setup!(program());
        let owner = funded_keypair(&mut svm, 1_000_000_000);
        let v = vault_for(&mut svm, &owner.pubkey(), TOKEN, 1_000_000);
        (svm, payer, owner, v)
    }

    #[test]
    fn owner_withdraws_part_of_the_vault() {
        let (mut svm, payer, owner, v) = setup();
        let ix = withdraw_ix(&owner.pubkey(), true, &v, 400_000);
        send(&mut svm, &payer, &[ix], &[&owner]).expect("withdraw");
        assert_eq!(balance(&svm, &v.vault), 600_000);
        assert_eq!(balance(&svm, &v.destination), 400_000);
    }

    #[test]
    fn the_whole_balance_can_leave_in_two_withdrawals() {
        let (mut svm, payer, owner, v) = setup();
        for amount in [999_999, 1] {
            let ix = withdraw_ix(&owner.pubkey(), true, &v, amount);
            send(&mut svm, &payer, &[ix], &[&owner]).expect("withdraw");
        }
        assert_eq!(balance(&svm, &v.vault), 0);
        assert_eq!(balance(&svm, &v.destination), 1_000_000);
    }

    #[test]
    fn works_with_a_token_2022_mint() {
        let (mut svm, payer) = test_utils::setup!(program());
        let owner = funded_keypair(&mut svm, 1_000_000_000);
        let v = vault_for(&mut svm, &owner.pubkey(), TOKEN_2022, 5_000);
        let ix = withdraw_ix(&owner.pubkey(), true, &v, 1_250);
        send(&mut svm, &payer, &[ix], &[&owner]).expect("withdraw from a Token-2022 vault");
        assert_eq!(balance(&svm, &v.vault), 3_750);
        assert_eq!(balance(&svm, &v.destination), 1_250);
    }

    #[test]
    fn rejects_a_withdraw_the_owner_did_not_sign() {
        let (mut svm, payer, owner, v) = setup();
        // The payer pays the fee but the owner's account is not marked as a signer.
        let ix = withdraw_ix(&owner.pubkey(), false, &v, 1);
        let result = send(&mut svm, &payer, &[ix], &[]);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::MissingRequiredSignature)
        );
        assert_eq!(balance(&svm, &v.vault), 1_000_000);
    }

    #[test]
    fn rejects_another_users_vault_with_that_users_authority() {
        let (mut svm, payer, _alice, v) = setup();
        let mallory = funded_keypair(&mut svm, 1_000_000_000);
        // Mallory signs, but the PDA she passes is Alice's, not the one derived from her key.
        let ix = withdraw_ix(&mallory.pubkey(), true, &v, 1);
        let result = send(&mut svm, &payer, &[ix], &[&mallory]);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::InvalidSeeds)
        );
        assert_eq!(balance(&svm, &v.vault), 1_000_000);
    }

    #[test]
    fn rejects_another_users_vault_with_her_own_authority() {
        let (mut svm, payer, _alice, mut v) = setup();
        let mallory = funded_keypair(&mut svm, 1_000_000_000);
        // Mallory's own PDA is correct for her key, but Alice's vault is not controlled by it.
        v.authority = authority_of(&mallory.pubkey());
        let ix = withdraw_ix(&mallory.pubkey(), true, &v, 1);
        let result = send(&mut svm, &payer, &[ix], &[&mallory]);
        assert_eq!(
            custom_error(&result),
            Some(VaultError::WrongVaultAuthority as u32)
        );
        assert_eq!(balance(&svm, &v.vault), 1_000_000);
    }

    #[test]
    fn rejects_a_destination_of_another_mint() {
        let (mut svm, payer, owner, mut v) = setup();
        let other_mint = plant_mint(&mut svm, &TOKEN, 6);
        v.destination = plant_token_account(&mut svm, &TOKEN, &other_mint, &owner.pubkey(), 0);
        let ix = withdraw_ix(&owner.pubkey(), true, &v, 1);
        let result = send(&mut svm, &payer, &[ix], &[&owner]);
        assert_eq!(custom_error(&result), Some(VaultError::MintMismatch as u32));
    }

    #[test]
    fn rejects_a_mint_that_is_not_the_mint_of_the_vault() {
        let (mut svm, payer, owner, mut v) = setup();
        v.mint = plant_mint(&mut svm, &TOKEN, 6);
        let ix = withdraw_ix(&owner.pubkey(), true, &v, 1);
        let result = send(&mut svm, &payer, &[ix], &[&owner]);
        assert_eq!(custom_error(&result), Some(VaultError::MintMismatch as u32));
    }

    #[test]
    fn overdraw_fails_in_the_program_before_the_cpi() {
        let (mut svm, payer, owner, v) = setup();
        let ix = withdraw_ix(&owner.pubkey(), true, &v, 1_000_001);
        let result = send(&mut svm, &payer, &[ix], &[&owner]);
        // The token program would say Custom(1); this program must answer first.
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::InsufficientFunds)
        );
        assert!(
            logs(&result)
                .iter()
                .all(|l| !l.contains("Program Tokenkeg")),
            "the token program must not be invoked: {:?}",
            logs(&result)
        );
    }

    #[test]
    fn rejects_a_program_that_is_not_a_token_program() {
        let (mut svm, payer, owner, mut v) = setup();
        v.token_program = Pubkey::new_unique();
        let ix = withdraw_ix(&owner.pubkey(), true, &v, 1);
        let result = send(&mut svm, &payer, &[ix], &[&owner]);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::IncorrectProgramId)
        );
        assert_eq!(balance(&svm, &v.vault), 1_000_000);
    }

    #[test]
    fn rejects_vault_and_destination_that_are_not_token_accounts() {
        for replace_vault in [true, false] {
            let (mut svm, payer, owner, mut v) = setup();
            // An account owned by the system program, with room for a token account's bytes.
            let fake = Pubkey::new_unique();
            put_account(&mut svm, fake, Pubkey::default(), vec![0; 165]);
            if replace_vault {
                v.vault = fake;
            } else {
                v.destination = fake;
            }
            let ix = withdraw_ix(&owner.pubkey(), true, &v, 1);
            let result = send(&mut svm, &payer, &[ix], &[&owner]);
            assert_eq!(
                instruction_error(&result),
                Some(InstructionError::IncorrectProgramId)
            );
        }
    }

    #[test]
    fn takes_the_decimals_from_the_mint() {
        let (mut svm, payer) = test_utils::setup!(program());
        let owner = funded_keypair(&mut svm, 1_000_000_000);
        let v = vault_with_decimals(&mut svm, &owner.pubkey(), TOKEN, 2_000_000_000, 9);
        let ix = withdraw_ix(&owner.pubkey(), true, &v, 1_500_000_000);
        send(&mut svm, &payer, &[ix], &[&owner]).expect("withdraw with 9 decimals");
        assert_eq!(balance(&svm, &v.vault), 500_000_000);
        assert_eq!(balance(&svm, &v.destination), 1_500_000_000);
    }

    #[test]
    fn ignores_accounts_after_the_sixth() {
        let (mut svm, payer, owner, v) = setup();
        let mut ix = withdraw_ix(&owner.pubkey(), true, &v, 10);
        ix.accounts
            .push(AccountMeta::new_readonly(Pubkey::new_unique(), false));
        ix.accounts.push(AccountMeta::new_readonly(v.vault, false));
        send(&mut svm, &payer, &[ix], &[&owner]).expect("extra accounts are not an error");
        assert_eq!(balance(&svm, &v.destination), 10);
    }

    #[test]
    fn rejects_malformed_instruction_data() {
        let (mut svm, payer, owner, v) = setup();
        for data in [vec![], vec![1; 7], vec![1; 9]] {
            let mut ix = withdraw_ix(&owner.pubkey(), true, &v, 1);
            ix.data = data;
            let result = send(&mut svm, &payer, &[ix], &[&owner]);
            assert_eq!(
                instruction_error(&result),
                Some(InstructionError::InvalidInstructionData)
            );
        }
        assert_eq!(balance(&svm, &v.vault), 1_000_000);
    }

    #[test]
    #[allow(deprecated)] // the runtime still reports `ProgramError::NotEnoughAccountKeys` under this name
    fn rejects_a_short_account_list() {
        let (mut svm, payer, owner, v) = setup();
        let mut ix = withdraw_ix(&owner.pubkey(), true, &v, 1);
        ix.accounts.pop();
        let result = send(&mut svm, &payer, &[ix], &[&owner]);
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

**Idea:** The vault is only as safe as the link between the signer and the PDA. Rules 3 and 4 tie the signature to the PDA derived from the same owner, rule 6 ties that PDA to the vault, and rules 7 and 8 stop a transfer between mints. The balance check in rule 9 gives a precise error and saves the CPI. Because the token program receives `decimals` from the mint account, a caller cannot lie about them. The PDA signs through `invoke_signed`: the runtime recomputes the address from the seeds and the calling program id and accepts the signature only if it matches an account marked as signer in the CPI.

The `pinocchio-token` types accept both token programs: `state::Account` and `state::Mint` read accounts owned by either, and `invoke_signed_with_program` rejects any other program id. The program id passed to the CPI is the `token_program` account's address, so a Token-2022 mint is processed by Token-2022. `invoke_signed` without a program argument would send every transfer to the classic program.

**Rust concepts:** slice patterns with `let ... else`, `ProgramError` and custom error codes through `From`, `Ref` guards and why they must be dropped before a CPI, `Seed` and `Signer`, type aliases that fix a generic parameter ([Rust reference: type aliases](https://doc.rust-lang.org/reference/items/type-aliases.html)).

```rust
use pinocchio::{
    cpi::{Seed, Signer},
    entrypoint,
    error::ProgramError,
    AccountView, Address, ProgramResult,
};
use pinocchio_token::{
    instructions::TransferChecked,
    state::{Account as TokenAccount, Mint},
};

solana_address::declare_id!("9kWLCviZd8GpY6tXXzUE5WDWQhPjkiXEPXafthdgRurK");

entrypoint!(process);

/// The first seed of every vault authority PDA; the second seed is the owner's address.
pub const VAULT_SEED: &[u8] = b"vault";

/// Errors of this program, returned as `ProgramError::Custom(code)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum VaultError {
    /// The vault is not controlled by the `authority` account.
    WrongVaultAuthority = 6000,
    /// A token account does not belong to the `mint` account.
    MintMismatch = 6001,
}

impl From<VaultError> for ProgramError {
    fn from(e: VaultError) -> Self {
        ProgramError::Custom(e as u32)
    }
}

/// The `withdraw` instruction (the program has no other).
fn process(program_id: &Address, accounts: &mut [AccountView], data: &[u8]) -> ProgramResult {
    let [owner, vault, mint, destination, authority, token_program, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    let amount = u64::from_le_bytes(
        data.try_into()
            .map_err(|_| ProgramError::InvalidInstructionData)?,
    );
    if !owner.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }
    let (expected, bump) =
        Address::find_program_address(&[VAULT_SEED, owner.address().as_ref()], program_id);
    if authority.address() != &expected {
        return Err(ProgramError::InvalidSeeds);
    }
    {
        let vault_state = TokenAccount::from_account_view(vault)?;
        if vault_state.owner() != authority.address() {
            return Err(VaultError::WrongVaultAuthority.into());
        }
        if vault_state.mint() != mint.address() {
            return Err(VaultError::MintMismatch.into());
        }
        let destination_state = TokenAccount::from_account_view(destination)?;
        if destination_state.mint() != mint.address() {
            return Err(VaultError::MintMismatch.into());
        }
        if vault_state.amount() < amount {
            return Err(ProgramError::InsufficientFunds);
        }
    }
    let decimals = Mint::from_account_view(mint)?.decimals();
    let bump = [bump];
    let seeds = [
        Seed::from(VAULT_SEED),
        Seed::from(owner.address().as_ref()),
        Seed::from(&bump),
    ];
    TransferChecked::new(vault, mint, destination, authority, amount, decimals)
        .invoke_signed_with_program(&[Signer::from(&seeds)], token_program.address())
}
```

Full tested solution: [`anchor/solutions/p1123_pinocchio_token_vault_transfer/src/lib.rs`](../anchor/solutions/p1123_pinocchio_token_vault_transfer/src/lib.rs)

</details>
