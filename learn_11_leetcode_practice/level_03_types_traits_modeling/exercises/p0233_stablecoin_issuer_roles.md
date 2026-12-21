# Problem 0233: Stablecoin Issuer Roles

- **Difficulty:** Medium
- **Topics:** role-based access, enums with data, `Result` and early returns, `HashMap`/`HashSet` state, check order, invariants
- **Source:** Original · [Circle FiatTokenV1 (stablecoin-evm)](https://github.com/circlefin/stablecoin-evm/blob/master/contracts/v1/FiatTokenV1.sol), [Rust Book 6.1](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html)

## Real-world context

**From job descriptions:** a DeFi back-end role asks for "Experience with cross-chain bridges, stablecoin or tokenised-asset flows"
([Blockchain.com: Rust & DeFi Back-End Engineer, Trading Execution](https://job-boards.greenhouse.io/blockchain/jobs/8476428)).

A stablecoin issuer runs a service next to its token contract. The service decides who may
mint and how much, who can freeze the token or a wallet, and it refuses to mint more than the
reserves its accountants have attested. Each of those decisions is a permission check with a
precise error, and the order of the checks decides which error an operator sees.

## Problem

Model the issuer side of a fiat-backed stablecoin. The roles follow Circle's open-source
`FiatToken` (the contract family used by Circle's stablecoins); that contract calls the last role `blacklister`. Amounts
are `u64` in the smallest unit (6 decimals, so `1_000_000` is one coin). Addresses are 20
bytes. Already written: `Address`, `ZERO_ADDRESS`, and these types.

```text
pub enum Role { MasterMinter, Pauser, Blocklister }       // the owner is separate and fixed at creation

pub enum IssuerError {
    Paused, NotOwner, MissingRole(Role), NotMinter, Blocklisted(Address), ZeroAddress, ZeroAmount,
    ExceedsMinterAllowance { allowance: u64, requested: u64 },
    ExceedsAttestedReserves { headroom: u64, requested: u64 },
    InsufficientBalance { balance: u64, requested: u64 },
}
```

Implement `StablecoinIssuer`. The starter struct is empty: declare its private fields yourself.
In `new(owner, master_minter, pauser, blocklister)` the token is
not paused, nothing is minted and `attested_reserves` is `0`. Every operation takes the
`caller` first (like `msg.sender`).

| Method | Who may call | Checks, in this order (first failure wins) | Effect |
| --- | --- | --- | --- |
| `assign_role(caller, role, holder)` | owner | `NotOwner`; `ZeroAddress` if `holder` is zero | `holder` takes the role |
| `attest_reserves(caller, reserves)` | owner | `NotOwner` | sets `attested_reserves` (replaces the old value, may go down) |
| `configure_minter(caller, minter, allowance)` | master minter | `Paused`; `MissingRole(MasterMinter)` | `minter` is a minter with exactly `allowance` left (replaces any old allowance) |
| `remove_minter(caller, minter)` | master minter | `MissingRole(MasterMinter)` (works while paused) | `minter` is no longer a minter; removing a non-minter is fine |
| `mint(caller, to, amount)` | minter | `Paused`; `NotMinter`; `Blocklisted(caller)`; `Blocklisted(to)`; `ZeroAddress` if `to` is zero; `ZeroAmount`; `ExceedsMinterAllowance { allowance, requested }`; `ExceedsAttestedReserves { headroom, requested }` | `to` gets `amount`, supply grows, the minter's allowance shrinks |
| `burn(caller, amount)` | minter | `Paused`; `NotMinter`; `Blocklisted(caller)`; `ZeroAmount`; `InsufficientBalance { balance, requested }` | burns from the caller's own balance, supply shrinks, the allowance is unchanged |
| `transfer(from, to, amount)` | anyone | `Paused`; `Blocklisted(from)`; `Blocklisted(to)`; `ZeroAddress` if `to` is zero; `InsufficientBalance` | moves `amount` (`0` is allowed) |
| `pause(caller)` / `unpause(caller)` | pauser | `MissingRole(Pauser)` | sets the flag (repeating is fine) |
| `blocklist(caller, account)` / `unblocklist(caller, account)` | blocklister | `MissingRole(Blocklister)` (works while paused) | adds or removes `account` (repeating is fine) |

The reserve rule: `headroom = attested_reserves - total_supply`, never below `0`. A mint of more
than `headroom` is rejected with the headroom in the error. A rejected call changes nothing.

Views: `role_holder(role) -> Address`, `balance_of(&Address) -> u64`, `total_supply() -> u64`,
`attested_reserves() -> u64`, `mint_headroom() -> u64`, `minter_allowance(&Address) ->
Option<u64>` (`None` when the address is not a minter; `Some(0)` for a minter that used its whole
allowance), `is_blocklisted(&Address) -> bool`, `is_paused() -> bool`.

## Examples

```text
new(owner, master, pauser, blocker);  attest_reserves(owner, 1_000_000_000)     // 1000 coins attested
configure_minter(master, minter, 600_000_000)

mint(minter, alice, 250_000_000)  -> Ok       supply 250_000_000, allowance Some(350_000_000), headroom 750_000_000
mint(minter, alice, 400_000_000)  -> Err(ExceedsMinterAllowance { allowance: 350_000_000, requested: 400_000_000 })

configure_minter(master, minter, 900_000_000)   // allowance is replaced, not added
mint(minter, bob, 800_000_000)    -> Err(ExceedsAttestedReserves { headroom: 750_000_000, requested: 800_000_000 })
mint(minter, bob, 750_000_000)    -> Ok       supply 1_000_000_000, headroom 0

pause(pauser) then mint(stranger, alice, 0) -> Err(Paused)    // the pause check comes before everything else
```

## Constraints

- `attested_reserves`, balances and allowances can be as large as `u64::MAX`; no call may overflow
  or panic (compute the headroom with a subtraction that cannot go below `0`).
- There is one holder per role at a time. Changing a role holder takes effect immediately for
  later calls.
- Accounts are not created by looking them up: an unknown address has balance `0`.

## Hints

1. Keep the minters in one `HashMap<Address, u64>` from minter to remaining allowance. Being a
   key means "is a minter", so a minter with `0` left is still a minter.
2. Small private helpers (`require_not_paused`, `require_role`, `require_not_blocklisted`) turn
   each row of the table into one line with `?`.
3. Do the reserve check as `amount > attested_reserves.saturating_sub(total_supply)`. Adding
   `total_supply + amount` can overflow when the reserves are near `u64::MAX`.

## Starter code

Write your code in [`src/practice/p0233_stablecoin_issuer_roles.rs`](../src/practice/p0233_stablecoin_issuer_roles.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0233
```

```rust
use std::collections::{HashMap, HashSet};

pub type Address = [u8; 20];

pub const ZERO_ADDRESS: Address = [0; 20];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    MasterMinter,
    Pauser,
    Blocklister,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssuerError {
    Paused,
    NotOwner,
    MissingRole(Role),
    NotMinter,
    Blocklisted(Address),
    ZeroAddress,
    ZeroAmount,
    ExceedsMinterAllowance { allowance: u64, requested: u64 },
    ExceedsAttestedReserves { headroom: u64, requested: u64 },
    InsufficientBalance { balance: u64, requested: u64 },
}

pub struct StablecoinIssuer {}

impl StablecoinIssuer {
    pub fn new(
        owner: Address,
        master_minter: Address,
        pauser: Address,
        blocklister: Address,
    ) -> Self {
        todo!("Write your solution here")
    }

    pub fn role_holder(&self, role: Role) -> Address {
        todo!("Write your solution here")
    }

    pub fn balance_of(&self, account: &Address) -> u64 {
        todo!("Write your solution here")
    }

    pub fn total_supply(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn attested_reserves(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn mint_headroom(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn minter_allowance(&self, minter: &Address) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn is_blocklisted(&self, account: &Address) -> bool {
        todo!("Write your solution here")
    }

    pub fn is_paused(&self) -> bool {
        todo!("Write your solution here")
    }

    pub fn assign_role(
        &mut self,
        caller: Address,
        role: Role,
        holder: Address,
    ) -> Result<(), IssuerError> {
        todo!("Write your solution here")
    }

    pub fn attest_reserves(&mut self, caller: Address, reserves: u64) -> Result<(), IssuerError> {
        todo!("Write your solution here")
    }

    pub fn configure_minter(
        &mut self,
        caller: Address,
        minter: Address,
        allowance: u64,
    ) -> Result<(), IssuerError> {
        todo!("Write your solution here")
    }

    pub fn remove_minter(&mut self, caller: Address, minter: Address) -> Result<(), IssuerError> {
        todo!("Write your solution here")
    }

    pub fn mint(&mut self, caller: Address, to: Address, amount: u64) -> Result<(), IssuerError> {
        todo!("Write your solution here")
    }

    pub fn burn(&mut self, caller: Address, amount: u64) -> Result<(), IssuerError> {
        todo!("Write your solution here")
    }

    pub fn transfer(&mut self, from: Address, to: Address, amount: u64) -> Result<(), IssuerError> {
        todo!("Write your solution here")
    }

    pub fn pause(&mut self, caller: Address) -> Result<(), IssuerError> {
        todo!("Write your solution here")
    }

    pub fn unpause(&mut self, caller: Address) -> Result<(), IssuerError> {
        todo!("Write your solution here")
    }

    pub fn blocklist(&mut self, caller: Address, account: Address) -> Result<(), IssuerError> {
        todo!("Write your solution here")
    }

    pub fn unblocklist(&mut self, caller: Address, account: Address) -> Result<(), IssuerError> {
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

    const OWNER: Address = [0x01; 20];
    const MASTER: Address = [0x02; 20];
    const PAUSER: Address = [0x03; 20];
    const BLOCKER: Address = [0x04; 20];
    const MINTER: Address = [0x05; 20];
    const ALICE: Address = [0xA1; 20];
    const BOB: Address = [0xB0; 20];
    const STRANGER: Address = [0x99; 20];

    const COIN: u64 = 1_000_000;

    fn bare() -> StablecoinIssuer {
        StablecoinIssuer::new(OWNER, MASTER, PAUSER, BLOCKER)
    }

    /// 1000 coins attested, one minter with 600 coins of allowance.
    fn issuer() -> StablecoinIssuer {
        let mut issuer = bare();
        issuer.attest_reserves(OWNER, 1_000 * COIN).unwrap();
        issuer.configure_minter(MASTER, MINTER, 600 * COIN).unwrap();
        issuer
    }

    #[test]
    fn new_issuer_starts_empty_and_unpaused() {
        let issuer = bare();
        assert_eq!(issuer.role_holder(Role::MasterMinter), MASTER);
        assert_eq!(issuer.role_holder(Role::Pauser), PAUSER);
        assert_eq!(issuer.role_holder(Role::Blocklister), BLOCKER);
        assert_eq!(issuer.total_supply(), 0);
        assert_eq!(issuer.attested_reserves(), 0);
        assert_eq!(issuer.mint_headroom(), 0);
        assert!(!issuer.is_paused());
        assert_eq!(issuer.minter_allowance(&MINTER), None);
        assert_eq!(issuer.balance_of(&ALICE), 0);
        assert!(!issuer.is_blocklisted(&ALICE));
    }

    #[test]
    fn owner_assigns_roles_and_the_old_holder_loses_them() {
        let mut issuer = issuer();
        assert_eq!(
            issuer.assign_role(MASTER, Role::Pauser, STRANGER),
            Err(IssuerError::NotOwner)
        );
        assert_eq!(
            issuer.assign_role(OWNER, Role::Pauser, ZERO_ADDRESS),
            Err(IssuerError::ZeroAddress)
        );
        assert_eq!(issuer.role_holder(Role::Pauser), PAUSER);
        assert_eq!(
            issuer.assign_role(OWNER, Role::MasterMinter, STRANGER),
            Ok(())
        );
        assert_eq!(issuer.role_holder(Role::MasterMinter), STRANGER);
        assert_eq!(
            issuer.configure_minter(MASTER, BOB, 1),
            Err(IssuerError::MissingRole(Role::MasterMinter))
        );
        assert_eq!(issuer.configure_minter(STRANGER, BOB, 1), Ok(()));
    }

    #[test]
    fn only_the_owner_attests_reserves_and_they_can_go_down() {
        let mut issuer = issuer();
        assert_eq!(
            issuer.attest_reserves(MASTER, 5),
            Err(IssuerError::NotOwner)
        );
        assert_eq!(issuer.attested_reserves(), 1_000 * COIN);
        issuer.mint(MINTER, ALICE, 300 * COIN).unwrap();
        assert_eq!(issuer.attest_reserves(OWNER, 200 * COIN), Ok(()));
        // supply (300) is above the attested reserves (200): headroom is 0, not an underflow
        assert_eq!(issuer.mint_headroom(), 0);
        assert_eq!(issuer.total_supply(), 300 * COIN);
    }

    #[test]
    fn configure_minter_replaces_the_allowance_and_checks_pause_first() {
        let mut issuer = issuer();
        assert_eq!(issuer.minter_allowance(&MINTER), Some(600 * COIN));
        issuer.configure_minter(MASTER, MINTER, 100 * COIN).unwrap();
        assert_eq!(issuer.minter_allowance(&MINTER), Some(100 * COIN));
        issuer.pause(PAUSER).unwrap();
        // a stranger gets Paused, not MissingRole, while the token is paused
        assert_eq!(
            issuer.configure_minter(STRANGER, BOB, 1),
            Err(IssuerError::Paused)
        );
        assert_eq!(
            issuer.configure_minter(MASTER, BOB, 1),
            Err(IssuerError::Paused)
        );
        issuer.unpause(PAUSER).unwrap();
        assert_eq!(
            issuer.configure_minter(STRANGER, BOB, 1),
            Err(IssuerError::MissingRole(Role::MasterMinter))
        );
    }

    #[test]
    fn remove_minter_works_while_paused_and_turns_the_minter_off() {
        let mut issuer = issuer();
        issuer.pause(PAUSER).unwrap();
        assert_eq!(
            issuer.remove_minter(STRANGER, MINTER),
            Err(IssuerError::MissingRole(Role::MasterMinter))
        );
        assert_eq!(issuer.remove_minter(MASTER, MINTER), Ok(()));
        assert_eq!(issuer.remove_minter(MASTER, STRANGER), Ok(()));
        assert_eq!(issuer.minter_allowance(&MINTER), None);
        issuer.unpause(PAUSER).unwrap();
        assert_eq!(
            issuer.mint(MINTER, ALICE, COIN),
            Err(IssuerError::NotMinter)
        );
    }

    #[test]
    fn mint_credits_the_recipient_and_shrinks_the_allowance() {
        let mut issuer = issuer();
        assert_eq!(issuer.mint(MINTER, ALICE, 250 * COIN), Ok(()));
        assert_eq!(issuer.balance_of(&ALICE), 250 * COIN);
        assert_eq!(issuer.total_supply(), 250 * COIN);
        assert_eq!(issuer.minter_allowance(&MINTER), Some(350 * COIN));
        assert_eq!(issuer.mint_headroom(), 750 * COIN);
        assert_eq!(
            issuer.mint(MINTER, ALICE, 400 * COIN),
            Err(IssuerError::ExceedsMinterAllowance {
                allowance: 350 * COIN,
                requested: 400 * COIN
            })
        );
    }

    #[test]
    fn mint_checks_follow_the_documented_order() {
        let mut issuer = issuer();
        // not a minter
        assert_eq!(
            issuer.mint(STRANGER, ALICE, COIN),
            Err(IssuerError::NotMinter)
        );
        // blocklisted minter beats blocklisted recipient
        issuer.blocklist(BLOCKER, MINTER).unwrap();
        issuer.blocklist(BLOCKER, ALICE).unwrap();
        assert_eq!(
            issuer.mint(MINTER, ALICE, COIN),
            Err(IssuerError::Blocklisted(MINTER))
        );
        issuer.unblocklist(BLOCKER, MINTER).unwrap();
        assert_eq!(
            issuer.mint(MINTER, ALICE, COIN),
            Err(IssuerError::Blocklisted(ALICE))
        );
        issuer.unblocklist(BLOCKER, ALICE).unwrap();
        // zero address beats zero amount, which beats the limits
        assert_eq!(
            issuer.mint(MINTER, ZERO_ADDRESS, u64::MAX),
            Err(IssuerError::ZeroAddress)
        );
        assert_eq!(issuer.mint(MINTER, ALICE, 0), Err(IssuerError::ZeroAmount));
        // allowance (600) is reported before the reserves (1000)
        assert_eq!(
            issuer.mint(MINTER, ALICE, 2_000 * COIN),
            Err(IssuerError::ExceedsMinterAllowance {
                allowance: 600 * COIN,
                requested: 2_000 * COIN
            })
        );
        // and pause beats everything
        issuer.pause(PAUSER).unwrap();
        assert_eq!(
            issuer.mint(STRANGER, ZERO_ADDRESS, 0),
            Err(IssuerError::Paused)
        );
        assert_eq!(issuer.total_supply(), 0);
    }

    #[test]
    fn minter_with_an_exhausted_allowance_is_still_a_minter() {
        let mut issuer = issuer();
        issuer.mint(MINTER, ALICE, 600 * COIN).unwrap();
        assert_eq!(issuer.minter_allowance(&MINTER), Some(0));
        assert_eq!(
            issuer.mint(MINTER, ALICE, 1),
            Err(IssuerError::ExceedsMinterAllowance {
                allowance: 0,
                requested: 1
            })
        );
    }

    #[test]
    fn minting_never_exceeds_attested_reserves() {
        let mut issuer = issuer();
        issuer.configure_minter(MASTER, MINTER, 900 * COIN).unwrap();
        issuer.mint(MINTER, ALICE, 250 * COIN).unwrap();
        issuer.configure_minter(MASTER, MINTER, 900 * COIN).unwrap();
        assert_eq!(
            issuer.mint(MINTER, BOB, 800 * COIN),
            Err(IssuerError::ExceedsAttestedReserves {
                headroom: 750 * COIN,
                requested: 800 * COIN
            })
        );
        // the rejected call did not use up any allowance
        assert_eq!(issuer.minter_allowance(&MINTER), Some(900 * COIN));
        assert_eq!(issuer.mint(MINTER, BOB, 750 * COIN), Ok(()));
        assert_eq!(issuer.total_supply(), 1_000 * COIN);
        assert_eq!(issuer.mint_headroom(), 0);
        assert_eq!(
            issuer.mint(MINTER, BOB, 1),
            Err(IssuerError::ExceedsAttestedReserves {
                headroom: 0,
                requested: 1
            })
        );
        // a new attestation opens new headroom
        issuer.attest_reserves(OWNER, 1_010 * COIN).unwrap();
        assert_eq!(issuer.mint(MINTER, BOB, 10 * COIN), Ok(()));
    }

    #[test]
    fn reserve_check_does_not_overflow_near_u64_max() {
        let mut issuer = bare();
        issuer.attest_reserves(OWNER, u64::MAX).unwrap();
        issuer.configure_minter(MASTER, MINTER, u64::MAX).unwrap();
        issuer.mint(MINTER, ALICE, u64::MAX - 1).unwrap();
        issuer.configure_minter(MASTER, MINTER, u64::MAX).unwrap();
        assert_eq!(
            issuer.mint(MINTER, ALICE, 2),
            Err(IssuerError::ExceedsAttestedReserves {
                headroom: 1,
                requested: 2
            })
        );
        assert_eq!(issuer.mint(MINTER, ALICE, 1), Ok(()));
        assert_eq!(issuer.balance_of(&ALICE), u64::MAX);
        assert_eq!(issuer.total_supply(), u64::MAX);
    }

    #[test]
    fn burn_frees_headroom_and_leaves_the_allowance_alone() {
        let mut issuer = issuer();
        issuer.mint(MINTER, MINTER, 500 * COIN).unwrap();
        assert_eq!(issuer.minter_allowance(&MINTER), Some(100 * COIN));
        assert_eq!(issuer.burn(MINTER, 200 * COIN), Ok(()));
        assert_eq!(issuer.balance_of(&MINTER), 300 * COIN);
        assert_eq!(issuer.total_supply(), 300 * COIN);
        assert_eq!(issuer.mint_headroom(), 700 * COIN);
        assert_eq!(issuer.minter_allowance(&MINTER), Some(100 * COIN));
    }

    #[test]
    fn burn_rejections_follow_the_documented_order() {
        let mut issuer = issuer();
        issuer.mint(MINTER, MINTER, 10 * COIN).unwrap();
        assert_eq!(issuer.burn(STRANGER, COIN), Err(IssuerError::NotMinter));
        assert_eq!(issuer.burn(MINTER, 0), Err(IssuerError::ZeroAmount));
        assert_eq!(
            issuer.burn(MINTER, 11 * COIN),
            Err(IssuerError::InsufficientBalance {
                balance: 10 * COIN,
                requested: 11 * COIN
            })
        );
        issuer.blocklist(BLOCKER, MINTER).unwrap();
        assert_eq!(
            issuer.burn(MINTER, COIN),
            Err(IssuerError::Blocklisted(MINTER))
        );
        issuer.pause(PAUSER).unwrap();
        assert_eq!(issuer.burn(MINTER, COIN), Err(IssuerError::Paused));
        assert_eq!(issuer.total_supply(), 10 * COIN);
    }

    #[test]
    fn transfer_checks_follow_the_documented_order() {
        let mut issuer = issuer();
        issuer.mint(MINTER, ALICE, 100 * COIN).unwrap();
        assert_eq!(issuer.transfer(ALICE, BOB, 40 * COIN), Ok(()));
        assert_eq!(issuer.balance_of(&ALICE), 60 * COIN);
        assert_eq!(issuer.balance_of(&BOB), 40 * COIN);
        assert_eq!(issuer.transfer(ALICE, BOB, 0), Ok(()));
        assert_eq!(
            issuer.transfer(ALICE, ZERO_ADDRESS, COIN),
            Err(IssuerError::ZeroAddress)
        );
        assert_eq!(
            issuer.transfer(ALICE, BOB, 61 * COIN),
            Err(IssuerError::InsufficientBalance {
                balance: 60 * COIN,
                requested: 61 * COIN
            })
        );
        issuer.blocklist(BLOCKER, BOB).unwrap();
        issuer.blocklist(BLOCKER, ALICE).unwrap();
        assert_eq!(
            issuer.transfer(ALICE, BOB, COIN),
            Err(IssuerError::Blocklisted(ALICE))
        );
        issuer.unblocklist(BLOCKER, ALICE).unwrap();
        assert_eq!(
            issuer.transfer(ALICE, BOB, COIN),
            Err(IssuerError::Blocklisted(BOB))
        );
        // a blocklisted wallet cannot send either
        assert_eq!(
            issuer.transfer(BOB, ALICE, COIN),
            Err(IssuerError::Blocklisted(BOB))
        );
        issuer.pause(PAUSER).unwrap();
        assert_eq!(issuer.transfer(ALICE, BOB, COIN), Err(IssuerError::Paused));
        assert_eq!(issuer.balance_of(&ALICE), 60 * COIN);
        assert_eq!(issuer.balance_of(&BOB), 40 * COIN);
    }

    #[test]
    fn only_the_pauser_pauses_and_unpauses() {
        let mut issuer = issuer();
        assert_eq!(
            issuer.pause(OWNER),
            Err(IssuerError::MissingRole(Role::Pauser))
        );
        assert!(!issuer.is_paused());
        assert_eq!(issuer.pause(PAUSER), Ok(()));
        assert_eq!(issuer.pause(PAUSER), Ok(()));
        assert!(issuer.is_paused());
        assert_eq!(
            issuer.unpause(MASTER),
            Err(IssuerError::MissingRole(Role::Pauser))
        );
        assert!(issuer.is_paused());
        assert_eq!(issuer.unpause(PAUSER), Ok(()));
        assert!(!issuer.is_paused());
    }

    #[test]
    fn only_the_blocklister_edits_the_blocklist_even_while_paused() {
        let mut issuer = issuer();
        assert_eq!(
            issuer.blocklist(PAUSER, ALICE),
            Err(IssuerError::MissingRole(Role::Blocklister))
        );
        assert!(!issuer.is_blocklisted(&ALICE));
        issuer.pause(PAUSER).unwrap();
        assert_eq!(issuer.blocklist(BLOCKER, ALICE), Ok(()));
        assert_eq!(issuer.blocklist(BLOCKER, ALICE), Ok(()));
        assert!(issuer.is_blocklisted(&ALICE));
        assert_eq!(
            issuer.unblocklist(PAUSER, ALICE),
            Err(IssuerError::MissingRole(Role::Blocklister))
        );
        assert_eq!(issuer.unblocklist(BLOCKER, ALICE), Ok(()));
        assert!(!issuer.is_blocklisted(&ALICE));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the contract's modifiers become small helper functions that return
`Result<(), IssuerError>`, and each operation calls them with `?` in the documented order. The
issuer-specific reserve check comes last, after the allowance check, so the operator sees the
error of the more specific limit first.

**Rust concepts:**
- [Enums with data](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html) make errors
  carry the numbers that explain them (`allowance`, `headroom`), not just a message.
- `Option` from `HashMap::get` separates "not a minter" from "minter with allowance 0"; `ok_or`
  converts it into the right error.
- Every check happens before the first mutation, so a rejected call leaves the state untouched
  without any rollback code.
- `u64::saturating_sub` computes the headroom without a branch; the supply can exceed the
  attested reserves after `attest_reserves` lowers them.
- The sums `total_supply + amount` and `balance + amount` cannot overflow once
  `amount <= headroom`, because every balance is at most `total_supply`.

```rust
use std::collections::{HashMap, HashSet};

pub type Address = [u8; 20];

pub const ZERO_ADDRESS: Address = [0; 20];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    MasterMinter,
    Pauser,
    Blocklister,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssuerError {
    Paused,
    NotOwner,
    MissingRole(Role),
    NotMinter,
    Blocklisted(Address),
    ZeroAddress,
    ZeroAmount,
    ExceedsMinterAllowance { allowance: u64, requested: u64 },
    ExceedsAttestedReserves { headroom: u64, requested: u64 },
    InsufficientBalance { balance: u64, requested: u64 },
}

pub struct StablecoinIssuer {
    owner: Address,
    master_minter: Address,
    pauser: Address,
    blocklister: Address,
    minters: HashMap<Address, u64>,
    blocklisted: HashSet<Address>,
    balances: HashMap<Address, u64>,
    total_supply: u64,
    attested_reserves: u64,
    paused: bool,
}

impl StablecoinIssuer {
    fn require_not_paused(&self) -> Result<(), IssuerError> {
        if self.paused {
            Err(IssuerError::Paused)
        } else {
            Ok(())
        }
    }

    fn require_owner(&self, caller: Address) -> Result<(), IssuerError> {
        if caller == self.owner {
            Ok(())
        } else {
            Err(IssuerError::NotOwner)
        }
    }

    fn require_role(&self, caller: Address, role: Role) -> Result<(), IssuerError> {
        if caller == self.role_holder(role) {
            Ok(())
        } else {
            Err(IssuerError::MissingRole(role))
        }
    }

    fn require_not_blocklisted(&self, account: Address) -> Result<(), IssuerError> {
        if self.blocklisted.contains(&account) {
            Err(IssuerError::Blocklisted(account))
        } else {
            Ok(())
        }
    }

    fn require_minter(&self, caller: Address) -> Result<u64, IssuerError> {
        self.minters
            .get(&caller)
            .copied()
            .ok_or(IssuerError::NotMinter)
    }

    pub fn new(
        owner: Address,
        master_minter: Address,
        pauser: Address,
        blocklister: Address,
    ) -> Self {
        StablecoinIssuer {
            owner,
            master_minter,
            pauser,
            blocklister,
            minters: HashMap::new(),
            blocklisted: HashSet::new(),
            balances: HashMap::new(),
            total_supply: 0,
            attested_reserves: 0,
            paused: false,
        }
    }

    pub fn role_holder(&self, role: Role) -> Address {
        match role {
            Role::MasterMinter => self.master_minter,
            Role::Pauser => self.pauser,
            Role::Blocklister => self.blocklister,
        }
    }

    pub fn balance_of(&self, account: &Address) -> u64 {
        self.balances.get(account).copied().unwrap_or(0)
    }

    pub fn total_supply(&self) -> u64 {
        self.total_supply
    }

    pub fn attested_reserves(&self) -> u64 {
        self.attested_reserves
    }

    pub fn mint_headroom(&self) -> u64 {
        self.attested_reserves.saturating_sub(self.total_supply)
    }

    pub fn minter_allowance(&self, minter: &Address) -> Option<u64> {
        self.minters.get(minter).copied()
    }

    pub fn is_blocklisted(&self, account: &Address) -> bool {
        self.blocklisted.contains(account)
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn assign_role(
        &mut self,
        caller: Address,
        role: Role,
        holder: Address,
    ) -> Result<(), IssuerError> {
        self.require_owner(caller)?;
        if holder == ZERO_ADDRESS {
            return Err(IssuerError::ZeroAddress);
        }
        match role {
            Role::MasterMinter => self.master_minter = holder,
            Role::Pauser => self.pauser = holder,
            Role::Blocklister => self.blocklister = holder,
        }
        Ok(())
    }

    pub fn attest_reserves(&mut self, caller: Address, reserves: u64) -> Result<(), IssuerError> {
        self.require_owner(caller)?;
        self.attested_reserves = reserves;
        Ok(())
    }

    pub fn configure_minter(
        &mut self,
        caller: Address,
        minter: Address,
        allowance: u64,
    ) -> Result<(), IssuerError> {
        self.require_not_paused()?;
        self.require_role(caller, Role::MasterMinter)?;
        self.minters.insert(minter, allowance);
        Ok(())
    }

    pub fn remove_minter(&mut self, caller: Address, minter: Address) -> Result<(), IssuerError> {
        self.require_role(caller, Role::MasterMinter)?;
        self.minters.remove(&minter);
        Ok(())
    }

    pub fn mint(&mut self, caller: Address, to: Address, amount: u64) -> Result<(), IssuerError> {
        self.require_not_paused()?;
        let allowance = self.require_minter(caller)?;
        self.require_not_blocklisted(caller)?;
        self.require_not_blocklisted(to)?;
        if to == ZERO_ADDRESS {
            return Err(IssuerError::ZeroAddress);
        }
        if amount == 0 {
            return Err(IssuerError::ZeroAmount);
        }
        if amount > allowance {
            return Err(IssuerError::ExceedsMinterAllowance {
                allowance,
                requested: amount,
            });
        }
        let headroom = self.mint_headroom();
        if amount > headroom {
            return Err(IssuerError::ExceedsAttestedReserves {
                headroom,
                requested: amount,
            });
        }
        // amount <= headroom, so neither sum can overflow
        self.minters.insert(caller, allowance - amount);
        self.total_supply += amount;
        *self.balances.entry(to).or_insert(0) += amount;
        Ok(())
    }

    pub fn burn(&mut self, caller: Address, amount: u64) -> Result<(), IssuerError> {
        self.require_not_paused()?;
        self.require_minter(caller)?;
        self.require_not_blocklisted(caller)?;
        if amount == 0 {
            return Err(IssuerError::ZeroAmount);
        }
        let balance = self.balance_of(&caller);
        if amount > balance {
            return Err(IssuerError::InsufficientBalance {
                balance,
                requested: amount,
            });
        }
        self.balances.insert(caller, balance - amount);
        self.total_supply -= amount;
        Ok(())
    }

    pub fn transfer(&mut self, from: Address, to: Address, amount: u64) -> Result<(), IssuerError> {
        self.require_not_paused()?;
        self.require_not_blocklisted(from)?;
        self.require_not_blocklisted(to)?;
        if to == ZERO_ADDRESS {
            return Err(IssuerError::ZeroAddress);
        }
        let balance = self.balance_of(&from);
        if amount > balance {
            return Err(IssuerError::InsufficientBalance {
                balance,
                requested: amount,
            });
        }
        *self.balances.entry(from).or_insert(0) -= amount;
        *self.balances.entry(to).or_insert(0) += amount;
        Ok(())
    }

    pub fn pause(&mut self, caller: Address) -> Result<(), IssuerError> {
        self.require_role(caller, Role::Pauser)?;
        self.paused = true;
        Ok(())
    }

    pub fn unpause(&mut self, caller: Address) -> Result<(), IssuerError> {
        self.require_role(caller, Role::Pauser)?;
        self.paused = false;
        Ok(())
    }

    pub fn blocklist(&mut self, caller: Address, account: Address) -> Result<(), IssuerError> {
        self.require_role(caller, Role::Blocklister)?;
        self.blocklisted.insert(account);
        Ok(())
    }

    pub fn unblocklist(&mut self, caller: Address, account: Address) -> Result<(), IssuerError> {
        self.require_role(caller, Role::Blocklister)?;
        self.blocklisted.remove(&account);
        Ok(())
    }
}
```

Full tested solution: [`src/solutions/p0233_stablecoin_issuer_roles.rs`](../src/solutions/p0233_stablecoin_issuer_roles.rs)

</details>
