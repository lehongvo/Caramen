# Problem 1110: Batch Payout Through `remaining_accounts`

- **Difficulty:** Hard
- **Topics:** Anchor 1.x, `ctx.remaining_accounts`, writable and owner checks, duplicate accounts, `Lamports` (`add_lamports`, `sub_lamports`), rent-exempt reserve, ordered validation, atomic rollback, LiteSVM
- **Source:** Original · [`Context`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/context/struct.Context.html) · [`Lamports`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/trait.Lamports.html)

## Real-world context

**From security reviews:** Helius' guide to Solana program security lists `remaining_accounts`
and duplicate mutable accounts among the vulnerability classes it covers, next to signer and
owner checks
([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

Payroll, airdrop and reward programs pay a variable number of wallets in one transaction, and
the only place those wallets can arrive is `remaining_accounts`. Anchor validates none of them,
so the loop that pays them is the part of the program an auditor reads line by line.

## Problem

A treasury program holds lamports in one PDA, `Treasury { admin, total_paid, bump }` with seeds
`[b"treasury"]`. `initialize()` (given) creates it. Anyone may send lamports to its address.

`payout(amounts)` is called by the admin (the `Payout` struct checks `has_one = admin`, the
signature and the PDA). The recipients are **not** declared in the accounts struct: the client
appends them after the declared accounts, so they arrive in `ctx.remaining_accounts`, in
order, and `amounts[i]` is the payment for the i-th one. Write the body of `payout`.

First the shape of the batch, in this order:

1. `remaining_accounts.len() != amounts.len()` fails with `PayoutError::LengthMismatch`;
2. an empty batch fails with `PayoutError::EmptyBatch`;
3. more than `MAX_RECIPIENTS` (8) recipients fails with `PayoutError::BatchTooLarge`.

Then walk the recipients **in index order**. For each one check these rules in this order and
stop at the first that fails, so the error always names the first bad account:

1. the account is writable (`is_writable`), else `PayoutError::NotWritable`;
2. it is owned by the System Program, so it is a plain wallet (an address that holds nothing
   yet is owned by the System Program too), else `PayoutError::NotAWallet`;
3. it is not the `admin` (nobody pays themselves), else `PayoutError::SelfPayment`;
4. no earlier recipient has the same address, else `PayoutError::DuplicateRecipient`;
5. `amounts[i] > 0`, else `PayoutError::ZeroAmount`;
6. the treasury can pay it: the lamports it holds at this moment, minus the rent-exempt
   minimum for its own data, are at least `amounts[i]`, else `PayoutError::InsufficientFunds`.

If the recipient passes, move `amounts[i]` lamports from the treasury to the recipient right
away (the treasury is owned by this program, so it can debit its own lamports directly). After
the loop, add everything that was paid to `treasury.total_paid`; a sum that does not fit in a
`u64` fails with `PayoutError::Overflow`. A failed instruction rolls everything back, earlier
payments of the same batch included.

The tests build real transactions and run them in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled
program. Without your checks the runtime still refuses some of these mistakes, but with a
generic error; the tests assert the specific one.

## Examples

```text
treasury holds rent + 10_000_000 lamports; recipients A, B, C are new wallets
payout([1_000_000, 2_500_000, 750_000]), remaining = [A, B, C]
    -> A, B, C receive exactly those amounts, the treasury keeps rent + 5_750_000, total_paid = 4_250_000
payout([1, 2]),             remaining = [A, B, C]  -> LengthMismatch (6000)
payout([]),                 remaining = []         -> EmptyBatch (6001)
payout([1_000_000; 9]),     nine recipients        -> BatchTooLarge (6002)

payout([5_000_000, 5_000_000, 5_000_000]), remaining = [A, B, B]  -> DuplicateRecipient (6006), nothing paid
payout([5_000_000, 5_000_000]), remaining = [A, X] where X is owned by another program -> NotAWallet (6004)
payout([5_000_000, 0, 5_000_000]), remaining = [A, B, C], C read-only -> ZeroAmount (6007), the
    first bad account is B, not C
available 5_000_000: payout([3_000_000, 3_000_000]) -> InsufficientFunds (6008), A is not paid either
                     payout([3_000_000, 2_000_000]) -> ok, the treasury is left with its rent
```

## Constraints

- Do not change the account structs, the error enum, the instruction signatures or the tests.
- Validate a recipient before you touch its lamports, and use checked arithmetic only.
- A transfer to an address that holds nothing must leave it rent-exempt (the runtime fails the
  whole transaction otherwise): the tests use amounts that satisfy this.

## Hints

1. `ctx.remaining_accounts` is a slice of `AccountInfo`: `iter().zip(amounts.iter())` pairs
   each with its amount, and `.enumerate()` gives the index for the duplicate check against
   `remaining_accounts[..i]`.
2. `info.is_writable`, `info.owner` and `info.key` are plain fields. The System Program id is
   `anchor_lang::system_program::ID`.
3. Account data is rent-exempt when `Rent::get()?.minimum_balance(data_len)` lamports remain.
   `Lamports::sub_lamports` and `add_lamports` change the balances of `AccountInfo`s with
   checked arithmetic.

## Starter code

Write your code in [`anchor/practice/p1110_remaining_accounts_batch_payout/src/lib.rs`](../anchor/practice/p1110_remaining_accounts_batch_payout/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1110_remaining_accounts_batch_payout/Cargo.toml
cargo test -p p1110_remaining_accounts_batch_payout_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("9xVKvihP3CWYxp7DaQ1M8ki3yas97SFJsKUtr5cb16Ze");

/// The most recipients one `payout` may carry.
pub const MAX_RECIPIENTS: usize = 8;

#[program]
pub mod p1110_remaining_accounts_batch_payout {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.treasury.set_inner(Treasury {
            admin: ctx.accounts.admin.key(),
            total_paid: 0,
            bump: ctx.bumps.treasury,
        });
        Ok(())
    }

    pub fn payout(ctx: Context<Payout>, amounts: Vec<u64>) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = admin, space = 8 + Treasury::INIT_SPACE, seeds = [b"treasury"], bump)]
    pub treasury: Account<'info, Treasury>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Payout<'info> {
    #[account(mut, seeds = [b"treasury"], bump = treasury.bump, has_one = admin)]
    pub treasury: Account<'info, Treasury>,
    pub admin: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Treasury {
    pub admin: Pubkey,
    /// Everything this treasury has ever paid out, in lamports.
    pub total_paid: u64,
    pub bump: u8,
}

#[error_code]
pub enum PayoutError {
    #[msg("the number of amounts differs from the number of recipient accounts")]
    LengthMismatch,
    #[msg("the batch has no recipients")]
    EmptyBatch,
    #[msg("the batch has more recipients than MAX_RECIPIENTS")]
    BatchTooLarge,
    #[msg("a recipient account is not writable")]
    NotWritable,
    #[msg("a recipient account is not owned by the System Program")]
    NotAWallet,
    #[msg("the admin cannot be a recipient")]
    SelfPayment,
    #[msg("the same recipient appears twice in the batch")]
    DuplicateRecipient,
    #[msg("a payment amount is zero")]
    ZeroAmount,
    #[msg("the treasury cannot pay this amount and stay rent-exempt")]
    InsufficientFunds,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::error::ErrorCode;
    use anchor_lang::{AccountDeserialize, AccountSerialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const SOL: u64 = 1_000_000_000;

    fn treasury_address() -> (Pubkey, u8) {
        Pubkey::find_program_address(&[b"treasury"], &ID)
    }

    fn error(e: PayoutError) -> Option<u32> {
        Some(u32::from(e))
    }

    /// A recipient account of the batch and whether the client marks it writable.
    type Recipient = (Pubkey, bool);

    fn writable(key: Pubkey) -> Recipient {
        (key, true)
    }

    fn read_only(key: Pubkey) -> Recipient {
        (key, false)
    }

    fn new_wallet() -> Pubkey {
        Pubkey::new_unique()
    }

    fn payout_ix(signer: Pubkey, recipients: &[Recipient], amounts: &[u64]) -> Instruction {
        let mut metas = accounts::Payout {
            treasury: treasury_address().0,
            admin: signer,
        }
        .to_account_metas(None);
        metas.extend(recipients.iter().map(|&(key, is_writable)| {
            if is_writable {
                AccountMeta::new(key, false)
            } else {
                AccountMeta::new_readonly(key, false)
            }
        }));
        Instruction {
            program_id: ID,
            accounts: metas,
            data: instruction::Payout {
                amounts: amounts.to_vec(),
            }
            .data(),
        }
    }

    /// A treasury holding its rent plus `funds` lamports, and its admin.
    struct Fixture {
        svm: LiteSVM,
        admin: Keypair,
    }

    fn fixture(funds: u64) -> Fixture {
        let (mut svm, admin) = test_utils::setup!(ID);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                treasury: treasury_address().0,
                admin: admin.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize {}.data(),
        };
        send(&mut svm, &admin, &[ix], &[]).expect("initialize");
        let mut f = Fixture { svm, admin };
        f.fund(funds);
        f
    }

    impl Fixture {
        fn fund(&mut self, lamports: u64) {
            let ix = anchor_lang::solana_program::system_instruction::transfer(
                &self.admin.pubkey(),
                &treasury_address().0,
                lamports,
            );
            send(&mut self.svm, &self.admin, &[ix], &[]).expect("fund the treasury");
        }

        fn reserve(&self) -> u64 {
            self.svm
                .minimum_balance_for_rent_exemption(8 + Treasury::INIT_SPACE)
        }

        fn payout(&mut self, recipients: &[Recipient], amounts: &[u64]) -> TransactionResult {
            let ix = payout_ix(self.admin.pubkey(), recipients, amounts);
            send(&mut self.svm, &self.admin, &[ix], &[])
        }

        fn balance(&self, key: Pubkey) -> u64 {
            self.svm.get_balance(&key).unwrap_or(0)
        }

        fn treasury_balance(&self) -> u64 {
            self.balance(treasury_address().0)
        }

        fn treasury(&self) -> Treasury {
            let account = self.svm.get_account(&treasury_address().0).unwrap();
            Treasury::try_deserialize(&mut account.data.as_slice()).unwrap()
        }

        /// Asserts that a rejected batch moved nothing.
        fn assert_untouched(&self, before: u64, wallets: &[Pubkey]) {
            assert_eq!(
                self.treasury_balance(),
                before,
                "the treasury kept its lamports"
            );
            for wallet in wallets {
                assert_eq!(self.balance(*wallet), 0, "{wallet} was not paid");
            }
        }
    }

    #[test]
    fn pays_every_recipient_in_one_instruction() {
        let mut f = fixture(10_000_000);
        let reserve = f.reserve();
        let (a, b, c) = (new_wallet(), new_wallet(), new_wallet());
        f.payout(
            &[writable(a), writable(b), writable(c)],
            &[1_000_000, 2_500_000, 750_000],
        )
        .expect("a batch of three");
        assert_eq!(f.balance(a), 1_000_000);
        assert_eq!(f.balance(b), 2_500_000);
        assert_eq!(f.balance(c), 750_000);
        assert_eq!(f.treasury_balance(), reserve + 5_750_000);
        assert_eq!(f.treasury().total_paid, 4_250_000);

        f.payout(&[writable(a)], &[500_000])
            .expect("a wallet that exists can be paid again");
        assert_eq!(f.balance(a), 1_500_000);
        assert_eq!(f.treasury().total_paid, 4_750_000);

        let full: Vec<Recipient> = (0..MAX_RECIPIENTS)
            .map(|_| writable(new_wallet()))
            .collect();
        f.payout(&full, &[500_000; MAX_RECIPIENTS])
            .expect("MAX_RECIPIENTS recipients are allowed");
        assert_eq!(f.treasury().total_paid, 4_750_000 + 4_000_000);
        assert_eq!(f.treasury_balance(), reserve + 10_000_000 - 8_750_000);
    }

    #[test]
    fn only_the_admin_can_pay() {
        let mut f = fixture(10_000_000);
        let a = new_wallet();
        f.payout(&[writable(a)], &[1_000_000])
            .expect("the admin pays");
        let before = f.treasury_balance();
        let mallory = funded_keypair(&mut f.svm, SOL);
        let ix = payout_ix(
            mallory.pubkey(),
            &[writable(mallory.pubkey())],
            &[5_000_000],
        );
        let result = send(&mut f.svm, &mallory, &[ix], &[]);
        assert_eq!(
            custom_error(&result),
            Some(ErrorCode::ConstraintHasOne as u32)
        );
        assert_eq!(f.treasury_balance(), before);
    }

    #[test]
    fn the_shape_of_the_batch_is_checked_first() {
        let mut f = fixture(10_000_000);
        let before = f.treasury_balance();
        let wallets: Vec<Pubkey> = (0..MAX_RECIPIENTS + 1).map(|_| new_wallet()).collect();
        let batch =
            |n: usize| -> Vec<Recipient> { wallets[..n].iter().map(|w| writable(*w)).collect() };

        let result = f.payout(&batch(3), &[1_000_000, 1_000_000]);
        assert_eq!(custom_error(&result), error(PayoutError::LengthMismatch));
        let result = f.payout(&batch(0), &[]);
        assert_eq!(custom_error(&result), error(PayoutError::EmptyBatch));
        let result = f.payout(&batch(MAX_RECIPIENTS + 1), &[500_000; MAX_RECIPIENTS + 1]);
        assert_eq!(custom_error(&result), error(PayoutError::BatchTooLarge));
        // A mismatch is reported before an empty or an oversized batch.
        let result = f.payout(&batch(0), &[1_000_000]);
        assert_eq!(custom_error(&result), error(PayoutError::LengthMismatch));
        let result = f.payout(&batch(MAX_RECIPIENTS + 1), &[500_000]);
        assert_eq!(custom_error(&result), error(PayoutError::LengthMismatch));
        f.assert_untouched(before, &wallets);
    }

    #[test]
    fn a_read_only_recipient_is_rejected_and_nothing_is_paid() {
        let mut f = fixture(10_000_000);
        let before = f.treasury_balance();
        let (a, b, c) = (new_wallet(), new_wallet(), new_wallet());
        let result = f.payout(
            &[writable(a), read_only(b), writable(c)],
            &[1_000_000, 1_000_000, 1_000_000],
        );
        assert_eq!(custom_error(&result), error(PayoutError::NotWritable));
        f.assert_untouched(before, &[a, b, c]);
    }

    #[test]
    fn recipients_must_be_plain_wallets() {
        let mut f = fixture(10_000_000);
        let before = f.treasury_balance();
        let a = new_wallet();
        let data_account = new_wallet();
        put_account(&mut f.svm, data_account, new_wallet(), vec![0; 32]);
        let token_account = new_wallet();
        put_account(
            &mut f.svm,
            token_account,
            anchor_spl::token::ID,
            vec![0; 165],
        );

        for (name, bad) in [
            ("an account of another program", data_account),
            ("a token account", token_account),
            ("the treasury itself", treasury_address().0),
        ] {
            let result = f.payout(&[writable(a), writable(bad)], &[1_000_000, 1_000_000]);
            assert_eq!(
                custom_error(&result),
                error(PayoutError::NotAWallet),
                "{name}"
            );
        }
        f.assert_untouched(before, &[a]);
        assert_eq!(
            f.balance(data_account),
            f.svm.minimum_balance_for_rent_exemption(32)
        );
    }

    #[test]
    fn the_admin_cannot_pay_themselves() {
        let mut f = fixture(10_000_000);
        let before = f.treasury_balance();
        let a = new_wallet();
        let admin = f.admin.pubkey();
        let result = f.payout(&[writable(a), writable(admin)], &[1_000_000, 1_000_000]);
        assert_eq!(custom_error(&result), error(PayoutError::SelfPayment));
        f.assert_untouched(before, &[a]);
    }

    #[test]
    fn a_recipient_listed_twice_is_rejected() {
        let mut f = fixture(10_000_000);
        let before = f.treasury_balance();
        let (a, b, c) = (new_wallet(), new_wallet(), new_wallet());
        let result = f.payout(
            &[writable(a), writable(b), writable(a)],
            &[1_000_000, 1_000_000, 1_000_000],
        );
        assert_eq!(
            custom_error(&result),
            error(PayoutError::DuplicateRecipient)
        );
        f.assert_untouched(before, &[a, b]);
        f.payout(
            &[writable(a), writable(b), writable(c)],
            &[1_000_000, 1_000_000, 1_000_000],
        )
        .expect("three different wallets with equal amounts are fine");
        assert_eq!(f.treasury().total_paid, 3_000_000);
    }

    #[test]
    fn a_zero_amount_is_rejected() {
        let mut f = fixture(10_000_000);
        let before = f.treasury_balance();
        let (a, b) = (new_wallet(), new_wallet());
        let result = f.payout(&[writable(a), writable(b)], &[1_000_000, 0]);
        assert_eq!(custom_error(&result), error(PayoutError::ZeroAmount));
        f.assert_untouched(before, &[a, b]);
    }

    #[test]
    fn the_first_bad_account_decides_the_error() {
        let mut f = fixture(10_000_000);
        let (a, b, c) = (new_wallet(), new_wallet(), new_wallet());
        let foreign = new_wallet();
        put_account(&mut f.svm, foreign, new_wallet(), vec![0; 8]);
        let admin = f.admin.pubkey();

        // Index 1 is read-only and index 2 is not a wallet: the earlier account wins.
        let result = f.payout(
            &[writable(a), read_only(b), writable(foreign)],
            &[1_000_000; 3],
        );
        assert_eq!(custom_error(&result), error(PayoutError::NotWritable));
        // Index 0 has a zero amount and index 1 is read-only: the earlier account wins again.
        let result = f.payout(&[writable(a), read_only(b)], &[0, 1_000_000]);
        assert_eq!(custom_error(&result), error(PayoutError::ZeroAmount));
        // Within one account the rules go in the order of the list.
        let result = f.payout(&[read_only(foreign)], &[1_000_000]);
        assert_eq!(custom_error(&result), error(PayoutError::NotWritable));
        let result = f.payout(&[writable(foreign)], &[0]);
        assert_eq!(custom_error(&result), error(PayoutError::NotAWallet));
        let result = f.payout(&[writable(admin), writable(admin)], &[1_000_000; 2]);
        assert_eq!(custom_error(&result), error(PayoutError::SelfPayment));
        let result = f.payout(&[writable(c), writable(c)], &[1_000_000, 0]);
        assert_eq!(
            custom_error(&result),
            error(PayoutError::DuplicateRecipient)
        );
        let result = f.payout(&[writable(c)], &[20_000_000_000]);
        assert_eq!(custom_error(&result), error(PayoutError::InsufficientFunds));
        let result = f.payout(&[writable(c)], &[0]);
        assert_eq!(custom_error(&result), error(PayoutError::ZeroAmount));
    }

    #[test]
    fn payments_cannot_dip_into_the_rent_reserve() {
        let mut f = fixture(5_000_000);
        let reserve = f.reserve();
        let (a, b) = (new_wallet(), new_wallet());
        // Each payment fits on its own; together they do not, and the first one is rolled back.
        let result = f.payout(&[writable(a), writable(b)], &[3_000_000, 3_000_000]);
        assert_eq!(custom_error(&result), error(PayoutError::InsufficientFunds));
        f.assert_untouched(reserve + 5_000_000, &[a, b]);

        f.payout(&[writable(a), writable(b)], &[3_000_000, 2_000_000])
            .expect("exactly everything above the reserve");
        assert_eq!(f.treasury_balance(), reserve, "only the rent is left");
        let result = f.payout(&[writable(a)], &[1]);
        assert_eq!(custom_error(&result), error(PayoutError::InsufficientFunds));
        assert_eq!(f.treasury().total_paid, 5_000_000);
    }

    #[test]
    fn the_total_paid_cannot_overflow() {
        let mut f = fixture(0);
        let treasury = Treasury {
            admin: f.admin.pubkey(),
            total_paid: u64::MAX - 1_500_000,
            bump: treasury_address().1,
        };
        let mut data = Vec::new();
        treasury.try_serialize(&mut data).unwrap();
        put_account(&mut f.svm, treasury_address().0, ID, data);
        f.fund(10_000_000);

        let a = new_wallet();
        f.payout(&[writable(a)], &[1_000_000]).expect("fits");
        assert_eq!(f.treasury().total_paid, u64::MAX - 500_000);
        let result = f.payout(&[writable(a)], &[1_000_000]);
        assert_eq!(custom_error(&result), error(PayoutError::Overflow));
        assert_eq!(f.treasury().total_paid, u64::MAX - 500_000);
        assert_eq!(f.balance(a), 1_000_000);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Anchor deserializes and checks the accounts you declare; everything in
`remaining_accounts` is a raw `AccountInfo` the caller chose. The loop therefore has to do
what the type system does for declared fields: *is it writable* (a read-only recipient would
fail later with `ReadonlyLamportChange`, a generic runtime error), *whose is it* (paying into a
program-owned account, even the treasury itself, is not paying a wallet), *is it a duplicate*
(the same wallet listed twice is paid twice, and the same account passed twice shares one
balance), and *is it a declared account in disguise* (the admin, here).

The order is part of the design. Checks that look only at the account come before the one
that needs the amount, and the reserve is checked against the balance **as it is now**, so
earlier payments count. Failing fast with a specific error, in index order, tells the operator
which line of the payroll file to fix, and the transaction's atomicity makes "stop at the
first bad account" safe: nothing is paid unless the whole batch is.

The batch size limit is not decoration. Every account costs 32 bytes in a transaction that has
1232 bytes in total, and every recipient costs compute units.

**Rust concepts:** `ctx.remaining_accounts`, `AccountInfo` fields, iterator `zip` and
`enumerate`, slicing for the duplicate check, the `Lamports` trait, `Rent::get`,
`checked_add` with `ok_or`, `require!` and `require_keys_eq!`.

```rust
use anchor_lang::prelude::*;

declare_id!("9xVKvihP3CWYxp7DaQ1M8ki3yas97SFJsKUtr5cb16Ze");

/// The most recipients one `payout` may carry.
pub const MAX_RECIPIENTS: usize = 8;

#[program]
pub mod p1110_remaining_accounts_batch_payout {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.treasury.set_inner(Treasury {
            admin: ctx.accounts.admin.key(),
            total_paid: 0,
            bump: ctx.bumps.treasury,
        });
        Ok(())
    }

    pub fn payout(ctx: Context<Payout>, amounts: Vec<u64>) -> Result<()> {
        let recipients = ctx.remaining_accounts;
        require_eq!(recipients.len(), amounts.len(), PayoutError::LengthMismatch);
        require!(!recipients.is_empty(), PayoutError::EmptyBatch);
        require!(
            recipients.len() <= MAX_RECIPIENTS,
            PayoutError::BatchTooLarge
        );

        let treasury = &mut ctx.accounts.treasury;
        let reserve = Rent::get()?.minimum_balance(treasury.to_account_info().data_len());
        let admin = ctx.accounts.admin.key();
        let mut paid: u64 = 0;
        for (i, (recipient, amount)) in recipients.iter().zip(amounts.iter().copied()).enumerate() {
            require!(recipient.is_writable, PayoutError::NotWritable);
            require_keys_eq!(
                *recipient.owner,
                anchor_lang::system_program::ID,
                PayoutError::NotAWallet
            );
            require_keys_neq!(*recipient.key, admin, PayoutError::SelfPayment);
            require!(
                !recipients[..i]
                    .iter()
                    .any(|earlier| earlier.key == recipient.key),
                PayoutError::DuplicateRecipient
            );
            require!(amount > 0, PayoutError::ZeroAmount);
            let available = treasury.get_lamports().saturating_sub(reserve);
            require_gte!(available, amount, PayoutError::InsufficientFunds);
            treasury.sub_lamports(amount)?;
            recipient.add_lamports(amount)?;
            paid = paid.checked_add(amount).ok_or(PayoutError::Overflow)?;
        }
        treasury.total_paid = treasury
            .total_paid
            .checked_add(paid)
            .ok_or(PayoutError::Overflow)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = admin, space = 8 + Treasury::INIT_SPACE, seeds = [b"treasury"], bump)]
    pub treasury: Account<'info, Treasury>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Payout<'info> {
    #[account(mut, seeds = [b"treasury"], bump = treasury.bump, has_one = admin)]
    pub treasury: Account<'info, Treasury>,
    pub admin: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Treasury {
    pub admin: Pubkey,
    /// Everything this treasury has ever paid out, in lamports.
    pub total_paid: u64,
    pub bump: u8,
}

#[error_code]
pub enum PayoutError {
    #[msg("the number of amounts differs from the number of recipient accounts")]
    LengthMismatch,
    #[msg("the batch has no recipients")]
    EmptyBatch,
    #[msg("the batch has more recipients than MAX_RECIPIENTS")]
    BatchTooLarge,
    #[msg("a recipient account is not writable")]
    NotWritable,
    #[msg("a recipient account is not owned by the System Program")]
    NotAWallet,
    #[msg("the admin cannot be a recipient")]
    SelfPayment,
    #[msg("the same recipient appears twice in the batch")]
    DuplicateRecipient,
    #[msg("a payment amount is zero")]
    ZeroAmount,
    #[msg("the treasury cannot pay this amount and stay rent-exempt")]
    InsufficientFunds,
    #[msg("arithmetic overflow")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1110_remaining_accounts_batch_payout/src/lib.rs`](../anchor/solutions/p1110_remaining_accounts_batch_payout/src/lib.rs)

</details>
