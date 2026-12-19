# Problem 1035: Review: Missing Account Checks

**Review task:** the starter compiles and runs, but it has bugs. Find them, fix them and explain each fix.

- **Difficulty:** Medium
- **Topics:** code review, Solana account validation, signer check, owner check, data matching, type cosplay, atomic failure
- **Source:** Original · [Sealevel Attacks](https://github.com/coral-xyz/sealevel-attacks), [`ProgramError`](https://docs.rs/solana-program/latest/solana_program/program_error/enum.ProgramError.html)

## Real-world context

**From interviews:** a write-up of a Solana Rust interview lists the owner check, a PDA vault and
the missing-signer bug among the topics that were asked
([Bobby Interview Notes: Solana Rust interview](https://interview-tpq.pages.dev/solana-rust-interview)).

A Solana program receives accounts chosen by the caller, so the first job of every handler is to
prove that each account is the one the instruction claims. Reading a short native handler and
saying which proof is missing is the most common form of the audit take-home.

## Problem

**Time box:** 40 minutes.

Below is a small native (non-Anchor) program, simulated in plain Rust: an `AccountInfo` has a
key, an owner, an `is_signer` flag, lamports and data, and `process` plays the role of the
program entrypoint. It manages payout vaults. The code works for honest callers but contains
**five missing checks** that let an attacker steal funds or lift the withdrawal cap. Find them,
fix them by editing the handlers in place and keep the tests unchanged.

State (both are 41 bytes, owned by the program, little-endian):

```text
Config: [tag = 1][admin: 32 bytes][max_withdraw: u64]   one account, written by the admin
Vault:  [tag = 2][authority: 32 bytes][balance: u64]    one per customer
```

`balance` is the ledger of lamports the authority may withdraw; the lamports themselves are in
the vault account's `lamports`, on top of a rent reserve that is never touched.

Instructions:

- `Withdraw { amount }` with accounts `[config, vault, authority, destination]`. The vault's
  authority takes `amount` lamports out of the vault into `destination`. One call may not pay
  more than the admin's `config.max_withdraw`, and never more than the vault's `balance`.
- `SetMaxWithdraw { new_max }` with accounts `[config, admin]`. The admin changes the cap.

The error enum documents what each error means. Every instruction must be **atomic**: when it
returns an error, no account may have changed. Caller-supplied accounts can be anything: any
key, any owner, any data, any signer flag (the runtime only guarantees that `is_signer` is true
for keys that really signed the transaction).

## Examples

```text
config.max_withdraw = 1_000, Alice's vault balance = 5_000, Alice signs
Withdraw { amount: 600 }    -> Ok: vault balance 4_400, destination +600
Withdraw { amount: 1_001 }  -> Err(AmountAboveCap)
Withdraw { amount: 6_000 }  -> Err(AmountAboveCap)   (the cap is checked first)

admin signs SetMaxWithdraw { new_max: 2_000 } -> Ok: config.max_withdraw = 2_000
```

## Constraints

- Check the cap before the balance, as in the examples. The other checks have no required order
  (each test breaks exactly one thing).
- Honest use must keep working: do not add checks that reject a correct call.

## Follow-ups

1. In Anchor, which type or constraint (`Signer<'info>`, `Account<'info, T>`, `has_one`) would
   have removed each of the five bugs without a line of handler code?
2. Which of these checks does the Solana runtime already do for you (for example who may debit
   the lamports of an account), and which can only the program do?

## Hints

1. Walk through the instructions one account at a time and ask: what proves this account is the
   right one? Candidates are the signature, the owner, a key stored in other state and the type
   tag in the data.
2. Compare `load_vault` with `load_config`: one of them checks more than the other.
3. `Vault` and `Config` have the same layout on purpose. A `Vault` account passed where a
   `Config` is expected is valid bytes for a `Config`.

## Starter code

Write your code in [`src/practice/p1035_review_missing_account_checks.rs`](../src/practice/p1035_review_missing_account_checks.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1035
```

```rust
/// A 32-byte public key.
pub type Pubkey = [u8; 32];

const TAG_CONFIG: u8 = 1;
const TAG_VAULT: u8 = 2;
/// Tag (1) + key (32) + amount (8).
const STATE_LEN: usize = 41;

/// The accounts a transaction passes to the program. Anyone can build any `AccountInfo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountInfo {
    pub key: Pubkey,
    pub owner: Pubkey,
    /// True only when the transaction carries a valid signature of `key`.
    pub is_signer: bool,
    pub lamports: u64,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgramError {
    /// Fewer accounts were passed than the instruction needs.
    NotEnoughAccountKeys,
    /// An account that must authorize the instruction did not sign it.
    MissingRequiredSignature,
    /// An account that holds program state is not owned by this program.
    IllegalOwner,
    /// The data of an account has the wrong length or is not the expected account type.
    InvalidAccountData,
    /// The signer is not the authority recorded in the state it wants to use.
    IncorrectAuthority,
    /// The amount is above the cap in the config.
    AmountAboveCap,
    /// The vault does not hold enough for the amount.
    InsufficientFunds,
    /// A lamport balance would overflow.
    ArithmeticOverflow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    Withdraw { amount: u64 },
    SetMaxWithdraw { new_max: u64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub admin: Pubkey,
    pub max_withdraw: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vault {
    pub authority: Pubkey,
    pub balance: u64,
}

fn read_key(data: &[u8], at: usize) -> Pubkey {
    let mut key = [0u8; 32];
    key.copy_from_slice(&data[at..at + 32]);
    key
}

fn read_u64(data: &[u8], at: usize) -> u64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&data[at..at + 8]);
    u64::from_le_bytes(bytes)
}

fn encode(tag: u8, key: &Pubkey, amount: u64) -> Vec<u8> {
    let mut data = Vec::with_capacity(STATE_LEN);
    data.push(tag);
    data.extend_from_slice(key);
    data.extend_from_slice(&amount.to_le_bytes());
    data
}

impl Config {
    pub fn to_bytes(&self) -> Vec<u8> {
        encode(TAG_CONFIG, &self.admin, self.max_withdraw)
    }

    fn unpack(data: &[u8]) -> Result<Config, ProgramError> {
        if data.len() != STATE_LEN {
            return Err(ProgramError::InvalidAccountData);
        }
        Ok(Config {
            admin: read_key(data, 1),
            max_withdraw: read_u64(data, 33),
        })
    }
}

impl Vault {
    pub fn to_bytes(&self) -> Vec<u8> {
        encode(TAG_VAULT, &self.authority, self.balance)
    }

    fn unpack(data: &[u8]) -> Result<Vault, ProgramError> {
        if data.len() != STATE_LEN || data[0] != TAG_VAULT {
            return Err(ProgramError::InvalidAccountData);
        }
        Ok(Vault {
            authority: read_key(data, 1),
            balance: read_u64(data, 33),
        })
    }
}

/// Entrypoint: runs one instruction against the accounts the caller passed.
pub fn process(
    program_id: &Pubkey,
    accounts: &mut [AccountInfo],
    instruction: &Instruction,
) -> Result<(), ProgramError> {
    match *instruction {
        Instruction::Withdraw { amount } => withdraw(program_id, accounts, amount),
        Instruction::SetMaxWithdraw { new_max } => set_max_withdraw(program_id, accounts, new_max),
    }
}

fn load_vault(program_id: &Pubkey, account: &AccountInfo) -> Result<Vault, ProgramError> {
    if account.owner != *program_id {
        return Err(ProgramError::IllegalOwner);
    }
    Vault::unpack(&account.data)
}

fn load_config(program_id: &Pubkey, account: &AccountInfo) -> Result<Config, ProgramError> {
    Config::unpack(&account.data)
}

fn withdraw(
    program_id: &Pubkey,
    accounts: &mut [AccountInfo],
    amount: u64,
) -> Result<(), ProgramError> {
    let [config, vault_account, authority, destination] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    let config = load_config(program_id, config)?;
    let mut vault = load_vault(program_id, vault_account)?;
    if amount > config.max_withdraw {
        return Err(ProgramError::AmountAboveCap);
    }
    let new_balance = vault
        .balance
        .checked_sub(amount)
        .ok_or(ProgramError::InsufficientFunds)?;
    let new_vault_lamports = vault_account
        .lamports
        .checked_sub(amount)
        .ok_or(ProgramError::InsufficientFunds)?;
    let new_destination_lamports = destination
        .lamports
        .checked_add(amount)
        .ok_or(ProgramError::ArithmeticOverflow)?;

    vault.balance = new_balance;
    vault_account.data = vault.to_bytes();
    vault_account.lamports = new_vault_lamports;
    destination.lamports = new_destination_lamports;
    Ok(())
}

fn set_max_withdraw(
    program_id: &Pubkey,
    accounts: &mut [AccountInfo],
    new_max: u64,
) -> Result<(), ProgramError> {
    let [config_account, admin] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    let mut config = load_config(program_id, config_account)?;
    if config.admin != admin.key {
        return Err(ProgramError::IncorrectAuthority);
    }
    config.max_withdraw = new_max;
    config_account.data = config.to_bytes();
    Ok(())
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const PROGRAM: Pubkey = [9; 32];
    const OTHER_PROGRAM: Pubkey = [8; 32];
    const SYSTEM: Pubkey = [0; 32];
    const ADMIN: Pubkey = [1; 32];
    const ALICE: Pubkey = [2; 32];
    const MALLORY: Pubkey = [3; 32];
    const RENT: u64 = 1_000_000;

    fn config(max_withdraw: u64) -> AccountInfo {
        AccountInfo {
            key: [100; 32],
            owner: PROGRAM,
            is_signer: false,
            lamports: RENT,
            data: Config {
                admin: ADMIN,
                max_withdraw,
            }
            .to_bytes(),
        }
    }

    /// A vault account of `authority` whose ledger and lamports match `balance`.
    fn vault(key: u8, authority: Pubkey, balance: u64) -> AccountInfo {
        AccountInfo {
            key: [key; 32],
            owner: PROGRAM,
            is_signer: false,
            lamports: RENT + balance,
            data: Vault { authority, balance }.to_bytes(),
        }
    }

    fn wallet(key: Pubkey, is_signer: bool) -> AccountInfo {
        AccountInfo {
            key,
            owner: SYSTEM,
            is_signer,
            lamports: 50,
            data: vec![],
        }
    }

    fn ledger(account: &AccountInfo) -> u64 {
        Vault::unpack(&account.data).expect("a vault").balance
    }

    fn withdraw_ix(amount: u64) -> Instruction {
        Instruction::Withdraw { amount }
    }

    #[test]
    fn withdraw_needs_the_authoritys_signature() {
        let mut accounts = vec![
            config(1_000),
            vault(20, ALICE, 5_000),
            wallet(ALICE, true),
            wallet([40; 32], false),
        ];
        process(&PROGRAM, &mut accounts, &withdraw_ix(600)).expect("Alice withdraws");
        assert_eq!(ledger(&accounts[1]), 4_400);
        assert_eq!(accounts[1].lamports, RENT + 4_400);
        assert_eq!(accounts[3].lamports, 650);

        // Mallory names Alice as the authority, but Alice did not sign.
        let mut accounts = vec![
            config(1_000),
            vault(20, ALICE, 5_000),
            wallet(ALICE, false),
            wallet(MALLORY, false),
        ];
        let before = accounts.clone();
        let result = process(&PROGRAM, &mut accounts, &withdraw_ix(600));
        assert_eq!(result, Err(ProgramError::MissingRequiredSignature));
        assert_eq!(accounts, before);
    }

    #[test]
    fn withdraw_only_works_on_the_signers_own_vault() {
        // Mallory signs with her own key, but the vault belongs to Alice.
        let mut accounts = vec![
            config(1_000),
            vault(20, ALICE, 5_000),
            wallet(MALLORY, true),
            wallet(MALLORY, false),
        ];
        let before = accounts.clone();
        let result = process(&PROGRAM, &mut accounts, &withdraw_ix(600));
        assert_eq!(result, Err(ProgramError::IncorrectAuthority));
        assert_eq!(accounts, before);

        // The same Mallory can use her own vault.
        let mut accounts = vec![
            config(1_000),
            vault(30, MALLORY, 5_000),
            wallet(MALLORY, true),
            wallet([41; 32], false),
        ];
        process(&PROGRAM, &mut accounts, &withdraw_ix(600)).expect("Mallory's own vault");
        assert_eq!(ledger(&accounts[1]), 4_400);
    }

    #[test]
    fn a_config_owned_by_another_program_is_not_trusted() {
        let mallory_vault = || vault(30, MALLORY, 5_000);
        // With the real config the cap holds.
        let mut accounts = vec![
            config(1_000),
            mallory_vault(),
            wallet(MALLORY, true),
            wallet([41; 32], false),
        ];
        assert_eq!(
            process(&PROGRAM, &mut accounts, &withdraw_ix(3_000)),
            Err(ProgramError::AmountAboveCap)
        );
        // Mallory creates an account under her own program that looks like a config with no cap.
        let fake = AccountInfo {
            key: [101; 32],
            owner: OTHER_PROGRAM,
            is_signer: false,
            lamports: RENT,
            data: Config {
                admin: MALLORY,
                max_withdraw: u64::MAX,
            }
            .to_bytes(),
        };
        let mut accounts = vec![
            fake,
            mallory_vault(),
            wallet(MALLORY, true),
            wallet([41; 32], false),
        ];
        let before = accounts.clone();
        let result = process(&PROGRAM, &mut accounts, &withdraw_ix(3_000));
        assert_eq!(result, Err(ProgramError::IllegalOwner));
        assert_eq!(accounts, before);
    }

    #[test]
    fn a_vault_cannot_pose_as_the_config() {
        // Mallory's second vault has the same layout as a Config: her key first, then 9_000.
        let decoy = vault(31, MALLORY, 9_000);
        let mut accounts = vec![
            decoy,
            vault(30, MALLORY, 5_000),
            wallet(MALLORY, true),
            wallet([41; 32], false),
        ];
        let before = accounts.clone();
        let result = process(&PROGRAM, &mut accounts, &withdraw_ix(3_000));
        assert_eq!(result, Err(ProgramError::InvalidAccountData));
        assert_eq!(accounts, before);

        // A config of the wrong length is rejected too.
        let mut short = config(1_000);
        short.data.pop();
        let mut accounts = vec![
            short,
            vault(30, MALLORY, 5_000),
            wallet(MALLORY, true),
            wallet([41; 32], false),
        ];
        assert_eq!(
            process(&PROGRAM, &mut accounts, &withdraw_ix(100)),
            Err(ProgramError::InvalidAccountData)
        );
    }

    #[test]
    fn only_the_signing_admin_changes_the_cap() {
        let set = Instruction::SetMaxWithdraw { new_max: 2_000 };
        let mut accounts = vec![config(1_000), wallet(ADMIN, true)];
        process(&PROGRAM, &mut accounts, &set).expect("the admin signs");
        assert_eq!(
            Config::unpack(&accounts[0].data).unwrap().max_withdraw,
            2_000
        );

        // The admin's key is public: naming it without the signature must not be enough.
        let mut accounts = vec![config(1_000), wallet(ADMIN, false)];
        let before = accounts.clone();
        let result = process(&PROGRAM, &mut accounts, &set);
        assert_eq!(result, Err(ProgramError::MissingRequiredSignature));
        assert_eq!(accounts, before);

        // A different signer is not the admin.
        let mut accounts = vec![config(1_000), wallet(MALLORY, true)];
        let before = accounts.clone();
        let result = process(&PROGRAM, &mut accounts, &set);
        assert_eq!(result, Err(ProgramError::IncorrectAuthority));
        assert_eq!(accounts, before);
    }

    #[test]
    fn errors_are_ordered_and_leave_the_accounts_untouched() {
        let mut accounts = vec![
            config(1_000),
            vault(20, ALICE, 500),
            wallet(ALICE, true),
            wallet([40; 32], false),
        ];
        assert_eq!(
            process(&PROGRAM, &mut accounts, &withdraw_ix(2_000)),
            Err(ProgramError::AmountAboveCap)
        );
        assert_eq!(
            process(&PROGRAM, &mut accounts, &withdraw_ix(600)),
            Err(ProgramError::InsufficientFunds)
        );
        assert_eq!(
            process(&PROGRAM, &mut accounts[..3], &withdraw_ix(100)),
            Err(ProgramError::NotEnoughAccountKeys)
        );
        // The vault is unchanged after the three failures, and a withdrawal that fits works.
        assert_eq!(ledger(&accounts[1]), 500);
        let mut unsigned = accounts.clone();
        unsigned[2].is_signer = false;
        assert_eq!(
            process(&PROGRAM, &mut unsigned, &withdraw_ix(100)),
            Err(ProgramError::MissingRequiredSignature)
        );
        process(&PROGRAM, &mut accounts, &withdraw_ix(100)).expect("fits");
        assert_eq!(ledger(&accounts[1]), 400);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each bug is a missing proof about an account.

1. **Missing owner check on the config.** `load_config` did not compare `config.owner` with the
   program id, so an attacker could pass a `Config`-shaped account that they created under
   their own program, with `max_withdraw = u64::MAX`. Anyone can write any bytes into an account
   they own, so the program must only trust data of accounts it owns. Fix: `owner != program_id`
   gives `IllegalOwner`.
2. **Type cosplay of the config.** `Config::unpack` ignored the tag, so a real, program-owned
   `Vault` passed as the config was read as a `Config` (its `authority` as `admin` and its
   `balance` as `max_withdraw`). The owner check passes here because the vault is genuine.
   Fix: compare the tag with `TAG_CONFIG`. (Anchor does this with the 8-byte discriminator.)
3. **Missing signer check on `Withdraw`.** The handler compared nothing about `is_signer`: a
   transaction could name Alice as the authority without her signature. A key is only a claim; a
   signature is the proof. Fix: `MissingRequiredSignature`.
4. **Missing data matching on `Withdraw`.** Even with a signature, any signer could withdraw
   from any vault, because the signer was never compared with `vault.authority`. Fix:
   `IncorrectAuthority`.
5. **Missing signer check on `SetMaxWithdraw`.** The handler compared the admin's key with
   `config.admin` but never required the signature, and the admin's key is public. Fix:
   `MissingRequiredSignature`.

The reference solution validates every account before the first write, which also gives the
atomicity the tests check.

**Rust concepts:**
- Slice patterns on `&mut [AccountInfo]` (`let [config, vault, ..] = accounts else { ... }`) give
  disjoint `&mut` bindings and a clean way to reject a wrong account count.
- `checked_sub` / `checked_add` with `ok_or` turn arithmetic failures into program errors.
- Compute every new value first and assign only at the end, so that an early `?` leaves no
  partial update.

```rust
/// A 32-byte public key.
pub type Pubkey = [u8; 32];

const TAG_CONFIG: u8 = 1;
const TAG_VAULT: u8 = 2;
/// Tag (1) + key (32) + amount (8).
const STATE_LEN: usize = 41;

/// The accounts a transaction passes to the program. Anyone can build any `AccountInfo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountInfo {
    pub key: Pubkey,
    pub owner: Pubkey,
    /// True only when the transaction carries a valid signature of `key`.
    pub is_signer: bool,
    pub lamports: u64,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgramError {
    /// Fewer accounts were passed than the instruction needs.
    NotEnoughAccountKeys,
    /// An account that must authorize the instruction did not sign it.
    MissingRequiredSignature,
    /// An account that holds program state is not owned by this program.
    IllegalOwner,
    /// The data of an account has the wrong length or is not the expected account type.
    InvalidAccountData,
    /// The signer is not the authority recorded in the state it wants to use.
    IncorrectAuthority,
    /// The amount is above the cap in the config.
    AmountAboveCap,
    /// The vault does not hold enough for the amount.
    InsufficientFunds,
    /// A lamport balance would overflow.
    ArithmeticOverflow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    Withdraw { amount: u64 },
    SetMaxWithdraw { new_max: u64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub admin: Pubkey,
    pub max_withdraw: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vault {
    pub authority: Pubkey,
    pub balance: u64,
}

fn read_key(data: &[u8], at: usize) -> Pubkey {
    let mut key = [0u8; 32];
    key.copy_from_slice(&data[at..at + 32]);
    key
}

fn read_u64(data: &[u8], at: usize) -> u64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&data[at..at + 8]);
    u64::from_le_bytes(bytes)
}

fn encode(tag: u8, key: &Pubkey, amount: u64) -> Vec<u8> {
    let mut data = Vec::with_capacity(STATE_LEN);
    data.push(tag);
    data.extend_from_slice(key);
    data.extend_from_slice(&amount.to_le_bytes());
    data
}

impl Config {
    pub fn to_bytes(&self) -> Vec<u8> {
        encode(TAG_CONFIG, &self.admin, self.max_withdraw)
    }

    fn unpack(data: &[u8]) -> Result<Config, ProgramError> {
        if data.len() != STATE_LEN {
            return Err(ProgramError::InvalidAccountData);
        }
        if data[0] != TAG_CONFIG {
            return Err(ProgramError::InvalidAccountData);
        }
        Ok(Config {
            admin: read_key(data, 1),
            max_withdraw: read_u64(data, 33),
        })
    }
}

impl Vault {
    pub fn to_bytes(&self) -> Vec<u8> {
        encode(TAG_VAULT, &self.authority, self.balance)
    }

    fn unpack(data: &[u8]) -> Result<Vault, ProgramError> {
        if data.len() != STATE_LEN || data[0] != TAG_VAULT {
            return Err(ProgramError::InvalidAccountData);
        }
        Ok(Vault {
            authority: read_key(data, 1),
            balance: read_u64(data, 33),
        })
    }
}

/// Entrypoint: runs one instruction against the accounts the caller passed.
pub fn process(
    program_id: &Pubkey,
    accounts: &mut [AccountInfo],
    instruction: &Instruction,
) -> Result<(), ProgramError> {
    match *instruction {
        Instruction::Withdraw { amount } => withdraw(program_id, accounts, amount),
        Instruction::SetMaxWithdraw { new_max } => set_max_withdraw(program_id, accounts, new_max),
    }
}

fn load_vault(program_id: &Pubkey, account: &AccountInfo) -> Result<Vault, ProgramError> {
    if account.owner != *program_id {
        return Err(ProgramError::IllegalOwner);
    }
    Vault::unpack(&account.data)
}

fn load_config(program_id: &Pubkey, account: &AccountInfo) -> Result<Config, ProgramError> {
    if account.owner != *program_id {
        return Err(ProgramError::IllegalOwner);
    }
    Config::unpack(&account.data)
}

fn withdraw(
    program_id: &Pubkey,
    accounts: &mut [AccountInfo],
    amount: u64,
) -> Result<(), ProgramError> {
    let [config, vault_account, authority, destination] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    let config = load_config(program_id, config)?;
    let mut vault = load_vault(program_id, vault_account)?;
    if !authority.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }
    if vault.authority != authority.key {
        return Err(ProgramError::IncorrectAuthority);
    }
    if amount > config.max_withdraw {
        return Err(ProgramError::AmountAboveCap);
    }
    let new_balance = vault
        .balance
        .checked_sub(amount)
        .ok_or(ProgramError::InsufficientFunds)?;
    let new_vault_lamports = vault_account
        .lamports
        .checked_sub(amount)
        .ok_or(ProgramError::InsufficientFunds)?;
    let new_destination_lamports = destination
        .lamports
        .checked_add(amount)
        .ok_or(ProgramError::ArithmeticOverflow)?;

    vault.balance = new_balance;
    vault_account.data = vault.to_bytes();
    vault_account.lamports = new_vault_lamports;
    destination.lamports = new_destination_lamports;
    Ok(())
}

fn set_max_withdraw(
    program_id: &Pubkey,
    accounts: &mut [AccountInfo],
    new_max: u64,
) -> Result<(), ProgramError> {
    let [config_account, admin] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    let mut config = load_config(program_id, config_account)?;
    if !admin.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }
    if config.admin != admin.key {
        return Err(ProgramError::IncorrectAuthority);
    }
    config.max_withdraw = new_max;
    config_account.data = config.to_bytes();
    Ok(())
}
```

Full tested solution: [`src/solutions/p1035_review_missing_account_checks.rs`](../src/solutions/p1035_review_missing_account_checks.rs)

</details>
