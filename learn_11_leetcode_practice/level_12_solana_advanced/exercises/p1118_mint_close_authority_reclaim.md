# Problem 1118: Close a Burned Ticket Mint and Reclaim Its Rent

- **Difficulty:** Medium
- **Topics:** Anchor 1.x, Token-2022 `MintCloseAuthority`, closing a mint, PDA as close authority, `has_one`, rent refund, account revival, LiteSVM
- **Source:** Original · [`MintCloseAuthority`](https://docs.rs/spl-token-2022-interface/2.1.0/spl_token_2022_interface/extension/mint_close_authority/struct.MintCloseAuthority.html),
  [`close_account`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token_2022/fn.close_account.html)
  and [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints)

## Real-world context

**From security reviews:** the Helius guide to Solana program security lists closing accounts among
the vulnerability classes: an account that is closed improperly can be reinitialized or misused when
the program neither marks it as closed nor prevents its reuse
([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).

Token-2022 lets a mint be closed once its supply is zero, which returns the rent of the mint account.
Ticketing, voucher and per-campaign token programs create one mint per campaign and close it when the
campaign ends; reviewers ask who may close, where the rent goes, and whether the closed address can come back.

## Problem

An event-ticketing program creates one Token-2022 mint per event; one ticket is one unit of the mint
(0 decimals). When every ticket has been burned, the organiser wants the rent of the mint back. The
program has these accounts (all given):

- `Event { organiser, mint, event_id, closed, bump }`: a PDA with seeds
  `["event", organiser, event_id as 8 little-endian bytes]`. It is the **close authority** of the mint,
  so no person holds a key that can close it: only this program can, by signing with the event's seeds.
- The ticket mint: a PDA with seeds `["ticket", event]`, 0 decimals, mint authority = the organiser (who
  mints tickets with plain Token-2022 instructions). It is created by `create_event(event_id)`, which
  also stores the `Event` record with `closed = false`.

You complete three places in the given code:

1. `CreateEvent`: the starter creates the mint **without** the `MintCloseAuthority` extension. Add the
   constraint that gives the mint that extension with the `event` account as the close authority.
2. `CloseEvent`: the `event` account must be constrained with `has_one = organiser` and `has_one = mint`,
   so that only the organiser of an event can close it, and only through the mint that the event record
   names (a different event's mint is refused).
3. The body of `close_event()`, in this order:
   1. If the mint's supply is not zero, fail with `TicketError::SupplyNotZero` before anything else
      happens. (Token-2022 would refuse as well, with `TokenError::MintHasSupply`, but the program
      must report its own error first.)
   2. Close the mint with a Token-2022 `CloseAccount` CPI signed by the event PDA, with the organiser
      as the destination of the rent.
   3. Set `event.closed = true`.

The `Event` record is **not** closed: it stays on-chain as a tombstone. Because `create_event`
initialises the record, the same `(organiser, event_id)` can never be created again, so the mint
address of a finished event can never come back as a different mint. A refused or failed close changes
nothing.

The tests create real Token-2022 mints, sell and burn tickets, and run the transactions in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html) against your compiled program.

## Examples

```text
create_event(7)                         -> mint M with MintCloseAuthority = event, supply 0
organiser sells 5 tickets, buyers burn 3 -> supply 2
close_event()                           -> SupplyNotZero (6000), M keeps its rent, event.closed = false
buyers burn the last 2 tickets          -> supply 0
close_event()                           -> ok: M no longer exists, the organiser's balance grows by
                                           exactly the lamports M held, event.closed = true
close_event() again                     -> Anchor AccountNotInitialized (3012): there is no mint any more
create_event(7) again                   -> System program error 0 (AccountAlreadyInUse): the record exists
create_event(8)                         -> ok, a new event with a new mint

mallory signs close_event() for the organiser's event      -> ConstraintHasOne (2001)
close_event() with event 7 and the mint of event 8         -> ConstraintHasOne (2001)
```

## Constraints

- Check the supply before the CPI, not after, and do not rely on Token-2022's own refusal.
- The rent must go to the organiser, who signs the transaction.
- Do not close the `Event` record and do not change the account structs, the instruction signatures or the tests.

## Hints

1. Among the `init` constraints of a mint, `extensions::close_authority::authority = <account>` makes
   Anchor allocate the extension and initialise it before the mint itself.
2. `has_one = organiser` compares the `organiser` field stored in `event` with the `organiser` account
   of the same accounts struct (`mint` works the same way). On `InterfaceAccount<Mint>`, `supply` is a `u64`.
3. The event PDA signs the CPI: `CpiContext::new_with_signer(program_id, CloseAccount { account, destination, authority }, &[seeds])`
   with `seeds = [b"event", organiser, event_id.to_le_bytes(), [bump]]` taken from the stored record.

## Starter code

Write your code in [`anchor/practice/p1118_mint_close_authority_reclaim/src/lib.rs`](../anchor/practice/p1118_mint_close_authority_reclaim/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1118_mint_close_authority_reclaim/Cargo.toml
cargo test -p p1118_mint_close_authority_reclaim_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_spl::token_2022::{close_account, CloseAccount, Token2022};
use anchor_spl::token_interface::Mint;

declare_id!("Cz7UVK5Whyqhs49YXR2ZrDno1edqcBeTH4HfRVTbokqx");

#[program]
pub mod p1118_mint_close_authority_reclaim {
    use super::*;

    pub fn create_event(ctx: Context<CreateEvent>, event_id: u64) -> Result<()> {
        ctx.accounts.event.set_inner(Event {
            organiser: ctx.accounts.organiser.key(),
            mint: ctx.accounts.mint.key(),
            event_id,
            closed: false,
            bump: ctx.bumps.event,
        });
        Ok(())
    }

    pub fn close_event(ctx: Context<CloseEvent>) -> Result<()> {
        todo!("Write your solution here")
    }
}

#[derive(Accounts)]
#[instruction(event_id: u64)]
pub struct CreateEvent<'info> {
    #[account(
        init,
        payer = organiser,
        space = 8 + Event::INIT_SPACE,
        seeds = [b"event", organiser.key().as_ref(), &event_id.to_le_bytes()],
        bump
    )]
    pub event: Account<'info, Event>,
    /// The ticket mint: a PDA of this program. The event record must be its close authority.
    #[account(
        init,
        payer = organiser,
        seeds = [b"ticket", event.key().as_ref()],
        bump,
        mint::decimals = 0,
        mint::authority = organiser,
        mint::token_program = token_program,
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub organiser: Signer<'info>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CloseEvent<'info> {
    /// Only the organiser of the event may close it.
    #[account(mut)]
    pub event: Account<'info, Event>,
    #[account(mut, mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    /// Receives the rent of the mint.
    #[account(mut)]
    pub organiser: Signer<'info>,
    pub token_program: Program<'info, Token2022>,
}

#[account]
#[derive(InitSpace)]
pub struct Event {
    pub organiser: Pubkey,
    pub mint: Pubkey,
    pub event_id: u64,
    /// Set when the ticket mint has been closed. The record itself stays on-chain.
    pub closed: bool,
    pub bump: u8,
}

#[error_code]
pub enum TicketError {
    #[msg("the ticket mint still has supply")]
    SupplyNotZero,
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
    use anchor_spl::associated_token::get_associated_token_address_with_program_id;
    use anchor_spl::associated_token::spl_associated_token_account::instruction::create_associated_token_account;
    use anchor_spl::token_2022::spl_token_2022::extension::mint_close_authority::MintCloseAuthority;
    use anchor_spl::token_2022::spl_token_2022::extension::{
        BaseStateWithExtensions, StateWithExtensions,
    };
    use anchor_spl::token_2022::spl_token_2022::instruction::{burn, mint_to};
    use anchor_spl::token_2022::spl_token_2022::state::Mint as MintState;
    use anchor_spl::token_2022::ID as TOKEN_2022;
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;

    struct World {
        svm: LiteSVM,
        /// Pays the fees, so the organiser's balance changes only by what the program moves.
        payer: Keypair,
        organiser: Keypair,
        event: Pubkey,
        mint: Pubkey,
    }

    fn event_address(organiser: &Pubkey, event_id: u64) -> Pubkey {
        Pubkey::find_program_address(
            &[b"event", organiser.as_ref(), &event_id.to_le_bytes()],
            &ID,
        )
        .0
    }

    fn mint_address(event: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"ticket", event.as_ref()], &ID).0
    }

    fn create_event(
        svm: &mut LiteSVM,
        payer: &Keypair,
        organiser: &Keypair,
        event_id: u64,
    ) -> TransactionResult {
        let event = event_address(&organiser.pubkey(), event_id);
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::CreateEvent {
                event,
                mint: mint_address(&event),
                organiser: organiser.pubkey(),
                token_program: TOKEN_2022,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::CreateEvent { event_id }.data(),
        };
        send(svm, payer, &[ix], &[organiser])
    }

    fn close_event_ix(event: Pubkey, mint: Pubkey, organiser: Pubkey) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::CloseEvent {
                event,
                mint,
                organiser,
                token_program: TOKEN_2022,
            }
            .to_account_metas(None),
            data: instruction::CloseEvent {}.data(),
        }
    }

    fn close_event(w: &mut World) -> TransactionResult {
        let ix = close_event_ix(w.event, w.mint, w.organiser.pubkey());
        send(&mut w.svm, &w.payer, &[ix], &[&w.organiser])
    }

    fn world() -> World {
        let (mut svm, payer) = test_utils::setup!(ID);
        let organiser = funded_keypair(&mut svm, 10_000_000_000);
        let event = event_address(&organiser.pubkey(), 7);
        create_event(&mut svm, &payer, &organiser, 7).expect("create_event");
        World {
            svm,
            payer,
            event,
            mint: mint_address(&event),
            organiser,
        }
    }

    /// Gives `holder` a token account for the ticket mint and mints `amount` tickets into it.
    fn sell(w: &mut World, holder: &Keypair, amount: u64) -> Pubkey {
        let account =
            get_associated_token_address_with_program_id(&holder.pubkey(), &w.mint, &TOKEN_2022);
        let create = create_associated_token_account(
            &w.payer.pubkey(),
            &holder.pubkey(),
            &w.mint,
            &TOKEN_2022,
        );
        let mint = mint_to(
            &TOKEN_2022,
            &w.mint,
            &account,
            &w.organiser.pubkey(),
            &[],
            amount,
        )
        .expect("mint_to");
        send(&mut w.svm, &w.payer, &[create, mint], &[&w.organiser]).expect("sell tickets");
        account
    }

    fn burn_tickets(w: &mut World, holder: &Keypair, account: Pubkey, amount: u64) {
        let ix = burn(
            &TOKEN_2022,
            &account,
            &w.mint,
            &holder.pubkey(),
            &[],
            amount,
        )
        .expect("burn");
        send(&mut w.svm, &w.payer, &[ix], &[holder]).expect("burn tickets");
    }

    fn supply(w: &World) -> u64 {
        let account = w.svm.get_account(&w.mint).expect("mint exists");
        StateWithExtensions::<MintState>::unpack(&account.data)
            .expect("a mint")
            .base
            .supply
    }

    fn lamports(w: &World, address: &Pubkey) -> u64 {
        w.svm.get_account(address).map_or(0, |a| a.lamports)
    }

    fn event_record(w: &World) -> Event {
        let account = w.svm.get_account(&w.event).expect("event exists");
        Event::try_deserialize(&mut account.data.as_slice()).expect("an Event")
    }

    #[test]
    fn the_ticket_mint_is_closable_by_the_event_record() {
        let w = world();
        let account = w.svm.get_account(&w.mint).expect("mint exists");
        assert_eq!(account.owner, TOKEN_2022);
        let mint = StateWithExtensions::<MintState>::unpack(&account.data).expect("a mint");
        assert_eq!(mint.base.decimals, 0);
        assert_eq!(
            mint.base.mint_authority,
            Some(w.organiser.pubkey()).into(),
            "the organiser mints tickets"
        );
        let close = mint
            .get_extension::<MintCloseAuthority>()
            .expect("the mint has the MintCloseAuthority extension");
        assert_eq!(Option::<Pubkey>::from(close.close_authority), Some(w.event));
        let event = event_record(&w);
        assert_eq!(event.mint, w.mint);
        assert!(!event.closed);
    }

    #[test]
    fn closing_after_every_ticket_is_burned_returns_the_rent() {
        let mut w = world();
        let alice = funded_keypair(&mut w.svm, 1_000_000_000);
        let bob = funded_keypair(&mut w.svm, 1_000_000_000);
        let alice_tickets = sell(&mut w, &alice, 3);
        let bob_tickets = sell(&mut w, &bob, 2);
        assert_eq!(supply(&w), 5);
        burn_tickets(&mut w, &alice, alice_tickets, 3);
        burn_tickets(&mut w, &bob, bob_tickets, 2);
        assert_eq!(supply(&w), 0);

        let rent = lamports(&w, &w.mint);
        assert!(rent > 0);
        let before = lamports(&w, &w.organiser.pubkey());
        close_event(&mut w).expect("close_event");

        assert_eq!(lamports(&w, &w.organiser.pubkey()), before + rent);
        assert!(
            w.svm.get_account(&w.mint).is_none(),
            "the mint account is gone"
        );
        assert!(event_record(&w).closed);
    }

    #[test]
    fn a_mint_that_never_sold_a_ticket_can_be_closed() {
        let mut w = world();
        let rent = lamports(&w, &w.mint);
        let before = lamports(&w, &w.organiser.pubkey());
        close_event(&mut w).expect("close_event");
        assert_eq!(lamports(&w, &w.organiser.pubkey()), before + rent);
        assert!(event_record(&w).closed);
    }

    #[test]
    fn refuses_to_close_while_tickets_are_in_circulation() {
        let mut w = world();
        let alice = funded_keypair(&mut w.svm, 1_000_000_000);
        let tickets = sell(&mut w, &alice, 3);
        burn_tickets(&mut w, &alice, tickets, 2);
        assert_eq!(supply(&w), 1);

        let rent = lamports(&w, &w.mint);
        let result = close_event(&mut w);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(TicketError::SupplyNotZero))
        );
        assert_eq!(lamports(&w, &w.mint), rent, "the mint keeps its rent");
        assert!(!event_record(&w).closed);

        burn_tickets(&mut w, &alice, tickets, 1);
        close_event(&mut w).expect("closes once the last ticket is burned");
        assert!(event_record(&w).closed);
    }

    #[test]
    fn only_the_organiser_of_the_event_can_close_it() {
        let mut w = world();
        let mallory = funded_keypair(&mut w.svm, 1_000_000_000);
        let ix = close_event_ix(w.event, w.mint, mallory.pubkey());
        let result = send(&mut w.svm, &w.payer, &[ix], &[&mallory]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert!(w.svm.get_account(&w.mint).is_some());
        assert!(!event_record(&w).closed);
    }

    #[test]
    fn the_event_must_point_at_the_mint_that_is_closed() {
        let mut w = world();
        // A second event of the same organiser has its own mint: it cannot be closed through event 7.
        create_event(&mut w.svm, &w.payer, &w.organiser, 8).expect("second event");
        let other_event = event_address(&w.organiser.pubkey(), 8);
        let ix = close_event_ix(w.event, mint_address(&other_event), w.organiser.pubkey());
        let result = send(&mut w.svm, &w.payer, &[ix], &[&w.organiser]);
        assert_eq!(
            custom_error(&result),
            Some(anchor_lang::error::ErrorCode::ConstraintHasOne as u32)
        );
        assert!(w.svm.get_account(&mint_address(&other_event)).is_some());
    }

    #[test]
    fn a_closed_event_cannot_be_revived_or_closed_twice() {
        let mut w = world();
        close_event(&mut w).expect("close_event");

        // The record stays, so the same event id (and so the same mint address) cannot be created again.
        let again = create_event(&mut w.svm, &w.payer, &w.organiser, 7);
        assert_eq!(custom_error(&again), Some(0), "System: AccountAlreadyInUse");
        assert!(w.svm.get_account(&w.mint).is_none());
        // A second close finds no mint any more.
        let twice = close_event(&mut w);
        assert_eq!(
            custom_error(&twice),
            Some(anchor_lang::error::ErrorCode::AccountNotInitialized as u32)
        );
        // Other event ids are still available.
        create_event(&mut w.svm, &w.payer, &w.organiser, 8).expect("a new event id works");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The close authority is a PDA, so the program is the only door to `CloseAccount`, and every
policy sits in that one door: the organiser must sign and match the record (`has_one`), the mint must be
the record's mint, the supply must be zero, and the rent goes to the organiser. The supply check comes
first so that a refusal is the program's own error and happens before any CPI. The tombstone is the
answer to revival: if the `Event` record were closed too, `create_event(7)` would work again and the
same mint address would be a new, unrelated token, while receipts and databases that stored the address
would still point at it. Keeping about 0.0014 SOL of rent in the record is the price of that guarantee.

**Rust concepts:** Anchor `init` extension constraints (`extensions::close_authority::authority`),
`has_one`, [`CpiContext::new_with_signer`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/context/struct.CpiContext.html#method.new_with_signer)
with PDA seeds, `u64::to_le_bytes`, `InterfaceAccount<Mint>`.

```rust
use anchor_lang::prelude::*;
use anchor_spl::token_2022::{close_account, CloseAccount, Token2022};
use anchor_spl::token_interface::Mint;

declare_id!("Cz7UVK5Whyqhs49YXR2ZrDno1edqcBeTH4HfRVTbokqx");

#[program]
pub mod p1118_mint_close_authority_reclaim {
    use super::*;

    pub fn create_event(ctx: Context<CreateEvent>, event_id: u64) -> Result<()> {
        ctx.accounts.event.set_inner(Event {
            organiser: ctx.accounts.organiser.key(),
            mint: ctx.accounts.mint.key(),
            event_id,
            closed: false,
            bump: ctx.bumps.event,
        });
        Ok(())
    }

    pub fn close_event(ctx: Context<CloseEvent>) -> Result<()> {
        require!(ctx.accounts.mint.supply == 0, TicketError::SupplyNotZero);
        let event = &ctx.accounts.event;
        let event_id = event.event_id.to_le_bytes();
        let signer_seeds: &[&[u8]] = &[
            b"event",
            event.organiser.as_ref(),
            event_id.as_ref(),
            &[event.bump],
        ];
        close_account(CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            CloseAccount {
                account: ctx.accounts.mint.to_account_info(),
                destination: ctx.accounts.organiser.to_account_info(),
                authority: ctx.accounts.event.to_account_info(),
            },
            &[signer_seeds],
        ))?;
        ctx.accounts.event.closed = true;
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(event_id: u64)]
pub struct CreateEvent<'info> {
    #[account(
        init,
        payer = organiser,
        space = 8 + Event::INIT_SPACE,
        seeds = [b"event", organiser.key().as_ref(), &event_id.to_le_bytes()],
        bump
    )]
    pub event: Account<'info, Event>,
    /// The ticket mint: a PDA of this program. The event record must be its close authority.
    #[account(
        init,
        payer = organiser,
        seeds = [b"ticket", event.key().as_ref()],
        bump,
        mint::decimals = 0,
        mint::authority = organiser,
        mint::token_program = token_program,
        extensions::close_authority::authority = event,
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub organiser: Signer<'info>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CloseEvent<'info> {
    /// Only the organiser of the event may close it.
    #[account(mut, has_one = organiser, has_one = mint)]
    pub event: Account<'info, Event>,
    #[account(mut, mint::token_program = token_program)]
    pub mint: InterfaceAccount<'info, Mint>,
    /// Receives the rent of the mint.
    #[account(mut)]
    pub organiser: Signer<'info>,
    pub token_program: Program<'info, Token2022>,
}

#[account]
#[derive(InitSpace)]
pub struct Event {
    pub organiser: Pubkey,
    pub mint: Pubkey,
    pub event_id: u64,
    /// Set when the ticket mint has been closed. The record itself stays on-chain.
    pub closed: bool,
    pub bump: u8,
}

#[error_code]
pub enum TicketError {
    #[msg("the ticket mint still has supply")]
    SupplyNotZero,
}
```

Full tested solution: [`anchor/solutions/p1118_mint_close_authority_reclaim/src/lib.rs`](../anchor/solutions/p1118_mint_close_authority_reclaim/src/lib.rs)

</details>
