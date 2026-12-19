# Problem 1027: Custom Precompile Take-Home

- **Difficulty:** Hard
- **Topics:** EVM precompiles, trait objects, `dyn` registry, gas metering, big-endian `U256` output, error priority
- **Source:** Original · [Scroll take-home repository](https://github.com/scroll-tech/rust-interview), [revm book](https://bluealloy.github.io/revm/), [EIP-170: contract code size limit](https://eips.ethereum.org/EIPS/eip-170), [Rust Book 18.2: trait objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)

## Real-world context

**From interviews:** a Rust take-home from a rollup team asks you to extend revm with a custom precompile that takes an account address, reads that account's contract code and returns the number of zero bytes in it ([scroll-tech/rust-interview](https://github.com/scroll-tech/rust-interview)).

Precompiles are native functions that live at fixed low addresses and run in place of EVM code, so every client (revm, reth, geth) needs a registry and a gas rule for each one. This problem keeps the shape of that task (an `Evm` built by `create_evm`, a precompile at address `0x...0101`, a database of accounts) without the real revm types.

**Time box:** 75 minutes.

## Problem

A tiny EVM-like harness is given: `Address = [u8; 20]`, an `AccountStore` that maps addresses
to contract code (`CodeDb`), the `Precompile` trait, an `Identity` precompile (address `0x04`,
gas `15 + 3 * words`, the real EVM rule) and the types `PrecompileOutput`,
`PrecompileError`, `RegistryError` and `CallOutcome`. You write the rest.

```text
pub trait Precompile {
    fn call(&self, input: &[u8], gas_limit: u64, db: &dyn CodeDb)
        -> Result<PrecompileOutput, PrecompileError>;
}

pub struct CountZeroBytes;                    // impl Precompile
pub struct PrecompileRegistry { /* ... */ }   // address -> Box<dyn Precompile>
impl PrecompileRegistry {
    pub fn new() -> Self                      // empty
    pub fn with_defaults() -> Self            // Identity at 0x04, CountZeroBytes at 0x0101
    pub fn register(&mut self, address: Address, precompile: Box<dyn Precompile>)
        -> Result<(), RegistryError>          // AddressTaken(address) if already used
    pub fn contains(&self, address: &Address) -> bool
}
pub fn create_evm(store: AccountStore) -> Evm       // registry = with_defaults()
impl Evm { pub fn call(&self, to: &Address, input: &[u8], gas_limit: u64) -> CallOutcome }
```

**`CountZeroBytes`** (address `COUNT_ZERO_BYTES_ADDRESS`, `0x00...0101`):

- `input` is exactly one 20-byte address; any other length is
  `Err(PrecompileError::InvalidInput { len })`. This check comes first, before any gas check.
- The code of that account is read from `db`. An account that does not exist counts as having
  empty code.
- Gas is `100 + 3 * ceil(code_len / 32)`. If `gas_limit` is smaller, the result is
  `Err(PrecompileError::OutOfGas)`; the bytes are not counted. (These are the numbers of this
  exercise, not mainnet values.)
- On success: `gas_used` is that gas and `output` is the count of `0x00` bytes in the code as
  a 32-byte big-endian unsigned integer (an EVM word, `U256`).

**`Evm::call`** sends a call to `to`:

- If no precompile is registered at `to`, it returns `CallOutcome::NotAPrecompile` (a real
  EVM would run the account's code; this harness stops here).
- If the precompile succeeds: `CallOutcome::Success { gas_used, output }`.
- If it fails, the call halts and **burns all the gas it was given**:
  `CallOutcome::Halt { error, gas_used: gas_limit }`.

The registry must keep working with precompiles you did not write: a test registers its own
`Precompile` at a new address, and `register` must refuse an address that is already taken
(including `0x04` and `0x0101` after `with_defaults`) without replacing what is there.

## Examples

```text
code of account A (hex)  zero bytes   gas     output (as a number)
""                       0            100     0
"00"                     1            103     1
"12340078"               1            103     1
"10023004500670"         0            103     0
"0011002200330044"       4            103     4

33 bytes of code, gas_limit 105  ->  Halt { error: OutOfGas, gas_used: 105 }   (needs 106)
input of 19 bytes                ->  Halt { error: InvalidInput { len: 19 }, .. }
call to address 0x05             ->  NotAPrecompile
```

The five bytecodes are the five cases in the original task's own tests.

## Constraints

- Contract code is at most 24,576 bytes (EIP-170), so `u64` arithmetic is enough for gas.
- Count the bytes the account stores; do not clone the code to count it.
- Do not cache anything between calls: the next call must see changed code.

## What reviewers look for

- **Tests:** the five bytecodes of the original task, an empty and a missing account, the
  gas boundary (exact limit passes, one less fails), invalid input lengths, a custom
  precompile in the registry, and a duplicate registration.
- **Error handling:** a distinct error for every failure, a fixed order of checks that you can
  state in one sentence, and no panics on odd input (empty input, huge `gas_limit`).
- **README trade-offs:** why `dyn Precompile` instead of a generic parameter (one registry
  holds different types), why gas is charged before the work, what changes if the account
  store is a real database that can fail.

## Follow-ups

1. Real precompiles are read-only functions of their input. Why is a precompile that reads
   account state a consensus risk, and what must every node agree on?
2. How would you also accept a 32-byte ABI-encoded address (left-padded with 12 zero bytes)?
   What does that do to the "exactly 20 bytes" rule?
3. A VM may keep contract code in a padded or analysed form. What would go wrong if the
   precompile counted the padded bytes?

## Hints

1. `code.iter().filter(|byte| **byte == 0).count()` counts zero bytes; `div_ceil` rounds the
   word count up.
2. A failed precompile call returns all the gas it was given, so `Evm::call` can build the
   `Halt` from `gas_limit` alone.
3. Do the checks in the order of the statement: input length, gas, work.

## Starter code

Write your code in [`src/practice/p1027_custom_precompile_take_home.rs`](../src/practice/p1027_custom_precompile_take_home.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1027
```

```rust
use std::collections::HashMap;
use std::collections::hash_map::Entry;

pub type Address = [u8; 20];

/// The address with the given low 16 bits and 18 leading zero bytes.
pub const fn address(low: u16) -> Address {
    let mut out = [0u8; 20];
    out[18] = (low >> 8) as u8;
    out[19] = (low & 0xff) as u8;
    out
}

pub const IDENTITY_ADDRESS: Address = address(0x04);
pub const COUNT_ZERO_BYTES_ADDRESS: Address = address(0x0101);

/// Read access to contract code, as a precompile sees the chain state.
pub trait CodeDb {
    fn code(&self, address: &Address) -> Option<&[u8]>;
}

#[derive(Default)]
pub struct AccountStore {
    codes: HashMap<Address, Vec<u8>>,
}

impl AccountStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_code(&mut self, address: Address, code: Vec<u8>) {
        self.codes.insert(address, code);
    }
}

impl CodeDb for AccountStore {
    fn code(&self, address: &Address) -> Option<&[u8]> {
        self.codes.get(address).map(Vec::as_slice)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct PrecompileOutput {
    pub gas_used: u64,
    pub output: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrecompileError {
    OutOfGas,
    InvalidInput { len: usize },
}

#[derive(Debug, PartialEq, Eq)]
pub enum RegistryError {
    AddressTaken(Address),
}

#[derive(Debug, PartialEq, Eq)]
pub enum CallOutcome {
    Success {
        gas_used: u64,
        output: Vec<u8>,
    },
    Halt {
        error: PrecompileError,
        gas_used: u64,
    },
    NotAPrecompile,
}

pub trait Precompile {
    fn call(
        &self,
        input: &[u8],
        gas_limit: u64,
        db: &dyn CodeDb,
    ) -> Result<PrecompileOutput, PrecompileError>;
}

/// The EVM identity precompile: returns its input, gas `15 + 3 * words`.
pub struct Identity;

impl Precompile for Identity {
    fn call(
        &self,
        input: &[u8],
        gas_limit: u64,
        _db: &dyn CodeDb,
    ) -> Result<PrecompileOutput, PrecompileError> {
        let gas_used = 15 + 3 * input.len().div_ceil(32) as u64;
        if gas_used > gas_limit {
            return Err(PrecompileError::OutOfGas);
        }
        Ok(PrecompileOutput {
            gas_used,
            output: input.to_vec(),
        })
    }
}

/// Counts the zero bytes in the code of the account named by the input.
pub struct CountZeroBytes;

impl Precompile for CountZeroBytes {
    fn call(
        &self,
        input: &[u8],
        gas_limit: u64,
        db: &dyn CodeDb,
    ) -> Result<PrecompileOutput, PrecompileError> {
        todo!("Write your solution here")
    }
}

#[derive(Default)]
pub struct PrecompileRegistry {}

impl PrecompileRegistry {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn with_defaults() -> Self {
        todo!("Write your solution here")
    }

    pub fn register(
        &mut self,
        address: Address,
        precompile: Box<dyn Precompile>,
    ) -> Result<(), RegistryError> {
        todo!("Write your solution here")
    }

    pub fn contains(&self, address: &Address) -> bool {
        todo!("Write your solution here")
    }
}

pub struct Evm {
    pub store: AccountStore,
    pub registry: PrecompileRegistry,
}

pub fn create_evm(store: AccountStore) -> Evm {
    todo!("Write your solution here")
}

impl Evm {
    pub fn call(&self, to: &Address, input: &[u8], gas_limit: u64) -> CallOutcome {
        todo!("Write your solution here")
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const CONTRACT: Address = [0x11; 20];

    fn bytes(hex: &str) -> Vec<u8> {
        (0..hex.len() / 2)
            .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
            .collect()
    }

    fn evm_with_code(code: Vec<u8>) -> Evm {
        let mut store = AccountStore::new();
        store.set_code(CONTRACT, code);
        create_evm(store)
    }

    fn word(value: u64) -> Vec<u8> {
        let mut out = vec![0u8; 24];
        out.extend_from_slice(&value.to_be_bytes());
        out
    }

    fn count_zeros(evm: &Evm, gas_limit: u64) -> CallOutcome {
        evm.call(&COUNT_ZERO_BYTES_ADDRESS, &CONTRACT, gas_limit)
    }

    /// `n` bytes where every third byte is zero and the others are never zero.
    fn patterned_code(n: usize) -> Vec<u8> {
        (0..n)
            .map(|i| if i % 3 == 0 { 0 } else { (i % 255) as u8 + 1 })
            .collect()
    }

    #[test]
    fn the_five_bytecodes_of_the_original_task() {
        let cases = [
            ("", 0),
            ("00", 1),
            ("12340078", 1),
            ("10023004500670", 0),
            ("0011002200330044", 4),
        ];
        for (code, expected) in cases {
            let evm = evm_with_code(bytes(code));
            let CallOutcome::Success { gas_used, output } = count_zeros(&evm, 1_000_000) else {
                panic!("code {code:?} should succeed");
            };
            assert_eq!(output, word(expected), "code {code:?}");
            assert_eq!(gas_used, if code.is_empty() { 100 } else { 103 });
        }
    }

    #[test]
    fn a_missing_account_counts_as_empty_code() {
        let evm = create_evm(AccountStore::new());
        assert_eq!(
            evm.call(&COUNT_ZERO_BYTES_ADDRESS, &[0x99; 20], 1_000),
            CallOutcome::Success {
                gas_used: 100,
                output: word(0)
            }
        );
    }

    #[test]
    fn the_output_is_a_32_byte_big_endian_word() {
        let evm = evm_with_code(vec![0u8; 300]);
        let CallOutcome::Success { output, .. } = count_zeros(&evm, 10_000) else {
            panic!("should succeed");
        };
        assert_eq!(output.len(), 32);
        assert_eq!(&output[..30], &[0u8; 30]);
        assert_eq!(&output[30..], &[0x01, 0x2c]); // 300 = 0x012c
    }

    #[test]
    fn gas_grows_by_three_per_started_word_of_code() {
        let cases = [
            (0, 100),
            (1, 103),
            (32, 103),
            (33, 106),
            (64, 106),
            (65, 109),
        ];
        for (len, gas) in cases {
            let evm = evm_with_code(vec![7u8; len]);
            let CallOutcome::Success { gas_used, .. } = count_zeros(&evm, 1_000) else {
                panic!("{len} bytes should succeed");
            };
            assert_eq!(gas_used, gas, "{len} bytes");
        }
    }

    #[test]
    fn code_of_the_maximum_size_is_counted_exactly() {
        let code = patterned_code(24_576);
        let zeros = code.iter().filter(|byte| **byte == 0).count() as u64;
        assert_eq!(zeros, 8_192);
        let evm = evm_with_code(code);
        // 24,576 bytes is 768 words: 100 + 3 * 768 = 2,404.
        assert_eq!(
            count_zeros(&evm, 2_404),
            CallOutcome::Success {
                gas_used: 2_404,
                output: word(zeros)
            }
        );
    }

    #[test]
    fn the_exact_gas_limit_passes_and_one_less_halts() {
        let evm = evm_with_code(vec![0u8; 33]); // needs 100 + 3 * 2 = 106
        assert!(matches!(
            count_zeros(&evm, 106),
            CallOutcome::Success { gas_used: 106, .. }
        ));
        assert_eq!(
            count_zeros(&evm, 105),
            CallOutcome::Halt {
                error: PrecompileError::OutOfGas,
                gas_used: 105
            }
        );
        assert_eq!(
            count_zeros(&evm, 0),
            CallOutcome::Halt {
                error: PrecompileError::OutOfGas,
                gas_used: 0
            }
        );
    }

    #[test]
    fn input_must_be_exactly_one_address_and_is_checked_before_gas() {
        let evm = evm_with_code(vec![0u8; 4]);
        for len in [0usize, 1, 19, 21, 32] {
            let input = vec![0x11u8; len];
            assert_eq!(
                evm.call(&COUNT_ZERO_BYTES_ADDRESS, &input, 0),
                CallOutcome::Halt {
                    error: PrecompileError::InvalidInput { len },
                    gas_used: 0
                },
                "input of {len} bytes"
            );
        }
    }

    #[test]
    fn calls_are_routed_by_address() {
        let evm = evm_with_code(vec![0u8; 4]);
        // Identity echoes its input: 15 + 3 * 1 gas for 20 bytes.
        assert_eq!(
            evm.call(&IDENTITY_ADDRESS, &CONTRACT, 100),
            CallOutcome::Success {
                gas_used: 18,
                output: CONTRACT.to_vec()
            }
        );
        assert_eq!(
            evm.call(&address(0x05), &CONTRACT, 100),
            CallOutcome::NotAPrecompile
        );
        assert_eq!(evm.call(&CONTRACT, &[], 100), CallOutcome::NotAPrecompile);
    }

    #[test]
    fn a_failed_call_burns_the_whole_gas_limit() {
        let evm = evm_with_code(vec![0u8; 4]);
        assert_eq!(
            evm.call(&IDENTITY_ADDRESS, &[1u8; 64], 20),
            CallOutcome::Halt {
                error: PrecompileError::OutOfGas,
                gas_used: 20
            }
        );
        assert_eq!(
            evm.call(&COUNT_ZERO_BYTES_ADDRESS, &[1u8; 3], 7_777),
            CallOutcome::Halt {
                error: PrecompileError::InvalidInput { len: 3 },
                gas_used: 7_777
            }
        );
    }

    #[test]
    fn the_next_call_sees_changed_code() {
        let mut evm = evm_with_code(bytes("0001"));
        assert!(matches!(
            count_zeros(&evm, 1_000),
            CallOutcome::Success { ref output, .. } if *output == word(1)
        ));
        evm.store.set_code(CONTRACT, bytes("000000"));
        assert!(matches!(
            count_zeros(&evm, 1_000),
            CallOutcome::Success { ref output, .. } if *output == word(3)
        ));
    }

    struct Constant(u8);

    impl Precompile for Constant {
        fn call(
            &self,
            _input: &[u8],
            _gas_limit: u64,
            _db: &dyn CodeDb,
        ) -> Result<PrecompileOutput, PrecompileError> {
            Ok(PrecompileOutput {
                gas_used: 1,
                output: vec![self.0],
            })
        }
    }

    #[test]
    fn the_registry_holds_precompiles_it_did_not_define() {
        let mut registry = PrecompileRegistry::new();
        assert!(!registry.contains(&IDENTITY_ADDRESS));
        assert_eq!(
            registry.register(address(0x0102), Box::new(Constant(9))),
            Ok(())
        );
        assert!(registry.contains(&address(0x0102)));

        let mut evm = create_evm(AccountStore::new());
        assert_eq!(
            evm.call(&address(0x0102), &[], 10),
            CallOutcome::NotAPrecompile
        );
        assert_eq!(
            evm.registry
                .register(address(0x0102), Box::new(Constant(7))),
            Ok(())
        );
        assert_eq!(
            evm.call(&address(0x0102), &[], 10),
            CallOutcome::Success {
                gas_used: 1,
                output: vec![7]
            }
        );
    }

    #[test]
    fn the_defaults_are_exactly_identity_and_count_zero_bytes() {
        let registry = PrecompileRegistry::with_defaults();
        assert!(registry.contains(&IDENTITY_ADDRESS));
        assert!(registry.contains(&COUNT_ZERO_BYTES_ADDRESS));
        for low in [0x00u16, 0x01, 0x03, 0x05, 0x0100, 0x0102] {
            assert!(!registry.contains(&address(low)), "{low:#06x}");
        }
        assert!(!PrecompileRegistry::new().contains(&COUNT_ZERO_BYTES_ADDRESS));
    }

    #[test]
    fn a_taken_address_is_refused_and_keeps_the_old_precompile() {
        let mut evm = evm_with_code(vec![0u8; 2]);
        assert_eq!(
            evm.registry
                .register(COUNT_ZERO_BYTES_ADDRESS, Box::new(Constant(1))),
            Err(RegistryError::AddressTaken(COUNT_ZERO_BYTES_ADDRESS))
        );
        assert_eq!(
            evm.registry
                .register(IDENTITY_ADDRESS, Box::new(Constant(1))),
            Err(RegistryError::AddressTaken(IDENTITY_ADDRESS))
        );
        // The original precompile still answers.
        assert!(matches!(
            count_zeros(&evm, 1_000),
            CallOutcome::Success { ref output, .. } if *output == word(2)
        ));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `CountZeroBytes::call` validates the input, looks the account up, computes the gas
from the code length, compares it with the limit, and only then counts. The registry is a
`HashMap<Address, Box<dyn Precompile>>`; `Evm::call` is a lookup plus a translation of the
precompile's `Result` into a `CallOutcome`.

**Rust concepts:**
- `Box<dyn Precompile>` stores different precompile types in one map; the trait is
  object-safe because `call` takes `&self` and has no generics
  ([trait objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)).
- `HashMap::entry` with `Entry::Occupied` / `Entry::Vacant` registers without overwriting
  ([`Entry`](https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html)).
- `usize::div_ceil` rounds a division up
  ([`usize::div_ceil`](https://doc.rust-lang.org/std/primitive.usize.html#method.div_ceil)).
- `u64::to_be_bytes` writes the count into the low 8 bytes of a 32-byte word.

```rust
use std::collections::HashMap;
use std::collections::hash_map::Entry;

pub type Address = [u8; 20];

/// The address with the given low 16 bits and 18 leading zero bytes.
pub const fn address(low: u16) -> Address {
    let mut out = [0u8; 20];
    out[18] = (low >> 8) as u8;
    out[19] = (low & 0xff) as u8;
    out
}

pub const IDENTITY_ADDRESS: Address = address(0x04);
pub const COUNT_ZERO_BYTES_ADDRESS: Address = address(0x0101);

/// Read access to contract code, as a precompile sees the chain state.
pub trait CodeDb {
    fn code(&self, address: &Address) -> Option<&[u8]>;
}

#[derive(Default)]
pub struct AccountStore {
    codes: HashMap<Address, Vec<u8>>,
}

impl AccountStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_code(&mut self, address: Address, code: Vec<u8>) {
        self.codes.insert(address, code);
    }
}

impl CodeDb for AccountStore {
    fn code(&self, address: &Address) -> Option<&[u8]> {
        self.codes.get(address).map(Vec::as_slice)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct PrecompileOutput {
    pub gas_used: u64,
    pub output: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrecompileError {
    OutOfGas,
    InvalidInput { len: usize },
}

#[derive(Debug, PartialEq, Eq)]
pub enum RegistryError {
    AddressTaken(Address),
}

#[derive(Debug, PartialEq, Eq)]
pub enum CallOutcome {
    Success {
        gas_used: u64,
        output: Vec<u8>,
    },
    Halt {
        error: PrecompileError,
        gas_used: u64,
    },
    NotAPrecompile,
}

pub trait Precompile {
    fn call(
        &self,
        input: &[u8],
        gas_limit: u64,
        db: &dyn CodeDb,
    ) -> Result<PrecompileOutput, PrecompileError>;
}

/// The EVM identity precompile: returns its input, gas `15 + 3 * words`.
pub struct Identity;

impl Precompile for Identity {
    fn call(
        &self,
        input: &[u8],
        gas_limit: u64,
        _db: &dyn CodeDb,
    ) -> Result<PrecompileOutput, PrecompileError> {
        let gas_used = 15 + 3 * input.len().div_ceil(32) as u64;
        if gas_used > gas_limit {
            return Err(PrecompileError::OutOfGas);
        }
        Ok(PrecompileOutput {
            gas_used,
            output: input.to_vec(),
        })
    }
}

/// Counts the zero bytes in the code of the account named by the input.
pub struct CountZeroBytes;

impl Precompile for CountZeroBytes {
    fn call(
        &self,
        input: &[u8],
        gas_limit: u64,
        db: &dyn CodeDb,
    ) -> Result<PrecompileOutput, PrecompileError> {
        let address: Address = input
            .try_into()
            .map_err(|_| PrecompileError::InvalidInput { len: input.len() })?;
        let code = db.code(&address).unwrap_or(&[]);
        let gas_used = 100 + 3 * code.len().div_ceil(32) as u64;
        if gas_used > gas_limit {
            return Err(PrecompileError::OutOfGas);
        }
        let zeros = code.iter().filter(|byte| **byte == 0).count() as u64;
        let mut output = vec![0u8; 32];
        output[24..].copy_from_slice(&zeros.to_be_bytes());
        Ok(PrecompileOutput { gas_used, output })
    }
}

#[derive(Default)]
pub struct PrecompileRegistry {
    precompiles: HashMap<Address, Box<dyn Precompile>>,
}

impl PrecompileRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_defaults() -> Self {
        let mut registry = Self::new();
        // The addresses are distinct and the registry is empty: neither call can fail.
        let _ = registry.register(IDENTITY_ADDRESS, Box::new(Identity));
        let _ = registry.register(COUNT_ZERO_BYTES_ADDRESS, Box::new(CountZeroBytes));
        registry
    }

    pub fn register(
        &mut self,
        address: Address,
        precompile: Box<dyn Precompile>,
    ) -> Result<(), RegistryError> {
        match self.precompiles.entry(address) {
            Entry::Occupied(_) => Err(RegistryError::AddressTaken(address)),
            Entry::Vacant(slot) => {
                slot.insert(precompile);
                Ok(())
            }
        }
    }

    pub fn contains(&self, address: &Address) -> bool {
        self.precompiles.contains_key(address)
    }

    fn get(&self, address: &Address) -> Option<&dyn Precompile> {
        self.precompiles.get(address).map(|boxed| boxed.as_ref())
    }
}

pub struct Evm {
    pub store: AccountStore,
    pub registry: PrecompileRegistry,
}

pub fn create_evm(store: AccountStore) -> Evm {
    Evm {
        store,
        registry: PrecompileRegistry::with_defaults(),
    }
}

impl Evm {
    pub fn call(&self, to: &Address, input: &[u8], gas_limit: u64) -> CallOutcome {
        let Some(precompile) = self.registry.get(to) else {
            return CallOutcome::NotAPrecompile;
        };
        match precompile.call(input, gas_limit, &self.store) {
            Ok(PrecompileOutput { gas_used, output }) => CallOutcome::Success { gas_used, output },
            Err(error) => CallOutcome::Halt {
                error,
                gas_used: gas_limit,
            },
        }
    }
}
```

Full tested solution: [`src/solutions/p1027_custom_precompile_take_home.rs`](../src/solutions/p1027_custom_precompile_take_home.rs)

</details>
