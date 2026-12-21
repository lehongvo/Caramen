# Problem 1350: Capstone, a Time-Boxed Audit of a Stake Pool

- **Difficulty:** Hard
- **Topics:** auditing a Rust model of a program, proof-of-concept scripts as `fn` pointers, structured findings, the severity matrix of problem 1341
- **Source:** Original · [Solana common pitfalls (Neodyme)](https://blog.neodyme.io/posts/solana_common_pitfalls/), [OpenZeppelin ERC-4626: inflation attack](https://docs.openzeppelin.com/contracts/5.x/erc4626), [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints), [The Rust Book 19.5](https://doc.rust-lang.org/book/ch19-05-advanced-functions-and-closures.html)

## Real-world context

**From job descriptions:** CertiK's Blockchain Security Expert role on the security audit track asks for someone who "Can write and deploy smart contracts/blockchain infrastructure and write tests with frameworks." ([CertiK: Blockchain Security Expert, Security Audit Track](https://jobs.lever.co/certik/d3b215da-1367-4a98-9fcf-4a63249125da)).

An audit ends in findings that each carry a proof: a script that runs the attack on the
vulnerable code, and the same script failing once the fix is in. This capstone asks for that in
one sitting, on a program small enough to read in a few minutes.

## Problem

**Time box:** 60 minutes. Read the program model below the statement once, list what each
handler is supposed to do, find the bugs, then write the report.

The code defines `Pool`, a Rust model of a Solana staking pool. Accounts are passed to the
handlers as `Acct { key, is_signer }`, like the accounts of an instruction. Lamports sit in
`wallets`; the pool keeps a vault, a reward vault and a fee account. **What each handler is
meant to do** (the specification you audit against):

```text
deposit(user, amount)           the user signs; lamports move from the wallet into the vault and
                                shares are minted: `amount` if the pool has no shares yet, else
                                amount * total_shares / pool assets (rounded down)
donate(from, amount)            anyone can send lamports straight into the vault (a token account
                                accepts transfers from everybody); no shares are minted
withdraw(caller, owner, shares) the caller signs; burns shares of `owner` and pays the proceeds,
                                minus the fee, to the caller. Only the owner may withdraw their
                                own shares
claim_rewards(user)             the user signs and receives the rewards owed to them, once, from
                                the reward vault
withdraw_fees(authority, to)    only the pool authority, signing, moves the accrued fees to `to`
set_fee(authority, bps)         only the pool authority, signing, sets the fee (at most 1_000 bps)
```

`Patches` holds one switch per planted bug. `Pool::launch(Patches::default())` is the
vulnerable program; setting one switch to `true` fixes exactly one bug. The program has **four**
bugs, each in a different function, and at least one function that looks suspicious and is
fine. `BugClass` lists more classes than the pool has bugs: a finding for a class that is not a
real bug of that function is a false positive that the tests reject. The `self.patches` checks are the switches the
harness needs; judge a handler by what it does when every switch is off.

**Your deliverable** is `pub fn audit() -> Vec<Finding>`, one `Finding` per bug:

```text
pub enum BugClass {
    MissingOwnerCheck, ShareInflation, DoubleClaim, MissingSignerCheck,
    FeeCapMissing, UncheckedArithmetic, ReentrancyViaCpi,
}
pub struct Finding {
    pub id: &'static str,            // "H-01": severity letter, '-', two digits
    pub function: &'static str,      // the handler that contains the bug, e.g. "deposit"
    pub class: BugClass,
    pub impact: Impact,
    pub likelihood: Likelihood,
    pub severity: Severity,          // severity(impact, likelihood), the matrix of problem 1341
    pub poc: Poc,                    // fn(&mut Pool) -> Result<(), PoolError>
}
```

- **Rating.** Use the matrix of problem 1341 (`severity`, `Impact`, `Likelihood`, `Severity`
  are imported). Impact is High if the attacker takes funds that belong to users (deposits or
  the rewards owed to stakers), Medium if the attacker takes only protocol-owned funds (the
  fees), Low if no funds are lost. Likelihood is High if any account can do it at any time with
  nothing but a wallet, Medium if it needs specific conditions (a victim must act at a
  particular moment, or the pool must be in a particular state), Low if it needs a privileged
  key.
- **Order and ids.** Sort the findings by severity (High first), then by `function` in
  ascending order. The ids are `H-01`, `H-02`, ..., `M-01`, ... : the letter is the first
  letter of the severity, the number counts the findings of that severity in report order.
- **Proof of concept.** `poc` is a script that attacks a freshly launched pool using only the
  public handlers (`?` stops the script at the first error). The harness `run_poc` launches the
  pool, runs your script, and measures `attacker_gain` (the change in what `"mallory"` owns:
  wallet, share value and owed rewards) and `victim_loss` (the same for `"alice"`). The
  launch state is: mallory has 2_000_000 lamports and 1_000 owed rewards, alice has 1_000_000
  lamports and 2_000 owed rewards, the reward vault holds 10_000, the fee is 100 bps, and the
  authority is `"admin"`. Your script may play every role (the victim and the admin
  included), exactly like a Foundry test.

## Examples

```text
Harness numbers for honest activity (not a bug): the script
    pool.deposit(&signer("alice"), 1_000_000)?; pool.withdraw(&signer("alice"), "alice", 1_000_000)?;
measures attacker_gain = 0 and victim_loss = 10_000 (the 1% fee), and completed = true.

Rating two hypothetical bugs (not bugs of this pool) with the rubric and the matrix:
    any account can make a handler fail for everybody, no funds lost
        -> impact Low, likelihood High -> severity Medium
    the admin key alone can take user deposits
        -> impact High, likelihood Low -> severity Medium
The first Medium finding of a report, in report order, is numbered "M-01".
```

## Constraints

- Do not edit the model or the harness; every bug is fixed by exactly one switch of `Patches`
  and `BugClass::patch` tells you which one.
- Each PoC must exploit only its own bug: it has to keep working when the other three bugs are
  fixed.
- With its own switch on, a PoC must stop making money for `"mallory"`.

## Hints

1. For every handler, compare the code with the specification above and ask which check the
   specification implies but the code does not do, and which state the code forgets to update.
2. One handler is correct although it looks like it is missing a cap: read it twice before you
   report it. A false positive costs a reviewer's time.
3. A non-capturing closure converts to a `fn` pointer: `poc: |pool| { ...; Ok(()) }` works.

## Starter code

Write your code in [`src/practice/p1350_timed_audit_with_report.rs`](../src/practice/p1350_timed_audit_with_report.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1350
```

```rust
use crate::solutions::p1341_severity_matrix_classifier::{Impact, Likelihood, Severity, severity};
use std::collections::BTreeMap;

pub type Pubkey = &'static str;

pub const ATTACKER: Pubkey = "mallory";
pub const VICTIM: Pubkey = "alice";
pub const ADMIN: Pubkey = "admin";

/// An account passed to an instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Acct {
    pub key: Pubkey,
    pub is_signer: bool,
}

pub fn signer(key: Pubkey) -> Acct {
    Acct {
        key,
        is_signer: true,
    }
}

pub fn unsigned(key: Pubkey) -> Acct {
    Acct {
        key,
        is_signer: false,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolError {
    NotSigner,
    NotAuthority,
    NotOwner,
    ZeroAmount,
    InsufficientFunds,
    InsufficientShares,
    NothingToClaim,
    InsufficientRewardVault,
    FeeTooHigh,
    MathError,
}

/// One switch per planted bug: `true` turns the fix on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Patches {
    pub check_owner: bool,
    pub internal_accounting: bool,
    pub reset_claim: bool,
    pub require_signer: bool,
}

const MAX_FEE_BPS: u16 = 1_000;
const BPS: u128 = 10_000;

pub struct Pool {
    patches: Patches,
    authority: Pubkey,
    fee_bps: u16,
    wallets: BTreeMap<Pubkey, u64>,
    /// Lamports in the pool's vault account, including direct transfers.
    vault_balance: u64,
    /// Lamports credited through `deposit`, minus what was paid out.
    total_assets: u64,
    total_shares: u64,
    shares: BTreeMap<Pubkey, u64>,
    reward_vault: u64,
    rewards_owed: BTreeMap<Pubkey, u64>,
    fees_accrued: u64,
}

impl Pool {
    pub fn launch(patches: Patches) -> Pool {
        Pool {
            patches,
            authority: ADMIN,
            fee_bps: 100,
            wallets: BTreeMap::from([(ATTACKER, 2_000_000), (VICTIM, 1_000_000), (ADMIN, 0)]),
            vault_balance: 0,
            total_assets: 0,
            total_shares: 0,
            shares: BTreeMap::new(),
            reward_vault: 10_000,
            rewards_owed: BTreeMap::from([(ATTACKER, 1_000), (VICTIM, 2_000)]),
            fees_accrued: 0,
        }
    }

    pub fn wallet(&self, key: Pubkey) -> u64 {
        self.wallets.get(key).copied().unwrap_or(0)
    }

    pub fn shares_of(&self, key: Pubkey) -> u64 {
        self.shares.get(key).copied().unwrap_or(0)
    }

    pub fn reward_vault(&self) -> u64 {
        self.reward_vault
    }

    pub fn fees_accrued(&self) -> u64 {
        self.fees_accrued
    }

    pub fn fee_bps(&self) -> u16 {
        self.fee_bps
    }

    /// Everything `key` owns through the pool: wallet, value of the shares, owed rewards.
    pub fn worth(&self, key: Pubkey) -> i128 {
        let redeemable = if self.total_shares == 0 {
            0
        } else {
            u128::from(self.shares_of(key)) * u128::from(self.price_base())
                / u128::from(self.total_shares)
        };
        i128::from(self.wallet(key))
            + i128::try_from(redeemable).unwrap_or(i128::MAX)
            + i128::from(self.rewards_owed.get(key).copied().unwrap_or(0))
    }

    /// The assets that back the shares when a price is computed.
    fn price_base(&self) -> u64 {
        if self.patches.internal_accounting {
            self.total_assets
        } else {
            self.vault_balance
        }
    }

    fn debit(&mut self, key: Pubkey, amount: u64) -> Result<(), PoolError> {
        let wallet = self.wallets.entry(key).or_default();
        *wallet = wallet
            .checked_sub(amount)
            .ok_or(PoolError::InsufficientFunds)?;
        Ok(())
    }

    fn credit(&mut self, key: Pubkey, amount: u64) {
        *self.wallets.entry(key).or_default() += amount;
    }

    pub fn deposit(&mut self, user: &Acct, amount: u64) -> Result<u64, PoolError> {
        if !user.is_signer {
            return Err(PoolError::NotSigner);
        }
        if amount == 0 {
            return Err(PoolError::ZeroAmount);
        }
        self.debit(user.key, amount)?;
        let minted = if self.total_shares == 0 {
            amount
        } else {
            let minted = u128::from(amount) * u128::from(self.total_shares);
            let minted = minted
                .checked_div(u128::from(self.price_base()))
                .ok_or(PoolError::MathError)?;
            u64::try_from(minted).map_err(|_| PoolError::MathError)?
        };
        self.vault_balance += amount;
        self.total_assets += amount;
        self.total_shares += minted;
        *self.shares.entry(user.key).or_default() += minted;
        Ok(minted)
    }

    pub fn donate(&mut self, from: &Acct, amount: u64) -> Result<(), PoolError> {
        if !from.is_signer {
            return Err(PoolError::NotSigner);
        }
        self.debit(from.key, amount)?;
        self.vault_balance += amount;
        Ok(())
    }

    pub fn withdraw(
        &mut self,
        caller: &Acct,
        owner: Pubkey,
        shares: u64,
    ) -> Result<u64, PoolError> {
        if !caller.is_signer {
            return Err(PoolError::NotSigner);
        }
        if self.patches.check_owner && caller.key != owner {
            return Err(PoolError::NotOwner);
        }
        if shares == 0 || shares > self.shares_of(owner) {
            return Err(PoolError::InsufficientShares);
        }
        let gross =
            u128::from(shares) * u128::from(self.price_base()) / u128::from(self.total_shares);
        let fee = gross * u128::from(self.fee_bps) / BPS;
        let gross = u64::try_from(gross).map_err(|_| PoolError::MathError)?;
        let fee = u64::try_from(fee).map_err(|_| PoolError::MathError)?;
        *self.shares.entry(owner).or_default() -= shares;
        self.total_shares -= shares;
        self.vault_balance -= gross;
        self.total_assets = self.total_assets.saturating_sub(gross);
        self.fees_accrued += fee;
        self.credit(caller.key, gross - fee);
        Ok(gross - fee)
    }

    pub fn claim_rewards(&mut self, user: &Acct) -> Result<u64, PoolError> {
        if !user.is_signer {
            return Err(PoolError::NotSigner);
        }
        let owed = self.rewards_owed.get(user.key).copied().unwrap_or(0);
        if owed == 0 {
            return Err(PoolError::NothingToClaim);
        }
        if owed > self.reward_vault {
            return Err(PoolError::InsufficientRewardVault);
        }
        self.reward_vault -= owed;
        self.credit(user.key, owed);
        if self.patches.reset_claim {
            self.rewards_owed.insert(user.key, 0);
        }
        Ok(owed)
    }

    pub fn withdraw_fees(&mut self, authority: &Acct, to: Pubkey) -> Result<u64, PoolError> {
        if authority.key != self.authority {
            return Err(PoolError::NotAuthority);
        }
        if self.patches.require_signer && !authority.is_signer {
            return Err(PoolError::NotSigner);
        }
        let paid = std::mem::take(&mut self.fees_accrued);
        self.credit(to, paid);
        Ok(paid)
    }

    pub fn set_fee(&mut self, authority: &Acct, bps: u16) -> Result<(), PoolError> {
        if !authority.is_signer {
            return Err(PoolError::NotSigner);
        }
        if authority.key != self.authority {
            return Err(PoolError::NotAuthority);
        }
        if bps > MAX_FEE_BPS {
            return Err(PoolError::FeeTooHigh);
        }
        self.fee_bps = bps;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BugClass {
    MissingOwnerCheck,
    ShareInflation,
    DoubleClaim,
    MissingSignerCheck,
    FeeCapMissing,
    UncheckedArithmetic,
    ReentrancyViaCpi,
}

impl BugClass {
    /// The `Patches` that fixes this bug and nothing else.
    pub fn patch(self) -> Patches {
        let none = Patches::default();
        match self {
            BugClass::MissingOwnerCheck => Patches {
                check_owner: true,
                ..none
            },
            BugClass::ShareInflation => Patches {
                internal_accounting: true,
                ..none
            },
            BugClass::DoubleClaim => Patches {
                reset_claim: true,
                ..none
            },
            BugClass::MissingSignerCheck => Patches {
                require_signer: true,
                ..none
            },
            BugClass::FeeCapMissing
            | BugClass::UncheckedArithmetic
            | BugClass::ReentrancyViaCpi => none,
        }
    }
}

/// An attack script: it plays every role of the scenario against a fresh pool.
pub type Poc = fn(&mut Pool) -> Result<(), PoolError>;

#[derive(Debug, Clone, Copy)]
pub struct Finding {
    pub id: &'static str,
    pub function: &'static str,
    pub class: BugClass,
    pub impact: Impact,
    pub likelihood: Likelihood,
    pub severity: Severity,
    pub poc: Poc,
}

pub struct Run {
    pub pool: Pool,
    pub completed: bool,
    pub attacker_gain: i128,
    pub victim_loss: i128,
}

/// Launches a pool with `patches`, runs the script and measures what it did.
pub fn run_poc(poc: Poc, patches: Patches) -> Run {
    let mut pool = Pool::launch(patches);
    let attacker_before = pool.worth(ATTACKER);
    let victim_before = pool.worth(VICTIM);
    let completed = poc(&mut pool).is_ok();
    Run {
        completed,
        attacker_gain: pool.worth(ATTACKER) - attacker_before,
        victim_loss: victim_before - pool.worth(VICTIM),
        pool,
    }
}

pub fn audit() -> Vec<Finding> {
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

    const EXPECTED: [(&str, &str, BugClass, Impact, Likelihood, Severity); 4] = [
        (
            "H-01",
            "claim_rewards",
            BugClass::DoubleClaim,
            Impact::High,
            Likelihood::High,
            Severity::High,
        ),
        (
            "H-02",
            "withdraw",
            BugClass::MissingOwnerCheck,
            Impact::High,
            Likelihood::High,
            Severity::High,
        ),
        (
            "M-01",
            "deposit",
            BugClass::ShareInflation,
            Impact::High,
            Likelihood::Medium,
            Severity::Medium,
        ),
        (
            "M-02",
            "withdraw_fees",
            BugClass::MissingSignerCheck,
            Impact::Medium,
            Likelihood::High,
            Severity::Medium,
        ),
    ];

    fn poc_of(class: BugClass) -> Poc {
        let findings = audit();
        let matching: Vec<&Finding> = findings.iter().filter(|f| f.class == class).collect();
        assert_eq!(matching.len(), 1, "exactly one finding for {class:?}");
        matching[0].poc
    }

    fn all_patches() -> Patches {
        Patches {
            check_owner: true,
            internal_accounting: true,
            reset_claim: true,
            require_signer: true,
        }
    }

    #[test]
    fn one_finding_per_planted_bug_and_none_for_the_correct_handler() {
        let findings = audit();
        let mut found: Vec<(&str, BugClass)> =
            findings.iter().map(|f| (f.function, f.class)).collect();
        found.sort_by_key(|(function, _)| *function);
        assert_eq!(
            found,
            [
                ("claim_rewards", BugClass::DoubleClaim),
                ("deposit", BugClass::ShareInflation),
                ("withdraw", BugClass::MissingOwnerCheck),
                ("withdraw_fees", BugClass::MissingSignerCheck),
            ]
        );
        assert!(findings.iter().all(|f| f.function != "set_fee"));
    }

    #[test]
    fn findings_are_rated_by_the_rubric_numbered_and_ordered() {
        let rows: Vec<_> = audit()
            .into_iter()
            .map(|f| {
                (
                    f.id,
                    f.function,
                    f.class,
                    f.impact,
                    f.likelihood,
                    f.severity,
                )
            })
            .collect();
        assert_eq!(rows, EXPECTED);
        for finding in audit() {
            assert_eq!(
                finding.severity,
                severity(finding.impact, finding.likelihood)
            );
        }
    }

    #[test]
    fn poc_steals_the_whole_position_of_another_user() {
        let run = run_poc(poc_of(BugClass::MissingOwnerCheck), Patches::default());
        assert!(run.completed);
        assert_eq!(run.victim_loss, 1_000_000);
        // 1% fee: 990_000 reach the attacker's wallet.
        assert_eq!(run.attacker_gain, 990_000);
        assert_eq!(run.pool.shares_of(VICTIM), 0);
    }

    #[test]
    fn poc_mints_the_victim_zero_shares_and_redeems_the_whole_vault() {
        let run = run_poc(poc_of(BugClass::ShareInflation), Patches::default());
        assert!(run.completed);
        assert_eq!(run.pool.shares_of(VICTIM), 0);
        assert_eq!(run.victim_loss, 1_000_000);
        // The attacker risks at most 2_000_000 lamports, so the 1% fee on the redeemed vault is
        // at most 30_000 and the profit is at least the victim's deposit minus that fee.
        assert!(run.attacker_gain >= 970_000, "gain {}", run.attacker_gain);
    }

    #[test]
    fn poc_claims_until_the_reward_vault_is_empty() {
        let run = run_poc(poc_of(BugClass::DoubleClaim), Patches::default());
        assert_eq!(run.pool.reward_vault(), 0);
        assert_eq!(run.attacker_gain, 10_000);
        assert_eq!(run.pool.wallet(ATTACKER), 2_010_000);
    }

    #[test]
    fn poc_takes_the_fee_revenue_without_the_admins_signature() {
        let run = run_poc(poc_of(BugClass::MissingSignerCheck), Patches::default());
        assert!(run.completed);
        assert_eq!(run.pool.fees_accrued(), 0);
        assert_eq!(run.attacker_gain, 10_000);
        assert_eq!(run.pool.wallet(ADMIN), 0);
    }

    #[test]
    fn each_fix_stops_its_own_proof_of_concept() {
        for finding in audit() {
            let run = run_poc(finding.poc, finding.class.patch());
            assert!(
                run.attacker_gain <= 0,
                "{:?} still pays {} after its fix",
                finding.class,
                run.attacker_gain
            );
            if matches!(
                finding.class,
                BugClass::MissingOwnerCheck | BugClass::ShareInflation
            ) {
                assert_eq!(
                    run.victim_loss, 0,
                    "{:?} still hurts the victim",
                    finding.class
                );
            }
        }
    }

    #[test]
    fn each_proof_of_concept_needs_only_its_own_bug() {
        for finding in audit() {
            for other in audit().iter().filter(|o| o.class != finding.class) {
                let run = run_poc(finding.poc, other.class.patch());
                assert!(
                    run.attacker_gain > 0,
                    "the {:?} script stops working when {:?} is fixed",
                    finding.class,
                    other.class
                );
            }
        }
    }

    #[test]
    fn honest_users_work_with_every_fix_and_the_harness_matches_the_example() {
        let honest: Poc = |pool| {
            pool.deposit(&signer(VICTIM), 1_000_000)?;
            pool.withdraw(&signer(VICTIM), VICTIM, 1_000_000)?;
            Ok(())
        };
        let mut switches: Vec<Patches> = audit().iter().map(|f| f.class.patch()).collect();
        switches.push(all_patches());
        switches.push(Patches::default());
        for patches in switches {
            let run = run_poc(honest, patches);
            assert!(run.completed);
            assert_eq!(run.attacker_gain, 0);
            assert_eq!(run.victim_loss, 10_000);
            assert_eq!(run.pool.fees_accrued(), 10_000);
        }

        let mut pool = Pool::launch(all_patches());
        assert_eq!(pool.deposit(&signer(VICTIM), 1_000_000), Ok(1_000_000));
        assert_eq!(pool.withdraw(&signer(VICTIM), VICTIM, 400_000), Ok(396_000));
        assert_eq!(pool.claim_rewards(&signer(VICTIM)), Ok(2_000));
        assert_eq!(
            pool.claim_rewards(&signer(VICTIM)),
            Err(PoolError::NothingToClaim)
        );
        assert_eq!(pool.withdraw_fees(&signer(ADMIN), ADMIN), Ok(4_000));
        assert_eq!(pool.set_fee(&signer(ADMIN), 1_000), Ok(()));
        assert_eq!(pool.fee_bps(), 1_000);
        assert_eq!(
            pool.set_fee(&signer(ADMIN), 1_001),
            Err(PoolError::FeeTooHigh)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** check each handler against its specification. `withdraw` never compares the signer
with the owner. `deposit` prices shares with the raw vault balance, which a donation can
inflate, so a victim's deposit rounds to zero shares. `claim_rewards` pays but never clears the
owed amount. `withdraw_fees` compares the authority's key but never requires the signature.
`set_fee` checks the signer, the key and the cap, so it is the decoy.

**Rust concepts:**
- A non-capturing closure coerces to a `fn` pointer, so a struct can carry a script as data.
- `?` on `Result<_, PoolError>` makes an attack script stop at the first rejected step.
- Reading the whole model before writing: a missing `if` is the hardest thing to see in code.
- A fieldless enum with a method (`BugClass::patch`) maps a finding to the switch that fixes it.

```rust
use crate::solutions::p1341_severity_matrix_classifier::{Impact, Likelihood, Severity, severity};
use std::collections::BTreeMap;

pub type Pubkey = &'static str;

pub const ATTACKER: Pubkey = "mallory";
pub const VICTIM: Pubkey = "alice";
pub const ADMIN: Pubkey = "admin";

/// An account passed to an instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Acct {
    pub key: Pubkey,
    pub is_signer: bool,
}

pub fn signer(key: Pubkey) -> Acct {
    Acct {
        key,
        is_signer: true,
    }
}

pub fn unsigned(key: Pubkey) -> Acct {
    Acct {
        key,
        is_signer: false,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolError {
    NotSigner,
    NotAuthority,
    NotOwner,
    ZeroAmount,
    InsufficientFunds,
    InsufficientShares,
    NothingToClaim,
    InsufficientRewardVault,
    FeeTooHigh,
    MathError,
}

/// One switch per planted bug: `true` turns the fix on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Patches {
    pub check_owner: bool,
    pub internal_accounting: bool,
    pub reset_claim: bool,
    pub require_signer: bool,
}

const MAX_FEE_BPS: u16 = 1_000;
const BPS: u128 = 10_000;

pub struct Pool {
    patches: Patches,
    authority: Pubkey,
    fee_bps: u16,
    wallets: BTreeMap<Pubkey, u64>,
    /// Lamports in the pool's vault account, including direct transfers.
    vault_balance: u64,
    /// Lamports credited through `deposit`, minus what was paid out.
    total_assets: u64,
    total_shares: u64,
    shares: BTreeMap<Pubkey, u64>,
    reward_vault: u64,
    rewards_owed: BTreeMap<Pubkey, u64>,
    fees_accrued: u64,
}

impl Pool {
    pub fn launch(patches: Patches) -> Pool {
        Pool {
            patches,
            authority: ADMIN,
            fee_bps: 100,
            wallets: BTreeMap::from([(ATTACKER, 2_000_000), (VICTIM, 1_000_000), (ADMIN, 0)]),
            vault_balance: 0,
            total_assets: 0,
            total_shares: 0,
            shares: BTreeMap::new(),
            reward_vault: 10_000,
            rewards_owed: BTreeMap::from([(ATTACKER, 1_000), (VICTIM, 2_000)]),
            fees_accrued: 0,
        }
    }

    pub fn wallet(&self, key: Pubkey) -> u64 {
        self.wallets.get(key).copied().unwrap_or(0)
    }

    pub fn shares_of(&self, key: Pubkey) -> u64 {
        self.shares.get(key).copied().unwrap_or(0)
    }

    pub fn reward_vault(&self) -> u64 {
        self.reward_vault
    }

    pub fn fees_accrued(&self) -> u64 {
        self.fees_accrued
    }

    pub fn fee_bps(&self) -> u16 {
        self.fee_bps
    }

    /// Everything `key` owns through the pool: wallet, value of the shares, owed rewards.
    pub fn worth(&self, key: Pubkey) -> i128 {
        let redeemable = if self.total_shares == 0 {
            0
        } else {
            u128::from(self.shares_of(key)) * u128::from(self.price_base())
                / u128::from(self.total_shares)
        };
        i128::from(self.wallet(key))
            + i128::try_from(redeemable).unwrap_or(i128::MAX)
            + i128::from(self.rewards_owed.get(key).copied().unwrap_or(0))
    }

    /// The assets that back the shares when a price is computed.
    fn price_base(&self) -> u64 {
        if self.patches.internal_accounting {
            self.total_assets
        } else {
            self.vault_balance
        }
    }

    fn debit(&mut self, key: Pubkey, amount: u64) -> Result<(), PoolError> {
        let wallet = self.wallets.entry(key).or_default();
        *wallet = wallet
            .checked_sub(amount)
            .ok_or(PoolError::InsufficientFunds)?;
        Ok(())
    }

    fn credit(&mut self, key: Pubkey, amount: u64) {
        *self.wallets.entry(key).or_default() += amount;
    }

    pub fn deposit(&mut self, user: &Acct, amount: u64) -> Result<u64, PoolError> {
        if !user.is_signer {
            return Err(PoolError::NotSigner);
        }
        if amount == 0 {
            return Err(PoolError::ZeroAmount);
        }
        self.debit(user.key, amount)?;
        let minted = if self.total_shares == 0 {
            amount
        } else {
            let minted = u128::from(amount) * u128::from(self.total_shares);
            let minted = minted
                .checked_div(u128::from(self.price_base()))
                .ok_or(PoolError::MathError)?;
            u64::try_from(minted).map_err(|_| PoolError::MathError)?
        };
        self.vault_balance += amount;
        self.total_assets += amount;
        self.total_shares += minted;
        *self.shares.entry(user.key).or_default() += minted;
        Ok(minted)
    }

    pub fn donate(&mut self, from: &Acct, amount: u64) -> Result<(), PoolError> {
        if !from.is_signer {
            return Err(PoolError::NotSigner);
        }
        self.debit(from.key, amount)?;
        self.vault_balance += amount;
        Ok(())
    }

    pub fn withdraw(
        &mut self,
        caller: &Acct,
        owner: Pubkey,
        shares: u64,
    ) -> Result<u64, PoolError> {
        if !caller.is_signer {
            return Err(PoolError::NotSigner);
        }
        if self.patches.check_owner && caller.key != owner {
            return Err(PoolError::NotOwner);
        }
        if shares == 0 || shares > self.shares_of(owner) {
            return Err(PoolError::InsufficientShares);
        }
        let gross =
            u128::from(shares) * u128::from(self.price_base()) / u128::from(self.total_shares);
        let fee = gross * u128::from(self.fee_bps) / BPS;
        let gross = u64::try_from(gross).map_err(|_| PoolError::MathError)?;
        let fee = u64::try_from(fee).map_err(|_| PoolError::MathError)?;
        *self.shares.entry(owner).or_default() -= shares;
        self.total_shares -= shares;
        self.vault_balance -= gross;
        self.total_assets = self.total_assets.saturating_sub(gross);
        self.fees_accrued += fee;
        self.credit(caller.key, gross - fee);
        Ok(gross - fee)
    }

    pub fn claim_rewards(&mut self, user: &Acct) -> Result<u64, PoolError> {
        if !user.is_signer {
            return Err(PoolError::NotSigner);
        }
        let owed = self.rewards_owed.get(user.key).copied().unwrap_or(0);
        if owed == 0 {
            return Err(PoolError::NothingToClaim);
        }
        if owed > self.reward_vault {
            return Err(PoolError::InsufficientRewardVault);
        }
        self.reward_vault -= owed;
        self.credit(user.key, owed);
        if self.patches.reset_claim {
            self.rewards_owed.insert(user.key, 0);
        }
        Ok(owed)
    }

    pub fn withdraw_fees(&mut self, authority: &Acct, to: Pubkey) -> Result<u64, PoolError> {
        if authority.key != self.authority {
            return Err(PoolError::NotAuthority);
        }
        if self.patches.require_signer && !authority.is_signer {
            return Err(PoolError::NotSigner);
        }
        let paid = std::mem::take(&mut self.fees_accrued);
        self.credit(to, paid);
        Ok(paid)
    }

    pub fn set_fee(&mut self, authority: &Acct, bps: u16) -> Result<(), PoolError> {
        if !authority.is_signer {
            return Err(PoolError::NotSigner);
        }
        if authority.key != self.authority {
            return Err(PoolError::NotAuthority);
        }
        if bps > MAX_FEE_BPS {
            return Err(PoolError::FeeTooHigh);
        }
        self.fee_bps = bps;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BugClass {
    MissingOwnerCheck,
    ShareInflation,
    DoubleClaim,
    MissingSignerCheck,
    FeeCapMissing,
    UncheckedArithmetic,
    ReentrancyViaCpi,
}

impl BugClass {
    /// The `Patches` that fixes this bug and nothing else.
    pub fn patch(self) -> Patches {
        let none = Patches::default();
        match self {
            BugClass::MissingOwnerCheck => Patches {
                check_owner: true,
                ..none
            },
            BugClass::ShareInflation => Patches {
                internal_accounting: true,
                ..none
            },
            BugClass::DoubleClaim => Patches {
                reset_claim: true,
                ..none
            },
            BugClass::MissingSignerCheck => Patches {
                require_signer: true,
                ..none
            },
            BugClass::FeeCapMissing
            | BugClass::UncheckedArithmetic
            | BugClass::ReentrancyViaCpi => none,
        }
    }
}

/// An attack script: it plays every role of the scenario against a fresh pool.
pub type Poc = fn(&mut Pool) -> Result<(), PoolError>;

#[derive(Debug, Clone, Copy)]
pub struct Finding {
    pub id: &'static str,
    pub function: &'static str,
    pub class: BugClass,
    pub impact: Impact,
    pub likelihood: Likelihood,
    pub severity: Severity,
    pub poc: Poc,
}

pub struct Run {
    pub pool: Pool,
    pub completed: bool,
    pub attacker_gain: i128,
    pub victim_loss: i128,
}

/// Launches a pool with `patches`, runs the script and measures what it did.
pub fn run_poc(poc: Poc, patches: Patches) -> Run {
    let mut pool = Pool::launch(patches);
    let attacker_before = pool.worth(ATTACKER);
    let victim_before = pool.worth(VICTIM);
    let completed = poc(&mut pool).is_ok();
    Run {
        completed,
        attacker_gain: pool.worth(ATTACKER) - attacker_before,
        victim_loss: victim_before - pool.worth(VICTIM),
        pool,
    }
}

pub fn audit() -> Vec<Finding> {
    vec![
        Finding {
            id: "H-01",
            function: "claim_rewards",
            class: BugClass::DoubleClaim,
            impact: Impact::High,
            likelihood: Likelihood::High,
            severity: severity(Impact::High, Likelihood::High),
            // The owed amount is never cleared: claim until the reward vault is empty.
            poc: |pool| {
                while pool.claim_rewards(&signer(ATTACKER)).is_ok() {}
                Ok(())
            },
        },
        Finding {
            id: "H-02",
            function: "withdraw",
            class: BugClass::MissingOwnerCheck,
            impact: Impact::High,
            likelihood: Likelihood::High,
            severity: severity(Impact::High, Likelihood::High),
            // The signer is never compared with the owner of the shares.
            poc: |pool| {
                pool.deposit(&signer(VICTIM), 1_000_000)?;
                pool.withdraw(&signer(ATTACKER), VICTIM, 1_000_000)?;
                Ok(())
            },
        },
        Finding {
            id: "M-01",
            function: "deposit",
            class: BugClass::ShareInflation,
            impact: Impact::High,
            likelihood: Likelihood::Medium,
            severity: severity(Impact::High, Likelihood::Medium),
            // One share, a donation that makes it worth more than the victim's deposit, then the
            // victim's deposit rounds to zero shares and the attacker redeems everything.
            poc: |pool| {
                pool.deposit(&signer(ATTACKER), 1)?;
                pool.donate(&signer(ATTACKER), 1_000_000)?;
                pool.deposit(&signer(VICTIM), 1_000_000)?;
                pool.withdraw(&signer(ATTACKER), ATTACKER, 1)?;
                Ok(())
            },
        },
        Finding {
            id: "M-02",
            function: "withdraw_fees",
            class: BugClass::MissingSignerCheck,
            impact: Impact::Medium,
            likelihood: Likelihood::High,
            severity: severity(Impact::Medium, Likelihood::High),
            // The admin's key is checked but the admin never has to sign.
            poc: |pool| {
                pool.deposit(&signer(VICTIM), 1_000_000)?;
                pool.withdraw(&signer(VICTIM), VICTIM, 1_000_000)?;
                pool.withdraw_fees(&unsigned(ADMIN), ATTACKER)?;
                Ok(())
            },
        },
    ]
}
```

Full tested solution: [`src/solutions/p1350_timed_audit_with_report.rs`](../src/solutions/p1350_timed_audit_with_report.rs)

</details>
