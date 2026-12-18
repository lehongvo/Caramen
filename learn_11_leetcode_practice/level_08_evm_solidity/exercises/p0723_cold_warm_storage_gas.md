# Problem 0723: Cold and Warm Storage Gas

- **Difficulty:** Hard
- **Topics:** EIP-2929 access sets, EIP-2200 net gas metering, EIP-3529 refunds, `HashMap` and `HashSet` state, signed counters
- **Source:** Original · [EIP-2929](https://eips.ethereum.org/EIPS/eip-2929), [EIP-3529](https://eips.ethereum.org/EIPS/eip-3529), [EIP-2930](https://eips.ethereum.org/EIPS/eip-2930)

## Real-world context

**From job descriptions:** a core protocol engineer role at Ritual that centres on EVM internals, execution clients such as Geth and Reth, precompiles and consensus ([Ritual: Core Protocol Engineer](https://weworkremotely.com/listings/ritual-core-protocol-engineer)).

Gas schedules are consensus rules: an execution client that charges one unit too much or too
little forks off the network. The SSTORE rules (cold versus warm access, original versus current
value, refunds that are capped) are the part that clients, simulators and gas profilers get
wrong most often.

## Problem

Model the storage gas of **one contract in one transaction**. Slots are `u16`, values are `u64`
(real ones are 256-bit; the rules do not change). A slot that is not set holds `0`. The gas
constants are given.

**Access sets (EIP-2929).** The transaction keeps a set of warm slots and a set of warm accounts.
They start with the contents of the `AccessList` given to `Tx::new` (EIP-2930). The first access
to a slot or an account that is not in its set is **cold**: it costs extra and the item joins the
set. Later accesses are **warm**.

**`sload(slot)`** returns `(current value, gas)`; gas is `COLD_SLOAD_COST` (2100) if the slot is
cold, else `WARM_ACCESS_COST` (100). **`account_access(account)`** (what `BALANCE` or
`EXTCODESIZE` do) costs `COLD_ACCOUNT_ACCESS_COST` (2600) if cold, else `WARM_ACCESS_COST`.

**`sstore(slot, value)`** returns its gas. Let `original` be the value at the start of the
transaction (never changes), `current` the value now, and `value` the new one. The gas is the sum of

- `COLD_SLOAD_COST` if the slot is cold (an `SSTORE` also makes the slot warm), and
- one base cost: `WARM_ACCESS_COST` if `value == current`; otherwise, if `current == original`
  (the slot is **clean**), `SSTORE_SET_GAS` (20000) when `original == 0` or `SSTORE_RESET_GAS`
  (2900) when it is not; otherwise (the slot is **dirty**) `WARM_ACCESS_COST`.

**Refunds (EIP-3529).** The refund counter is a signed integer that starts at `0`. When
`value != current`:

- clean slot (`current == original`): if `original != 0` and `value == 0`, add
  `SSTORE_CLEARS_REFUND` (4800);
- dirty slot: if `original != 0`, then subtract `SSTORE_CLEARS_REFUND` when `current == 0`, and add
  it when `value == 0`; and if `value == original`, add `SSTORE_SET_GAS - WARM_ACCESS_COST` when
  `original == 0`, else `SSTORE_RESET_GAS - WARM_ACCESS_COST`.

Then the slot holds `value`. **`refund()`** returns the counter. **`gas_after_refund(gas_used)`**
returns what the sender pays, where `gas_used` is the whole transaction's gas before the refund
(21000 base cost included): `gas_used - min(refund, gas_used / 5)`, with a negative counter
counting as `0`.

**`access_list_gas(list)`** is the extra intrinsic gas of an access list:
`ACCESS_LIST_ADDRESS_COST` (2400) per account plus `ACCESS_LIST_STORAGE_KEY_COST` (1900) per slot.
The 2300-gas stipend rule of `SSTORE` is not modelled.

```text
pub fn access_list_gas(list: &AccessList) -> u64
impl Tx { pub fn new(original: &[(Slot, Word)], access_list: &AccessList) -> Tx
          pub fn sload(&mut self, slot: Slot) -> (Word, u64)
          pub fn sstore(&mut self, slot: Slot, value: Word) -> u64
          pub fn account_access(&mut self, account: Address) -> u64
          pub fn refund(&self) -> i64
          pub fn gas_after_refund(&self, gas_used: u64) -> u64 }
```

## Examples

```text
original {1: 0}:  sstore(1, 1)                         -> 22100   (2100 cold + 20000 set)
original {1: 5}:  sstore(1, 6), sstore(1, 7), sstore(1, 5)
                                                      -> 5000, 100, 100   refund 2800
original {1: 0}:  sstore(1, 1), sstore(1, 0)           -> 22100, 100       refund 19900
                  gas_after_refund(43212) = 43212 - min(19900, 43212 / 5) = 34570
```

All values were checked against a real EVM (`debug_traceCall` for per-instruction gas and the
receipt `gasUsed` for the refund) on a local anvil node.

## Constraints

- A slot or account is cold at most once per transaction: the access set only grows.
- Storage is the only state; there are no reverts or nested calls.

## Hints

1. `HashSet::insert` returns `true` when the item was new: that is the "cold" test and the
   "make warm" step in one call.
2. Look the original and the current value up with `copied().unwrap_or(0)`; write to the current
   map only (never to the original).
3. Handle `value == current` first and return early after the base cost; it changes no refund.

## Starter code

Write your code in [`src/practice/p0723_cold_warm_storage_gas.rs`](../src/practice/p0723_cold_warm_storage_gas.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0723
```

```rust
use std::collections::{HashMap, HashSet};

pub type Address = u16;
pub type Slot = u16;
pub type Word = u64;

pub const COLD_SLOAD_COST: u64 = 2100;
pub const COLD_ACCOUNT_ACCESS_COST: u64 = 2600;
pub const WARM_ACCESS_COST: u64 = 100;
pub const SSTORE_SET_GAS: u64 = 20_000;
/// The 5000 of the original rule minus the 2100 cold surcharge that is now charged separately.
pub const SSTORE_RESET_GAS: u64 = 2900;
pub const SSTORE_CLEARS_REFUND: i64 = 4800;
pub const ACCESS_LIST_ADDRESS_COST: u64 = 2400;
pub const ACCESS_LIST_STORAGE_KEY_COST: u64 = 1900;

/// An EIP-2930 access list: accounts and storage slots (of the executing contract) that start warm.
#[derive(Debug, Default, Clone)]
pub struct AccessList {
    pub accounts: Vec<Address>,
    pub slots: Vec<Slot>,
}

pub fn access_list_gas(list: &AccessList) -> u64 {
    todo!("Write your solution here")
}

pub struct Tx {}

impl Tx {
    /// `original` holds the slots that are non-zero at the start of the transaction.
    pub fn new(original: &[(Slot, Word)], access_list: &AccessList) -> Tx {
        todo!("Write your solution here")
    }

    pub fn sload(&mut self, slot: Slot) -> (Word, u64) {
        todo!("Write your solution here")
    }

    pub fn sstore(&mut self, slot: Slot, value: Word) -> u64 {
        todo!("Write your solution here")
    }

    pub fn account_access(&mut self, account: Address) -> u64 {
        todo!("Write your solution here")
    }

    pub fn refund(&self) -> i64 {
        todo!("Write your solution here")
    }

    pub fn gas_after_refund(&self, gas_used: u64) -> u64 {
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

    fn tx(original: &[(Slot, Word)]) -> Tx {
        Tx::new(original, &AccessList::default())
    }

    #[test]
    fn sload_is_cold_once_then_warm() {
        let mut tx = tx(&[(1, 5)]);
        assert_eq!(tx.sload(1), (5, 2100));
        assert_eq!(tx.sload(1), (5, 100));
        // A slot that was never set reads as zero and is cold on first access.
        assert_eq!(tx.sload(2), (0, 2100));
    }

    #[test]
    fn setting_a_zero_slot_costs_the_full_price() {
        let mut tx = tx(&[]);
        assert_eq!(tx.sstore(1, 1), 22_100);
        assert_eq!(tx.refund(), 0);
        assert_eq!(tx.sload(1), (1, 100)); // the store made the slot warm
    }

    #[test]
    fn resetting_a_non_zero_slot_and_rewriting_it() {
        let mut tx = tx(&[(1, 5)]);
        assert_eq!(tx.sstore(1, 6), 5000);
        assert_eq!(tx.sstore(1, 7), 100); // dirty slot
        assert_eq!(tx.refund(), 0);
        // Restoring the original value refunds SSTORE_RESET_GAS - WARM_ACCESS_COST.
        assert_eq!(tx.sstore(1, 5), 100);
        assert_eq!(tx.refund(), 2800);
        assert_eq!(tx.gas_after_refund(26_218), 23_418);
    }

    #[test]
    fn writing_the_current_value_only_pays_the_access() {
        let mut tx = tx(&[(1, 5)]);
        assert_eq!(tx.sstore(1, 5), 2200);
        assert_eq!(tx.sstore(1, 5), 100);
        assert_eq!(tx.refund(), 0);
    }

    #[test]
    fn clearing_a_slot_earns_the_clears_refund() {
        let mut tx = tx(&[(1, 5)]);
        assert_eq!(tx.sstore(1, 0), 5000);
        assert_eq!(tx.refund(), 4800);
        assert_eq!(tx.gas_after_refund(26_006), 21_206);
    }

    #[test]
    fn clearing_then_undoing_and_clearing_again_tracks_the_counter() {
        let mut tx = tx(&[(1, 5)]);
        assert_eq!(tx.sstore(1, 0), 5000);
        assert_eq!(tx.refund(), 4800);
        assert_eq!(tx.sstore(1, 9), 100); // takes the clears refund back
        assert_eq!(tx.refund(), 0);
        assert_eq!(tx.sstore(1, 0), 100);
        assert_eq!(tx.refund(), 4800);
    }

    #[test]
    fn clearing_then_restoring_the_original_value() {
        let mut tx = tx(&[(1, 5)]);
        assert_eq!(tx.sstore(1, 0), 5000);
        assert_eq!(tx.sstore(1, 5), 100);
        // -4800 for undoing the clear, +2800 for restoring the original value.
        assert_eq!(tx.refund(), 2800);
    }

    #[test]
    fn setting_and_then_resetting_to_zero_hits_the_refund_cap() {
        let mut tx = tx(&[]);
        assert_eq!(tx.sstore(1, 1), 22_100);
        assert_eq!(tx.sstore(1, 0), 100);
        assert_eq!(tx.refund(), 19_900);
        // 43212 gas before the refund: the cap is 43212 / 5 = 8642, not 19900.
        assert_eq!(tx.gas_after_refund(43_212), 34_570);
    }

    #[test]
    fn a_refund_below_the_cap_is_paid_in_full() {
        let mut tx = tx(&[(1, 5)]);
        tx.sstore(1, 0);
        assert_eq!(tx.gas_after_refund(100_000), 95_200);
        assert_eq!(tx.gas_after_refund(0), 0);
    }

    #[test]
    fn slots_are_independent() {
        let mut tx = tx(&[(1, 5)]);
        assert_eq!(tx.sstore(1, 6), 5000);
        assert_eq!(tx.sstore(2, 8), 22_100);
        assert_eq!(tx.sstore(1, 6), 100);
        assert_eq!(tx.sload(2), (8, 100));
        assert_eq!(tx.sload(3), (0, 2100));
    }

    #[test]
    fn an_access_list_pre_warms_slots_and_accounts() {
        let list = AccessList {
            accounts: vec![0x1234],
            slots: vec![1],
        };
        let mut tx = Tx::new(&[], &list);
        assert_eq!(tx.sstore(1, 1), 20_000); // no cold surcharge
        assert_eq!(tx.sload(2), (0, 2100)); // not listed
        assert_eq!(tx.account_access(0x1234), 100);
        assert_eq!(access_list_gas(&list), 2400 + 1900);
        assert_eq!(access_list_gas(&AccessList::default()), 0);
    }

    #[test]
    fn account_access_is_cold_then_warm() {
        let mut tx = tx(&[]);
        assert_eq!(tx.account_access(0xbeef), 2600);
        assert_eq!(tx.account_access(0xbeef), 100);
        assert_eq!(tx.account_access(0xcafe), 2600);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** remember three things per slot (original, current, warm or cold) plus a refund counter,
and apply the EIP-2200 decision table: equal values are cheap, a clean slot pays the full price,
a dirty slot pays the warm price and may take back an earlier refund.

**Rust concepts:**
- [`HashSet::insert`](https://doc.rust-lang.org/std/collections/struct.HashSet.html#method.insert)
  doubles as the membership test and the update.
- [`HashMap::get`](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.get)
  with [`Option::copied`](https://doc.rust-lang.org/std/option/enum.Option.html#method.copied)
  and `unwrap_or(0)` models "unset means zero".
- A signed `i64` refund counter can dip below zero in the middle of a transaction, which an
  unsigned type would not allow; convert with `max(0)` and `as u64` at the end.
- [`Ord::min`](https://doc.rust-lang.org/std/cmp/trait.Ord.html#method.min) applies the 1/5 cap.

```rust
use std::collections::{HashMap, HashSet};

pub type Address = u16;
pub type Slot = u16;
pub type Word = u64;

pub const COLD_SLOAD_COST: u64 = 2100;
pub const COLD_ACCOUNT_ACCESS_COST: u64 = 2600;
pub const WARM_ACCESS_COST: u64 = 100;
pub const SSTORE_SET_GAS: u64 = 20_000;
/// The 5000 of the original rule minus the 2100 cold surcharge that is now charged separately.
pub const SSTORE_RESET_GAS: u64 = 2900;
pub const SSTORE_CLEARS_REFUND: i64 = 4800;
pub const ACCESS_LIST_ADDRESS_COST: u64 = 2400;
pub const ACCESS_LIST_STORAGE_KEY_COST: u64 = 1900;

/// An EIP-2930 access list: accounts and storage slots (of the executing contract) that start warm.
#[derive(Debug, Default, Clone)]
pub struct AccessList {
    pub accounts: Vec<Address>,
    pub slots: Vec<Slot>,
}

pub fn access_list_gas(list: &AccessList) -> u64 {
    list.accounts.len() as u64 * ACCESS_LIST_ADDRESS_COST
        + list.slots.len() as u64 * ACCESS_LIST_STORAGE_KEY_COST
}

pub struct Tx {
    original: HashMap<Slot, Word>,
    current: HashMap<Slot, Word>,
    warm_slots: HashSet<Slot>,
    warm_accounts: HashSet<Address>,
    refund: i64,
}

impl Tx {
    /// `original` holds the slots that are non-zero at the start of the transaction.
    pub fn new(original: &[(Slot, Word)], access_list: &AccessList) -> Tx {
        let original: HashMap<Slot, Word> = original.iter().copied().collect();
        Tx {
            current: original.clone(),
            original,
            warm_slots: access_list.slots.iter().copied().collect(),
            warm_accounts: access_list.accounts.iter().copied().collect(),
            refund: 0,
        }
    }

    pub fn sload(&mut self, slot: Slot) -> (Word, u64) {
        let gas = if self.warm_slots.insert(slot) {
            COLD_SLOAD_COST
        } else {
            WARM_ACCESS_COST
        };
        (self.current.get(&slot).copied().unwrap_or(0), gas)
    }

    pub fn sstore(&mut self, slot: Slot, value: Word) -> u64 {
        let original = self.original.get(&slot).copied().unwrap_or(0);
        let current = self.current.get(&slot).copied().unwrap_or(0);
        let mut gas = if self.warm_slots.insert(slot) {
            COLD_SLOAD_COST
        } else {
            0
        };
        if value == current {
            return gas + WARM_ACCESS_COST;
        }
        if current == original {
            gas += if original == 0 {
                SSTORE_SET_GAS
            } else {
                SSTORE_RESET_GAS
            };
            if original != 0 && value == 0 {
                self.refund += SSTORE_CLEARS_REFUND;
            }
        } else {
            gas += WARM_ACCESS_COST;
            if original != 0 {
                if current == 0 {
                    self.refund -= SSTORE_CLEARS_REFUND;
                }
                if value == 0 {
                    self.refund += SSTORE_CLEARS_REFUND;
                }
            }
            if value == original {
                let base = if original == 0 {
                    SSTORE_SET_GAS
                } else {
                    SSTORE_RESET_GAS
                };
                self.refund += (base - WARM_ACCESS_COST) as i64;
            }
        }
        self.current.insert(slot, value);
        gas
    }

    pub fn account_access(&mut self, account: Address) -> u64 {
        if self.warm_accounts.insert(account) {
            COLD_ACCOUNT_ACCESS_COST
        } else {
            WARM_ACCESS_COST
        }
    }

    pub fn refund(&self) -> i64 {
        self.refund
    }

    pub fn gas_after_refund(&self, gas_used: u64) -> u64 {
        let refund = self.refund.max(0) as u64;
        gas_used - refund.min(gas_used / 5)
    }
}
```

Full tested solution: [`src/solutions/p0723_cold_warm_storage_gas.rs`](../src/solutions/p0723_cold_warm_storage_gas.rs)

</details>
