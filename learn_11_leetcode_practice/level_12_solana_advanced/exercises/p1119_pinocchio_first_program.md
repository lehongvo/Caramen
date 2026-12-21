# Problem 1119: Your First Pinocchio Program: Set the Protocol Fee

- **Difficulty:** Medium
- **Topics:** Pinocchio, `AccountView`, hand-written signer/owner/writable checks, `ProgramError`, raw account bytes, LiteSVM
- **Source:** Original · [Pinocchio 0.12 crate docs](https://docs.rs/pinocchio/0.12.0/pinocchio/),
  [`AccountView`](https://docs.rs/pinocchio/0.12.0/pinocchio/struct.AccountView.html) and
  [`ProgramError`](https://docs.rs/solana-program-error/3.0.1/solana_program_error/enum.ProgramError.html)

## Real-world context

**From job descriptions:** Ellipsis Labs asks for "Experience building, deploying, and maintaining SVM smart contracts in production, with and without Anchor" ([Ellipsis Labs: Senior Smart Contract Engineer (SVM)](https://jobs.ashbyhq.com/ellipsislabs/35aad59f-fa9d-4624-9efd-71c6a4f3fd15)).

In a program without Anchor nobody runs `Signer<'info>`, `Account<'info, T>` or `has_one` for you:
the handler receives raw account views and every check that Anchor generates must be written by
hand, in a sensible order, with an error that tells the caller which check failed. Auditors read
exactly these first lines of a native program.

## Problem

A protocol keeps its trading fee in a single **config account** owned by the program. Only the
stored admin may change the fee. You write the whole instruction handler
`process_instruction(program_id, accounts, data)` of this program; the entrypoint is given.

**Config account layout (34 bytes, no discriminator):**

```text
offset  size  field
0       32    admin    (the admin's address)
32      2     fee_bps  (u16, little-endian; 100 bps = 1%)
```

**Instruction:** `set_fee`.

- Accounts: `[0]` the admin (must sign), `[1]` the config account (writable). Further accounts
  after these two are allowed and ignored.
- Instruction data: exactly 2 bytes, the new `fee_bps` as a little-endian `u16`.

**Checks.** Run them in exactly this order and return the first failing one, so that a caller can
read the error and know what to fix. On success, overwrite the two `fee_bps` bytes and nothing
else.

```text
 1. fewer than 2 accounts                 -> ProgramError::NotEnoughAccountKeys
 2. accounts[0] did not sign              -> ProgramError::MissingRequiredSignature
 3. accounts[1] is not writable           -> ProgramError::Immutable
 4. accounts[1] not owned by this program -> ProgramError::InvalidAccountOwner
 5. accounts[1] data length != 34         -> ProgramError::InvalidAccountData
 6. instruction data length != 2          -> ProgramError::InvalidInstructionData
 7. stored admin != accounts[0] address   -> ProgramError::IncorrectAuthority
 8. new fee_bps > 10_000                  -> ProgramError::InvalidArgument
```

The tests run the compiled program in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html): build it first with
`cargo build-sbf --manifest-path solutions/p1119_pinocchio_first_program/Cargo.toml`, then run
`cargo test -p p1119_pinocchio_first_program` inside `anchor/`.

**Your first Pinocchio program?** A short tour of the starter. `entrypoint!(process_instruction)`
exports the function the runtime calls. Unlike Anchor, Pinocchio does not deserialize anything
for you: `accounts` is a `&mut [AccountView]`, one view per account of the instruction, and
`data` is the raw instruction data. An `AccountView` answers `is_signer()`, `is_writable()`,
`owned_by(&Address)`, `address()`, `data_len()` and `try_borrow_mut()` (the account's bytes, with
a runtime borrow check). `ProgramError` is the error type of every handler. The `?` operator
works on `Result<_, ProgramError>`, and Anchor's checks map like this: `Signer<'info>` is
`is_signer()`, `#[account(mut)]` is `is_writable()`, the owner check of `Account<'info, T>` is
`owned_by(program_id)`, and `has_one = admin` is comparing the stored key with the signer.

## Examples

```text
config = [admin = A][fee_bps = 30], owned by this program, writable
accounts = [A (signer), config]   data = 250u16 LE = [0xfa, 0x00]
  -> Ok; config bytes 32..34 become [0xfa, 0x00]

accounts = [A (signer), config]   data = 10_001u16 LE
  -> Err(InvalidArgument); config unchanged

accounts = [A (not signing), config]
  -> Err(MissingRequiredSignature)

attacker M creates an account with the same bytes ([admin = M][fee_bps = 9_999]) but owned by
another program, and signs as M:
  accounts = [M (signer), look-alike]
  -> Err(InvalidAccountOwner); the look-alike is never read

accounts = [B (signer), config]   where B is not the stored admin A
  -> Err(IncorrectAuthority)

accounts = [B (not signing), config (read-only)]  (two checks fail)
  -> Err(MissingRequiredSignature): check 2 comes before check 3
```

## Constraints

- Return the errors above exactly and in that order; do not invent other error values.
- Do not read the config's bytes before the owner check (4) and the length check (5) have passed:
  an account the program does not own is data chosen by someone else.
- A failed call must not change any account.
- Do not change the entrypoint, the constants or the tests.

## Hints

1. A slice pattern parses the account list in one line:
   `let [admin, config, ..] = accounts else { return Err(...) };`.
2. `u16::from_le_bytes` wants a `[u8; 2]`: `<[u8; 2]>::try_from(data)` fails exactly when the slice
   length is not 2.
3. Compare the stored admin with `admin.address().as_array()`. Take the mutable borrow with
   `config.try_borrow_mut()?` after the checks that need no data (3, 4, 5 and 6).

## Starter code

Write your code in [`anchor/practice/p1119_pinocchio_first_program/src/lib.rs`](../anchor/practice/p1119_pinocchio_first_program/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1119_pinocchio_first_program/Cargo.toml
cargo test -p p1119_pinocchio_first_program_practice
```

```rust
use pinocchio::{entrypoint, error::ProgramError, AccountView, Address, ProgramResult};

solana_address::declare_id!("9s4aHT2uZFio5Xy3Q2K3jhkf3Y9XmVqMyqQsLDw9jehj");

entrypoint!(process_instruction);

/// Byte length of the config account.
pub const CONFIG_LEN: usize = 34;
/// Offset of the admin address inside the config account.
pub const ADMIN_OFFSET: usize = 0;
/// Offset of the little-endian `u16` fee inside the config account.
pub const FEE_OFFSET: usize = 32;
/// The largest allowed fee: 10_000 basis points is 100%.
pub const MAX_FEE_BPS: u16 = 10_000;

/// The `set_fee` instruction. See the problem statement for the account list and the order of the checks.
pub fn process_instruction(
    program_id: &Address,
    accounts: &mut [AccountView],
    data: &[u8],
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

    /// The System program id, the owner of every plain wallet account.
    const SYSTEM_PROGRAM: Pubkey = Pubkey::new_from_array([0; 32]);

    fn program() -> Pubkey {
        Pubkey::new_from_array(ID.to_bytes())
    }

    /// The bytes of a config account: `admin` followed by `fee_bps` (little-endian).
    fn config_bytes(admin: &Pubkey, fee_bps: u16) -> Vec<u8> {
        let mut bytes = admin.to_bytes().to_vec();
        bytes.extend_from_slice(&fee_bps.to_le_bytes());
        bytes
    }

    /// Plants an account owned by `owner` and returns its address.
    fn plant(svm: &mut LiteSVM, owner: Pubkey, bytes: Vec<u8>) -> Pubkey {
        let address = Pubkey::new_unique();
        put_account(svm, address, owner, bytes);
        address
    }

    /// One `set_fee` call; every flag can be turned off to build an attack.
    struct Call {
        admin: Pubkey,
        admin_signs: bool,
        config: Pubkey,
        config_writable: bool,
        data: Vec<u8>,
    }

    impl Call {
        fn new(admin: &Keypair, config: Pubkey, fee_bps: u16) -> Self {
            Call {
                admin: admin.pubkey(),
                admin_signs: true,
                config,
                config_writable: true,
                data: fee_bps.to_le_bytes().to_vec(),
            }
        }

        fn instruction(&self) -> Instruction {
            let config = if self.config_writable {
                AccountMeta::new(self.config, false)
            } else {
                AccountMeta::new_readonly(self.config, false)
            };
            Instruction::new_with_bytes(
                program(),
                &self.data,
                vec![
                    AccountMeta::new_readonly(self.admin, self.admin_signs),
                    config,
                ],
            )
        }

        /// Sends the call; `signer` is the keypair that signs for `admin` (when it signs at all).
        fn send(&self, svm: &mut LiteSVM, payer: &Keypair, signer: &Keypair) -> TransactionResult {
            let signers: &[&Keypair] = if self.admin_signs { &[signer] } else { &[] };
            send(svm, payer, &[self.instruction()], signers)
        }
    }

    fn bytes_of(svm: &LiteSVM, address: Pubkey) -> Vec<u8> {
        svm.get_account(&address).expect("account exists").data
    }

    /// A funded admin keypair and a program-owned config holding `fee_bps`.
    fn setup(svm: &mut LiteSVM, fee_bps: u16) -> (Keypair, Pubkey) {
        let admin = funded_keypair(svm, 1_000_000_000);
        let config = plant(svm, program(), config_bytes(&admin.pubkey(), fee_bps));
        (admin, config)
    }

    #[test]
    fn admin_sets_the_fee_and_nothing_else_changes() {
        let (mut svm, payer) = test_utils::setup!(program());
        let (admin, config) = setup(&mut svm, 30);
        Call::new(&admin, config, 250)
            .send(&mut svm, &payer, &admin)
            .expect("the admin may set the fee");
        assert_eq!(
            bytes_of(&svm, config),
            config_bytes(&admin.pubkey(), 250),
            "only bytes 32..34 change"
        );
        assert_eq!(bytes_of(&svm, config)[32..], [0xfa, 0x00]);
    }

    #[test]
    fn fee_bounds_zero_and_one_hundred_percent_are_accepted() {
        let (mut svm, payer) = test_utils::setup!(program());
        let (admin, config) = setup(&mut svm, 30);
        Call::new(&admin, config, 10_000)
            .send(&mut svm, &payer, &admin)
            .expect("10_000 bps is allowed");
        assert_eq!(bytes_of(&svm, config)[32..], 10_000u16.to_le_bytes());
        Call::new(&admin, config, 0)
            .send(&mut svm, &payer, &admin)
            .expect("0 bps is allowed");
        assert_eq!(bytes_of(&svm, config)[32..], [0, 0]);
    }

    #[test]
    fn extra_trailing_accounts_are_ignored() {
        let (mut svm, payer) = test_utils::setup!(program());
        let (admin, config) = setup(&mut svm, 30);
        let mut ix = Call::new(&admin, config, 77).instruction();
        ix.accounts
            .push(AccountMeta::new_readonly(Pubkey::new_unique(), false));
        send(&mut svm, &payer, &[ix], &[&admin]).expect("extra accounts are allowed");
        assert_eq!(bytes_of(&svm, config)[32..], 77u16.to_le_bytes());
    }

    #[test]
    // The runtime still reports `ProgramError::NotEnoughAccountKeys` as this (deprecated) variant.
    #[allow(deprecated)]
    fn rejects_fewer_than_two_accounts() {
        let (mut svm, payer) = test_utils::setup!(program());
        let (admin, config) = setup(&mut svm, 30);
        let mut ix = Call::new(&admin, config, 100).instruction();
        ix.accounts.truncate(1);
        let result = send(&mut svm, &payer, &[ix.clone()], &[&admin]);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::NotEnoughAccountKeys)
        );
        ix.accounts.clear();
        let result = send(&mut svm, &payer, &[ix], &[]);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::NotEnoughAccountKeys)
        );
    }

    #[test]
    fn rejects_an_admin_that_did_not_sign() {
        let (mut svm, payer) = test_utils::setup!(program());
        let (admin, config) = setup(&mut svm, 30);
        let mut call = Call::new(&admin, config, 100);
        call.admin_signs = false;
        let result = call.send(&mut svm, &payer, &admin);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::MissingRequiredSignature)
        );
        assert_eq!(bytes_of(&svm, config), config_bytes(&admin.pubkey(), 30));
    }

    #[test]
    fn rejects_a_read_only_config() {
        let (mut svm, payer) = test_utils::setup!(program());
        let (admin, config) = setup(&mut svm, 30);
        let mut call = Call::new(&admin, config, 100);
        call.config_writable = false;
        let result = call.send(&mut svm, &payer, &admin);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::Immutable)
        );
    }

    #[test]
    fn rejects_a_look_alike_config_owned_by_another_program() {
        let (mut svm, payer) = test_utils::setup!(program());
        let attacker = funded_keypair(&mut svm, 1_000_000_000);
        // Same layout, the attacker as stored admin, a huge fee already in place.
        let bytes = config_bytes(&attacker.pubkey(), 9_999);
        for owner in [Pubkey::new_unique(), SYSTEM_PROGRAM] {
            let fake = plant(&mut svm, owner, bytes.clone());
            let result = Call::new(&attacker, fake, 0).send(&mut svm, &payer, &attacker);
            assert_eq!(
                instruction_error(&result),
                Some(InstructionError::InvalidAccountOwner),
                "owner {owner}"
            );
            assert_eq!(bytes_of(&svm, fake), bytes, "the look-alike is untouched");
        }
    }

    #[test]
    fn rejects_a_config_of_the_wrong_length() {
        let (mut svm, payer) = test_utils::setup!(program());
        let admin = funded_keypair(&mut svm, 1_000_000_000);
        for len in [0usize, 33, 35, 64] {
            let mut bytes = config_bytes(&admin.pubkey(), 30);
            bytes.resize(len, 0);
            let config = plant(&mut svm, program(), bytes);
            let result = Call::new(&admin, config, 100).send(&mut svm, &payer, &admin);
            assert_eq!(
                instruction_error(&result),
                Some(InstructionError::InvalidAccountData),
                "length {len}"
            );
        }
    }

    #[test]
    fn rejects_instruction_data_that_is_not_two_bytes() {
        let (mut svm, payer) = test_utils::setup!(program());
        let (admin, config) = setup(&mut svm, 30);
        for data in [vec![], vec![1], vec![1, 0, 0], vec![0; 8]] {
            let mut call = Call::new(&admin, config, 0);
            call.data = data.clone();
            let result = call.send(&mut svm, &payer, &admin);
            assert_eq!(
                instruction_error(&result),
                Some(InstructionError::InvalidInstructionData),
                "data {data:?}"
            );
        }
        assert_eq!(bytes_of(&svm, config), config_bytes(&admin.pubkey(), 30));
    }

    #[test]
    fn rejects_a_signer_that_is_not_the_stored_admin() {
        let (mut svm, payer) = test_utils::setup!(program());
        let (admin, config) = setup(&mut svm, 30);
        let stranger = funded_keypair(&mut svm, 1_000_000_000);
        let result = Call::new(&stranger, config, 0).send(&mut svm, &payer, &stranger);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::IncorrectAuthority)
        );
        assert_eq!(bytes_of(&svm, config), config_bytes(&admin.pubkey(), 30));
    }

    #[test]
    fn rejects_a_fee_above_one_hundred_percent() {
        let (mut svm, payer) = test_utils::setup!(program());
        let (admin, config) = setup(&mut svm, 30);
        for fee in [10_001u16, u16::MAX] {
            let result = Call::new(&admin, config, fee).send(&mut svm, &payer, &admin);
            assert_eq!(
                instruction_error(&result),
                Some(InstructionError::InvalidArgument),
                "fee {fee}"
            );
        }
        assert_eq!(bytes_of(&svm, config), config_bytes(&admin.pubkey(), 30));
    }

    #[test]
    fn the_first_failing_check_decides_the_error() {
        let (mut svm, payer) = test_utils::setup!(program());
        let stranger = funded_keypair(&mut svm, 1_000_000_000);
        let fake = plant(&mut svm, Pubkey::new_unique(), vec![0; 10]);

        // 2 comes before 3 to 8: unsigned, read-only, foreign owner, bad data.
        let mut call = Call::new(&stranger, fake, 0);
        call.admin_signs = false;
        call.config_writable = false;
        call.data = vec![9];
        let result = call.send(&mut svm, &payer, &stranger);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::MissingRequiredSignature)
        );

        // 3 comes before 4 to 8.
        call.admin_signs = true;
        let result = call.send(&mut svm, &payer, &stranger);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::Immutable)
        );

        // 4 comes before 5 to 8.
        call.config_writable = true;
        let result = call.send(&mut svm, &payer, &stranger);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::InvalidAccountOwner)
        );

        // 5 comes before 6 to 8: a program-owned config of the wrong length.
        call.config = plant(&mut svm, program(), vec![0; 10]);
        let result = call.send(&mut svm, &payer, &stranger);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::InvalidAccountData)
        );

        // 6 comes before 7 and 8: a well-formed config, a stranger and one byte of data.
        let (_admin, config) = setup(&mut svm, 30);
        call.config = config;
        let result = call.send(&mut svm, &payer, &stranger);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::InvalidInstructionData)
        );

        // 7 comes before 8: a stranger asking for a fee above the cap.
        call.data = 20_000u16.to_le_bytes().to_vec();
        let result = call.send(&mut svm, &payer, &stranger);
        assert_eq!(
            instruction_error(&result),
            Some(InstructionError::IncorrectAuthority)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each line is one fact the program must establish before it trusts the input: enough
accounts, a signature from the key that will be compared with the stored admin, a writable
account (a write to a read-only one fails later with the runtime's `ReadonlyDataModified`), an
owner check (only the owning program can write the account, so only then are its bytes trusted),
the exact data length (so the offsets are valid) and finally the authority comparison, which is
the `has_one` of Anchor. Checking the signature but not comparing the key, or comparing the key
without the owner check, are the classic holes: anyone can create an account that carries the
admin's address in the right place if the program does not check who owns it.

**Rust concepts:**
- [slice patterns](https://doc.rust-lang.org/reference/patterns.html#slice-patterns) with
  `let ... else`;
- [`TryFrom<&[u8]>` for arrays](https://doc.rust-lang.org/std/primitive.array.html#impl-TryFrom%3C%26%5BT%5D%3E-for-%5BT;+N%5D)
  and [`u16::from_le_bytes`](https://doc.rust-lang.org/std/primitive.u16.html#method.from_le_bytes);
- `Result<(), ProgramError>` and the `?` operator;
- a runtime borrow guard (`try_borrow_mut`) around raw account bytes.

```rust
use pinocchio::{entrypoint, error::ProgramError, AccountView, Address, ProgramResult};

solana_address::declare_id!("9s4aHT2uZFio5Xy3Q2K3jhkf3Y9XmVqMyqQsLDw9jehj");

entrypoint!(process_instruction);

/// Byte length of the config account.
pub const CONFIG_LEN: usize = 34;
/// Offset of the admin address inside the config account.
pub const ADMIN_OFFSET: usize = 0;
/// Offset of the little-endian `u16` fee inside the config account.
pub const FEE_OFFSET: usize = 32;
/// The largest allowed fee: 10_000 basis points is 100%.
pub const MAX_FEE_BPS: u16 = 10_000;

/// The `set_fee` instruction. See the problem statement for the account list and the order of the checks.
pub fn process_instruction(
    program_id: &Address,
    accounts: &mut [AccountView],
    data: &[u8],
) -> ProgramResult {
    let [admin, config, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if !admin.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }
    if !config.is_writable() {
        return Err(ProgramError::Immutable);
    }
    if !config.owned_by(program_id) {
        return Err(ProgramError::InvalidAccountOwner);
    }
    if config.data_len() != CONFIG_LEN {
        return Err(ProgramError::InvalidAccountData);
    }
    let new_fee = <[u8; 2]>::try_from(data)
        .map(u16::from_le_bytes)
        .map_err(|_| ProgramError::InvalidInstructionData)?;
    let mut bytes = config.try_borrow_mut()?;
    if bytes[ADMIN_OFFSET..ADMIN_OFFSET + 32] != admin.address().as_array()[..] {
        return Err(ProgramError::IncorrectAuthority);
    }
    if new_fee > MAX_FEE_BPS {
        return Err(ProgramError::InvalidArgument);
    }
    bytes[FEE_OFFSET..FEE_OFFSET + 2].copy_from_slice(&new_fee.to_le_bytes());
    Ok(())
}
```

Full tested solution: [`anchor/solutions/p1119_pinocchio_first_program/src/lib.rs`](../anchor/solutions/p1119_pinocchio_first_program/src/lib.rs)

</details>
