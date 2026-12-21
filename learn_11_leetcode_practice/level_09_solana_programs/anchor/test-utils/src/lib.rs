//! Given test helpers shared by every Anchor problem of this level. You do not edit this crate.
//!
//! - [`setup!`] loads the compiled program (`target/deploy/<crate>.so`) into a fresh
//!   [LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/) and returns it with a funded payer.
//! - [`send`] signs and sends one transaction; [`custom_error`] and [`instruction_error`] read
//!   why it failed.
//! - [`token`] re-exports `litesvm-token`, which creates mints and token accounts for tests.

use std::path::Path;

pub use litesvm::types::{FailedTransactionMetadata, TransactionMetadata, TransactionResult};
pub use litesvm::LiteSVM;
pub use litesvm_token as token;
pub use solana_instruction::error::InstructionError;
pub use solana_instruction::{AccountMeta, Instruction};
pub use solana_keypair::Keypair;
pub use solana_message::Message;
pub use solana_pubkey::Pubkey;
// Imported anonymously: an Anchor program's `use anchor_lang::prelude::*` already has a type named `Signer`.
pub use solana_signer::Signer as _;
pub use solana_transaction::Transaction;
pub use solana_transaction_error::TransactionError;

/// Lamports given to the payer that [`setup!`] returns (100 SOL).
pub const PAYER_LAMPORTS: u64 = 100_000_000_000;

/// Loads the calling crate's compiled program under `$program_id` and returns
/// `(LiteSVM, payer)`. Panics with the build command when the `.so` file is missing or older
/// than `src/lib.rs`.
#[macro_export]
macro_rules! setup {
    ($program_id:expr) => {
        $crate::load_program(
            $program_id,
            env!("CARGO_MANIFEST_DIR"),
            env!("CARGO_CRATE_NAME"),
        )
    };
}

/// The function behind [`setup!`]. `manifest_dir` is `<workspace>/<group>/<problem>`.
pub fn load_program(
    program_id: Pubkey,
    manifest_dir: &str,
    crate_name: &str,
) -> (LiteSVM, Keypair) {
    let dir = Path::new(manifest_dir);
    let so = dir
        .join("../../target/deploy")
        .join(format!("{crate_name}.so"));
    let name = |p: &Path| {
        p.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let member = format!(
        "{}/{}",
        dir.parent().map(name).unwrap_or_default(),
        name(dir)
    );
    let build = format!("cargo build-sbf --manifest-path {member}/Cargo.toml");
    let built = std::fs::metadata(&so)
        .and_then(|m| m.modified())
        .unwrap_or_else(|_| {
            panic!("{member}: no compiled program yet; build it first with `{build}`")
        });
    let edited = std::fs::metadata(dir.join("src/lib.rs"))
        .and_then(|m| m.modified())
        .expect("src/lib.rs exists");
    assert!(
        built >= edited,
        "{member}/src/lib.rs changed after the last build: run `{build}` again"
    );
    let mut svm = LiteSVM::new();
    svm.add_program_from_file(program_id, &so)
        .expect("a valid SBF program");
    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), PAYER_LAMPORTS)
        .expect("airdrop to the payer");
    (svm, payer)
}

/// Signs `ixs` with `payer` (the fee payer) and `signers`, sends them as one transaction and
/// returns the result. The blockhash is expired afterwards, so sending the same instructions
/// again is a new transaction rather than a rejected duplicate.
pub fn send(
    svm: &mut LiteSVM,
    payer: &Keypair,
    ixs: &[Instruction],
    signers: &[&Keypair],
) -> TransactionResult {
    let mut all = vec![payer];
    all.extend_from_slice(signers);
    let tx = Transaction::new(
        &all,
        Message::new(ixs, Some(&payer.pubkey())),
        svm.latest_blockhash(),
    );
    let result = svm.send_transaction(tx);
    svm.expire_blockhash();
    result
}

/// Writes an account directly into the test validator: `data` owned by `owner`, holding the rent-exempt
/// minimum. Tests use it to plant accounts a real attacker could create (for example a look-alike account
/// owned by another program).
pub fn put_account(svm: &mut LiteSVM, address: Pubkey, owner: Pubkey, data: Vec<u8>) {
    let lamports = svm.minimum_balance_for_rent_exemption(data.len());
    let account = solana_account::Account {
        lamports,
        data,
        owner,
        executable: false,
        rent_epoch: 0,
    };
    svm.set_account(address, account).expect("set_account");
}

/// A new keypair whose system account holds `lamports`.
pub fn funded_keypair(svm: &mut LiteSVM, lamports: u64) -> Keypair {
    let kp = Keypair::new();
    svm.airdrop(&kp.pubkey(), lamports).expect("airdrop");
    kp
}

/// The instruction error of a failed transaction; `None` when it succeeded or failed before any
/// instruction ran.
pub fn instruction_error(result: &TransactionResult) -> Option<InstructionError> {
    match result {
        Err(failed) => match &failed.err {
            TransactionError::InstructionError(_, e) => Some(e.clone()),
            _ => None,
        },
        Ok(_) => None,
    }
}

/// The custom error code of a failed transaction (`InstructionError::Custom`), if any. Anchor's
/// own errors are below 6000 (see `anchor_lang::error::ErrorCode`); a program's `#[error_code]`
/// variants start at 6000.
pub fn custom_error(result: &TransactionResult) -> Option<u32> {
    match instruction_error(result) {
        Some(InstructionError::Custom(code)) => Some(code),
        _ => None,
    }
}

/// The program logs of a transaction, whether it succeeded or failed.
pub fn logs(result: &TransactionResult) -> &[String] {
    match result {
        Ok(meta) => &meta.logs,
        Err(failed) => &failed.meta.logs,
    }
}
