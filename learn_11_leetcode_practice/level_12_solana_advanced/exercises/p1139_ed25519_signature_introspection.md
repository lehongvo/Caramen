# Problem 1139: Signed Vouchers: Reading the Ed25519 Instruction

- **Difficulty:** Hard
- **Topics:** Anchor, Ed25519 program, instructions sysvar, instruction introspection, signed messages, replay protection, sysvar spoofing, LiteSVM
- **Source:** Original · [`solana-instructions-sysvar`](https://docs.rs/solana-instructions-sysvar/3.0.1/solana_instructions_sysvar/) · [`solana-ed25519-program`](https://docs.rs/solana-ed25519-program/2.2.3/solana_ed25519_program/)

## Real-world context

**From security reviews:** The crytic/solana-lints project, a set of lints for the
Sealevel attack classes, lists checks for arbitrary CPI, bump, close, owner, signer,
sysvar and type cosplay mistakes
([crytic/solana-lints](https://github.com/crytic/solana-lints)).

A backend that signs claim vouchers (rewards, allowlist spots, off-chain orders) cannot make the
program check an Ed25519 signature itself: the runtime checks it in a separate instruction of the
same transaction, and the program only reads that instruction through the instructions sysvar.
Auditors read that code for two questions: is the sysvar account the real one, and is what the
runtime verified exactly what the program goes on to use?

## Problem

A rewards program lets a backend authorise point claims off-chain. `Config { admin, signer, bump }`
(given, created by `initialize`) holds the backend's Ed25519 public key. A user has a
`Ledger { owner, points, bump }` (given, `open_ledger`). The backend signs one text message per
voucher; `voucher_message(claimant, amount, nonce)` (given) builds it:
`<program id>:claim:<claimant>:<amount>:<nonce>` (base58 keys, decimal numbers). The user sends one
transaction with two instructions:

1. an instruction to the Ed25519 program (`Ed25519SigVerify111111111111111111111111111`, constant
   `ED25519_PROGRAM_ID`) that carries the public key, signature and message and makes the
   transaction fail when the signature is wrong;
2. `claim(amount, nonce)` of this program, **directly after it**.

The Ed25519 program never says what it verified, so `claim` has to read the instruction in front
of it from the instructions sysvar and compare. The data of an Ed25519 instruction is
`[num_signatures: u8, padding: u8]` followed by `num_signatures` records of 14 bytes, seven
little-endian `u16` fields each, in this order: `signature_offset`, `signature_instruction_index`,
`public_key_offset`, `public_key_instruction_index`, `message_data_offset`, `message_data_size`,
`message_instruction_index`. A 32-byte public key, a 64-byte signature and the message sit at
those offsets of the instruction named by the matching `*_instruction_index`; `u16::MAX` means
"the Ed25519 instruction itself", and a small number is the position of an instruction of the
same transaction (its own position means the same as `u16::MAX`). Your job:

1. `check_ed25519_data(data, own_index, signer, message)`: check the data of the Ed25519
   instruction at transaction position `own_index`, in this order:
   - `BadEd25519Data` when `data` is shorter than the 2-byte header, when `num_signatures` is not
     exactly 1, or when the 14-byte record does not fit;
   - `ForeignInstructionData` when any of the three `*_instruction_index` fields is neither
     `u16::MAX` nor `own_index`;
   - `BadEd25519Data` when the 32-byte public key or the `message_data_size` bytes of the message
     do not lie inside `data`;
   - `WrongSigner` when the public key is not `signer`;
   - `MessageMismatch` when the message is not exactly `message`.
2. The body of `claim`: read the current instruction index and the instruction before it from the
   instructions sysvar (`MissingEd25519Instruction` when `claim` is the first instruction or the
   instruction before it belongs to another program), run `check_ed25519_data` against
   `config.signer` and `voucher_message(...)`, add `amount` to the ledger (`Overflow` when it does
   not fit in a `u64`) and fill the `Voucher` record. `Voucher` is a PDA per `(claimant, nonce)`
   that the given `init` creates, so a voucher can only be claimed once.
3. In the `Claim` accounts, pin `instructions` to the real sysvar with the `address` constraint.

**About the tests.** The LiteSVM in this workspace is built without the Ed25519 precompile, so the
tests install SPL Memo under the Ed25519 program's address as a stand-in: it accepts any
instruction whose data is valid UTF-8 and checks nothing. That is why the test keys and
"signatures" are ASCII filler and the instruction indexes are the instruction's own position.
The real program would have verified the signature already; you are testing what comes after.

## Examples

```text
tx = [ed25519(signer, "<id>:claim:<alice>:1500:7"), claim(1500, 7)]  -> ok, alice has 1500 points
same tx again                                                          -> fails: the voucher exists
tx = [ed25519(other key, ...), claim(1500, 7)]                         -> WrongSigner (6003)
tx = [ed25519(signer, "...:1500:7"), claim(9000, 7)]                   -> MessageMismatch (6004)
tx = [claim(1500, 7)]                                                  -> MissingEd25519Instruction (6000)
ed25519 record with message_instruction_index = 5                      -> ForeignInstructionData (6002)
ed25519 data = [0, 0] (no signatures)                                  -> BadEd25519Data (6001)
claim with another account in place of the instructions sysvar         -> rejected, handler never runs
```

## Constraints

- Do not change the account structs (except the `address` constraint), the instruction
  signatures or the tests.
- A failed `claim` changes no account.
- No arithmetic may overflow; slice only with checked indexing (`get`), never `data[a..b]` with
  offsets taken from the data.

## Hints

1. `load_current_index_checked(&sysvar_info)` and `load_instruction_at_checked(index, &sysvar_info)`
   live in `anchor_lang::compat::solana_instructions_sysvar`. Both check that the account is the
   instructions sysvar. The returned `Instruction` has `program_id` and `data`.
2. `data.get(start..end)` returns `None` instead of panicking, and `u16::from_le_bytes([lo, hi])`
   reads one field. Compute `end` in `usize`: a `u16` offset plus a `u16` length cannot overflow it.
3. The Ed25519 instruction must be at `current - 1`: do not search the whole transaction, and
   pass `current - 1` as `own_index`.

## Starter code

Write your code in [`anchor/practice/p1139_ed25519_signature_introspection/src/lib.rs`](../anchor/practice/p1139_ed25519_signature_introspection/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1139_ed25519_signature_introspection/Cargo.toml
cargo test -p p1139_ed25519_signature_introspection_practice
```

```rust
use anchor_lang::compat::solana_instructions_sysvar::{
    load_current_index_checked, load_instruction_at_checked, ID as INSTRUCTIONS_SYSVAR,
};
use anchor_lang::prelude::*;

declare_id!("EiUF1fjrRxUzbunbuTyRTNPAkr5YtVPXkaALLaNgje9t");

/// The Ed25519 signature-verification program.
pub const ED25519_PROGRAM_ID: Pubkey = pubkey!("Ed25519SigVerify111111111111111111111111111");

/// The text the backend signs for one voucher.
pub fn voucher_message(claimant: &Pubkey, amount: u64, nonce: u64) -> String {
    format!("{}:claim:{}:{}:{}", crate::ID, claimant, amount, nonce)
}

#[program]
pub mod p1139_ed25519_signature_introspection {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, signer: Pubkey) -> Result<()> {
        ctx.accounts.config.set_inner(Config {
            admin: ctx.accounts.admin.key(),
            signer,
            bump: ctx.bumps.config,
        });
        Ok(())
    }

    pub fn open_ledger(ctx: Context<OpenLedger>) -> Result<()> {
        ctx.accounts.ledger.set_inner(Ledger {
            owner: ctx.accounts.owner.key(),
            points: 0,
            bump: ctx.bumps.ledger,
        });
        Ok(())
    }

    pub fn claim(ctx: Context<Claim>, amount: u64, nonce: u64) -> Result<()> {
        let accounts = &mut *ctx.accounts;
        todo!("Write your solution here")
    }
}

/// Checks the data of the Ed25519 instruction at transaction position `own_index`: exactly one
/// signature, every part of it read from this instruction, by `signer`, over `message`.
pub fn check_ed25519_data(
    data: &[u8],
    own_index: u16,
    signer: &Pubkey,
    message: &[u8],
) -> Result<()> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = admin, space = 8 + Config::INIT_SPACE, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct OpenLedger<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Ledger::INIT_SPACE,
        seeds = [b"ledger", owner.key().as_ref()],
        bump
    )]
    pub ledger: Account<'info, Ledger>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(amount: u64, nonce: u64)]
pub struct Claim<'info> {
    #[account(mut)]
    pub claimant: Signer<'info>,
    #[account(seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(mut, seeds = [b"ledger", claimant.key().as_ref()], bump = ledger.bump)]
    pub ledger: Account<'info, Ledger>,
    #[account(
        init,
        payer = claimant,
        space = 8 + Voucher::INIT_SPACE,
        seeds = [b"voucher", claimant.key().as_ref(), &nonce.to_le_bytes()],
        bump
    )]
    pub voucher: Account<'info, Voucher>,
    /// CHECK: the instructions sysvar. The `address` constraint makes sure it is the real one.
    pub instructions: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
    /// The backend's Ed25519 public key.
    pub signer: Pubkey,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Ledger {
    pub owner: Pubkey,
    pub points: u64,
    pub bump: u8,
}

/// Exists once a voucher has been claimed.
#[account]
#[derive(InitSpace)]
pub struct Voucher {
    pub claimant: Pubkey,
    pub nonce: u64,
    pub amount: u64,
}

#[error_code]
pub enum VoucherError {
    #[msg("the instruction before claim is not an Ed25519 verification")]
    MissingEd25519Instruction,
    #[msg("the Ed25519 instruction data is malformed")]
    BadEd25519Data,
    #[msg("the Ed25519 instruction verified data that lives in another instruction")]
    ForeignInstructionData,
    #[msg("the voucher was not signed by the configured signer")]
    WrongSigner,
    #[msg("the signed message is not this claim")]
    MessageMismatch,
    #[msg("the ledger balance overflows")]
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
    use anchor_lang::solana_program::sysvar::instructions::{
        construct_instructions_data, BorrowedInstruction,
    };
    use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const MEMO: Pubkey = pubkey!("MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr");
    /// ASCII filler: the Memo stand-in needs UTF-8 and checks no signature.
    const BACKEND: Pubkey = Pubkey::new_from_array(*b"voucher-signer-key-for-tests-001");
    const OTHER: Pubkey = Pubkey::new_from_array(*b"some-other-signer-key-for-tests0");
    const FAKE_SIGNATURE: [u8; 64] = [b's'; 64];

    /// The data of an Ed25519 instruction in the layout the runtime's own helper writes: header,
    /// one record, then public key, signature and message. `indexes` are the three
    /// `*_instruction_index` fields (signature, public key, message).
    fn ed25519_data(signer: &Pubkey, message: &[u8], indexes: [u16; 3]) -> Vec<u8> {
        let mut data = vec![1, 0];
        let fields = [
            16 + 32,
            indexes[0],
            16,
            indexes[1],
            16 + 32 + 64,
            u16::try_from(message.len()).unwrap(),
            indexes[2],
        ];
        for field in fields {
            data.extend_from_slice(&field.to_le_bytes());
        }
        data.extend_from_slice(signer.as_ref());
        data.extend_from_slice(&FAKE_SIGNATURE);
        data.extend_from_slice(message);
        data
    }

    fn verify_ix(data: Vec<u8>) -> Instruction {
        Instruction {
            program_id: ED25519_PROGRAM_ID,
            accounts: vec![],
            data,
        }
    }

    /// A correct verification instruction at transaction position 0.
    fn good_verify_ix(signer: &Pubkey, claimant: &Pubkey, amount: u64, nonce: u64) -> Instruction {
        let message = voucher_message(claimant, amount, nonce);
        verify_ix(ed25519_data(signer, message.as_bytes(), [0, 0, 0]))
    }

    fn config_address() -> Pubkey {
        Pubkey::find_program_address(&[b"config"], &ID).0
    }

    fn ledger_address(owner: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[b"ledger", owner.as_ref()], &ID).0
    }

    fn voucher_address(claimant: &Pubkey, nonce: u64) -> Pubkey {
        Pubkey::find_program_address(&[b"voucher", claimant.as_ref(), &nonce.to_le_bytes()], &ID).0
    }

    fn setup() -> (LiteSVM, Keypair) {
        let (mut svm, user) = test_utils::setup!(ID);
        let memo = svm.get_account(&MEMO).expect("LiteSVM preloads Memo");
        svm.set_account(ED25519_PROGRAM_ID, memo)
            .expect("stand-in installed");
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                config: config_address(),
                admin: user.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize { signer: BACKEND }.data(),
        };
        send(&mut svm, &user, &[ix], &[]).expect("initialize");
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::OpenLedger {
                ledger: ledger_address(&user.pubkey()),
                owner: user.pubkey(),
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::OpenLedger {}.data(),
        };
        send(&mut svm, &user, &[ix], &[]).expect("open_ledger");
        (svm, user)
    }

    fn claim_ix(claimant: &Pubkey, amount: u64, nonce: u64, sysvar: Pubkey) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Claim {
                claimant: *claimant,
                config: config_address(),
                ledger: ledger_address(claimant),
                voucher: voucher_address(claimant, nonce),
                instructions: sysvar,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Claim { amount, nonce }.data(),
        }
    }

    /// Sends `[verify, claim]` as one transaction.
    fn claim_with(
        svm: &mut LiteSVM,
        user: &Keypair,
        verify: Instruction,
        amount: u64,
        nonce: u64,
    ) -> TransactionResult {
        let claim = claim_ix(&user.pubkey(), amount, nonce, INSTRUCTIONS_SYSVAR);
        send(svm, user, &[verify, claim], &[])
    }

    fn points(svm: &LiteSVM, owner: &Pubkey) -> u64 {
        let account = svm.get_account(&ledger_address(owner)).expect("ledger");
        Ledger::try_deserialize(&mut account.data.as_slice())
            .expect("a Ledger")
            .points
    }

    fn error_number(result: Result<()>) -> u32 {
        match result {
            Err(Error::AnchorError(e)) => e.error_code_number,
            other => panic!("expected an Anchor error, got {other:?}"),
        }
    }

    #[test]
    fn a_signed_voucher_credits_the_ledger_and_leaves_a_record() {
        let (mut svm, user) = setup();
        let verify = good_verify_ix(&BACKEND, &user.pubkey(), 1500, 7);
        claim_with(&mut svm, &user, verify, 1500, 7).expect("claim");
        assert_eq!(points(&svm, &user.pubkey()), 1500);
        let account = svm
            .get_account(&voucher_address(&user.pubkey(), 7))
            .expect("voucher record");
        let record = Voucher::try_deserialize(&mut account.data.as_slice()).unwrap();
        assert_eq!((record.nonce, record.amount), (7, 1500));
    }

    #[test]
    fn the_same_voucher_cannot_be_claimed_twice_but_the_next_nonce_can() {
        let (mut svm, user) = setup();
        let verify = good_verify_ix(&BACKEND, &user.pubkey(), 1500, 7);
        claim_with(&mut svm, &user, verify.clone(), 1500, 7).expect("first claim");
        let replay = claim_with(&mut svm, &user, verify, 1500, 7);
        assert_eq!(
            instruction_error(&replay),
            Some(InstructionError::Custom(0)),
            "the voucher PDA already exists (System error AccountAlreadyInUse)"
        );
        assert_eq!(points(&svm, &user.pubkey()), 1500);
        let verify = good_verify_ix(&BACKEND, &user.pubkey(), 500, 8);
        claim_with(&mut svm, &user, verify, 500, 8).expect("new nonce");
        assert_eq!(points(&svm, &user.pubkey()), 2000);
    }

    #[test]
    fn a_valid_signature_from_another_key_is_rejected() {
        let (mut svm, user) = setup();
        let verify = good_verify_ix(&OTHER, &user.pubkey(), 1500, 7);
        let result = claim_with(&mut svm, &user, verify, 1500, 7);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VoucherError::WrongSigner))
        );
        assert_eq!(points(&svm, &user.pubkey()), 0);
    }

    #[test]
    fn claiming_more_than_was_signed_is_rejected() {
        let (mut svm, user) = setup();
        let verify = good_verify_ix(&BACKEND, &user.pubkey(), 1500, 7);
        let result = claim_with(&mut svm, &user, verify.clone(), 9000, 7);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VoucherError::MessageMismatch))
        );
        let result = claim_with(&mut svm, &user, verify, 1500, 8);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VoucherError::MessageMismatch)),
            "the nonce is part of the message too"
        );
        assert_eq!(points(&svm, &user.pubkey()), 0);
    }

    #[test]
    fn a_voucher_signed_for_someone_else_is_rejected() {
        let (mut svm, user) = setup();
        let someone_else = Pubkey::new_unique();
        let verify = good_verify_ix(&BACKEND, &someone_else, 1500, 7);
        let result = claim_with(&mut svm, &user, verify, 1500, 7);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VoucherError::MessageMismatch))
        );
    }

    #[test]
    fn claim_needs_an_ed25519_instruction_in_front_of_it() {
        let (mut svm, user) = setup();
        let claim = claim_ix(&user.pubkey(), 1500, 7, INSTRUCTIONS_SYSVAR);
        let result = send(&mut svm, &user, &[claim], &[]);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VoucherError::MissingEd25519Instruction))
        );
        // A System transfer in front is not an Ed25519 instruction either.
        let transfer = anchor_lang::solana_program::system_instruction::transfer(
            &user.pubkey(),
            &Pubkey::new_unique(),
            1,
        );
        let result = claim_with(&mut svm, &user, transfer, 1500, 7);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VoucherError::MissingEd25519Instruction))
        );
        assert_eq!(points(&svm, &user.pubkey()), 0);
    }

    #[test]
    fn data_with_the_right_shape_is_useless_when_another_program_carries_it() {
        let (mut svm, user) = setup();
        let mut verify = good_verify_ix(&BACKEND, &user.pubkey(), 1500, 7);
        verify.program_id = MEMO;
        let result = claim_with(&mut svm, &user, verify, 1500, 7);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VoucherError::MissingEd25519Instruction))
        );
    }

    #[test]
    fn only_the_instruction_directly_before_claim_counts() {
        let (mut svm, user) = setup();
        let good = good_verify_ix(&BACKEND, &user.pubkey(), 1500, 7);
        let memo = Instruction {
            program_id: MEMO,
            accounts: vec![],
            data: b"padding".to_vec(),
        };
        let claim = claim_ix(&user.pubkey(), 1500, 7, INSTRUCTIONS_SYSVAR);
        let result = send(&mut svm, &user, &[good, memo, claim], &[]);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VoucherError::MissingEd25519Instruction))
        );
    }

    #[test]
    fn verified_data_that_lives_in_another_instruction_is_rejected() {
        let (mut svm, user) = setup();
        let message = voucher_message(&user.pubkey(), 1500, 7);
        // The record says: this part is in instruction 5. A real Ed25519 program would have
        // verified instruction 5's bytes, while the bytes at the same offsets of this instruction
        // are what a careless program would read.
        for indexes in [[5, 0, 0], [0, 5, 0], [0, 0, 5]] {
            let verify = verify_ix(ed25519_data(&BACKEND, message.as_bytes(), indexes));
            let result = claim_with(&mut svm, &user, verify, 1500, 7);
            assert_eq!(
                custom_error(&result),
                Some(u32::from(VoucherError::ForeignInstructionData)),
                "indexes {indexes:?}"
            );
        }
        assert_eq!(points(&svm, &user.pubkey()), 0);
    }

    #[test]
    fn an_ed25519_instruction_with_no_signatures_proves_nothing() {
        let (mut svm, user) = setup();
        // The runtime accepts exactly these two bytes: zero signatures, nothing to verify.
        let result = claim_with(&mut svm, &user, verify_ix(vec![0, 0]), 1500, 7);
        assert_eq!(
            custom_error(&result),
            Some(u32::from(VoucherError::BadEd25519Data))
        );
    }

    #[test]
    fn a_forged_instructions_sysvar_account_is_rejected() {
        let (mut svm, user) = setup();
        let message = voucher_message(&user.pubkey(), 1500, 7);
        let data = ed25519_data(&BACKEND, message.as_bytes(), [0, 0, 0]);
        // The attacker builds an account that looks like the instructions sysvar of a transaction
        // with a correct Ed25519 instruction in front of `claim` (current index 1).
        let claim = claim_ix(&user.pubkey(), 1500, 7, INSTRUCTIONS_SYSVAR);
        let mut forged = construct_instructions_data(&[
            BorrowedInstruction {
                program_id: &ED25519_PROGRAM_ID,
                accounts: vec![],
                data: &data,
            },
            BorrowedInstruction {
                program_id: &ID,
                accounts: vec![],
                data: &claim.data,
            },
        ]);
        let end = forged.len();
        forged[end - 2..].copy_from_slice(&1u16.to_le_bytes());
        let fake = Pubkey::new_unique();
        put_account(&mut svm, fake, SYSTEM, forged);
        let tx = [claim_ix(&user.pubkey(), 1500, 7, fake)];
        let result = send(&mut svm, &user, &tx, &[]);
        let by_address =
            custom_error(&result) == Some(anchor_lang::error::ErrorCode::ConstraintAddress as u32);
        let by_loader = instruction_error(&result) == Some(InstructionError::UnsupportedSysvar);
        assert!(
            by_address || by_loader,
            "the forged account must be refused, got {result:?}"
        );
        assert_eq!(points(&svm, &user.pubkey()), 0);
    }

    #[test]
    fn the_client_layout_with_u16_max_indexes_is_accepted() {
        // `solana-ed25519-program` writes u16::MAX in all three index fields ("this instruction").
        let message = voucher_message(&Pubkey::new_unique(), 1500, 7);
        let data = ed25519_data(&BACKEND, message.as_bytes(), [u16::MAX; 3]);
        check_ed25519_data(&data, 3, &BACKEND, message.as_bytes()).expect("canonical layout");
        check_ed25519_data(&data, 0, &BACKEND, message.as_bytes()).expect("any own position");
    }

    #[test]
    fn malformed_data_is_rejected_without_panicking() {
        let message = b"hello";
        let good = ed25519_data(&BACKEND, message, [u16::MAX; 3]);
        let bad = u32::from(VoucherError::BadEd25519Data);
        let check = |data: &[u8]| error_number(check_ed25519_data(data, 0, &BACKEND, message));
        assert_eq!(check(&[]), bad);
        assert_eq!(check(&[1]), bad);
        assert_eq!(check(&good[..15]), bad, "record cut short");
        let mut two = good.clone();
        two[0] = 2;
        assert_eq!(check(&two), bad, "two signatures");
        let mut far = good.clone();
        far[2 + 8..2 + 10].copy_from_slice(&u16::MAX.to_le_bytes());
        assert_eq!(check(&far), bad, "message offset outside the data");
        let mut long = good.clone();
        long[2 + 10..2 + 12].copy_from_slice(&200u16.to_le_bytes());
        assert_eq!(check(&long), bad, "message size beyond the data");
        assert!(check_ed25519_data(&good, 0, &BACKEND, message).is_ok());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Two different things must be true for a signed voucher: the runtime verified a
signature, and the bytes it verified are the bytes the program acts on. The Ed25519 program
proves the first only for the data it was pointed at. Its offsets may point into any instruction
of the transaction, while a program that reads "its" public key and message from the same offsets
of the Ed25519 instruction's own data sees different bytes. An attacker puts a real signed
voucher for 1 point into one instruction, lets the Ed25519 record point at it, and fills the
Ed25519 instruction's own bytes with a forged voucher for 1,000,000 points. The runtime is
satisfied, the program reads the forgery. The three index checks close that gap, as does the
check that `num_signatures` is exactly 1 (a record count of 0 is accepted by the runtime and
verifies nothing). Reading the instruction at `current - 1` with the `_checked` loaders, and
pinning the account with `address`, closes the other classic hole: a forged account passed
in place of the instructions sysvar, with made-up contents. Replay protection is an `init` on a
PDA derived from the nonce: the second `init` finds the account in use.

**Rust concepts:** slices and `get`, `u16::from_le_bytes`, `Option::ok_or`, `require!` and
`require_keys_eq!`, `checked_add`. See
[`load_instruction_at_checked`](https://docs.rs/solana-instructions-sysvar/3.0.1/solana_instructions_sysvar/fn.load_instruction_at_checked.html),
[`slice::get`](https://doc.rust-lang.org/std/primitive.slice.html#method.get) and
[`u16::from_le_bytes`](https://doc.rust-lang.org/std/primitive.u16.html#method.from_le_bytes).

```rust
use anchor_lang::compat::solana_instructions_sysvar::{
    load_current_index_checked, load_instruction_at_checked, ID as INSTRUCTIONS_SYSVAR,
};
use anchor_lang::prelude::*;

declare_id!("EiUF1fjrRxUzbunbuTyRTNPAkr5YtVPXkaALLaNgje9t");

/// The Ed25519 signature-verification program.
pub const ED25519_PROGRAM_ID: Pubkey = pubkey!("Ed25519SigVerify111111111111111111111111111");

/// The text the backend signs for one voucher.
pub fn voucher_message(claimant: &Pubkey, amount: u64, nonce: u64) -> String {
    format!("{}:claim:{}:{}:{}", crate::ID, claimant, amount, nonce)
}

#[program]
pub mod p1139_ed25519_signature_introspection {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, signer: Pubkey) -> Result<()> {
        ctx.accounts.config.set_inner(Config {
            admin: ctx.accounts.admin.key(),
            signer,
            bump: ctx.bumps.config,
        });
        Ok(())
    }

    pub fn open_ledger(ctx: Context<OpenLedger>) -> Result<()> {
        ctx.accounts.ledger.set_inner(Ledger {
            owner: ctx.accounts.owner.key(),
            points: 0,
            bump: ctx.bumps.ledger,
        });
        Ok(())
    }

    pub fn claim(ctx: Context<Claim>, amount: u64, nonce: u64) -> Result<()> {
        let accounts = &mut *ctx.accounts;
        let sysvar = accounts.instructions.to_account_info();
        let current = load_current_index_checked(&sysvar)?;
        require!(current > 0, VoucherError::MissingEd25519Instruction);
        let verify_index = current - 1;
        let verify = load_instruction_at_checked(usize::from(verify_index), &sysvar)?;
        require_keys_eq!(
            verify.program_id,
            ED25519_PROGRAM_ID,
            VoucherError::MissingEd25519Instruction
        );
        let claimant = accounts.claimant.key();
        let message = voucher_message(&claimant, amount, nonce);
        check_ed25519_data(
            &verify.data,
            verify_index,
            &accounts.config.signer,
            message.as_bytes(),
        )?;
        accounts.ledger.points = accounts
            .ledger
            .points
            .checked_add(amount)
            .ok_or(VoucherError::Overflow)?;
        accounts.voucher.set_inner(Voucher {
            claimant,
            nonce,
            amount,
        });
        Ok(())
    }
}

/// Checks the data of the Ed25519 instruction at transaction position `own_index`: exactly one
/// signature, every part of it read from this instruction, by `signer`, over `message`.
pub fn check_ed25519_data(
    data: &[u8],
    own_index: u16,
    signer: &Pubkey,
    message: &[u8],
) -> Result<()> {
    require!(data.first() == Some(&1), VoucherError::BadEd25519Data);
    let record = data.get(2..16).ok_or(VoucherError::BadEd25519Data)?;
    let field = |i: usize| u16::from_le_bytes([record[2 * i], record[2 * i + 1]]);
    for index in [field(1), field(3), field(6)] {
        require!(
            index == u16::MAX || index == own_index,
            VoucherError::ForeignInstructionData
        );
    }
    let slice = |offset: u16, len: usize| {
        let start = usize::from(offset);
        data.get(start..start + len)
            .ok_or(VoucherError::BadEd25519Data)
    };
    let public_key = slice(field(2), 32)?;
    let signed = slice(field(4), usize::from(field(5)))?;
    require!(public_key == signer.as_ref(), VoucherError::WrongSigner);
    require!(signed == message, VoucherError::MessageMismatch);
    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = admin, space = 8 + Config::INIT_SPACE, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct OpenLedger<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Ledger::INIT_SPACE,
        seeds = [b"ledger", owner.key().as_ref()],
        bump
    )]
    pub ledger: Account<'info, Ledger>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(amount: u64, nonce: u64)]
pub struct Claim<'info> {
    #[account(mut)]
    pub claimant: Signer<'info>,
    #[account(seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(mut, seeds = [b"ledger", claimant.key().as_ref()], bump = ledger.bump)]
    pub ledger: Account<'info, Ledger>,
    #[account(
        init,
        payer = claimant,
        space = 8 + Voucher::INIT_SPACE,
        seeds = [b"voucher", claimant.key().as_ref(), &nonce.to_le_bytes()],
        bump
    )]
    pub voucher: Account<'info, Voucher>,
    /// CHECK: the instructions sysvar. The `address` constraint makes sure it is the real one.
    #[account(address = INSTRUCTIONS_SYSVAR)]
    pub instructions: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
    /// The backend's Ed25519 public key.
    pub signer: Pubkey,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Ledger {
    pub owner: Pubkey,
    pub points: u64,
    pub bump: u8,
}

/// Exists once a voucher has been claimed.
#[account]
#[derive(InitSpace)]
pub struct Voucher {
    pub claimant: Pubkey,
    pub nonce: u64,
    pub amount: u64,
}

#[error_code]
pub enum VoucherError {
    #[msg("the instruction before claim is not an Ed25519 verification")]
    MissingEd25519Instruction,
    #[msg("the Ed25519 instruction data is malformed")]
    BadEd25519Data,
    #[msg("the Ed25519 instruction verified data that lives in another instruction")]
    ForeignInstructionData,
    #[msg("the voucher was not signed by the configured signer")]
    WrongSigner,
    #[msg("the signed message is not this claim")]
    MessageMismatch,
    #[msg("the ledger balance overflows")]
    Overflow,
}
```

Full tested solution: [`anchor/solutions/p1139_ed25519_signature_introspection/src/lib.rs`](../anchor/solutions/p1139_ed25519_signature_introspection/src/lib.rs)

</details>
