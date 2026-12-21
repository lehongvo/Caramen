# Problem 0846: Session Keys

- **Difficulty:** Hard
- **Topics:** Anchor, PDAs, delegated keys, `has_one`, `close`, lamports of a program-owned account, `Clock`, LiteSVM
- **Source:** Original. Read [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints)
  and [`Rent`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/prelude/struct.Rent.html).

## Real-world context

**From job descriptions:** The Solana Foundation's Solana Rust Engineer posting mentions smart
wallets, session keys and recurring subscriptions
([Solana Foundation: Solana Rust Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/49622807-solana-rust-engineer)).

Games and trading apps cannot ask for a wallet popup on every click. They ask the user to
approve one short-lived key that may only do a narrow job, and the program that holds the funds
enforces the scope. Reviewing such a program means checking, for each instruction, that the
session belongs to this wallet, to this signer, and has not expired.

## Problem

A smart wallet is a PDA owned by the program, `Wallet { owner }` at seeds `[b"wallet", owner]`,
that holds lamports (anyone can top it up with a plain system transfer). The owner can hand a
throw-away key a narrow permission, a `Session`, at seeds `[b"session", wallet, session_key]`:

- `wallet`, `session_key`: which wallet it is for and which key may use it.
- `target`: the only account the key may pay.
- `expires_at`: unix timestamp; the session is dead from that second on (`now >= expires_at`).
- `remaining`: lamports the key may still spend in total.

`create_wallet` is given. You write:

1. `create_session(session_key, target, expires_at, limit)`, signed by the wallet owner. Fail
   with `SessionError::InvalidExpiry` unless `now < expires_at <= now + MAX_SESSION_SECS`
   (7 days), and with `SessionError::InvalidLimit` when `limit == 0` (expiry is checked first).
   Store the session with `remaining = limit`. Add `has_one = owner` to the `wallet` of
   `CreateSession`, so that nobody else can create sessions on someone's wallet.
2. `spend(amount)`, signed by the session key (not by the owner), pays `amount` lamports from
   the wallet to `recipient`. Check, in this order: the session has not expired
   (`SessionExpired`), `recipient` is the session's `target` (`WrongRecipient`),
   `amount <= remaining` (`LimitExceeded`), and the wallet keeps its rent-exempt minimum
   (`InsufficientFunds`). Then lower `remaining` and move the lamports. Add
   `has_one = wallet` and `has_one = session_key` to the `session` of `Spend`: the session must
   be for this wallet and for the signing key.
3. `revoke_session`, signed by the owner: close the session and return its rent to the owner.
   In the `Revoke` struct add `close = owner` and `has_one = wallet` to the `session`.

A wallet that is owned by the program can be debited directly: subtract from its lamports and
add to the recipient's (the system program is not involved, which is why the program must
protect the rent-exempt minimum itself).

The tests send real transactions to your compiled program in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html).

## Examples

```text
create_session(key K, target T, expires_at = now + 3600, limit = 2 SOL) by the owner
spend(1 SOL, recipient T) signed by K        -> ok, remaining = 1 SOL
spend(1 SOL + 1)                             -> LimitExceeded (6004)
spend(1) to another account                  -> WrongRecipient (6003)
at now = expires_at: spend(1)                -> SessionExpired (6002)

another key signs with K's session           -> ConstraintHasOne (2001)
a session of the attacker's own wallet used on the victim's wallet -> ConstraintHasOne
the owner revokes the session                -> the session account is closed
```

## Constraints

- A failed instruction must change no balance and no `remaining`.
- Use checked arithmetic; never let the wallet fall below its rent-exempt minimum.
- Do not change the account structs' fields, the instruction signatures or the tests.

## Hints

1. `Rent::get()?.minimum_balance(wallet.to_account_info().data_len())` is the rent-exempt
   minimum of the wallet account.
2. `**account_info.try_borrow_mut_lamports()? -= amount;` debits an account the program owns.
3. `#[account(mut, close = owner, has_one = wallet)]` closes the account into `owner` after the
   handler returns.

## Starter code

Write your code in [`anchor/practice/p0846_session_keys/src/lib.rs`](../anchor/practice/p0846_session_keys/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0846_session_keys/Cargo.toml
cargo test -p p0846_session_keys_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("9tCotHpdxUV7pvREqMXEna4yZ5RQQ64UyWeypJK7wZay");

/// The longest a session may live: 7 days.
pub const MAX_SESSION_SECS: i64 = 7 * 24 * 60 * 60;

#[program]
pub mod p0846_session_keys {
    use super::*;

    pub fn create_wallet(ctx: Context<CreateWallet>) -> Result<()> {
        ctx.accounts.wallet.owner = ctx.accounts.owner.key();
        Ok(())
    }

    pub fn create_session(
        ctx: Context<CreateSession>,
        session_key: Pubkey,
        target: Pubkey,
        expires_at: i64,
        limit: u64,
    ) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn spend(ctx: Context<Spend>, amount: u64) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn revoke_session(_ctx: Context<Revoke>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateWallet<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Wallet::INIT_SPACE,
        seeds = [b"wallet", owner.key().as_ref()],
        bump
    )]
    pub wallet: Account<'info, Wallet>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(session_key: Pubkey)]
pub struct CreateSession<'info> {
    #[account()]
    pub wallet: Account<'info, Wallet>,
    #[account(
        init,
        payer = owner,
        space = 8 + Session::INIT_SPACE,
        seeds = [b"session", wallet.key().as_ref(), session_key.as_ref()],
        bump
    )]
    pub session: Account<'info, Session>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Spend<'info> {
    #[account(mut)]
    pub wallet: Account<'info, Wallet>,
    #[account(mut)]
    pub session: Account<'info, Session>,
    pub session_key: Signer<'info>,
    #[account(mut)]
    pub recipient: SystemAccount<'info>,
}

#[derive(Accounts)]
pub struct Revoke<'info> {
    #[account(has_one = owner)]
    pub wallet: Account<'info, Wallet>,
    #[account(mut)]
    pub session: Account<'info, Session>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Wallet {
    pub owner: Pubkey,
}

#[account]
#[derive(InitSpace)]
pub struct Session {
    pub wallet: Pubkey,
    pub session_key: Pubkey,
    /// The only account the session key may pay.
    pub target: Pubkey,
    /// Unix timestamp from which the session is dead.
    pub expires_at: i64,
    /// Lamports the session key may still spend.
    pub remaining: u64,
}

#[error_code]
pub enum SessionError {
    #[msg("the expiry must be in the future and at most 7 days away")]
    InvalidExpiry,
    #[msg("the spending limit must be above zero")]
    InvalidLimit,
    #[msg("the session has expired")]
    SessionExpired,
    #[msg("the recipient is not the session's target")]
    WrongRecipient,
    #[msg("the amount is above the remaining allowance")]
    LimitExceeded,
    #[msg("the wallet must keep its rent-exempt minimum")]
    InsufficientFunds,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const T0: i64 = 1_700_000_000;
    const SOL: u64 = 1_000_000_000;

    fn wallet_address(owner: Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"wallet", owner.as_ref()], &ID).0
    }

    fn session_address(wallet: Pubkey, key: Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"session", wallet.as_ref(), key.as_ref()], &ID).0
    }

    fn set_time(svm: &mut LiteSVM, unix_timestamp: i64) {
        let mut clock: Clock = svm.get_sysvar();
        clock.unix_timestamp = unix_timestamp;
        svm.set_sysvar(&clock);
    }

    /// The wallet owner (also the fee payer) with its funded wallet.
    fn new_wallet(svm: &mut LiteSVM, owner: &Keypair, lamports: u64) -> Pubkey {
        let wallet = wallet_address(owner.pubkey());
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreateWallet {
                wallet,
                owner: owner.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::CreateWallet {}.data(),
        };
        send(svm, owner, &[ix], &[]).expect("create_wallet");
        let transfer = system_transfer(owner.pubkey(), wallet, lamports);
        send(svm, owner, &[transfer], &[]).expect("fund the wallet");
        wallet
    }

    /// A plain system-program transfer instruction (type 2: u32 tag + u64 lamports).
    fn system_transfer(from: Pubkey, to: Pubkey, lamports: u64) -> Instruction {
        let mut data = 2u32.to_le_bytes().to_vec();
        data.extend_from_slice(&lamports.to_le_bytes());
        Instruction {
            program_id: SYSTEM,
            accounts: vec![AccountMeta::new(from, true), AccountMeta::new(to, false)],
            data,
        }
    }

    fn create_session(
        svm: &mut LiteSVM,
        signer: &Keypair,
        wallet: Pubkey,
        session_key: Pubkey,
        target: Pubkey,
        expires_at: i64,
        limit: u64,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreateSession {
                wallet,
                session: session_address(wallet, session_key),
                owner: signer.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::CreateSession {
                session_key,
                target,
                expires_at,
                limit,
            }
            .data(),
        };
        send(svm, signer, &[ix], &[])
    }

    fn spend_ix(
        wallet: Pubkey,
        session: Pubkey,
        key: Pubkey,
        recipient: Pubkey,
        amount: u64,
    ) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Spend {
                wallet,
                session,
                session_key: key,
                recipient,
            }
            .to_account_metas(None),
            data: instruction::Spend { amount }.data(),
        }
    }

    /// `payer` pays the fee, `key` signs as the session key.
    fn spend(
        svm: &mut LiteSVM,
        payer: &Keypair,
        key: &Keypair,
        wallet: Pubkey,
        recipient: Pubkey,
        amount: u64,
    ) -> TransactionResult {
        let session = session_address(wallet, key.pubkey());
        let ix = spend_ix(wallet, session, key.pubkey(), recipient, amount);
        send(svm, payer, &[ix], &[key])
    }

    fn revoke(
        svm: &mut LiteSVM,
        signer: &Keypair,
        wallet: Pubkey,
        session: Pubkey,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Revoke {
                wallet,
                session,
                owner: signer.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::RevokeSession {}.data(),
        };
        send(svm, signer, &[ix], &[])
    }

    fn session(svm: &LiteSVM, address: Pubkey) -> Session {
        let account = svm.get_account(&address).expect("session exists");
        Session::try_deserialize(&mut account.data.as_slice()).expect("a Session")
    }

    fn lamports(svm: &LiteSVM, address: Pubkey) -> u64 {
        svm.get_account(&address).map_or(0, |a| a.lamports)
    }

    fn session_error(e: SessionError) -> Option<u32> {
        Some(u32::from(e))
    }

    fn anchor_error(e: anchor_lang::error::ErrorCode) -> Option<u32> {
        Some(e as u32)
    }

    /// An owner with a wallet of 5 SOL, a session key and a target; one session of `limit`.
    struct World {
        svm: LiteSVM,
        owner: Keypair,
        wallet: Pubkey,
        key: Keypair,
        target: Pubkey,
        /// Lamports the target held before any spend.
        target_start: u64,
    }

    fn world(limit: u64) -> World {
        let (mut svm, owner) = test_utils::setup!(ID);
        set_time(&mut svm, T0);
        let wallet = new_wallet(&mut svm, &owner, 5 * SOL);
        let key = Keypair::new();
        let target = Pubkey::new_unique();
        // The runtime refuses a payment that leaves a new account below the rent-exempt
        // minimum, so the target starts as an existing account that holds it.
        let target_start = svm.minimum_balance_for_rent_exemption(0);
        svm.airdrop(&target, target_start).expect("fund the target");
        create_session(
            &mut svm,
            &owner,
            wallet,
            key.pubkey(),
            target,
            T0 + 3600,
            limit,
        )
        .expect("create_session");
        World {
            svm,
            owner,
            wallet,
            key,
            target,
            target_start,
        }
    }

    #[test]
    fn a_session_key_spends_inside_its_scope() {
        let mut w = world(2 * SOL);
        let stored = session(&w.svm, session_address(w.wallet, w.key.pubkey()));
        assert_eq!(stored.target, w.target);
        assert_eq!(stored.remaining, 2 * SOL);
        let before = lamports(&w.svm, w.wallet);
        spend(&mut w.svm, &w.owner, &w.key, w.wallet, w.target, SOL).expect("1 SOL");
        assert_eq!(lamports(&w.svm, w.target) - w.target_start, SOL);
        assert_eq!(lamports(&w.svm, w.wallet), before - SOL);
        let address = session_address(w.wallet, w.key.pubkey());
        assert_eq!(session(&w.svm, address).remaining, SOL);
        spend(&mut w.svm, &w.owner, &w.key, w.wallet, w.target, SOL).expect("exactly the limit");
        assert_eq!(session(&w.svm, address).remaining, 0);
        let result = spend(&mut w.svm, &w.owner, &w.key, w.wallet, w.target, 1);
        assert_eq!(
            custom_error(&result),
            session_error(SessionError::LimitExceeded)
        );
        assert_eq!(lamports(&w.svm, w.target) - w.target_start, 2 * SOL);
    }

    #[test]
    fn a_session_dies_at_its_expiry_second() {
        let mut w = world(2 * SOL);
        set_time(&mut w.svm, T0 + 3599);
        spend(&mut w.svm, &w.owner, &w.key, w.wallet, w.target, 10).expect("one second left");
        set_time(&mut w.svm, T0 + 3600);
        let result = spend(&mut w.svm, &w.owner, &w.key, w.wallet, w.target, 10);
        assert_eq!(
            custom_error(&result),
            session_error(SessionError::SessionExpired)
        );
        assert_eq!(lamports(&w.svm, w.target) - w.target_start, 10);
    }

    #[test]
    fn spending_is_limited_to_the_target() {
        let mut w = world(2 * SOL);
        spend(&mut w.svm, &w.owner, &w.key, w.wallet, w.target, 5).expect("the target");
        let elsewhere = Pubkey::new_unique();
        let result = spend(&mut w.svm, &w.owner, &w.key, w.wallet, elsewhere, 5);
        assert_eq!(
            custom_error(&result),
            session_error(SessionError::WrongRecipient)
        );
        assert_eq!(lamports(&w.svm, elsewhere), 0);
    }

    #[test]
    fn the_wallet_keeps_its_rent_exempt_minimum() {
        let mut w = world(10 * SOL);
        let minimum = w
            .svm
            .minimum_balance_for_rent_exemption(8 + Wallet::INIT_SPACE);
        let spendable = lamports(&w.svm, w.wallet) - minimum;
        let result = spend(
            &mut w.svm,
            &w.owner,
            &w.key,
            w.wallet,
            w.target,
            spendable + 1,
        );
        assert_eq!(
            custom_error(&result),
            session_error(SessionError::InsufficientFunds)
        );
        let result = spend(&mut w.svm, &w.owner, &w.key, w.wallet, w.target, 6 * SOL);
        assert_eq!(
            custom_error(&result),
            session_error(SessionError::InsufficientFunds)
        );
        spend(&mut w.svm, &w.owner, &w.key, w.wallet, w.target, spendable)
            .expect("everything above the minimum");
        assert_eq!(lamports(&w.svm, w.wallet), minimum);
    }

    #[test]
    fn another_key_cannot_use_someone_elses_session() {
        let mut w = world(2 * SOL);
        spend(&mut w.svm, &w.owner, &w.key, w.wallet, w.target, 5).expect("honest spend");
        let thief = Keypair::new();
        let session = session_address(w.wallet, w.key.pubkey());
        let ix = spend_ix(w.wallet, session, thief.pubkey(), w.target, SOL);
        let result = send(&mut w.svm, &w.owner, &[ix], &[&thief]);
        assert_eq!(
            custom_error(&result),
            anchor_error(anchor_lang::error::ErrorCode::ConstraintHasOne)
        );
        assert_eq!(session_remaining(&w), 2 * SOL - 5);
    }

    fn session_remaining(w: &World) -> u64 {
        session(&w.svm, session_address(w.wallet, w.key.pubkey())).remaining
    }

    #[test]
    fn the_session_key_must_sign() {
        let mut w = world(2 * SOL);
        spend(&mut w.svm, &w.owner, &w.key, w.wallet, w.target, 5).expect("honest spend");
        let session = session_address(w.wallet, w.key.pubkey());
        let mut ix = spend_ix(w.wallet, session, w.key.pubkey(), w.target, SOL);
        ix.accounts[2].is_signer = false;
        let result = send(&mut w.svm, &w.owner, &[ix], &[]);
        assert_eq!(
            custom_error(&result),
            anchor_error(anchor_lang::error::ErrorCode::AccountNotSigner)
        );
        assert_eq!(session_remaining(&w), 2 * SOL - 5);
    }

    #[test]
    fn a_session_of_the_attackers_wallet_does_not_work_on_the_victims_wallet() {
        let mut w = world(2 * SOL);
        spend(&mut w.svm, &w.owner, &w.key, w.wallet, w.target, 5).expect("honest spend");
        let attacker = funded_keypair(&mut w.svm, 10 * SOL);
        let attacker_wallet = new_wallet(&mut w.svm, &attacker, SOL);
        let attacker_key = Keypair::new();
        create_session(
            &mut w.svm,
            &attacker,
            attacker_wallet,
            attacker_key.pubkey(),
            attacker.pubkey(),
            T0 + 3600,
            1_000 * SOL,
        )
        .expect("the attacker's own session");
        let before = lamports(&w.svm, w.wallet);
        // The attacker's session and key, but the victim's wallet.
        let session = session_address(attacker_wallet, attacker_key.pubkey());
        let ix = spend_ix(
            w.wallet,
            session,
            attacker_key.pubkey(),
            attacker.pubkey(),
            SOL,
        );
        let result = send(&mut w.svm, &attacker, &[ix], &[&attacker_key]);
        assert_eq!(
            custom_error(&result),
            anchor_error(anchor_lang::error::ErrorCode::ConstraintHasOne)
        );
        assert_eq!(lamports(&w.svm, w.wallet), before);
    }

    #[test]
    fn only_the_owner_creates_sessions() {
        let mut w = world(2 * SOL);
        let attacker = funded_keypair(&mut w.svm, SOL);
        let result = create_session(
            &mut w.svm,
            &attacker,
            w.wallet,
            attacker.pubkey(),
            attacker.pubkey(),
            T0 + 3600,
            5 * SOL,
        );
        assert_eq!(
            custom_error(&result),
            anchor_error(anchor_lang::error::ErrorCode::ConstraintHasOne)
        );
        assert!(w
            .svm
            .get_account(&session_address(w.wallet, attacker.pubkey()))
            .is_none());
        spend(&mut w.svm, &w.owner, &w.key, w.wallet, w.target, 5).expect("honest spend");
    }

    #[test]
    fn session_terms_are_validated() {
        let (mut svm, owner) = test_utils::setup!(ID);
        set_time(&mut svm, T0);
        let wallet = new_wallet(&mut svm, &owner, SOL);
        let key = Pubkey::new_unique();
        let target = Pubkey::new_unique();
        let attempt = |svm: &mut LiteSVM, expires_at: i64, limit: u64| {
            create_session(svm, &owner, wallet, key, target, expires_at, limit)
        };
        let result = attempt(&mut svm, T0, 5);
        assert_eq!(
            custom_error(&result),
            session_error(SessionError::InvalidExpiry),
            "not in the future"
        );
        let result = attempt(&mut svm, T0 + MAX_SESSION_SECS + 1, 5);
        assert_eq!(
            custom_error(&result),
            session_error(SessionError::InvalidExpiry),
            "more than 7 days"
        );
        let result = attempt(&mut svm, T0 + 60, 0);
        assert_eq!(
            custom_error(&result),
            session_error(SessionError::InvalidLimit)
        );
        attempt(&mut svm, T0 + MAX_SESSION_SECS, 5).expect("exactly 7 days is allowed");
        let stored = session(&svm, session_address(wallet, key));
        assert_eq!(stored.expires_at, T0 + MAX_SESSION_SECS);
    }

    #[test]
    fn revoking_closes_the_session() {
        let mut w = world(2 * SOL);
        spend(&mut w.svm, &w.owner, &w.key, w.wallet, w.target, 5).expect("honest spend");
        let address = session_address(w.wallet, w.key.pubkey());
        revoke(&mut w.svm, &w.owner, w.wallet, address).expect("the owner revokes");
        assert!(
            w.svm.get_account(&address).is_none(),
            "the session is closed"
        );
        let result = spend(&mut w.svm, &w.owner, &w.key, w.wallet, w.target, 5);
        assert_eq!(
            custom_error(&result),
            anchor_error(anchor_lang::error::ErrorCode::AccountNotInitialized)
        );
        create_session(
            &mut w.svm,
            &w.owner,
            w.wallet,
            w.key.pubkey(),
            w.target,
            T0 + 60,
            SOL,
        )
        .expect("the same key can get a new session");
    }

    #[test]
    fn only_the_owner_can_revoke_a_session_of_the_wallet() {
        let mut w = world(2 * SOL);
        spend(&mut w.svm, &w.owner, &w.key, w.wallet, w.target, 5).expect("honest spend");
        let address = session_address(w.wallet, w.key.pubkey());
        let attacker = funded_keypair(&mut w.svm, 10 * SOL);
        // 1. The victim's wallet with the attacker as the signer.
        let result = revoke(&mut w.svm, &attacker, w.wallet, address);
        assert_eq!(
            custom_error(&result),
            anchor_error(anchor_lang::error::ErrorCode::ConstraintHasOne)
        );
        // 2. The attacker's own wallet with the victim's session, to collect its rent.
        let attacker_wallet = new_wallet(&mut w.svm, &attacker, SOL);
        let result = revoke(&mut w.svm, &attacker, attacker_wallet, address);
        assert_eq!(
            custom_error(&result),
            anchor_error(anchor_lang::error::ErrorCode::ConstraintHasOne)
        );
        assert_eq!(session_remaining(&w), 2 * SOL - 5);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** A session key is a capability, so every instruction that uses it must prove three
things: the capability is for this wallet (`has_one = wallet`), it is held by the signer
(`has_one = session_key` plus a `Signer`), and it is still valid (expiry, target, remaining
allowance). Without `has_one = wallet`, a session that an attacker made on their own wallet
could be pointed at a victim's wallet; without `has_one = session_key`, anyone could use a
session whose address they know. The owner-only instructions (`create_session`, `revoke`) rely
on `has_one = owner` of the wallet, and revoking relies on `close`, which moves the lamports
and marks the account closed so it cannot be revived in the same transaction.

The wallet is program-owned, so the program may debit its lamports directly. The runtime
only checks that the transaction balances and that rent-exempt accounts stay rent-exempt or
empty; keeping the rent-exempt minimum for a wallet that should stay alive is the program's job.

**Rust concepts:** `has_one` and `close` constraints, `#[instruction(...)]` arguments in
seeds, `try_borrow_mut_lamports`, `checked_sub`, `Rent::get`, `SystemAccount`.

```rust
use anchor_lang::prelude::*;

declare_id!("9tCotHpdxUV7pvREqMXEna4yZ5RQQ64UyWeypJK7wZay");

/// The longest a session may live: 7 days.
pub const MAX_SESSION_SECS: i64 = 7 * 24 * 60 * 60;

#[program]
pub mod p0846_session_keys {
    use super::*;

    pub fn create_wallet(ctx: Context<CreateWallet>) -> Result<()> {
        ctx.accounts.wallet.owner = ctx.accounts.owner.key();
        Ok(())
    }

    pub fn create_session(
        ctx: Context<CreateSession>,
        session_key: Pubkey,
        target: Pubkey,
        expires_at: i64,
        limit: u64,
    ) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        require!(
            expires_at > now && expires_at <= now.saturating_add(MAX_SESSION_SECS),
            SessionError::InvalidExpiry
        );
        require!(limit > 0, SessionError::InvalidLimit);
        ctx.accounts.session.set_inner(Session {
            wallet: ctx.accounts.wallet.key(),
            session_key,
            target,
            expires_at,
            remaining: limit,
        });
        Ok(())
    }

    pub fn spend(ctx: Context<Spend>, amount: u64) -> Result<()> {
        let session = &mut ctx.accounts.session;
        require!(
            Clock::get()?.unix_timestamp < session.expires_at,
            SessionError::SessionExpired
        );
        require_keys_eq!(
            ctx.accounts.recipient.key(),
            session.target,
            SessionError::WrongRecipient
        );
        require!(amount <= session.remaining, SessionError::LimitExceeded);
        let wallet = ctx.accounts.wallet.to_account_info();
        let minimum = Rent::get()?.minimum_balance(wallet.data_len());
        let left = wallet
            .lamports()
            .checked_sub(amount)
            .ok_or(error!(SessionError::InsufficientFunds))?;
        require!(left >= minimum, SessionError::InsufficientFunds);
        session.remaining -= amount;
        **wallet.try_borrow_mut_lamports()? -= amount;
        **ctx.accounts.recipient.try_borrow_mut_lamports()? += amount;
        Ok(())
    }

    pub fn revoke_session(_ctx: Context<Revoke>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateWallet<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Wallet::INIT_SPACE,
        seeds = [b"wallet", owner.key().as_ref()],
        bump
    )]
    pub wallet: Account<'info, Wallet>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(session_key: Pubkey)]
pub struct CreateSession<'info> {
    #[account(has_one = owner)]
    pub wallet: Account<'info, Wallet>,
    #[account(
        init,
        payer = owner,
        space = 8 + Session::INIT_SPACE,
        seeds = [b"session", wallet.key().as_ref(), session_key.as_ref()],
        bump
    )]
    pub session: Account<'info, Session>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Spend<'info> {
    #[account(mut)]
    pub wallet: Account<'info, Wallet>,
    #[account(mut, has_one = wallet, has_one = session_key)]
    pub session: Account<'info, Session>,
    pub session_key: Signer<'info>,
    #[account(mut)]
    pub recipient: SystemAccount<'info>,
}

#[derive(Accounts)]
pub struct Revoke<'info> {
    #[account(has_one = owner)]
    pub wallet: Account<'info, Wallet>,
    #[account(mut, close = owner, has_one = wallet)]
    pub session: Account<'info, Session>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Wallet {
    pub owner: Pubkey,
}

#[account]
#[derive(InitSpace)]
pub struct Session {
    pub wallet: Pubkey,
    pub session_key: Pubkey,
    /// The only account the session key may pay.
    pub target: Pubkey,
    /// Unix timestamp from which the session is dead.
    pub expires_at: i64,
    /// Lamports the session key may still spend.
    pub remaining: u64,
}

#[error_code]
pub enum SessionError {
    #[msg("the expiry must be in the future and at most 7 days away")]
    InvalidExpiry,
    #[msg("the spending limit must be above zero")]
    InvalidLimit,
    #[msg("the session has expired")]
    SessionExpired,
    #[msg("the recipient is not the session's target")]
    WrongRecipient,
    #[msg("the amount is above the remaining allowance")]
    LimitExceeded,
    #[msg("the wallet must keep its rent-exempt minimum")]
    InsufficientFunds,
}
```

Full tested solution: [`anchor/solutions/p0846_session_keys/src/lib.rs`](../anchor/solutions/p0846_session_keys/src/lib.rs)

</details>
