# Problem 0724: Call Context Simulator

- **Difficulty:** Hard
- **Topics:** `CALL` vs `DELEGATECALL` vs `STATICCALL`, execution context (`msg.sender`, `msg.value`, storage owner), revert by snapshot, recursion with `Result`
- **Source:** Original · [Solidity docs: Delegatecall and Libraries](https://docs.soliditylang.org/en/latest/introduction-to-smart-contracts.html#delegatecall-and-libraries), [EIP-214: STATICCALL](https://eips.ethereum.org/EIPS/eip-214)

## Real-world context

**From job descriptions:** a Solana developer posting from Solstice Labs that asks for "secure, upgradeable smart contracts" ([Solstice Labs: Solana Developer](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

On the EVM, upgradeable contracts are proxies that `delegatecall` an implementation, and the
classic proxy bugs (wrong `msg.sender`, storage written to the wrong contract, state changed
inside a `view` call) all come from mixing up the three call kinds. Proxy and auditing
interviews ask you to say, for each kind, who `msg.sender` is and whose storage and balance move.

## Problem

Build a small world of accounts. An `Account` has a `balance`, a `storage` map (slot to word) and
`code`, a list of `Action`s. Addresses, slots and words are `u64`. Running a contract means
executing the actions of its code in order. A **context** says who is running:

| `Context` field | Meaning |
| --- | --- |
| `address` | `address(this)`: the account whose **storage and balance** the code reads and writes |
| `code_address` | the account whose **code** runs |
| `caller` | `msg.sender` |
| `value` | `msg.value` |
| `is_static` | `true` inside a `STATICCALL` and everything it calls |

**1. `child_context(parent, kind, target) -> Context`** builds the context of a nested call:

| Kind | `address` | `code_address` | `caller` | `value` | `is_static` |
| --- | --- | --- | --- | --- | --- |
| `Call { value }` | `target` | `target` | `parent.address` | `value` | `parent.is_static` |
| `DelegateCall` | `parent.address` | `target` | `parent.caller` | `parent.value` | `parent.is_static` |
| `StaticCall` | `target` | `target` | `parent.address` | `0` | `true` |

**2. `World::transact(from, to, value) -> Result<(), CallError>`** is a top-level transaction. It
moves `value` from `from` to `to` (an account that does not exist has balance `0`; the
destination is created if needed), then runs the code of `to` with the context
`{ address: to, code_address: to, caller: from, value, is_static: false }`. If anything fails the
whole transaction is reverted: afterwards the world equals the world before the call, and the
error is returned.

**3. Actions**, executed against the running context `ctx` (the account `ctx.address`):

| Action | Effect |
| --- | --- |
| `Store { slot, value }` | `storage[slot] = value` of `ctx.address` |
| `StoreSender { slot }` | `storage[slot] = ctx.caller` |
| `StoreSelf { slot }` | `storage[slot] = ctx.address` |
| `StoreValue { slot }` | `storage[slot] = ctx.value` |
| `Call { target, value }` | move `value` from `ctx.address` to `target`, then run `target`'s code in `child_context(ctx, Call { value }, target)` |
| `DelegateCall { target }` | run `target`'s code in `child_context(ctx, DelegateCall, target)`; no funds move |
| `StaticCall { target }` | run `target`'s code in `child_context(ctx, StaticCall, target)` |

A failing nested call makes its caller fail with the same error (like a Solidity high-level call
that bubbles up a revert). Errors, in the order they are checked for an action:

- `CallError::StaticViolation`: any `Store*` action, or a `Call` with `value > 0`, when
  `ctx.is_static`.
- `CallError::InsufficientBalance`: a transfer of more than the sender's balance.

A call to an address that has no account or empty code just moves the value (if any) and succeeds.

```text
pub fn child_context(parent: &Context, kind: CallKind, target: Address) -> Context
impl World { pub fn transact(&mut self, from: Address, to: Address, value: Word) -> Result<(), CallError> }
```

## Examples

```text
B.code = [StoreSender{0}, StoreSelf{1}, StoreValue{2}]       A.balance = 10, EOA.balance = 100

A.code = [Call{B, 5}],   transact(EOA, A, 0)
    B.storage = {0: A, 1: B, 2: 5}   A.storage = {}   balances: A 5, B 5
A.code = [DelegateCall{B}],   transact(EOA, A, 7)
    A.storage = {0: EOA, 1: A, 2: 7}   B.storage = {}   (the code of B ran on A's storage)
A.code = [StaticCall{B}],   transact(EOA, A, 0)
    Err(StaticViolation), and the world is unchanged
```

## Constraints

- Every program is finite: no contract calls itself in a cycle, so there is no depth limit.
- Balances stay below `2^63`; you do not need overflow checks on additions.
- `World`, `Account` and `Action` derive `Clone`, `PartialEq` and `Debug`.

## Hints

1. Write `child_context` first and test it against the table; the recursion is easy afterwards.
2. Keep one private recursive method, for example `fn run(&mut self, ctx: &Context) -> Result<(), CallError>`,
   and clone the code of `ctx.code_address` before the loop so you can mutate `self` inside it.
3. For the revert, `let snapshot = self.clone();` before running, and `*self = snapshot;` on `Err`.

## Starter code

Write your code in [`src/practice/p0724_call_context_simulator.rs`](../src/practice/p0724_call_context_simulator.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0724
```

```rust
use std::collections::BTreeMap;

pub type Address = u64;
pub type Slot = u64;
pub type Word = u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Store { slot: Slot, value: Word },
    StoreSender { slot: Slot },
    StoreSelf { slot: Slot },
    StoreValue { slot: Slot },
    Call { target: Address, value: Word },
    DelegateCall { target: Address },
    StaticCall { target: Address },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Account {
    pub balance: Word,
    pub storage: BTreeMap<Slot, Word>,
    pub code: Vec<Action>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Context {
    pub address: Address,
    pub code_address: Address,
    pub caller: Address,
    pub value: Word,
    pub is_static: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallKind {
    Call { value: Word },
    DelegateCall,
    StaticCall,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CallError {
    StaticViolation,
    InsufficientBalance,
}

pub fn child_context(parent: &Context, kind: CallKind, target: Address) -> Context {
    todo!("Write your solution here")
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct World {
    pub accounts: BTreeMap<Address, Account>,
}

impl World {
    pub fn new() -> World {
        World::default()
    }

    /// Creates or replaces an account with this balance, empty storage and this code.
    pub fn deploy(&mut self, address: Address, balance: Word, code: Vec<Action>) {
        self.accounts.insert(
            address,
            Account {
                balance,
                storage: BTreeMap::new(),
                code,
            },
        );
    }

    pub fn balance_of(&self, address: Address) -> Word {
        self.accounts.get(&address).map_or(0, |a| a.balance)
    }

    pub fn storage_at(&self, address: Address, slot: Slot) -> Word {
        self.accounts
            .get(&address)
            .and_then(|a| a.storage.get(&slot))
            .copied()
            .unwrap_or(0)
    }

    pub fn transact(&mut self, from: Address, to: Address, value: Word) -> Result<(), CallError> {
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

    const EOA: Address = 0xE0A;
    const A: Address = 0xA;
    const B: Address = 0xB;
    const C: Address = 0xC;

    /// `B` records who called it, which account it runs as, and the value it received.
    fn recorder() -> Vec<Action> {
        vec![
            Action::StoreSender { slot: 0 },
            Action::StoreSelf { slot: 1 },
            Action::StoreValue { slot: 2 },
        ]
    }

    fn world_with(a_code: Vec<Action>) -> World {
        let mut world = World::new();
        world.deploy(EOA, 100, vec![]);
        world.deploy(A, 10, a_code);
        world.deploy(B, 0, recorder());
        world
    }

    fn storage_of(world: &World, address: Address) -> Vec<(Slot, Word)> {
        world
            .accounts
            .get(&address)
            .map(|a| a.storage.iter().map(|(&k, &v)| (k, v)).collect())
            .unwrap_or_default()
    }

    #[test]
    fn child_context_follows_the_table() {
        let parent = Context {
            address: A,
            code_address: 0x99,
            caller: EOA,
            value: 7,
            is_static: false,
        };
        assert_eq!(
            child_context(&parent, CallKind::Call { value: 5 }, B),
            Context {
                address: B,
                code_address: B,
                caller: A,
                value: 5,
                is_static: false
            }
        );
        assert_eq!(
            child_context(&parent, CallKind::DelegateCall, B),
            Context {
                address: A,
                code_address: B,
                caller: EOA,
                value: 7,
                is_static: false
            }
        );
        assert_eq!(
            child_context(&parent, CallKind::StaticCall, B),
            Context {
                address: B,
                code_address: B,
                caller: A,
                value: 0,
                is_static: true
            }
        );
    }

    #[test]
    fn static_mode_is_inherited_by_every_call_kind() {
        let parent = Context {
            address: A,
            code_address: A,
            caller: EOA,
            value: 0,
            is_static: true,
        };
        assert!(child_context(&parent, CallKind::Call { value: 0 }, B).is_static);
        assert!(child_context(&parent, CallKind::DelegateCall, B).is_static);
        assert!(child_context(&parent, CallKind::StaticCall, B).is_static);
    }

    #[test]
    fn call_runs_the_callee_with_the_caller_contract_as_sender() {
        let mut world = world_with(vec![Action::Call {
            target: B,
            value: 5,
        }]);
        assert_eq!(world.transact(EOA, A, 0), Ok(()));
        assert_eq!(storage_of(&world, B), vec![(0, A), (1, B), (2, 5)]);
        assert_eq!(storage_of(&world, A), vec![]);
        assert_eq!((world.balance_of(A), world.balance_of(B)), (5, 5));
    }

    #[test]
    fn delegatecall_runs_the_callee_code_on_the_callers_storage() {
        let mut world = world_with(vec![Action::DelegateCall { target: B }]);
        assert_eq!(world.transact(EOA, A, 7), Ok(()));
        // msg.sender is still the EOA, address(this) is A, msg.value is the 7 sent to A.
        assert_eq!(storage_of(&world, A), vec![(0, EOA), (1, A), (2, 7)]);
        assert_eq!(storage_of(&world, B), vec![]);
        assert_eq!(world.balance_of(A), 17);
        assert_eq!(world.balance_of(B), 0);
        assert_eq!(world.balance_of(EOA), 93);
    }

    #[test]
    fn delegatecall_chains_keep_the_original_sender() {
        let mut world = world_with(vec![Action::DelegateCall { target: C }]);
        world.deploy(C, 0, vec![Action::DelegateCall { target: B }]);
        assert_eq!(world.transact(EOA, A, 0), Ok(()));
        assert_eq!(storage_of(&world, A), vec![(0, EOA), (1, A), (2, 0)]);
    }

    #[test]
    fn a_call_made_by_delegated_code_spends_the_proxys_balance() {
        // A delegatecalls C; C's code calls B with 3 wei. The wei come from A, and B sees A as sender.
        let mut world = world_with(vec![Action::DelegateCall { target: C }]);
        world.deploy(
            C,
            1000,
            vec![Action::Call {
                target: B,
                value: 3,
            }],
        );
        assert_eq!(world.transact(EOA, A, 0), Ok(()));
        assert_eq!(world.balance_of(A), 7);
        assert_eq!(world.balance_of(C), 1000);
        assert_eq!(storage_of(&world, B), vec![(0, A), (1, B), (2, 3)]);
    }

    #[test]
    fn staticcall_to_a_writer_fails_and_reverts_everything() {
        let mut world = world_with(vec![
            Action::Store { slot: 9, value: 1 },
            Action::StaticCall { target: B },
        ]);
        let before = world.clone();
        assert_eq!(world.transact(EOA, A, 4), Err(CallError::StaticViolation));
        assert_eq!(world, before); // the transferred 4 and the Store are undone
    }

    #[test]
    fn staticcall_to_a_reader_succeeds() {
        let mut world = world_with(vec![Action::StaticCall { target: C }]);
        world.deploy(C, 0, vec![]);
        assert_eq!(world.transact(EOA, A, 0), Ok(()));
        // An address with no account is a call to empty code.
        let mut world = world_with(vec![Action::StaticCall { target: 0x777 }]);
        assert_eq!(world.transact(EOA, A, 0), Ok(()));
    }

    #[test]
    fn the_static_flag_reaches_nested_calls_and_blocks_value_transfers() {
        // A -staticcall-> C -call(value 0)-> B, and B writes.
        let mut world = world_with(vec![Action::StaticCall { target: C }]);
        world.deploy(
            C,
            0,
            vec![Action::Call {
                target: B,
                value: 0,
            }],
        );
        assert_eq!(world.transact(EOA, A, 0), Err(CallError::StaticViolation));
        // A -staticcall-> C, and C sends 1 wei even though it owns plenty.
        let mut world = world_with(vec![Action::StaticCall { target: C }]);
        world.deploy(
            C,
            500,
            vec![Action::Call {
                target: B,
                value: 1,
            }],
        );
        assert_eq!(world.transact(EOA, A, 0), Err(CallError::StaticViolation));
        // A static delegatecall cannot write either.
        let mut world = world_with(vec![Action::StaticCall { target: C }]);
        world.deploy(C, 0, vec![Action::DelegateCall { target: B }]);
        assert_eq!(world.transact(EOA, A, 0), Err(CallError::StaticViolation));
    }

    #[test]
    fn insufficient_balance_reverts_the_transaction() {
        let mut world = world_with(vec![
            Action::Store { slot: 0, value: 1 },
            Action::Call {
                target: B,
                value: 50,
            },
        ]);
        let before = world.clone();
        assert_eq!(
            world.transact(EOA, A, 0),
            Err(CallError::InsufficientBalance)
        );
        assert_eq!(world, before);
        // The top-level transfer is checked too, also for an account that does not exist.
        assert_eq!(
            world.transact(EOA, A, 101),
            Err(CallError::InsufficientBalance)
        );
        assert_eq!(
            world.transact(0x555, A, 1),
            Err(CallError::InsufficientBalance)
        );
        assert_eq!(world, before);
    }

    #[test]
    fn a_transfer_to_a_new_account_creates_it() {
        let mut world = world_with(vec![]);
        assert_eq!(world.transact(EOA, 0x888, 25), Ok(()));
        assert_eq!((world.balance_of(EOA), world.balance_of(0x888)), (75, 25));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every nested call gets a fresh `Context` derived from its parent by a pure function;
the storage and balance owner (`address`) is separate from the code owner (`code_address`),
which is exactly what `delegatecall` changes. Errors bubble up with `?`, and the top level undoes
everything by restoring a snapshot.

**Rust concepts:**
- [`Result` and `?`](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)
  propagate a revert through any call depth.
- [`Clone`](https://doc.rust-lang.org/std/clone/trait.Clone.html) gives a cheap-to-write
  snapshot; assigning `*self = snapshot` restores it.
- [`BTreeMap::entry`](https://doc.rust-lang.org/std/collections/btree_map/struct.BTreeMap.html#method.entry)
  with `or_default()` creates accounts on first use.
- Cloning the code before iterating avoids borrowing `self` immutably while the loop needs
  `&mut self`.

```rust
use std::collections::BTreeMap;

pub type Address = u64;
pub type Slot = u64;
pub type Word = u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Store { slot: Slot, value: Word },
    StoreSender { slot: Slot },
    StoreSelf { slot: Slot },
    StoreValue { slot: Slot },
    Call { target: Address, value: Word },
    DelegateCall { target: Address },
    StaticCall { target: Address },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Account {
    pub balance: Word,
    pub storage: BTreeMap<Slot, Word>,
    pub code: Vec<Action>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Context {
    pub address: Address,
    pub code_address: Address,
    pub caller: Address,
    pub value: Word,
    pub is_static: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallKind {
    Call { value: Word },
    DelegateCall,
    StaticCall,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CallError {
    StaticViolation,
    InsufficientBalance,
}

pub fn child_context(parent: &Context, kind: CallKind, target: Address) -> Context {
    match kind {
        CallKind::Call { value } => Context {
            address: target,
            code_address: target,
            caller: parent.address,
            value,
            is_static: parent.is_static,
        },
        CallKind::DelegateCall => Context {
            address: parent.address,
            code_address: target,
            caller: parent.caller,
            value: parent.value,
            is_static: parent.is_static,
        },
        CallKind::StaticCall => Context {
            address: target,
            code_address: target,
            caller: parent.address,
            value: 0,
            is_static: true,
        },
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct World {
    pub accounts: BTreeMap<Address, Account>,
}

impl World {
    pub fn new() -> World {
        World::default()
    }

    /// Creates or replaces an account with this balance, empty storage and this code.
    pub fn deploy(&mut self, address: Address, balance: Word, code: Vec<Action>) {
        self.accounts.insert(
            address,
            Account {
                balance,
                storage: BTreeMap::new(),
                code,
            },
        );
    }

    pub fn balance_of(&self, address: Address) -> Word {
        self.accounts.get(&address).map_or(0, |a| a.balance)
    }

    pub fn storage_at(&self, address: Address, slot: Slot) -> Word {
        self.accounts
            .get(&address)
            .and_then(|a| a.storage.get(&slot))
            .copied()
            .unwrap_or(0)
    }

    fn transfer(&mut self, from: Address, to: Address, value: Word) -> Result<(), CallError> {
        if self.balance_of(from) < value {
            return Err(CallError::InsufficientBalance);
        }
        self.accounts.entry(from).or_default().balance -= value;
        self.accounts.entry(to).or_default().balance += value;
        Ok(())
    }

    fn store(&mut self, ctx: &Context, slot: Slot, value: Word) -> Result<(), CallError> {
        if ctx.is_static {
            return Err(CallError::StaticViolation);
        }
        self.accounts
            .entry(ctx.address)
            .or_default()
            .storage
            .insert(slot, value);
        Ok(())
    }

    fn run(&mut self, ctx: &Context) -> Result<(), CallError> {
        let code = self
            .accounts
            .get(&ctx.code_address)
            .map(|account| account.code.clone())
            .unwrap_or_default();
        for action in code {
            match action {
                Action::Store { slot, value } => self.store(ctx, slot, value)?,
                Action::StoreSender { slot } => self.store(ctx, slot, ctx.caller)?,
                Action::StoreSelf { slot } => self.store(ctx, slot, ctx.address)?,
                Action::StoreValue { slot } => self.store(ctx, slot, ctx.value)?,
                Action::Call { target, value } => {
                    if ctx.is_static && value > 0 {
                        return Err(CallError::StaticViolation);
                    }
                    self.transfer(ctx.address, target, value)?;
                    let child = child_context(ctx, CallKind::Call { value }, target);
                    self.run(&child)?;
                }
                Action::DelegateCall { target } => {
                    let child = child_context(ctx, CallKind::DelegateCall, target);
                    self.run(&child)?;
                }
                Action::StaticCall { target } => {
                    let child = child_context(ctx, CallKind::StaticCall, target);
                    self.run(&child)?;
                }
            }
        }
        Ok(())
    }

    pub fn transact(&mut self, from: Address, to: Address, value: Word) -> Result<(), CallError> {
        let snapshot = self.clone();
        let result = self.transfer(from, to, value).and_then(|()| {
            let ctx = Context {
                address: to,
                code_address: to,
                caller: from,
                value,
                is_static: false,
            };
            self.run(&ctx)
        });
        if result.is_err() {
            *self = snapshot;
        }
        result
    }
}
```

Full tested solution: [`src/solutions/p0724_call_context_simulator.rs`](../src/solutions/p0724_call_context_simulator.rs)

</details>
