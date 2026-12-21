# Problem 1038: Review: Stale State After a Call

**Review task:** the starter compiles and runs, but it has bugs. Find them, fix them and explain each fix.

- **Difficulty:** Hard
- **Topics:** code review, Solana CPI, stale account data, `reload`, balance deltas, transfer-fee tokens, share accounting
- **Source:** Original · [Anchor `Account::reload`](https://docs.rs/anchor-lang/latest/anchor_lang/accounts/account/struct.Account.html#method.reload), [Token-2022 transfer fee source](https://github.com/solana-program/token-2022/blob/main/interface/src/extension/transfer_fee/mod.rs)

## Real-world context

**From security reviews:** Zellic's write-up of the vulnerabilities programs written with Anchor
still contain covers account data that is stale after a CPI (cross-program invocation: one
program calls another), the case where the program keeps reading a deserialized account that
the called program has already changed
([Zellic: The vulnerabilities you'll write with Anchor](https://www.zellic.io/blog/the-vulnerabilities-youll-write-with-anchor)).

A vault program that mints shares for a deposit reads the vault balance, calls the token
program to move the tokens and then reads the balance again to see what arrived. If the second
read comes from the copy taken before the call, the program mints against numbers that are no
longer true.

## Problem

**Time box:** 40 minutes.

The code below simulates a Solana vault program in plain Rust. `Bank` holds the token account
balances and plays the token program: `Bank::transfer` is the CPI. Like Token-2022's transfer
fee extension, it takes a fee in basis points of the amount, **rounded up**, and the receiver
gets the amount minus the fee (the fee is burned). `TokenView` plays Anchor's
`Account<'info, TokenAccount>`: it is a **copy** of the balance made by `load`, it does not
follow later changes, and `reload` refreshes it, exactly like `Account::reload` after a CPI.

The vault program has two instructions and **three bugs**. Find and fix them by editing the
functions in place; do not change the tests, the signatures or the given types.

```text
deposit_many(bank, pool, deposits) -> Result<Vec<u64>, PoolError>
    For every (user, amount) in order: move `amount` from the user's token account into the
    vault with Bank::transfer, then mint shares for the tokens that ARRIVED in the vault
    (the transfer may have taken a fee on the way):
        received = vault balance after the transfer - vault balance before the transfer
        shares   = received                                    if pool.total_shares == 0
                 = received * pool.total_shares / vault balance before   (rounded down) otherwise
    Add the shares to pool.total_shares and return the shares minted per deposit.
    Shares of zero are Err(ZeroShares), and so is a deposit that cannot be priced (the vault
    balance before is 0 while shares exist).

sweep(bank, pool, recipient, fee_bps) -> Result<(), PoolError>
    Closes out the vault: first transfer `vault balance * fee_bps / 10_000` (rounded down) to
    the treasury, then transfer everything that is left in the vault to `recipient`.
```

The simulation has no rollback: a transfer that already happened stays when a later step
fails. The tests only use valid input except where an error is stated.

## Examples

```text
no transfer fee, empty pool, Alice deposits 1_000
    -> vault 1_000, shares minted [1_000]

transfer fee 100 bps (1%), empty pool, Alice deposits 1_000, Bob deposits 500
    -> 990 arrives (fee 10), then 495 arrives (fee 5): shares minted [990, 495]

vault 1_000, pool.total_shares 500, a batch of Alice 200 and Bob 300, no transfer fee
    -> Alice: 200 * 500 / 1_000 = 100 shares; Bob: 300 * 600 / 1_200 = 150 shares

vault 10_000, no transfer fee, sweep(recipient, 250 bps)
    -> treasury 250, recipient 9_750, vault 0
```

## Constraints

- Account ids are indexes into the bank; a deposit may name any of them.
- `transfer_fee_bps` is at most 10 000.

## Follow-ups

1. Name two other values that a Solana program reads before a CPI and may use after it (think
   of a mint's supply or an account that the callee can close or resize).
2. The shares are priced from the vault balance. Why does that make the first depositor of an
   empty pool a target (a direct transfer to the vault changes the price), and what do real
   vaults do about it?

## Hints

1. For every function, list its CPIs, then list every value read from an account before the
   first CPI and used after it. Each of those is a candidate.
2. A copy made by `load` is only valid until the next CPI that can touch that account.
3. In a loop the CPI runs once per iteration. Which values must be read again every time round?

## Starter code

Write your code in [`src/practice/p1038_review_stale_state_after_call.rs`](../src/practice/p1038_review_stale_state_after_call.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1038
```

```rust
pub type AccountId = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolError {
    UnknownAccount,
    SameAccount,
    InsufficientFunds,
    ZeroShares,
    Arithmetic,
}

/// The token program and the ledger of token accounts, indexed by `AccountId`.
pub struct Bank {
    balances: Vec<u64>,
    transfer_fee_bps: u64,
}

impl Bank {
    pub fn new(balances: Vec<u64>, transfer_fee_bps: u64) -> Self {
        Bank {
            balances,
            transfer_fee_bps,
        }
    }

    pub fn balance(&self, id: AccountId) -> Result<u64, PoolError> {
        self.balances
            .get(id)
            .copied()
            .ok_or(PoolError::UnknownAccount)
    }

    /// The CPI into the token program: `to` receives `amount` minus the transfer fee.
    pub fn transfer(
        &mut self,
        from: AccountId,
        to: AccountId,
        amount: u64,
    ) -> Result<(), PoolError> {
        if from == to {
            return Err(PoolError::SameAccount);
        }
        let from_balance = self.balance(from)?;
        let to_balance = self.balance(to)?;
        let fee = mul_div_ceil(amount, self.transfer_fee_bps, 10_000)?;
        let arrives = amount.checked_sub(fee).ok_or(PoolError::Arithmetic)?;
        self.balances[from] = from_balance
            .checked_sub(amount)
            .ok_or(PoolError::InsufficientFunds)?;
        self.balances[to] = to_balance
            .checked_add(arrives)
            .ok_or(PoolError::Arithmetic)?;
        Ok(())
    }
}

/// A copy of a token account's balance, like `Account<'info, TokenAccount>` in Anchor.
pub struct TokenView {
    id: AccountId,
    pub amount: u64,
}

impl TokenView {
    pub fn load(bank: &Bank, id: AccountId) -> Result<Self, PoolError> {
        Ok(TokenView {
            id,
            amount: bank.balance(id)?,
        })
    }

    /// Reads the balance again, like `Account::reload`.
    pub fn reload(&mut self, bank: &Bank) -> Result<(), PoolError> {
        self.amount = bank.balance(self.id)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pool {
    pub vault: AccountId,
    pub treasury: AccountId,
    pub total_shares: u64,
}

/// `a * b / c` rounded down, computed in 128 bits. A zero `c` is `ZeroShares`.
fn mul_div(a: u64, b: u64, c: u64) -> Result<u64, PoolError> {
    let quotient = (u128::from(a) * u128::from(b))
        .checked_div(u128::from(c))
        .ok_or(PoolError::ZeroShares)?;
    u64::try_from(quotient).map_err(|_| PoolError::Arithmetic)
}

/// `a * b / c` rounded up, computed in 128 bits (`c` is never zero here).
fn mul_div_ceil(a: u64, b: u64, c: u64) -> Result<u64, PoolError> {
    u64::try_from((u128::from(a) * u128::from(b)).div_ceil(u128::from(c)))
        .map_err(|_| PoolError::Arithmetic)
}

/// Deposits into the vault and mints shares for what the vault received.
pub fn deposit_many(
    bank: &mut Bank,
    pool: &mut Pool,
    deposits: &[(AccountId, u64)],
) -> Result<Vec<u64>, PoolError> {
    let mut vault = TokenView::load(bank, pool.vault)?;
    let before = vault.amount;
    let mut minted = Vec::with_capacity(deposits.len());
    for &(user, amount) in deposits {
        bank.transfer(user, pool.vault, amount)?;
        let received = vault
            .amount
            .checked_sub(before)
            .ok_or(PoolError::Arithmetic)?;
        let shares = if pool.total_shares == 0 {
            received
        } else {
            mul_div(received, pool.total_shares, before)?
        };
        if shares == 0 {
            return Err(PoolError::ZeroShares);
        }
        pool.total_shares = pool
            .total_shares
            .checked_add(shares)
            .ok_or(PoolError::Arithmetic)?;
        minted.push(shares);
    }
    Ok(minted)
}

/// Skims `fee_bps` of the vault to the treasury and sends the rest to `recipient`.
pub fn sweep(
    bank: &mut Bank,
    pool: &Pool,
    recipient: AccountId,
    fee_bps: u64,
) -> Result<(), PoolError> {
    let mut vault = TokenView::load(bank, pool.vault)?;
    let fee = mul_div(vault.amount, fee_bps, 10_000)?;
    bank.transfer(pool.vault, pool.treasury, fee)?;
    bank.transfer(pool.vault, recipient, vault.amount)
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const VAULT: AccountId = 0;
    const TREASURY: AccountId = 1;
    const ALICE: AccountId = 2;
    const BOB: AccountId = 3;
    const CAROL: AccountId = 4;

    /// Vault and treasury start with the given balances; Alice and Bob hold 10_000 each.
    fn setup(vault: u64, total_shares: u64, transfer_fee_bps: u64) -> (Bank, Pool) {
        let bank = Bank::new(vec![vault, 0, 10_000, 10_000, 0], transfer_fee_bps);
        let pool = Pool {
            vault: VAULT,
            treasury: TREASURY,
            total_shares,
        };
        (bank, pool)
    }

    #[test]
    fn shares_follow_what_the_vault_received() {
        let (mut bank, mut pool) = setup(0, 0, 0);
        let minted = deposit_many(&mut bank, &mut pool, &[(ALICE, 1_000)]);
        assert_eq!(minted, Ok(vec![1_000]));
        assert_eq!(pool.total_shares, 1_000);
        assert_eq!(bank.balance(VAULT), Ok(1_000));
        assert_eq!(bank.balance(ALICE), Ok(9_000));
    }

    #[test]
    fn a_fee_token_mints_for_the_amount_that_arrived() {
        let (mut bank, mut pool) = setup(0, 0, 100);
        let minted = deposit_many(&mut bank, &mut pool, &[(ALICE, 1_000), (BOB, 500)]);
        assert_eq!(minted, Ok(vec![990, 495]));
        assert_eq!(bank.balance(VAULT), Ok(1_485));
        assert_eq!(pool.total_shares, 1_485);
        // The fee was burned: Alice and Bob paid the full amounts.
        assert_eq!(
            (bank.balance(ALICE), bank.balance(BOB)),
            (Ok(9_000), Ok(9_500))
        );
    }

    #[test]
    fn every_deposit_of_a_batch_is_measured_on_its_own() {
        // The vault holds 1_000 tokens for 500 shares: one share is worth two tokens.
        let (mut bank, mut pool) = setup(1_000, 500, 0);
        let minted = deposit_many(&mut bank, &mut pool, &[(ALICE, 200), (BOB, 300)]);
        assert_eq!(minted, Ok(vec![100, 150]));
        assert_eq!(pool.total_shares, 750);
        assert_eq!(bank.balance(VAULT), Ok(1_500));
    }

    #[test]
    fn a_batch_and_single_deposits_agree_with_a_fee_token() {
        let (mut batch_bank, mut batch_pool) = setup(1_000, 500, 100);
        let batch = deposit_many(
            &mut batch_bank,
            &mut batch_pool,
            &[(ALICE, 400), (BOB, 600)],
        );
        let (mut bank, mut pool) = setup(1_000, 500, 100);
        let first = deposit_many(&mut bank, &mut pool, &[(ALICE, 400)]).unwrap();
        let second = deposit_many(&mut bank, &mut pool, &[(BOB, 600)]).unwrap();
        assert_eq!(batch, Ok(vec![first[0], second[0]]));
        assert_eq!(batch_pool, pool);
        assert_eq!(batch_bank.balance(VAULT), bank.balance(VAULT));
        // 400 loses 4 to the fee, so 396 arrive: 396 * 500 / 1_000 = 198 shares.
        assert_eq!(first, vec![198]);
    }

    #[test]
    fn sweep_pays_the_fee_and_then_everything_that_is_left() {
        let (mut bank, pool) = setup(10_000, 10_000, 0);
        assert_eq!(sweep(&mut bank, &pool, CAROL, 250), Ok(()));
        assert_eq!(bank.balance(TREASURY), Ok(250));
        assert_eq!(bank.balance(CAROL), Ok(9_750));
        assert_eq!(bank.balance(VAULT), Ok(0));
    }

    #[test]
    fn sweep_leaves_nothing_behind_with_a_fee_token() {
        let (mut bank, pool) = setup(10_000, 10_000, 100);
        assert_eq!(sweep(&mut bank, &pool, CAROL, 250), Ok(()));
        // 250 to the treasury (ceil(2.5) = 3 lost), 9_750 to Carol (ceil(97.5) = 98 lost).
        assert_eq!(bank.balance(TREASURY), Ok(247));
        assert_eq!(bank.balance(CAROL), Ok(9_652));
        assert_eq!(bank.balance(VAULT), Ok(0));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** after each CPI, refresh every snapshot that the CPI can change before you use it, and
take a "before" value at the start of each step, not once for the whole batch.

1. **Missing `reload` in `deposit_many`.** `vault.amount` was still the value from `load`, so
   `received` was always 0 and every deposit failed with `ZeroShares` while the tokens were
   already in the vault. Fix: `vault.reload(bank)?` right after the transfer. Replacing
   `received` by the nominal `amount` only looks like a fix: with a transfer fee the vault
   receives less than `amount`, and the pool would mint shares for tokens it never got.
2. **`before` taken once, outside the loop.** With the reload in place, the second deposit of a
   batch measured `vault.amount - before` against the balance from before the first deposit.
   It counted the first deposit again and minted too many shares (150 became 300 in the
   example). Fix: read `before` at the start of every iteration.
3. **Stale balance in `sweep`.** The fee CPI changed the vault, but the second transfer used the
   copy from before it and tried to move more than the vault held (`InsufficientFunds`). Fix:
   reload after the fee transfer and send the reloaded balance. With a transfer-fee token the
   amounts that arrive are smaller than the amounts sent, which is why reading the balance back
   is better than computing it.

**Rust concepts:**
- A struct that copies a value at construction (`TokenView`) is a snapshot: ordinary Rust
  borrowing does not help, because the data it copied lives in another owner (`Bank`).
- `checked_sub`, `checked_add` and `u128` intermediates in `mul_div` keep share math exact.
- `Result` plus `?` carries the first failure out of a loop; the simulation shows why a real
  program relies on the runtime to roll back the whole transaction.

```rust
pub type AccountId = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolError {
    UnknownAccount,
    SameAccount,
    InsufficientFunds,
    ZeroShares,
    Arithmetic,
}

/// The token program and the ledger of token accounts, indexed by `AccountId`.
pub struct Bank {
    balances: Vec<u64>,
    transfer_fee_bps: u64,
}

impl Bank {
    pub fn new(balances: Vec<u64>, transfer_fee_bps: u64) -> Self {
        Bank {
            balances,
            transfer_fee_bps,
        }
    }

    pub fn balance(&self, id: AccountId) -> Result<u64, PoolError> {
        self.balances
            .get(id)
            .copied()
            .ok_or(PoolError::UnknownAccount)
    }

    /// The CPI into the token program: `to` receives `amount` minus the transfer fee.
    pub fn transfer(
        &mut self,
        from: AccountId,
        to: AccountId,
        amount: u64,
    ) -> Result<(), PoolError> {
        if from == to {
            return Err(PoolError::SameAccount);
        }
        let from_balance = self.balance(from)?;
        let to_balance = self.balance(to)?;
        let fee = mul_div_ceil(amount, self.transfer_fee_bps, 10_000)?;
        let arrives = amount.checked_sub(fee).ok_or(PoolError::Arithmetic)?;
        self.balances[from] = from_balance
            .checked_sub(amount)
            .ok_or(PoolError::InsufficientFunds)?;
        self.balances[to] = to_balance
            .checked_add(arrives)
            .ok_or(PoolError::Arithmetic)?;
        Ok(())
    }
}

/// A copy of a token account's balance, like `Account<'info, TokenAccount>` in Anchor.
pub struct TokenView {
    id: AccountId,
    pub amount: u64,
}

impl TokenView {
    pub fn load(bank: &Bank, id: AccountId) -> Result<Self, PoolError> {
        Ok(TokenView {
            id,
            amount: bank.balance(id)?,
        })
    }

    /// Reads the balance again, like `Account::reload`.
    pub fn reload(&mut self, bank: &Bank) -> Result<(), PoolError> {
        self.amount = bank.balance(self.id)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pool {
    pub vault: AccountId,
    pub treasury: AccountId,
    pub total_shares: u64,
}

/// `a * b / c` rounded down, computed in 128 bits. A zero `c` is `ZeroShares`.
fn mul_div(a: u64, b: u64, c: u64) -> Result<u64, PoolError> {
    let quotient = (u128::from(a) * u128::from(b))
        .checked_div(u128::from(c))
        .ok_or(PoolError::ZeroShares)?;
    u64::try_from(quotient).map_err(|_| PoolError::Arithmetic)
}

/// `a * b / c` rounded up, computed in 128 bits (`c` is never zero here).
fn mul_div_ceil(a: u64, b: u64, c: u64) -> Result<u64, PoolError> {
    u64::try_from((u128::from(a) * u128::from(b)).div_ceil(u128::from(c)))
        .map_err(|_| PoolError::Arithmetic)
}

/// Deposits into the vault and mints shares for what the vault received.
pub fn deposit_many(
    bank: &mut Bank,
    pool: &mut Pool,
    deposits: &[(AccountId, u64)],
) -> Result<Vec<u64>, PoolError> {
    let mut vault = TokenView::load(bank, pool.vault)?;
    let mut minted = Vec::with_capacity(deposits.len());
    for &(user, amount) in deposits {
        let before = vault.amount;
        bank.transfer(user, pool.vault, amount)?;
        vault.reload(bank)?;
        let received = vault
            .amount
            .checked_sub(before)
            .ok_or(PoolError::Arithmetic)?;
        let shares = if pool.total_shares == 0 {
            received
        } else {
            mul_div(received, pool.total_shares, before)?
        };
        if shares == 0 {
            return Err(PoolError::ZeroShares);
        }
        pool.total_shares = pool
            .total_shares
            .checked_add(shares)
            .ok_or(PoolError::Arithmetic)?;
        minted.push(shares);
    }
    Ok(minted)
}

/// Skims `fee_bps` of the vault to the treasury and sends the rest to `recipient`.
pub fn sweep(
    bank: &mut Bank,
    pool: &Pool,
    recipient: AccountId,
    fee_bps: u64,
) -> Result<(), PoolError> {
    let mut vault = TokenView::load(bank, pool.vault)?;
    let fee = mul_div(vault.amount, fee_bps, 10_000)?;
    bank.transfer(pool.vault, pool.treasury, fee)?;
    vault.reload(bank)?;
    bank.transfer(pool.vault, recipient, vault.amount)
}
```

Full tested solution: [`src/solutions/p1038_review_stale_state_after_call.rs`](../src/solutions/p1038_review_stale_state_after_call.rs)

</details>
