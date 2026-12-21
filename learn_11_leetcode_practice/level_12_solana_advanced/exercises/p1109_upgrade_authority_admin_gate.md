# Problem 1109: Gate an Admin Instruction on the Upgrade Authority

- **Difficulty:** Medium
- **Topics:** Anchor 1.x, upgrade authority, `ProgramData`, `Program::programdata_address`, BPF Loader Upgradeable, authority handover, immutable programs, account substitution, LiteSVM
- **Source:** Original · [Anchor: `Program`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/accounts/program/struct.Program.html) · [`UpgradeableLoaderState`](https://docs.rs/solana-loader-v3-interface/6.1.1/solana_loader_v3_interface/state/enum.UpgradeableLoaderState.html)

## Real-world context

**From job descriptions:** The Zama posting for a Solana program engineer expects
"PDAs and seeds, account validation, CPIs and signer privileges, rent, and upgrade authority"
([Solana Program Engineer – Zama](https://web3.career/solana-program-engineer-zama/156736)).

A program that has no admin key of its own can let its upgrade authority (usually a multisig)
run the one-time `initialize` and the parameter changes: nobody else can front-run the
initialization, the admin follows the authority when it is handed over, and the instructions
stop working for good when the program is made immutable.

## Problem

An upgradeable program is two accounts. The executable **program account** holds
`Program { programdata_address }`. The **ProgramData account**, the PDA with seeds
`[program id]` under the BPF Loader Upgradeable (`BPFLoaderUpgradeab1e11111111111111111111111`),
holds `ProgramData { slot, upgrade_authority_address: Option<Pubkey> }` followed by the program
bytes. `None` means the program is immutable. Anchor reads both: `Program<'info, T>` is the
program account (its key must be the program id, and it must be executable), and
`Account<'info, ProgramData>` decodes a ProgramData account owned by the loader.

The program stores one `Config { fee_bps, updated_by, bump }` PDA (seeds `[b"config"]`) with two
given instructions, `initialize(fee_bps)` and `set_fee(fee_bps)`. Both start with
`require_upgrade_authority(program, program_data, signer)`. Write its body. In this order:

1. `program.programdata_address()?` must be `Some(program_data.key())`; otherwise fail with
   `GateError::WrongProgramData`. It is `None` when the program is not deployed with the
   upgradeable loader, and then there is no valid ProgramData account at all.
2. `program_data.upgrade_authority_address` is `None`: fail with `GateError::ProgramIsImmutable`.
3. It is `Some(authority)` and `authority != signer.key()`: fail with
   `GateError::NotUpgradeAuthority`. Otherwise succeed.

Step 1 is the one that is forgotten. Anchor makes sure that `program_data` is *a* ProgramData
account owned by the loader, not that it is the one of *this* program. An attacker deploys a
program of their own (they are its upgrade authority), passes that program's ProgramData, signs
with their key, and a check that only compares the authority passes.

The tests send real transactions to your compiled program in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html). LiteSVM deploys a program
as immutable (`upgrade_authority_address == None`); the tests set the authority by editing the
ProgramData account, and hand it over or freeze it with the loader's own instructions
(`set_upgrade_authority_checked`, which needs the signatures of the old and the new authority,
and `set_upgrade_authority` with no new authority).

## Examples

```text
the upgrade authority is A
A.initialize(30)                       -> Config { fee_bps: 30, updated_by: A }
A.set_fee(45)                          -> fee_bps 45
M.set_fee(1), M is not A               -> NotUpgradeAuthority (6002), config unchanged

M deploys its own program X and is its upgrade authority
M.initialize(1) with X's ProgramData    -> WrongProgramData (6000), no config is created

the loader hands the authority from A to B (both sign)
A.set_fee(1)                           -> NotUpgradeAuthority (6002)
B.set_fee(60)                          -> ok, updated_by B

the loader sets the authority to None (the program is frozen)
B.set_fee(1)                           -> ProgramIsImmutable (6001), for every signer
```

## Constraints

- Do not change the account structs, the handlers, the instruction signatures or the tests.
- `programdata_address()` returns `Result<Option<Pubkey>>`: do not `unwrap` the option (a panic
  would fail the transaction with the wrong error).
- Keep the order of the three checks: the tests assert which error wins.

## Hints

1. `program.programdata_address()?` is an `Option<Pubkey>`. Compare it with
   `Some(program_data.key())`, or use `unwrap_or_default()` and `require_keys_eq!`.
2. `Account<ProgramData>` derefs to `ProgramData`, so `program_data.upgrade_authority_address`
   is the `Option<Pubkey>` to match on.
3. A `match` on that option with arms for `None` and `Some(authority)` gives the last two
   checks.

## Starter code

Write your code in [`anchor/practice/p1109_upgrade_authority_admin_gate/src/lib.rs`](../anchor/practice/p1109_upgrade_authority_admin_gate/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1109_upgrade_authority_admin_gate/Cargo.toml
cargo test -p p1109_upgrade_authority_admin_gate_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("Cdi29j19AvJegEi6vWVNn5rqy248JkzsxvYz4WirME6S");

#[program]
pub mod p1109_upgrade_authority_admin_gate {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, fee_bps: u16) -> Result<()> {
        require_upgrade_authority(
            &ctx.accounts.program,
            &ctx.accounts.program_data,
            &ctx.accounts.authority,
        )?;
        ctx.accounts.config.set_inner(Config {
            fee_bps,
            updated_by: ctx.accounts.authority.key(),
            bump: ctx.bumps.config,
        });
        Ok(())
    }

    pub fn set_fee(ctx: Context<SetFee>, fee_bps: u16) -> Result<()> {
        require_upgrade_authority(
            &ctx.accounts.program,
            &ctx.accounts.program_data,
            &ctx.accounts.authority,
        )?;
        let config = &mut ctx.accounts.config;
        config.fee_bps = fee_bps;
        config.updated_by = ctx.accounts.authority.key();
        Ok(())
    }
}

/// The gate shared by both instructions: `signer` must be the upgrade authority of THIS program.
pub fn require_upgrade_authority(
    program: &Program<program::P1109UpgradeAuthorityAdminGate>,
    program_data: &Account<ProgramData>,
    signer: &Signer,
) -> Result<()> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = authority, space = 8 + Config::INIT_SPACE, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub program: Program<'info, program::P1109UpgradeAuthorityAdminGate>,
    pub program_data: Account<'info, ProgramData>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetFee<'info> {
    #[account(mut, seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, Config>,
    pub authority: Signer<'info>,
    pub program: Program<'info, program::P1109UpgradeAuthorityAdminGate>,
    pub program_data: Account<'info, ProgramData>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub fee_bps: u16,
    pub updated_by: Pubkey,
    pub bump: u8,
}

#[error_code]
pub enum GateError {
    #[msg("the program data account does not belong to this program")]
    WrongProgramData,
    #[msg("the program has no upgrade authority: it is immutable")]
    ProgramIsImmutable,
    #[msg("the signer is not the upgrade authority of this program")]
    NotUpgradeAuthority,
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
    use anchor_lang::solana_program::bpf_loader_upgradeable;
    use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const SOL: u64 = 1_000_000_000;
    /// Size of the serialized `UpgradeableLoaderState::ProgramData` header before the program bytes.
    const PROGRAM_DATA_HEADER: usize = 45;
    const BPF_LOADER_V2: Pubkey = pubkey!("BPFLoader2111111111111111111111111111111111");

    fn gate(error: GateError) -> Option<u32> {
        Some(u32::from(error))
    }

    fn config_address() -> (Pubkey, u8) {
        Pubkey::find_program_address(&[b"config"], &ID)
    }

    fn program_data_address(program: Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[program.as_ref()], &bpf_loader_upgradeable::ID).0
    }

    /// Overwrites the upgrade authority in a ProgramData account (LiteSVM deploys programs with none).
    fn set_authority(svm: &mut LiteSVM, program: Pubkey, authority: Option<Pubkey>) {
        let address = program_data_address(program);
        let mut account = svm.get_account(&address).expect("program data");
        match authority {
            Some(key) => {
                account.data[12] = 1;
                account.data[13..PROGRAM_DATA_HEADER].copy_from_slice(key.as_ref());
            }
            None => {
                account.data[12] = 0;
                account.data[13..PROGRAM_DATA_HEADER].fill(0);
            }
        }
        svm.set_account(address, account).expect("set_account");
    }

    fn authority_of(svm: &LiteSVM, program: Pubkey) -> Option<Pubkey> {
        let account = svm
            .get_account(&program_data_address(program))
            .expect("program data");
        ProgramData::try_deserialize(&mut account.data.as_slice())
            .expect("a ProgramData account")
            .upgrade_authority_address
    }

    /// A second program (the same bytes under another id) whose upgrade authority is `owner`.
    fn deploy_other_program(svm: &mut LiteSVM, owner: Pubkey) -> Pubkey {
        let elf = svm
            .get_account(&program_data_address(ID))
            .expect("program data")
            .data[PROGRAM_DATA_HEADER..]
            .to_vec();
        let other = Pubkey::new_unique();
        svm.add_program(other, &elf).expect("deploy");
        set_authority(svm, other, Some(owner));
        other
    }

    fn initialize(
        svm: &mut LiteSVM,
        signer: &Keypair,
        program_data: Pubkey,
        fee_bps: u16,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Initialize {
                config: config_address().0,
                authority: signer.pubkey(),
                program: ID,
                program_data,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Initialize { fee_bps }.data(),
        };
        send(svm, signer, &[ix], &[])
    }

    fn set_fee(
        svm: &mut LiteSVM,
        signer: &Keypair,
        program_data: Pubkey,
        fee_bps: u16,
    ) -> TransactionResult {
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::SetFee {
                config: config_address().0,
                authority: signer.pubkey(),
                program: ID,
                program_data,
            }
            .to_account_metas(None),
            data: instruction::SetFee { fee_bps }.data(),
        };
        send(svm, signer, &[ix], &[])
    }

    fn read_config(svm: &LiteSVM) -> Config {
        let account = svm.get_account(&config_address().0).expect("config exists");
        Config::try_deserialize(&mut account.data.as_slice()).expect("a Config")
    }

    /// A program whose upgrade authority is the returned keypair.
    fn deployed_with_authority() -> (LiteSVM, Keypair, Keypair) {
        let (mut svm, payer) = test_utils::setup!(ID);
        let authority = funded_keypair(&mut svm, SOL);
        set_authority(&mut svm, ID, Some(authority.pubkey()));
        (svm, payer, authority)
    }

    #[test]
    fn the_upgrade_authority_initializes_and_manages_the_config() {
        let (mut svm, _payer, authority) = deployed_with_authority();
        let program_data = program_data_address(ID);
        initialize(&mut svm, &authority, program_data, 30).expect("initialize");
        let config = read_config(&svm);
        assert_eq!(config.fee_bps, 30);
        assert_eq!(config.updated_by, authority.pubkey());
        assert_eq!(config.bump, config_address().1);

        set_fee(&mut svm, &authority, program_data, 45).expect("set_fee");
        assert_eq!(read_config(&svm).fee_bps, 45);
    }

    #[test]
    fn a_stranger_cannot_initialize_or_change_the_fee() {
        let (mut svm, _payer, authority) = deployed_with_authority();
        let program_data = program_data_address(ID);
        let mallory = funded_keypair(&mut svm, SOL);

        let result = initialize(&mut svm, &mallory, program_data, 10_000);
        assert_eq!(custom_error(&result), gate(GateError::NotUpgradeAuthority));
        assert!(
            svm.get_account(&config_address().0).is_none(),
            "no config was created"
        );

        initialize(&mut svm, &authority, program_data, 30).expect("the real authority");
        let result = set_fee(&mut svm, &mallory, program_data, 0);
        assert_eq!(custom_error(&result), gate(GateError::NotUpgradeAuthority));
        assert_eq!(read_config(&svm).fee_bps, 30);
        assert_eq!(read_config(&svm).updated_by, authority.pubkey());
    }

    #[test]
    fn the_program_data_of_another_program_proves_nothing() {
        let (mut svm, _payer, authority) = deployed_with_authority();
        let mallory = funded_keypair(&mut svm, SOL);
        // Mallory deploys a program of her own and is its upgrade authority.
        let other = deploy_other_program(&mut svm, mallory.pubkey());
        assert_eq!(authority_of(&svm, other), Some(mallory.pubkey()));
        let other_data = program_data_address(other);

        let result = initialize(&mut svm, &mallory, other_data, 10_000);
        assert_eq!(custom_error(&result), gate(GateError::WrongProgramData));
        assert!(
            svm.get_account(&config_address().0).is_none(),
            "mallory did not become the admin"
        );

        // Even the real authority cannot use another program's data.
        let result = initialize(&mut svm, &authority, other_data, 30);
        assert_eq!(custom_error(&result), gate(GateError::WrongProgramData));

        // A forged account is stopped by Anchor itself: it is not owned by the loader.
        let forged = Pubkey::new_unique();
        let mut data = vec![0u8; PROGRAM_DATA_HEADER];
        data[..4].copy_from_slice(&3u32.to_le_bytes());
        data[12] = 1;
        data[13..PROGRAM_DATA_HEADER].copy_from_slice(mallory.pubkey().as_ref());
        put_account(&mut svm, forged, Pubkey::new_unique(), data);
        let result = initialize(&mut svm, &mallory, forged, 10_000);
        assert_eq!(
            custom_error(&result),
            Some(ErrorCode::AccountOwnedByWrongProgram as u32)
        );

        // The real ProgramData with the real signer still works, and mallory is still a stranger.
        let program_data = program_data_address(ID);
        let result = initialize(&mut svm, &mallory, program_data, 10_000);
        assert_eq!(custom_error(&result), gate(GateError::NotUpgradeAuthority));
        initialize(&mut svm, &authority, program_data, 30).expect("the real authority");
    }

    #[test]
    fn an_immutable_program_has_no_admin() {
        let (mut svm, payer) = test_utils::setup!(ID);
        let program_data = program_data_address(ID);
        assert_eq!(authority_of(&svm, ID), None, "LiteSVM deploys it immutable");
        let anyone = funded_keypair(&mut svm, SOL);
        for signer in [&payer, &anyone] {
            let result = initialize(&mut svm, signer, program_data, 30);
            assert_eq!(custom_error(&result), gate(GateError::ProgramIsImmutable));
        }

        // A program that was configured and then frozen keeps its config but nobody can change it.
        let authority = funded_keypair(&mut svm, SOL);
        set_authority(&mut svm, ID, Some(authority.pubkey()));
        initialize(&mut svm, &authority, program_data, 30).expect("initialize");
        let freeze = bpf_loader_upgradeable::set_upgrade_authority(&ID, &authority.pubkey(), None);
        send(&mut svm, &authority, &[freeze], &[]).expect("the loader freezes the program");
        assert_eq!(authority_of(&svm, ID), None);
        let result = set_fee(&mut svm, &authority, program_data, 0);
        assert_eq!(custom_error(&result), gate(GateError::ProgramIsImmutable));
        assert_eq!(read_config(&svm).fee_bps, 30);
    }

    #[test]
    fn the_gate_follows_the_authority_through_a_handover() {
        let (mut svm, payer, old) = deployed_with_authority();
        let program_data = program_data_address(ID);
        let new = funded_keypair(&mut svm, SOL);
        initialize(&mut svm, &old, program_data, 30).expect("initialize");

        let handover = bpf_loader_upgradeable::set_upgrade_authority_checked(
            &ID,
            &old.pubkey(),
            &new.pubkey(),
        );
        send(&mut svm, &payer, &[handover], &[&old, &new]).expect("both authorities sign");
        assert_eq!(authority_of(&svm, ID), Some(new.pubkey()));

        let result = set_fee(&mut svm, &old, program_data, 1);
        assert_eq!(custom_error(&result), gate(GateError::NotUpgradeAuthority));
        set_fee(&mut svm, &new, program_data, 60).expect("the new authority");
        let config = read_config(&svm);
        assert_eq!(config.fee_bps, 60);
        assert_eq!(config.updated_by, new.pubkey());
    }

    #[test]
    fn a_program_without_the_upgradeable_loader_has_no_program_data() {
        let (mut svm, _payer, authority) = deployed_with_authority();
        let elf = svm
            .get_account(&program_data_address(ID))
            .expect("program data")
            .data[PROGRAM_DATA_HEADER..]
            .to_vec();
        // The same program, deployed with the older loader: its program account has no ProgramData.
        svm.add_program_with_loader(ID, &elf, BPF_LOADER_V2)
            .expect("deploy with loader v2");
        let other = deploy_other_program(&mut svm, authority.pubkey());
        let result = initialize(&mut svm, &authority, program_data_address(other), 30);
        assert_eq!(custom_error(&result), gate(GateError::WrongProgramData));
        let result = initialize(&mut svm, &authority, program_data_address(ID), 30);
        assert_eq!(custom_error(&result), gate(GateError::WrongProgramData));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** The upgrade authority is already stored on chain, so the program does not need an
admin key of its own: the gate reads it from the ProgramData account. The gate is only sound
if that account is *this program's* ProgramData. That link is the program account's
`programdata_address`, checked against the account that was passed (step 1). Without it the
signer's authority over *some other* program proves nothing.

In Anchor's own example the same checks are written as constraints on the two fields:

```text
#[account(constraint = program.programdata_address()? == Some(program_data.key()))]
pub program: Program<'info, MyProgram>,
#[account(constraint = program_data.upgrade_authority_address == Some(authority.key()))]
pub program_data: Account<'info, ProgramData>,
```

A shared function gives the same checks with distinct errors for the three failures, and the
two instructions cannot drift apart. Two operational facts follow from reading the live
authority: a handover through the loader moves the admin rights in the same instant, and
freezing the program (authority `None`) switches the instructions off permanently, which is a
feature for a program that wants no admin and a trap for one that still needs `set_fee`.
Gating `initialize` this way also removes the usual race where whoever calls it first becomes
the admin.

**Rust concepts:** Anchor `Program<'info, T>`, `Account<'info, ProgramData>`,
`Option::unwrap_or_default`, `match` on `Option`, `require_keys_eq!`, `err!`, `#[error_code]`.

```rust
use anchor_lang::prelude::*;

declare_id!("Cdi29j19AvJegEi6vWVNn5rqy248JkzsxvYz4WirME6S");

#[program]
pub mod p1109_upgrade_authority_admin_gate {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, fee_bps: u16) -> Result<()> {
        require_upgrade_authority(
            &ctx.accounts.program,
            &ctx.accounts.program_data,
            &ctx.accounts.authority,
        )?;
        ctx.accounts.config.set_inner(Config {
            fee_bps,
            updated_by: ctx.accounts.authority.key(),
            bump: ctx.bumps.config,
        });
        Ok(())
    }

    pub fn set_fee(ctx: Context<SetFee>, fee_bps: u16) -> Result<()> {
        require_upgrade_authority(
            &ctx.accounts.program,
            &ctx.accounts.program_data,
            &ctx.accounts.authority,
        )?;
        let config = &mut ctx.accounts.config;
        config.fee_bps = fee_bps;
        config.updated_by = ctx.accounts.authority.key();
        Ok(())
    }
}

/// The gate shared by both instructions: `signer` must be the upgrade authority of THIS program.
pub fn require_upgrade_authority(
    program: &Program<program::P1109UpgradeAuthorityAdminGate>,
    program_data: &Account<ProgramData>,
    signer: &Signer,
) -> Result<()> {
    require_keys_eq!(
        program.programdata_address()?.unwrap_or_default(),
        program_data.key(),
        GateError::WrongProgramData
    );
    match program_data.upgrade_authority_address {
        None => err!(GateError::ProgramIsImmutable),
        Some(authority) => {
            require_keys_eq!(authority, signer.key(), GateError::NotUpgradeAuthority);
            Ok(())
        }
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = authority, space = 8 + Config::INIT_SPACE, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub program: Program<'info, program::P1109UpgradeAuthorityAdminGate>,
    pub program_data: Account<'info, ProgramData>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetFee<'info> {
    #[account(mut, seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, Config>,
    pub authority: Signer<'info>,
    pub program: Program<'info, program::P1109UpgradeAuthorityAdminGate>,
    pub program_data: Account<'info, ProgramData>,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub fee_bps: u16,
    pub updated_by: Pubkey,
    pub bump: u8,
}

#[error_code]
pub enum GateError {
    #[msg("the program data account does not belong to this program")]
    WrongProgramData,
    #[msg("the program has no upgrade authority: it is immutable")]
    ProgramIsImmutable,
    #[msg("the signer is not the upgrade authority of this program")]
    NotUpgradeAuthority,
}
```

Full tested solution: [`anchor/solutions/p1109_upgrade_authority_admin_gate/src/lib.rs`](../anchor/solutions/p1109_upgrade_authority_admin_gate/src/lib.rs)

</details>
