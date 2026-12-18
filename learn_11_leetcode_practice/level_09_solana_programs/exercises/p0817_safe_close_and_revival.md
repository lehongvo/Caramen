# Problem 0817: Safe Account Closing and the Revival Attack

- **Difficulty:** Hard
- **Topics:** Anchor, closing accounts, revival attack, closed-account discriminator, direct lamport transfer, `AccountDeserialize`, multi-instruction transactions, LiteSVM
- **Source:** Original. Read [Anchor: account constraints (`close`)](https://www.anchor-lang.com/docs/references/account-constraints)
  and [`AccountDeserialize`](https://docs.rs/anchor-lang/0.31.1/anchor_lang/trait.AccountDeserialize.html).

## Real-world context

**From security reviews:** The Crytic solana-lints project ships lints for arbitrary CPI, bump,
close, owner, signer, sysvar and type cosplay mistakes
([crytic/solana-lints (Sealevel Attacks)](https://github.com/crytic/solana-lints)).

A handler that closes an account by moving its lamports out, and nothing else, leaves the old
data in place until the transaction ends. A later instruction of the same transaction can
refund the rent and use the closed account again, which is called a revival attack. Production
code uses Anchor's `close` constraint or does the same work by hand, and auditors check it for
every account that a program closes.

## Problem

A voucher program sells prepaid vouchers. `buy_voucher(amount)` (given) moves `amount`
lamports from the buyer into the `Pool` account and creates `Voucher { owner, amount }`;
`Pool.outstanding` tracks the sum of the vouchers that are still open. `redeem()` pays the
voucher amount back out of the pool to its owner and closes the voucher, refunding its rent to
the owner. The voucher is passed as an `UncheckedAccount`; you write the helpers and the
handler, and you must not use Anchor's `close = ...` constraint (in 0.32 it assigns the
account to the System Program and shrinks it; older versions wrote the all-`0xFF` marker you
write here):

1. `close_voucher(voucher, destination)`: add all lamports of `voucher` to `destination`
   (checked, `VoucherError::Overflow`), set the voucher's lamports to 0, fill its whole data
   with zeros and write `CLOSED_DISCRIMINATOR` (eight `0xFF` bytes) over the first 8 bytes.
   The owner and the data length stay as they are.
2. `load_voucher(info)`: fail with `VoucherError::WrongOwner` unless `info` is owned by this
   program; then fail with `VoucherError::AccountClosed` if the first 8 bytes are
   `CLOSED_DISCRIMINATOR`; otherwise return `Voucher::try_deserialize`'s result unchanged.
3. `redeem`, in this order:
   - load the voucher with `load_voucher`;
   - its `owner` must equal the key of the `owner` signer, otherwise
     `VoucherError::NotVoucherOwner`;
   - subtract the amount from `pool.outstanding` and from the pool's lamports, and add it to
     the owner's lamports, all checked (an underflow on the pool side is
     `VoucherError::PoolUnderfunded`, an overflow on the owner side `VoucherError::Overflow`);
   - close the voucher into the owner with `close_voucher`.

The tests run real transactions in
[LiteSVM](https://docs.rs/litesvm/0.7.1/litesvm/struct.LiteSVM.html) against your compiled
program, including transactions that refund a voucher's rent between two `redeem`
instructions.

## Examples

```text
Alice buys a voucher for 2_000_000 lamports (voucher rent R)
redeem() by Alice            -> Alice receives 2_000_000 + R, the voucher account is gone
redeem() again, later        -> error WrongOwner (6000): the address holds no program account

one transaction: [redeem, transfer R lamports to the voucher, redeem]
                             -> the second redeem fails with AccountClosed (6001) and the
                                whole transaction is rolled back: the pool is not drained
one transaction: [redeem, transfer R lamports to the voucher]
                             -> ok; the revived account holds 0xFF x 8 followed by zeros,
                                and a later redeem fails with AccountClosed
```

## Constraints

- Do not use `#[account(close = ...)]`, do not change the owner of the voucher and do not change
  its data length.
- Do not change the account structs, the instruction signatures or the tests.

## Hints

1. `**info.try_borrow_mut_lamports()? = value;` sets the lamports of an account the program
   owns; the destination can be credited because anyone may receive lamports.
2. `info.try_borrow_mut_data()?` gives the bytes as a `RefMut<&mut [u8]>`: `data.fill(0)` and
   `data[..8].copy_from_slice(&CLOSED_DISCRIMINATOR)` do the marking.
3. `data.get(..8) == Some(&CLOSED_DISCRIMINATOR[..])` compares a prefix without panicking on
   short data.

## Starter code

Write your code in [`anchor/practice/p0817_safe_close_and_revival/src/lib.rs`](../anchor/practice/p0817_safe_close_and_revival/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p0817_safe_close_and_revival/Cargo.toml
cargo test -p p0817_safe_close_and_revival_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("81JNscjmTgKiVuzpwuoNMg53ShrxfDwQ6wXGYCQiSW1d");

/// Written over the first 8 bytes of a closed voucher (what older Anchor versions used too).
pub const CLOSED_DISCRIMINATOR: [u8; 8] = [255; 8];

#[program]
pub mod p0817_safe_close_and_revival {
    use super::*;

    pub fn init_pool(ctx: Context<InitPool>) -> Result<()> {
        ctx.accounts.pool.set_inner(Pool { outstanding: 0 });
        Ok(())
    }

    pub fn buy_voucher(ctx: Context<BuyVoucher>, amount: u64) -> Result<()> {
        require!(amount > 0, VoucherError::ZeroAmount);
        anchor_lang::system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                anchor_lang::system_program::Transfer {
                    from: ctx.accounts.buyer.to_account_info(),
                    to: ctx.accounts.pool.to_account_info(),
                },
            ),
            amount,
        )?;
        let pool = &mut ctx.accounts.pool;
        pool.outstanding = pool
            .outstanding
            .checked_add(amount)
            .ok_or(VoucherError::Overflow)?;
        ctx.accounts.voucher.set_inner(Voucher {
            owner: ctx.accounts.buyer.key(),
            amount,
        });
        Ok(())
    }

    pub fn redeem(ctx: Context<Redeem>) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// Decodes a voucher; a closed voucher is reported as `AccountClosed`.
pub fn load_voucher(info: &AccountInfo) -> Result<Voucher> {
    todo!("Write your solution here")
}

/// Closes `voucher`: lamports to `destination`, data zeroed, closed marker written.
pub fn close_voucher(voucher: &AccountInfo, destination: &AccountInfo) -> Result<()> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct InitPool<'info> {
    #[account(init, payer = payer, space = 8 + Pool::INIT_SPACE)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct BuyVoucher<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    #[account(init, payer = buyer, space = 8 + Voucher::INIT_SPACE)]
    pub voucher: Account<'info, Voucher>,
    #[account(mut)]
    pub buyer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Redeem<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    /// CHECK: `load_voucher` checks the owner, the closed marker and the discriminator.
    #[account(mut)]
    pub voucher: UncheckedAccount<'info>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    /// Lamports of the vouchers that are still open.
    pub outstanding: u64,
}

#[account]
#[derive(InitSpace)]
pub struct Voucher {
    pub owner: Pubkey,
    pub amount: u64,
}

#[error_code]
pub enum VoucherError {
    #[msg("the voucher account is not owned by this program")]
    WrongOwner,
    #[msg("the voucher account was closed")]
    AccountClosed,
    #[msg("the signer does not own this voucher")]
    NotVoucherOwner,
    #[msg("the pool holds less than the voucher is worth")]
    PoolUnderfunded,
    #[msg("arithmetic overflow")]
    Overflow,
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::solana_program::system_instruction;
    use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;

    fn init_pool(svm: &mut LiteSVM, payer: &Keypair) -> Pubkey {
        let pool = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::InitPool {
                pool: pool.pubkey(),
                payer: payer.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::InitPool {}.data(),
        };
        send(svm, payer, &[ix], &[&pool]).expect("init_pool");
        pool.pubkey()
    }

    /// `payer` pays the fee, `buyer` pays the amount and the voucher rent.
    fn buy_voucher(
        svm: &mut LiteSVM,
        payer: &Keypair,
        buyer: &Keypair,
        pool: Pubkey,
        amount: u64,
    ) -> Pubkey {
        let voucher = Keypair::new();
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::BuyVoucher {
                pool,
                voucher: voucher.pubkey(),
                buyer: buyer.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::BuyVoucher { amount }.data(),
        };
        send(svm, payer, &[ix], &[buyer, &voucher]).expect("buy_voucher");
        voucher.pubkey()
    }

    fn redeem_ix(owner: &Keypair, pool: Pubkey, voucher: Pubkey) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Redeem {
                pool,
                voucher,
                owner: owner.pubkey(),
            }
            .to_account_metas(None),
            data: instruction::Redeem {}.data(),
        }
    }

    fn redeem(
        svm: &mut LiteSVM,
        payer: &Keypair,
        owner: &Keypair,
        pool: Pubkey,
        voucher: Pubkey,
    ) -> TransactionResult {
        send(svm, payer, &[redeem_ix(owner, pool, voucher)], &[owner])
    }

    fn balance(svm: &LiteSVM, address: Pubkey) -> u64 {
        svm.get_balance(&address).unwrap_or(0)
    }

    fn voucher_rent(svm: &LiteSVM) -> u64 {
        svm.minimum_balance_for_rent_exemption(8 + Voucher::INIT_SPACE)
    }

    fn outstanding(svm: &LiteSVM, pool: Pubkey) -> u64 {
        let account = svm.get_account(&pool).expect("pool exists");
        Pool::try_deserialize(&mut account.data.as_slice())
            .expect("a Pool")
            .outstanding
    }

    #[test]
    fn redeeming_pays_the_amount_refunds_the_rent_and_closes_the_voucher() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let pool = init_pool(&mut svm, &payer);
        let alice = funded_keypair(&mut svm, 10_000_000_000);
        let voucher = buy_voucher(&mut svm, &payer, &alice, pool, 2_000_000);
        let pool_rent = svm.minimum_balance_for_rent_exemption(8 + Pool::INIT_SPACE);
        assert_eq!(balance(&svm, pool), pool_rent + 2_000_000);
        let before = balance(&svm, alice.pubkey());
        redeem(&mut svm, &payer, &alice, pool, voucher).expect("redeem");
        assert_eq!(
            balance(&svm, alice.pubkey()),
            before + 2_000_000 + voucher_rent(&svm)
        );
        assert_eq!(balance(&svm, pool), pool_rent);
        assert_eq!(outstanding(&svm, pool), 0);
        assert!(svm.get_account(&voucher).is_none(), "the account is gone");
    }

    #[test]
    fn a_closed_voucher_cannot_be_redeemed_in_a_later_transaction() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let pool = init_pool(&mut svm, &payer);
        let alice = funded_keypair(&mut svm, 10_000_000_000);
        let bob = funded_keypair(&mut svm, 10_000_000_000);
        let voucher = buy_voucher(&mut svm, &payer, &alice, pool, 2_000_000);
        buy_voucher(&mut svm, &payer, &bob, pool, 3_000_000);
        redeem(&mut svm, &payer, &alice, pool, voucher).expect("redeem");
        let pool_balance = balance(&svm, pool);
        let result = redeem(&mut svm, &payer, &alice, pool, voucher);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VoucherError::WrongOwner))
        );
        assert_eq!(balance(&svm, pool), pool_balance);
        assert_eq!(outstanding(&svm, pool), 3_000_000);
    }

    #[test]
    fn a_revived_voucher_holds_only_the_closed_marker() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let pool = init_pool(&mut svm, &payer);
        let alice = funded_keypair(&mut svm, 10_000_000_000);
        let voucher = buy_voucher(&mut svm, &payer, &alice, pool, 2_000_000);
        let rent = voucher_rent(&svm);
        // The same transaction refunds the rent of the voucher that `redeem` just closed.
        let ixs = [
            redeem_ix(&alice, pool, voucher),
            system_instruction::transfer(&payer.pubkey(), &voucher, rent),
        ];
        send(&mut svm, &payer, &ixs, &[&alice]).expect("redeem and refund");
        let revived = svm.get_account(&voucher).expect("the account was revived");
        assert_eq!(revived.lamports, rent);
        assert_eq!(revived.owner, ID, "the owner is unchanged");
        let mut expected = vec![0u8; 8 + Voucher::INIT_SPACE];
        expected[..8].copy_from_slice(&CLOSED_DISCRIMINATOR);
        assert_eq!(
            revived.data, expected,
            "zeroed data behind the closed marker"
        );
        let pool_balance = balance(&svm, pool);
        let result = redeem(&mut svm, &payer, &alice, pool, voucher);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VoucherError::AccountClosed))
        );
        assert_eq!(balance(&svm, pool), pool_balance);
    }

    #[test]
    fn revival_inside_one_transaction_cannot_pay_a_voucher_twice() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let pool = init_pool(&mut svm, &payer);
        let victim = funded_keypair(&mut svm, 10_000_000_000);
        let attacker = funded_keypair(&mut svm, 10_000_000_000);
        buy_voucher(&mut svm, &payer, &victim, pool, 2_000_000);
        let voucher = buy_voucher(&mut svm, &payer, &attacker, pool, 1_000_000);
        let rent = voucher_rent(&svm);
        let pool_balance = balance(&svm, pool);
        let attacker_balance = balance(&svm, attacker.pubkey());
        let ixs = [
            redeem_ix(&attacker, pool, voucher),
            system_instruction::transfer(&attacker.pubkey(), &voucher, rent),
            redeem_ix(&attacker, pool, voucher),
        ];
        let result = send(&mut svm, &payer, &ixs, &[&attacker]);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VoucherError::AccountClosed))
        );
        assert_eq!(
            balance(&svm, pool),
            pool_balance,
            "the victim's money is safe"
        );
        assert_eq!(balance(&svm, attacker.pubkey()), attacker_balance);
        assert_eq!(outstanding(&svm, pool), 3_000_000);
        assert!(
            svm.get_account(&voucher).is_some(),
            "rolled back: still open"
        );
    }

    #[test]
    fn rejects_a_redeem_by_someone_who_does_not_own_the_voucher() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let pool = init_pool(&mut svm, &payer);
        let alice = funded_keypair(&mut svm, 10_000_000_000);
        let thief = funded_keypair(&mut svm, 10_000_000_000);
        let voucher = buy_voucher(&mut svm, &payer, &alice, pool, 2_000_000);
        let thief_balance = balance(&svm, thief.pubkey());
        let result = redeem(&mut svm, &payer, &thief, pool, voucher);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VoucherError::NotVoucherOwner))
        );
        assert_eq!(balance(&svm, thief.pubkey()), thief_balance);
        assert_eq!(outstanding(&svm, pool), 2_000_000);
        redeem(&mut svm, &payer, &alice, pool, voucher).expect("the owner still can");
    }

    #[test]
    fn rejects_an_account_that_is_not_a_voucher() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let pool = init_pool(&mut svm, &payer);
        let alice = funded_keypair(&mut svm, 10_000_000_000);
        buy_voucher(&mut svm, &payer, &alice, pool, 2_000_000);
        // The pool is owned by this program but is not a voucher: Anchor's discriminator check.
        let result = redeem(&mut svm, &payer, &alice, pool, pool);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::AccountDiscriminatorMismatch as u32)
        );
        // An account owned by another program.
        let foreign = Pubkey::new_unique();
        put_account(&mut svm, foreign, Pubkey::new_unique(), vec![0; 48]);
        let result = redeem(&mut svm, &payer, &alice, pool, foreign);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VoucherError::WrongOwner))
        );
        assert_eq!(outstanding(&svm, pool), 2_000_000);
    }

    #[test]
    fn rejects_a_redeem_when_the_pool_holds_less_than_the_voucher_is_worth() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let pool = init_pool(&mut svm, &payer);
        let alice = funded_keypair(&mut svm, 10_000_000_000);
        let voucher = buy_voucher(&mut svm, &payer, &alice, pool, 2_000_000);
        let mut account = svm.get_account(&pool).expect("pool");
        account.lamports = 1_000_000;
        svm.set_account(pool, account).expect("set_account");
        let alice_balance = balance(&svm, alice.pubkey());
        let result = redeem(&mut svm, &payer, &alice, pool, voucher);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VoucherError::PoolUnderfunded))
        );
        assert_eq!(balance(&svm, alice.pubkey()), alice_balance);
        assert!(svm.get_account(&voucher).is_some());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The runtime deletes an account with zero lamports only when the transaction ends, so
between two instructions a "closed" account is still there and anyone can send it lamports.
If its data survived, it comes back to life with its old state (here: a voucher that can be
redeemed again, paid from other buyers' money). Closing therefore has three parts: move the
lamports, erase the data, and mark the account so that every later instruction recognizes it.
`load_voucher` is that recognition: `AccountClosed` for the marker, and the ordinary
discriminator check for everything else. Anchor 0.32's own `close` achieves the same by
handing the account to the System Program and resizing it to zero bytes.

**Rust concepts:** `AccountInfo` lamport and data borrows (`RefMut`), `slice::fill`,
`copy_from_slice`, `slice::get` with a range, checked arithmetic with `ok_or`, associated
constants through `[u8; 8]`.

```rust
use anchor_lang::prelude::*;

declare_id!("81JNscjmTgKiVuzpwuoNMg53ShrxfDwQ6wXGYCQiSW1d");

/// Written over the first 8 bytes of a closed voucher (what older Anchor versions used too).
pub const CLOSED_DISCRIMINATOR: [u8; 8] = [255; 8];

#[program]
pub mod p0817_safe_close_and_revival {
    use super::*;

    pub fn init_pool(ctx: Context<InitPool>) -> Result<()> {
        ctx.accounts.pool.set_inner(Pool { outstanding: 0 });
        Ok(())
    }

    pub fn buy_voucher(ctx: Context<BuyVoucher>, amount: u64) -> Result<()> {
        require!(amount > 0, VoucherError::ZeroAmount);
        anchor_lang::system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                anchor_lang::system_program::Transfer {
                    from: ctx.accounts.buyer.to_account_info(),
                    to: ctx.accounts.pool.to_account_info(),
                },
            ),
            amount,
        )?;
        let pool = &mut ctx.accounts.pool;
        pool.outstanding = pool
            .outstanding
            .checked_add(amount)
            .ok_or(VoucherError::Overflow)?;
        ctx.accounts.voucher.set_inner(Voucher {
            owner: ctx.accounts.buyer.key(),
            amount,
        });
        Ok(())
    }

    pub fn redeem(ctx: Context<Redeem>) -> Result<()> {
        let voucher = load_voucher(&ctx.accounts.voucher)?;
        require_keys_eq!(
            voucher.owner,
            ctx.accounts.owner.key(),
            VoucherError::NotVoucherOwner
        );
        let pool = &mut ctx.accounts.pool;
        pool.outstanding = pool
            .outstanding
            .checked_sub(voucher.amount)
            .ok_or(VoucherError::PoolUnderfunded)?;
        let pool_info = pool.to_account_info();
        let owner_info = ctx.accounts.owner.to_account_info();
        let remaining = pool_info
            .lamports()
            .checked_sub(voucher.amount)
            .ok_or(VoucherError::PoolUnderfunded)?;
        let credited = owner_info
            .lamports()
            .checked_add(voucher.amount)
            .ok_or(VoucherError::Overflow)?;
        **pool_info.try_borrow_mut_lamports()? = remaining;
        **owner_info.try_borrow_mut_lamports()? = credited;
        close_voucher(&ctx.accounts.voucher, &owner_info)
    }
}

/// Decodes a voucher; a closed voucher is reported as `AccountClosed`.
pub fn load_voucher(info: &AccountInfo) -> Result<Voucher> {
    require_keys_eq!(*info.owner, crate::ID, VoucherError::WrongOwner);
    let data = info.try_borrow_data()?;
    require!(
        data.get(..8) != Some(&CLOSED_DISCRIMINATOR[..]),
        VoucherError::AccountClosed
    );
    Voucher::try_deserialize(&mut &data[..])
}

/// Closes `voucher`: lamports to `destination`, data zeroed, closed marker written.
pub fn close_voucher(voucher: &AccountInfo, destination: &AccountInfo) -> Result<()> {
    let credited = destination
        .lamports()
        .checked_add(voucher.lamports())
        .ok_or(VoucherError::Overflow)?;
    **destination.try_borrow_mut_lamports()? = credited;
    **voucher.try_borrow_mut_lamports()? = 0;
    let mut data = voucher.try_borrow_mut_data()?;
    data.fill(0);
    data[..8].copy_from_slice(&CLOSED_DISCRIMINATOR);
    Ok(())
}

#[derive(Accounts)]
pub struct InitPool<'info> {
    #[account(init, payer = payer, space = 8 + Pool::INIT_SPACE)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct BuyVoucher<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    #[account(init, payer = buyer, space = 8 + Voucher::INIT_SPACE)]
    pub voucher: Account<'info, Voucher>,
    #[account(mut)]
    pub buyer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Redeem<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    /// CHECK: `load_voucher` checks the owner, the closed marker and the discriminator.
    #[account(mut)]
    pub voucher: UncheckedAccount<'info>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    /// Lamports of the vouchers that are still open.
    pub outstanding: u64,
}

#[account]
#[derive(InitSpace)]
pub struct Voucher {
    pub owner: Pubkey,
    pub amount: u64,
}

#[error_code]
pub enum VoucherError {
    #[msg("the voucher account is not owned by this program")]
    WrongOwner,
    #[msg("the voucher account was closed")]
    AccountClosed,
    #[msg("the signer does not own this voucher")]
    NotVoucherOwner,
    #[msg("the pool holds less than the voucher is worth")]
    PoolUnderfunded,
    #[msg("arithmetic overflow")]
    Overflow,
    #[msg("the amount must be greater than zero")]
    ZeroAmount,
}
```

Full tested solution: [`anchor/solutions/p0817_safe_close_and_revival/src/lib.rs`](../anchor/solutions/p0817_safe_close_and_revival/src/lib.rs)

</details>
