# Problem 1121: A Zero-Copy Vault View With Size, Alignment and Discriminator Checks

- **Difficulty:** Hard
- **Topics:** Pinocchio, zero-copy account state, `#[repr(C)]`, size and alignment checks, discriminators, safe wrappers around `unsafe`, LiteSVM
- **Source:** Original · [The Rust Reference: type layout](https://doc.rust-lang.org/reference/type-layout.html),
  [The Rustonomicon: alternative representations](https://doc.rust-lang.org/nomicon/other-reprs.html) and
  [`AccountView`](https://docs.rs/pinocchio/0.12.0/pinocchio/struct.AccountView.html)

## Real-world context

**From job descriptions:** R3 lists "Experience with Pinocchio and zero copy" ([R3: Corda Solana On-Chain Rust Engineer](https://jobs.solana.com/companies/r3/jobs/52582636-corda-solana-on-chain-rust-engineer)).

Zero copy means the program never deserializes an account: it reinterprets the account's bytes as
a struct and reads or writes the fields in place, which saves compute units and needs no heap.
The price is that the program, not a framework, must prove that the cast is valid, and a review
of such a program starts with the function that does the cast.

## Problem

A vault program keeps one `Vault` per account, laid out exactly like this `#[repr(C)]` struct
(the type is given; integers are native, which on Solana means little-endian):

```text
offset  size  field              type
0       8     discriminator      [u8; 8]   must be b"vault_v1" once initialized
8       32    authority          [u8; 32]
40      8     total_deposited    u64
48      8     last_update_slot   u64
56      2     fee_bps            u16
58      1     status             u8        0 = Active, 1 = Paused
59      1     bump               u8
60      4     _padding           [u8; 4]   explicit, so no byte of the struct is uninitialized
total 64 bytes, alignment 8
```

Every field is an integer or an array of bytes, so **every bit pattern is a valid `Vault`**. This
is why `status` is a `u8` and not an enum (an out-of-range enum value in memory is undefined
behaviour) and why the padding is a field. You implement these methods of `Vault`:

1. `Vault::from_bytes(data: &[u8]) -> Result<&Vault, StateError>`: a shared view of `data`.
2. `Vault::from_bytes_mut(data: &mut [u8]) -> Result<&mut Vault, StateError>`: a mutable view.
3. `Vault::initialize(data, authority, bump, fee_bps) -> Result<&mut Vault, StateError>`: turn a
   fresh, zeroed account into an initialized vault.
4. `Vault::status(&self) -> Result<Status, StateError>`.
5. `Vault::set_status(&mut self, status: Status)`.
6. `Vault::record_deposit(&mut self, amount: u64, slot: u64) -> Result<(), StateError>`.

**Checks of the views (1, 2 and 3), in this order, and the first failing one is returned:**

```text
1. data.len() != 64                   -> StateError::WrongSize
2. data.as_ptr() not 8-aligned        -> StateError::Misaligned
3. (1 and 2 only) discriminator != b"vault_v1"
                                      -> StateError::WrongDiscriminator
   (3 only) discriminator is not eight zero bytes
                                      -> StateError::AlreadyInitialized
```

- `initialize` then writes the discriminator, `authority`, `bump` and `fee_bps`; all other
  fields keep their (zero) bytes. It returns the mutable view.
- `status()` is `Active` for 0, `Paused` for 1 and `StateError::InvalidStatus` for any other
  byte. `set_status` stores the byte of the given status.
- `record_deposit` adds `amount` to `total_deposited` with checked arithmetic
  (`StateError::Overflow`, leaving the vault unchanged) and stores `slot` in `last_update_slot`.
- The views must borrow from `data`: a returned reference cannot outlive the slice, and the
  mutable one excludes every other access. You will need exactly one `unsafe` pointer cast per
  view function, with a `// SAFETY:` comment that names the three facts you checked.

The rest of the program is given: `process_instruction` has three instructions (`0` initialize
with `[bump, fee_bps as u16 LE]`, `1` deposit with `[amount as u64 LE]`, `2` set status with
`[status]`) for the accounts `[vault (writable), authority (signer)]`, and it uses the methods
above. A `StateError` reaches the client as `ProgramError::Custom(code)` with the codes in the
enum below. The tests call the views natively on hand-built byte arrays (including a deliberately
misaligned one) and then send transactions to the compiled program in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html): build it first with
`cargo build-sbf --manifest-path solutions/p1121_pinocchio_zero_copy_state/Cargo.toml`, then run
`cargo test -p p1121_pinocchio_zero_copy_state` inside `anchor/`.

## Examples

```text
64 aligned bytes: b"vault_v1", authority A, total = 500 (bytes 40..48 = [244, 1, 0, ...]), ...
  from_bytes(&bytes)   -> Ok(view) with view.total_deposited() == 500
63 or 65 bytes         -> Err(WrongSize)
a 64-byte slice that starts at an odd address (for example &buf[1..65])
                       -> Err(Misaligned)
64 zero bytes          -> from_bytes: Err(WrongDiscriminator)
                          initialize: Ok, then a second initialize: Err(AlreadyInitialized)

view.record_deposit(250, 9_001): total 500 -> 750, last_update_slot = 9_001; the account bytes
40..48 now read [238, 2, 0, ...] and 48..56 read 9_001 (no copy of the account was made)
view.record_deposit(u64::MAX, 1) with total 750 -> Err(Overflow), nothing changed
status byte 7          -> view.status() == Err(InvalidStatus)
```

## Constraints

- No allocation and no copies of the struct: the view is a reference into `data`.
- Do not change the struct, the constants, the error codes, the handlers or the tests.
- The only `unsafe` code you write is the pointer cast in the view functions (and
  `initialize`).

## Hints

1. Put the size and alignment checks in one private helper that all three functions call. For
   the alignment, `data.as_ptr().cast::<Vault>().is_aligned()` asks exactly the question.
2. A cast `&*data.as_ptr().cast::<Vault>()` is sound only because of the three facts: the slice
   is exactly `size_of::<Vault>()` bytes long, its address is a multiple of `align_of::<Vault>()`,
   and every bit pattern is a valid `Vault`. The lifetime of the result is the lifetime of
   `data`, which the signature already says. (If you forget the alignment check, a debug build
   aborts the test run with "misaligned pointer dereference" at the cast.)
3. For `initialize`, look at the discriminator bytes through the view before you write them: the
   freshly cast view of an all-zero account is a valid `Vault` with a zero discriminator.

## Starter code

Write your code in [`anchor/practice/p1121_pinocchio_zero_copy_state/src/lib.rs`](../anchor/practice/p1121_pinocchio_zero_copy_state/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1121_pinocchio_zero_copy_state/Cargo.toml
cargo test -p p1121_pinocchio_zero_copy_state_practice
```

```rust
use pinocchio::{
    entrypoint,
    error::ProgramError,
    sysvars::{clock::Clock, Sysvar},
    AccountView, Address, ProgramResult,
};

solana_address::declare_id!("ERzF6tFbgDibJAN8ZShBUDf7sqD1ZWewwpCX2UE3LnuU");

entrypoint!(process_instruction);

/// Why a view or an update of a [`Vault`] failed. Clients see `ProgramError::Custom(code)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum StateError {
    /// The account data is not exactly `Vault::LEN` bytes.
    WrongSize = 0,
    /// The account data does not start at an address aligned for `Vault`.
    Misaligned = 1,
    /// The first 8 bytes are not `Vault::DISCRIMINATOR`.
    WrongDiscriminator = 2,
    /// `initialize` was called on an account whose discriminator is not zero.
    AlreadyInitialized = 3,
    /// The status byte is neither 0 nor 1.
    InvalidStatus = 4,
    /// A deposit would overflow `total_deposited`.
    Overflow = 5,
    /// The vault is paused.
    Paused = 6,
}

impl From<StateError> for ProgramError {
    fn from(error: StateError) -> Self {
        ProgramError::Custom(error as u32)
    }
}

/// The meaning of the `status` byte of a vault.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Status {
    Active = 0,
    Paused = 1,
}

/// The account layout from the statement. Plain integers and byte arrays only, so every bit
/// pattern is a valid value.
#[repr(C)]
pub struct Vault {
    discriminator: [u8; 8],
    authority: [u8; 32],
    total_deposited: u64,
    last_update_slot: u64,
    fee_bps: u16,
    status: u8,
    bump: u8,
    _padding: [u8; 4],
}

// The layout the statement documents; a change of the struct fails to compile.
const _: () = {
    assert!(size_of::<Vault>() == 64);
    assert!(align_of::<Vault>() == 8);
};

impl Vault {
    /// Size of a vault account in bytes.
    pub const LEN: usize = size_of::<Vault>();
    /// The first 8 bytes of an initialized vault.
    pub const DISCRIMINATOR: [u8; 8] = *b"vault_v1";

    pub fn authority(&self) -> &[u8; 32] {
        &self.authority
    }

    pub fn total_deposited(&self) -> u64 {
        self.total_deposited
    }

    pub fn last_update_slot(&self) -> u64 {
        self.last_update_slot
    }

    pub fn fee_bps(&self) -> u16 {
        self.fee_bps
    }

    pub fn bump(&self) -> u8 {
        self.bump
    }

    /// A shared view of `data`. See the problem statement for the checks and their order.
    pub fn from_bytes(data: &[u8]) -> Result<&Vault, StateError> {
        todo!("Write your solution here")
    }

    /// A mutable view of `data`. See the problem statement for the checks and their order.
    pub fn from_bytes_mut(data: &mut [u8]) -> Result<&mut Vault, StateError> {
        todo!("Write your solution here")
    }

    /// Turns a fresh (all-zero discriminator) account into an initialized vault.
    pub fn initialize<'a>(
        data: &'a mut [u8],
        authority: &[u8; 32],
        bump: u8,
        fee_bps: u16,
    ) -> Result<&'a mut Vault, StateError> {
        todo!("Write your solution here")
    }

    /// The status of the vault; a byte other than 0 or 1 is `StateError::InvalidStatus`.
    pub fn status(&self) -> Result<Status, StateError> {
        todo!("Write your solution here")
    }

    pub fn set_status(&mut self, status: Status) {
        todo!("Write your solution here")
    }

    /// Adds `amount` to `total_deposited` and stores `slot`; on overflow nothing changes.
    pub fn record_deposit(&mut self, amount: u64, slot: u64) -> Result<(), StateError> {
        todo!("Write your solution here")
    }
}

const INITIALIZE: u8 = 0;
const DEPOSIT: u8 = 1;
const SET_STATUS: u8 = 2;

/// Accounts: `[vault (writable, owned by this program), authority (signer)]`.
pub fn process_instruction(
    program_id: &Address,
    accounts: &mut [AccountView],
    data: &[u8],
) -> ProgramResult {
    let [vault, authority, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if !vault.owned_by(program_id) {
        return Err(ProgramError::InvalidAccountOwner);
    }
    if !authority.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }
    let (&tag, args) = data
        .split_first()
        .ok_or(ProgramError::InvalidInstructionData)?;
    let mut bytes = vault.try_borrow_mut()?;
    if tag == INITIALIZE {
        let [bump, fee_lo, fee_hi] = args else {
            return Err(ProgramError::InvalidInstructionData);
        };
        let fee_bps = u16::from_le_bytes([*fee_lo, *fee_hi]);
        Vault::initialize(&mut bytes, authority.address().as_array(), *bump, fee_bps)?;
        return Ok(());
    }
    let vault = Vault::from_bytes_mut(&mut bytes)?;
    if vault.authority() != authority.address().as_array() {
        return Err(ProgramError::IncorrectAuthority);
    }
    match (tag, args) {
        (DEPOSIT, &[a0, a1, a2, a3, a4, a5, a6, a7]) => {
            if vault.status()? == Status::Paused {
                return Err(StateError::Paused.into());
            }
            let amount = u64::from_le_bytes([a0, a1, a2, a3, a4, a5, a6, a7]);
            vault.record_deposit(amount, Clock::get()?.slot)?;
        }
        (SET_STATUS, &[0]) => vault.set_status(Status::Active),
        (SET_STATUS, &[1]) => vault.set_status(Status::Paused),
        _ => return Err(ProgramError::InvalidInstructionData),
    }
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
    use test_utils::*;

    /// 72 bytes at an 8-aligned address: room for an aligned vault and for a misaligned one
    /// (`bytes[1..65]`).
    #[repr(C, align(8))]
    struct Aligned([u8; 72]);

    const AUTHORITY: [u8; 32] = [7; 32];

    /// A 64-byte initialized vault: total 500, slot 300, fee 25, Active, bump 254.
    fn sample() -> Aligned {
        let mut buf = Aligned([0; 72]);
        buf.0[0..8].copy_from_slice(b"vault_v1");
        buf.0[8..40].copy_from_slice(&AUTHORITY);
        buf.0[40..48].copy_from_slice(&500u64.to_le_bytes());
        buf.0[48..56].copy_from_slice(&300u64.to_le_bytes());
        buf.0[56..58].copy_from_slice(&25u16.to_le_bytes());
        buf.0[58] = 0;
        buf.0[59] = 254;
        buf
    }

    #[test]
    fn views_the_documented_layout_in_place() {
        let buf = sample();
        let vault = Vault::from_bytes(&buf.0[..64]).expect("a valid vault");
        assert_eq!(vault.authority(), &AUTHORITY);
        assert_eq!(vault.total_deposited(), 500);
        assert_eq!(vault.last_update_slot(), 300);
        assert_eq!(vault.fee_bps(), 25);
        assert_eq!(vault.bump(), 254);
        assert_eq!(vault.status(), Ok(Status::Active));
        let vault_ptr: *const Vault = vault;
        assert_eq!(vault_ptr.cast::<u8>(), buf.0.as_ptr(), "no copy was made");
    }

    #[test]
    fn rejects_data_that_is_not_exactly_one_vault_long() {
        let buf = sample();
        for len in [0usize, 8, 63, 65, 72] {
            assert!(matches!(
                Vault::from_bytes(&buf.0[..len]),
                Err(StateError::WrongSize)
            ));
        }
        let mut buf = sample();
        assert!(matches!(
            Vault::from_bytes_mut(&mut buf.0[..63]),
            Err(StateError::WrongSize)
        ));
        assert!(matches!(
            Vault::initialize(&mut buf.0[..65], &AUTHORITY, 1, 0),
            Err(StateError::WrongSize)
        ));
    }

    #[test]
    fn rejects_a_view_that_starts_at_a_misaligned_address() {
        let mut buf = sample();
        for start in [1usize, 2, 4, 7] {
            // Each slice is 64 bytes long, so the length check passes and only the alignment fails.
            assert!(matches!(
                Vault::from_bytes(&buf.0[start..start + 64]),
                Err(StateError::Misaligned)
            ));
            assert!(matches!(
                Vault::from_bytes_mut(&mut buf.0[start..start + 64]),
                Err(StateError::Misaligned)
            ));
            assert!(matches!(
                Vault::initialize(&mut buf.0[start..start + 64], &AUTHORITY, 1, 0),
                Err(StateError::Misaligned)
            ));
        }
    }

    #[test]
    fn the_size_check_comes_before_the_alignment_check() {
        let buf = sample();
        assert!(matches!(
            Vault::from_bytes(&buf.0[1..64]),
            Err(StateError::WrongSize)
        ));
    }

    #[test]
    fn rejects_a_wrong_or_missing_discriminator() {
        let mut buf = sample();
        buf.0[0..8].copy_from_slice(b"vault_v2");
        assert!(matches!(
            Vault::from_bytes(&buf.0[..64]),
            Err(StateError::WrongDiscriminator)
        ));
        assert!(matches!(
            Vault::from_bytes_mut(&mut buf.0[..64]),
            Err(StateError::WrongDiscriminator)
        ));
        let zeros = Aligned([0; 72]);
        assert!(matches!(
            Vault::from_bytes(&zeros.0[..64]),
            Err(StateError::WrongDiscriminator)
        ));
        // One wrong byte anywhere in the discriminator is enough.
        for i in 0..8 {
            let mut buf = sample();
            buf.0[i] ^= 1;
            assert!(Vault::from_bytes(&buf.0[..64]).is_err(), "byte {i}");
        }
    }

    #[test]
    fn writes_through_the_mutable_view_land_in_the_account_bytes() {
        let mut buf = sample();
        let vault = Vault::from_bytes_mut(&mut buf.0[..64]).expect("a valid vault");
        vault.record_deposit(250, 9_001).expect("no overflow");
        vault.set_status(Status::Paused);
        assert_eq!(buf.0[40..48], 750u64.to_le_bytes());
        assert_eq!(buf.0[48..56], 9_001u64.to_le_bytes());
        assert_eq!(buf.0[58], 1);
        assert_eq!(buf.0[0..8], *b"vault_v1");
        assert_eq!(buf.0[8..40], AUTHORITY);
        assert_eq!(buf.0[64..], [0; 8], "bytes after the vault are untouched");
    }

    #[test]
    fn a_failed_deposit_changes_nothing() {
        let mut buf = sample();
        let vault = Vault::from_bytes_mut(&mut buf.0[..64]).expect("a valid vault");
        assert_eq!(vault.record_deposit(u64::MAX, 1), Err(StateError::Overflow));
        assert_eq!(vault.total_deposited(), 500);
        assert_eq!(vault.last_update_slot(), 300);
        vault
            .record_deposit(u64::MAX - 500, 2)
            .expect("exactly fills the u64");
        assert_eq!(vault.total_deposited(), u64::MAX);
        assert_eq!(vault.record_deposit(1, 3), Err(StateError::Overflow));
        assert_eq!(vault.last_update_slot(), 2);
    }

    #[test]
    fn the_status_byte_is_validated_when_read() {
        let mut buf = sample();
        for (byte, expected) in [
            (0u8, Ok(Status::Active)),
            (1, Ok(Status::Paused)),
            (2, Err(StateError::InvalidStatus)),
            (255, Err(StateError::InvalidStatus)),
        ] {
            buf.0[58] = byte;
            let vault = Vault::from_bytes(&buf.0[..64]).expect("a valid vault");
            assert_eq!(vault.status(), expected, "byte {byte}");
        }
    }

    #[test]
    fn initialize_writes_the_header_and_refuses_a_second_call() {
        let mut buf = Aligned([0; 72]);
        let vault = Vault::initialize(&mut buf.0[..64], &AUTHORITY, 253, 40).expect("fresh");
        assert_eq!(vault.authority(), &AUTHORITY);
        assert_eq!(vault.bump(), 253);
        assert_eq!(vault.fee_bps(), 40);
        assert_eq!(vault.total_deposited(), 0);
        assert_eq!(vault.status(), Ok(Status::Active));
        assert_eq!(buf.0[0..8], *b"vault_v1");
        assert_eq!(buf.0[8..40], AUTHORITY);
        assert_eq!(buf.0[56..58], 40u16.to_le_bytes());
        assert_eq!(buf.0[59], 253);

        // A second call, even with another authority, must not take the vault over.
        assert!(matches!(
            Vault::initialize(&mut buf.0[..64], &[9; 32], 1, 0),
            Err(StateError::AlreadyInitialized)
        ));
        assert_eq!(buf.0[8..40], AUTHORITY);

        // Any non-zero discriminator counts: another account type is not ours to overwrite.
        let mut other = Aligned([0; 72]);
        other.0[3] = 1;
        assert!(matches!(
            Vault::initialize(&mut other.0[..64], &AUTHORITY, 1, 0),
            Err(StateError::AlreadyInitialized)
        ));
    }

    fn program() -> Pubkey {
        Pubkey::new_from_array(ID.to_bytes())
    }

    /// A program-owned account holding `bytes`.
    fn plant(svm: &mut LiteSVM, bytes: Vec<u8>) -> Pubkey {
        let address = Pubkey::new_unique();
        put_account(svm, address, program(), bytes);
        address
    }

    fn call(
        svm: &mut LiteSVM,
        payer: &Keypair,
        vault: Pubkey,
        authority: &Keypair,
        data: &[u8],
    ) -> TransactionResult {
        let ix = Instruction::new_with_bytes(
            program(),
            data,
            vec![
                AccountMeta::new(vault, false),
                AccountMeta::new_readonly(authority.pubkey(), true),
            ],
        );
        send(svm, payer, &[ix], &[authority])
    }

    fn init_data(bump: u8, fee_bps: u16) -> Vec<u8> {
        [&[INITIALIZE, bump][..], &fee_bps.to_le_bytes()].concat()
    }

    fn deposit_data(amount: u64) -> Vec<u8> {
        [&[DEPOSIT][..], &amount.to_le_bytes()].concat()
    }

    fn account_bytes(svm: &LiteSVM, address: Pubkey) -> Vec<u8> {
        svm.get_account(&address).expect("account exists").data
    }

    /// A fresh vault account initialized by `authority`.
    fn new_vault(svm: &mut LiteSVM, payer: &Keypair, authority: &Keypair) -> Pubkey {
        let vault = plant(svm, vec![0; 64]);
        call(svm, payer, vault, authority, &init_data(254, 25)).expect("initialize");
        vault
    }

    #[test]
    fn the_program_initializes_and_updates_the_account_in_place() {
        let (mut svm, payer) = test_utils::setup!(program());
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        let vault = new_vault(&mut svm, &payer, &authority);
        let bytes = account_bytes(&svm, vault);
        assert_eq!(bytes.len(), 64);
        assert_eq!(bytes[0..8], *b"vault_v1");
        assert_eq!(bytes[8..40], authority.pubkey().to_bytes());
        assert_eq!(bytes[56..58], 25u16.to_le_bytes());
        assert_eq!(bytes[59], 254);

        svm.warp_to_slot(1_234);
        call(&mut svm, &payer, vault, &authority, &deposit_data(500)).expect("deposit");
        svm.warp_to_slot(2_345);
        call(&mut svm, &payer, vault, &authority, &deposit_data(250)).expect("deposit");
        let bytes = account_bytes(&svm, vault);
        assert_eq!(bytes.len(), 64, "the account never changes size");
        assert_eq!(bytes[40..48], 750u64.to_le_bytes());
        assert_eq!(bytes[48..56], 2_345u64.to_le_bytes());
        assert_eq!(bytes[8..40], authority.pubkey().to_bytes());
    }

    #[test]
    fn initializing_twice_cannot_take_over_the_vault() {
        let (mut svm, payer) = test_utils::setup!(program());
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        let vault = new_vault(&mut svm, &payer, &authority);
        call(&mut svm, &payer, vault, &authority, &deposit_data(500)).expect("deposit");
        let before = account_bytes(&svm, vault);

        let attacker = funded_keypair(&mut svm, 1_000_000_000);
        let result = call(&mut svm, &payer, vault, &attacker, &init_data(1, 9_999));
        assert_eq!(
            custom_error(&result),
            Some(StateError::AlreadyInitialized as u32)
        );
        assert_eq!(account_bytes(&svm, vault), before);
    }

    #[test]
    fn only_the_stored_authority_may_deposit_or_pause() {
        let (mut svm, payer) = test_utils::setup!(program());
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        let vault = new_vault(&mut svm, &payer, &authority);
        let stranger = funded_keypair(&mut svm, 1_000_000_000);
        let before = account_bytes(&svm, vault);
        for data in [deposit_data(1), vec![SET_STATUS, 1]] {
            let result = call(&mut svm, &payer, vault, &stranger, &data);
            assert_eq!(
                instruction_error(&result),
                Some(InstructionError::IncorrectAuthority)
            );
        }
        assert_eq!(account_bytes(&svm, vault), before);
    }

    #[test]
    fn accounts_that_are_not_initialized_vaults_are_refused() {
        let (mut svm, payer) = test_utils::setup!(program());
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        // Zeroed: no discriminator yet. Another type's discriminator. Too short and too long.
        let mut other_type = vec![0; 64];
        other_type[..8].copy_from_slice(b"market_1");
        let cases = [
            (vec![0; 64], StateError::WrongDiscriminator),
            (other_type, StateError::WrongDiscriminator),
            (vec![0; 63], StateError::WrongSize),
            (vec![0; 72], StateError::WrongSize),
        ];
        for (bytes, expected) in cases {
            let account = plant(&mut svm, bytes.clone());
            let result = call(&mut svm, &payer, account, &authority, &deposit_data(1));
            assert_eq!(custom_error(&result), Some(expected as u32), "{bytes:?}");
        }
    }

    #[test]
    fn a_paused_vault_refuses_deposits_until_it_is_resumed() {
        let (mut svm, payer) = test_utils::setup!(program());
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        let vault = new_vault(&mut svm, &payer, &authority);
        call(&mut svm, &payer, vault, &authority, &[SET_STATUS, 1]).expect("pause");
        assert_eq!(account_bytes(&svm, vault)[58], 1);
        let result = call(&mut svm, &payer, vault, &authority, &deposit_data(5));
        assert_eq!(custom_error(&result), Some(StateError::Paused as u32));
        call(&mut svm, &payer, vault, &authority, &[SET_STATUS, 0]).expect("resume");
        call(&mut svm, &payer, vault, &authority, &deposit_data(5)).expect("deposit");
        assert_eq!(account_bytes(&svm, vault)[40..48], 5u64.to_le_bytes());
    }

    #[test]
    fn a_corrupted_status_byte_and_an_overflowing_deposit_report_their_codes() {
        let (mut svm, payer) = test_utils::setup!(program());
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        let vault = new_vault(&mut svm, &payer, &authority);
        call(&mut svm, &payer, vault, &authority, &deposit_data(u64::MAX)).expect("fills it");
        let result = call(&mut svm, &payer, vault, &authority, &deposit_data(1));
        assert_eq!(custom_error(&result), Some(StateError::Overflow as u32));
        assert_eq!(
            account_bytes(&svm, vault)[40..48],
            u64::MAX.to_le_bytes(),
            "the failed deposit changed nothing"
        );

        // Plant a vault whose status byte is outside 0..=1.
        let mut bytes = account_bytes(&svm, vault);
        bytes[58] = 9;
        let corrupted = plant(&mut svm, bytes);
        let result = call(&mut svm, &payer, corrupted, &authority, &deposit_data(1));
        assert_eq!(
            custom_error(&result),
            Some(StateError::InvalidStatus as u32)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a zero-copy view is a pointer cast, so the three conditions that make the cast sound
are checked first, in the cheapest order: the length (a wrong-size account cannot be a vault, and
a short one would be read out of bounds), the alignment (a misaligned `&Vault` is undefined
behaviour even on hardware that tolerates unaligned loads) and, for an already used account, the
discriminator (it keeps one account type from posing as another, the "type cosplay" bug).
`initialize` is the only function that accepts a zeroed discriminator, and it refuses anything
else, so an attacker cannot re-initialize a live vault to take over its `authority`. On Solana
the account data of a program-owned account starts 8-byte aligned, which is why `repr(C)` with a
`u64` field works there; the alignment check is what keeps the same code sound on the host and
when a caller hands in some other slice. All arithmetic is checked, and a failed
`record_deposit` writes nothing.

**Rust concepts:**
- [`#[repr(C)]`](https://doc.rust-lang.org/reference/type-layout.html#the-c-representation) and
  `size_of`/`align_of` as compile-time layout assertions;
- [`<*const T>::is_aligned`](https://doc.rust-lang.org/std/primitive.pointer.html#method.is_aligned)
  and `ptr.cast::<T>()`;
- an `unsafe` block with a `// SAFETY:` comment, wrapped in a safe function whose signature carries
  the lifetime of the borrow;
- why enums and `bool` are not valid fields of a type viewed over arbitrary bytes.

```rust
use pinocchio::{
    entrypoint,
    error::ProgramError,
    sysvars::{clock::Clock, Sysvar},
    AccountView, Address, ProgramResult,
};

solana_address::declare_id!("ERzF6tFbgDibJAN8ZShBUDf7sqD1ZWewwpCX2UE3LnuU");

entrypoint!(process_instruction);

/// Why a view or an update of a [`Vault`] failed. Clients see `ProgramError::Custom(code)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum StateError {
    /// The account data is not exactly `Vault::LEN` bytes.
    WrongSize = 0,
    /// The account data does not start at an address aligned for `Vault`.
    Misaligned = 1,
    /// The first 8 bytes are not `Vault::DISCRIMINATOR`.
    WrongDiscriminator = 2,
    /// `initialize` was called on an account whose discriminator is not zero.
    AlreadyInitialized = 3,
    /// The status byte is neither 0 nor 1.
    InvalidStatus = 4,
    /// A deposit would overflow `total_deposited`.
    Overflow = 5,
    /// The vault is paused.
    Paused = 6,
}

impl From<StateError> for ProgramError {
    fn from(error: StateError) -> Self {
        ProgramError::Custom(error as u32)
    }
}

/// The meaning of the `status` byte of a vault.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Status {
    Active = 0,
    Paused = 1,
}

/// The account layout from the statement. Plain integers and byte arrays only, so every bit
/// pattern is a valid value.
#[repr(C)]
pub struct Vault {
    discriminator: [u8; 8],
    authority: [u8; 32],
    total_deposited: u64,
    last_update_slot: u64,
    fee_bps: u16,
    status: u8,
    bump: u8,
    _padding: [u8; 4],
}

// The layout the statement documents; a change of the struct fails to compile.
const _: () = {
    assert!(size_of::<Vault>() == 64);
    assert!(align_of::<Vault>() == 8);
};

impl Vault {
    /// Size of a vault account in bytes.
    pub const LEN: usize = size_of::<Vault>();
    /// The first 8 bytes of an initialized vault.
    pub const DISCRIMINATOR: [u8; 8] = *b"vault_v1";

    pub fn authority(&self) -> &[u8; 32] {
        &self.authority
    }

    pub fn total_deposited(&self) -> u64 {
        self.total_deposited
    }

    pub fn last_update_slot(&self) -> u64 {
        self.last_update_slot
    }

    pub fn fee_bps(&self) -> u16 {
        self.fee_bps
    }

    pub fn bump(&self) -> u8 {
        self.bump
    }

    /// A shared view of `data`. See the problem statement for the checks and their order.
    pub fn from_bytes(data: &[u8]) -> Result<&Vault, StateError> {
        Self::check_layout(data)?;
        // SAFETY: `check_layout` verified that `data` is exactly `size_of::<Vault>()` bytes and
        // aligned for `Vault`, and every bit pattern is a valid `Vault`; the result borrows `data`.
        let vault = unsafe { &*data.as_ptr().cast::<Vault>() };
        if vault.discriminator != Self::DISCRIMINATOR {
            return Err(StateError::WrongDiscriminator);
        }
        Ok(vault)
    }

    /// A mutable view of `data`. See the problem statement for the checks and their order.
    pub fn from_bytes_mut(data: &mut [u8]) -> Result<&mut Vault, StateError> {
        Self::check_layout(data)?;
        // SAFETY: `check_layout` verified that `data` is exactly `size_of::<Vault>()` bytes and
        // aligned for `Vault`, and every bit pattern is a valid `Vault`; `data` is borrowed
        // mutably for as long as the result lives, so nothing else can reach these bytes.
        let vault = unsafe { &mut *data.as_mut_ptr().cast::<Vault>() };
        if vault.discriminator != Self::DISCRIMINATOR {
            return Err(StateError::WrongDiscriminator);
        }
        Ok(vault)
    }

    /// Turns a fresh (all-zero discriminator) account into an initialized vault.
    pub fn initialize<'a>(
        data: &'a mut [u8],
        authority: &[u8; 32],
        bump: u8,
        fee_bps: u16,
    ) -> Result<&'a mut Vault, StateError> {
        Self::check_layout(data)?;
        // SAFETY: as in `from_bytes_mut`: exact size, aligned, every bit pattern valid, and the
        // result keeps `data` mutably borrowed.
        let vault = unsafe { &mut *data.as_mut_ptr().cast::<Vault>() };
        if vault.discriminator != [0; 8] {
            return Err(StateError::AlreadyInitialized);
        }
        vault.discriminator = Self::DISCRIMINATOR;
        vault.authority = *authority;
        vault.bump = bump;
        vault.fee_bps = fee_bps;
        Ok(vault)
    }

    /// The size and alignment checks shared by the three views.
    fn check_layout(data: &[u8]) -> Result<(), StateError> {
        if data.len() != Self::LEN {
            return Err(StateError::WrongSize);
        }
        if !data.as_ptr().cast::<Vault>().is_aligned() {
            return Err(StateError::Misaligned);
        }
        Ok(())
    }

    /// The status of the vault; a byte other than 0 or 1 is `StateError::InvalidStatus`.
    pub fn status(&self) -> Result<Status, StateError> {
        match self.status {
            0 => Ok(Status::Active),
            1 => Ok(Status::Paused),
            _ => Err(StateError::InvalidStatus),
        }
    }

    pub fn set_status(&mut self, status: Status) {
        self.status = status as u8;
    }

    /// Adds `amount` to `total_deposited` and stores `slot`; on overflow nothing changes.
    pub fn record_deposit(&mut self, amount: u64, slot: u64) -> Result<(), StateError> {
        self.total_deposited = self
            .total_deposited
            .checked_add(amount)
            .ok_or(StateError::Overflow)?;
        self.last_update_slot = slot;
        Ok(())
    }
}

const INITIALIZE: u8 = 0;
const DEPOSIT: u8 = 1;
const SET_STATUS: u8 = 2;

/// Accounts: `[vault (writable, owned by this program), authority (signer)]`.
pub fn process_instruction(
    program_id: &Address,
    accounts: &mut [AccountView],
    data: &[u8],
) -> ProgramResult {
    let [vault, authority, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if !vault.owned_by(program_id) {
        return Err(ProgramError::InvalidAccountOwner);
    }
    if !authority.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }
    let (&tag, args) = data
        .split_first()
        .ok_or(ProgramError::InvalidInstructionData)?;
    let mut bytes = vault.try_borrow_mut()?;
    if tag == INITIALIZE {
        let [bump, fee_lo, fee_hi] = args else {
            return Err(ProgramError::InvalidInstructionData);
        };
        let fee_bps = u16::from_le_bytes([*fee_lo, *fee_hi]);
        Vault::initialize(&mut bytes, authority.address().as_array(), *bump, fee_bps)?;
        return Ok(());
    }
    let vault = Vault::from_bytes_mut(&mut bytes)?;
    if vault.authority() != authority.address().as_array() {
        return Err(ProgramError::IncorrectAuthority);
    }
    match (tag, args) {
        (DEPOSIT, &[a0, a1, a2, a3, a4, a5, a6, a7]) => {
            if vault.status()? == Status::Paused {
                return Err(StateError::Paused.into());
            }
            let amount = u64::from_le_bytes([a0, a1, a2, a3, a4, a5, a6, a7]);
            vault.record_deposit(amount, Clock::get()?.slot)?;
        }
        (SET_STATUS, &[0]) => vault.set_status(Status::Active),
        (SET_STATUS, &[1]) => vault.set_status(Status::Paused),
        _ => return Err(ProgramError::InvalidInstructionData),
    }
    Ok(())
}
```

Full tested solution: [`anchor/solutions/p1121_pinocchio_zero_copy_state/src/lib.rs`](../anchor/solutions/p1121_pinocchio_zero_copy_state/src/lib.rs)

</details>
