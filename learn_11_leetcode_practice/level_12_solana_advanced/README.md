# Level 12: Solana Advanced (problems 1101-1150)

> Focus: Anchor 1.x in depth, Token-2022 extensions inside programs, Pinocchio and compute units, deep
> program testing with LiteSVM, stablecoin and payment programs, TypeScript clients with `@solana/kit`,
> and off-chain Rust services around Solana.

Solana job posts ask for "Experience building, deploying, and maintaining SVM smart contracts in production, with and without Anchor"
([Ellipsis Labs](https://jobs.ashbyhq.com/ellipsislabs/35aad59f-fa9d-4624-9efd-71c6a4f3fd15)) and for people who
"Design and build Solana programs (Rust/Anchor) for vaults, lending markets, or related liquidity infrastructure."
([R3](https://careers.r3.com/jobs/8433229-senior-engineer-solana)). This level goes past level 09: the programs
run on Anchor 1.2.2 and Pinocchio 0.12, use real Token-2022 extensions, the real Pyth price layout and
mainnet account fixtures, and are tested in LiteSVM. Each problem's **Real-world context** section names the
job requirement it trains.

## Prerequisites

- Level 09 (Solana Program Development), including its Anchor problems.
- The Solana CLI / Agave 4.1 or newer for `cargo build-sbf` ([install guide](https://docs.anza.xyz/cli/install)),
  as in level 09.
- The [Anchor docs](https://www.anchor-lang.com/docs), above all
  [account constraints](https://www.anchor-lang.com/docs/references/account-constraints), and the
  [Token-2022 docs](https://www.solana-program.com/docs/token-2022) before 1111.
- The [Pinocchio API docs](https://docs.rs/pinocchio/latest/pinocchio/) before 1119.
- For 1141-1146: the [TypeScript handbook](https://www.typescriptlang.org/docs/handbook/intro.html), the
  [Kit repository](https://github.com/anza-xyz/kit) and Node.js 22 or newer.

## What you will practice

- Anchor 1.x features that change program design: `dup`, token interfaces, zero-copy accounts, `realloc`,
  `emit_cpi!`, a safe `init_if_needed`, upgrade-authority gates and `remaining_accounts`
  ([account constraints](https://www.anchor-lang.com/docs/references/account-constraints),
  [zero-copy](https://www.anchor-lang.com/docs/features/zero-copy),
  [events](https://www.anchor-lang.com/docs/features/events)).
- Token-2022 extensions used from a program: non-transferable, permanent delegate, transfer fees, metadata,
  interest-bearing, transfer hooks, required memos and mint close authority
  ([extensions](https://www.solana-program.com/docs/token-2022/extensions),
  [`spl_token_2022`](https://docs.rs/spl-token-2022/latest/spl_token_2022/)).
- Programs without Anchor in Pinocchio, measured in compute units: zero-allocation decoding, zero-copy views,
  signed CPIs, a lazy entrypoint and a CU regression gate ([`pinocchio`](https://docs.rs/pinocchio/latest/pinocchio/)).
- Testing in depth with LiteSVM: moving the clock, mainnet fixtures, instruction-sequence properties,
  invariant harnesses and CPI failure paths ([`LiteSVM`](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html)).
- Stablecoin, payment and DeFi programs: minter quotas, payment streams, Pyth prices, a lending index, a
  multisig, timelocks, Ed25519 vouchers and a fund redemption queue
  ([`anchor_lang`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/)).
- TypeScript clients with `@solana/kit`: sending transactions, deriving addresses, encoding Anchor
  instructions, decoding accounts, priority fees and program events ([Kit](https://github.com/anza-xyz/kit)).
- Off-chain Rust around Solana: slot streams with rollback, transaction landing with retries, an idempotent
  indexer and a custody withdrawal state machine
  ([async Rust](https://doc.rust-lang.org/book/ch17-00-async-await.html)).

## Roadmap

| Problems | Theme |
| -------- | ----- |
| 1101-1110 | Anchor 1.x in depth: `dup`, token interfaces, zero-copy, `realloc`, `emit_cpi!`, `init_if_needed`, error context, PDA trees, upgrade authority, `remaining_accounts` |
| 1111-1118 | Token-2022 extensions in programs: non-transferable, permanent delegate, transfer fees, metadata, interest-bearing, transfer hooks, required memos, mint close authority |
| 1119-1126 | Pinocchio and compute units: first program, decoding, zero-copy views, signed CPIs, token transfers, CU optimisation, lazy entrypoint, CU regression gate |
| 1127-1132 | Testing in depth: time travel, mainnet fixtures, sequence properties, invariant harnesses, CPI failure paths, chunked work |
| 1133-1140 | Stablecoins, payments and DeFi: minter quotas, payment streams, Pyth prices, lending index, multisig, timelocks, Ed25519 vouchers, fund redemptions |
| 1141-1146 | TypeScript clients with `@solana/kit`: transfers, addresses, Anchor instruction encoding, account decoding, priority fees, events |
| 1147-1150 | Off-chain Rust: slot streams, transaction landing, an idempotent indexer, a custody state machine |

## How to work on a problem

```bash
cd learn_11_leetcode_practice/level_12_solana_advanced

# Plain Rust problems 1147-1150
cargo test practice::p1147      # run the tests for the problem you are solving
cargo test solutions::p1147     # run the tests against the reference solution

# Anchor and Pinocchio programs 1101-1140 (inside anchor/)
cd anchor
cargo build-sbf --manifest-path practice/p1101_anchor1_duplicate_accounts_and_dup/Cargo.toml   # compile yours
cargo test -p p1101_anchor1_duplicate_accounts_and_dup_practice                                 # run it in LiteSVM
cargo build-sbf --manifest-path solutions/p1101_anchor1_duplicate_accounts_and_dup/Cargo.toml  # the reference
cargo test -p p1101_anchor1_duplicate_accounts_and_dup

# TypeScript clients 1141-1146 (inside ts/)
cd ../ts
npm ci                                                       # once: installs @solana/kit, LiteSVM and TypeScript
node --test src/practice/p1141_kit_transfer_and_confirm.ts
node --test src/solutions/p1141_kit_transfer_and_confirm.ts  # the reference solution
```

1. Read the statement in `exercises/` (click a problem in the table below).
2. Write your code in the file with the same name: `src/practice/pNNNN_name.rs` for 1147-1150,
   `anchor/practice/pNNNN_name/src/lib.rs` for 1101-1140 and `ts/src/practice/pNNNN_name.ts` for 1141-1146.
   Replace each `todo!(...)` (Rust) or `throw new Error("Write your solution here");` (TypeScript).
   **Do not edit the tests.**
3. Run the matching command above until every test passes. For a program, **rebuild with `cargo build-sbf`
   after every change**: the tests load `anchor/target/deploy/<package>.so` and stop with a message that
   names the build command if the file is missing or older than `src/lib.rs`.
4. Problems 1143, 1144 and 1146 drive the payment stream program of 1134. Build it once inside `anchor/`
   with `cargo build-sbf --manifest-path solutions/p1134_payment_stream_program/Cargo.toml` before you run them.
5. Problems 1106 and 1124 are review tasks: instead of `todo!()` stubs, the starter is a working program with
   a planted bug (1106) or wasted compute units (1124), and the statement says what to look for.
6. Open the **Answer** section at the bottom of the Markdown file to compare.

Run the Anchor commands inside `anchor/`, which is its own Cargo workspace: `cargo test` in the level directory
does not run the program tests, and do not set `CARGO_TARGET_DIR`. The first build compiles Anchor and LiteSVM
and takes several minutes. Build outputs are ignored by git and safe to delete: `target/` (several GB for
`anchor/`) and `ts/node_modules/`.

## Problems

<!-- PROBLEM_TABLE:START -->

| # | Problem | Difficulty | Topics | Source |
| --- | ------- | ---------- | ------ | ------ |
| 1101 | [One Wallet in Two Slots: Anchor 1.x `dup`](exercises/p1101_anchor1_duplicate_accounts_and_dup.md) | Medium | Anchor 1.x, duplicate mutable accounts, the `dup` constraint, account aliasing, `Account<T>` write-back order, `ConstraintDuplicateMutableAccount`, checked arithmetic, LiteSVM | Original |
| 1102 | [One Deposit for SPL Token and Token-2022 Mints](exercises/p1102_interface_accounts_token_and_2022.md) | Medium | Anchor 1.x, `InterfaceAccount`, `Interface<TokenInterface>`, `transfer_checked` CPI, SPL Token vs Token-2022, `token::` and `mint::` constraints, reload after CPI, transfer-fee mints, LiteSVM | Original |
| 1103 | [A 10 KB Fill History in a Zero-Copy Ring Buffer](exercises/p1103_zero_copy_fill_ring.md) | Hard | Anchor 1.x, zero-copy accounts, `AccountLoader`, `#[account(zero_copy)]`, `#[repr(C)]` layout, ring buffer, wrap-around indexing, return data, compute units, LiteSVM | Original |
| 1104 | [A Member List That Grows and Shrinks with `realloc`](exercises/p1104_realloc_member_list.md) | Medium | Anchor 1.x, the `realloc` constraint, `realloc::payer`, `realloc::zero`, `#[instruction(...)]` arguments in constraints, rent top-up and refund, `MAX_PERMITTED_DATA_INCREASE`, `Vec<Pubkey>` state, LiteSVM | Original |
| 1105 | [Events That Log Truncation Cannot Drop: `emit_cpi!`](exercises/p1105_emit_cpi_event_log.md) | Hard | Anchor 1.x, `emit_cpi!`, `#[event_cpi]`, `emit!` vs self-CPI events, event authority PDA, inner instructions, `Program data:` logs, log truncation, Borsh event decoding, LiteSVM | Original |
| 1106 | [`init_if_needed` Without the Overwrite](exercises/p1106_init_if_needed_overwrite_guard.md) | Medium | Anchor 1.x, `init_if_needed`, re-initialization attack, account takeover, handle-keyed PDA, stored bump, fresh-account marker, LiteSVM | Original |
| 1107 | [Require Macros and Error Context](exercises/p1107_require_macros_and_error_context.md) | Medium | Anchor 1.x, `require_keys_eq!`, `require_keys_neq!`, `require_gt!`, `require_gte!`, `require_eq!`, `#[error_code]`, error numbers, compared values in the logs, order of checks, LiteSVM | Original |
| 1108 | [A Config PDA and a Tree of User PDAs](exercises/p1108_config_and_user_pda_tree.md) | Medium | Anchor 1.x, PDAs, `seeds` and `bump` constraints, stored bump (`bump = account.bump`), `has_one`, PDA derived from another PDA, `init` once per seed set (receipts), LiteSVM | Original |
| 1109 | [Gate an Admin Instruction on the Upgrade Authority](exercises/p1109_upgrade_authority_admin_gate.md) | Medium | Anchor 1.x, upgrade authority, `ProgramData`, `Program::programdata_address`, BPF Loader Upgradeable, authority handover, immutable programs, account substitution, LiteSVM | Original |
| 1110 | [Batch Payout Through `remaining_accounts`](exercises/p1110_remaining_accounts_batch_payout.md) | Hard | Anchor 1.x, `ctx.remaining_accounts`, writable and owner checks, duplicate accounts, `Lamports` (`add_lamports`, `sub_lamports`), rent-exempt reserve, ordered validation, atomic rollback, LiteSVM | Original |
| 1111 | [Soulbound Credential Mint (Token-2022 NonTransferable)](exercises/p1111_non_transferable_credential_mint.md) | Medium | Anchor 1.x, Token-2022, `NonTransferable` extension, extension-sized mint account, associated token account CPI, mint authority, burn and close, LiteSVM | Original |
| 1112 | [Regulated Token Clawback with a Permanent Delegate](exercises/p1112_permanent_delegate_clawback.md) | Hard | Anchor 1.x, Token-2022, `PermanentDelegate` extension, `extensions::permanent_delegate` constraint, PDA signer, `transfer_checked` CPI, flags and audit records as PDAs, LiteSVM | Original |
| 1113 | [Harvest and Withdraw Token-2022 Transfer Fees](exercises/p1113_transfer_fee_harvest_and_withdraw.md) | Hard | Anchor 1.x, Token-2022, `TransferFeeConfig`, withheld fees, `remaining_accounts`, PDA as withdraw authority, accounting invariants, LiteSVM | Original |
| 1114 | [Token-2022 Mint with On-Mint Metadata](exercises/p1114_metadata_pointer_token_mint.md) | Medium | Anchor 1.x, Token-2022, `MetadataPointer`, `TokenMetadata`, account size and rent top-up, `extensions::metadata_pointer` constraints, byte-length limits, LiteSVM | Original |
| 1115 | [The UI Amount of an Interest-Bearing Mint](exercises/p1115_interest_bearing_ui_amount.md) | Medium | Anchor 1.x, Token-2022 `InterestBearingConfig`, rate authority as a PDA, `update_rate` CPI, `f64` arithmetic, return data, LiteSVM | Original |
| 1116 | [A Transfer Hook That Only Lets Allowlisted Wallets Receive](exercises/p1116_transfer_hook_allowlist.md) | Hard | Anchor 1.x, Token-2022 `TransferHook` extension, `ExtraAccountMetaList`, PDA seeds from account data, SPL instruction discriminator, `transferring` flag, LiteSVM | Original |
| 1117 | [Pay a Merchant Whose Account Requires a Memo](exercises/p1117_memo_required_incoming_payments.md) | Medium | Anchor 1.x, Token-2022 `MemoTransfer` account extension, `reallocate`, Memo program CPI, instruction order, PDA signing, LiteSVM | Original |
| 1118 | [Close a Burned Ticket Mint and Reclaim Its Rent](exercises/p1118_mint_close_authority_reclaim.md) | Medium | Anchor 1.x, Token-2022 `MintCloseAuthority`, closing a mint, PDA as close authority, `has_one`, rent refund, account revival, LiteSVM | Original |
| 1119 | [Your First Pinocchio Program: Set the Protocol Fee](exercises/p1119_pinocchio_first_program.md) | Medium | Pinocchio, `AccountView`, hand-written signer/owner/writable checks, `ProgramError`, raw account bytes, LiteSVM | Original |
| 1120 | [Decode Instruction Data Without Allocating](exercises/p1120_pinocchio_instruction_decoder.md) | Medium | Pinocchio, instruction data, tag byte, little-endian integers, `split_first_chunk`, borrowed `&str`, `no_allocator!`, LiteSVM | Original |
| 1121 | [A Zero-Copy Vault View With Size, Alignment and Discriminator Checks](exercises/p1121_pinocchio_zero_copy_state.md) | Hard | Pinocchio, zero-copy account state, `#[repr(C)]`, size and alignment checks, discriminators, safe wrappers around `unsafe`, LiteSVM | Original |
| 1122 | [Create a Profile PDA With a Signed System CPI](exercises/p1122_pinocchio_create_pda_account.md) | Hard | Pinocchio, PDA, canonical bump, `invoke_signed`, System program CPI, rent exemption, pre-funded address, LiteSVM | Original |
| 1123 | [Pinocchio Token Vault Transfer](exercises/p1123_pinocchio_token_vault_transfer.md) | Medium | Pinocchio, SPL Token and Token-2022, PDA token authority, `TransferChecked` CPI, `invoke_signed`, borrow rules, LiteSVM | Original |
| 1124 | [CU Budget Optimisation](exercises/p1124_cu_budget_optimisation.md) | Hard | Pinocchio, compute units, `sol_log_` cost, stored PDA bump, `Address::derive_address`, compile-time constants, early exits, LiteSVM | Original |
| 1125 | [Lazy Entrypoint Hot Path](exercises/p1125_lazy_entrypoint_hot_path.md) | Hard | Pinocchio, `lazy_program_entrypoint!`, `InstructionContext`, duplicate accounts, no allocation, compute-unit ceilings, LiteSVM | Original |
| 1126 | [CU Regression Gate](exercises/p1126_cu_regression_gate.md) | Medium | compute-unit measurement, CI gates, LiteSVM transaction metadata, failed transactions, ceilings per instruction, Pinocchio | Original |
| 1127 | [Time-Travel Dutch Auction](exercises/p1127_time_travel_dutch_auction.md) | Medium | Anchor 1.x, LiteSVM, `Clock` sysvar, `set_sysvar`, time travel in tests, linear price decay, rounding direction, return data, system transfer CPI | Original |
| 1128 | [Mainnet Fixture Accounts](exercises/p1128_mainnet_fixture_accounts.md) | Medium | Anchor 1.x, LiteSVM fixtures, SPL Token `Mint` and `Account` byte layout, `COption`, hand-written account decoding, patching a snapshot, `UncheckedAccount` | Original |
| 1129 | [Instruction Sequence Properties](exercises/p1129_instruction_sequence_properties.md) | Hard | Anchor 1.x, LiteSVM, property-based testing, seeded random instruction sequences, model-based testing, conservation of lamports, error paths, direct lamport transfers from a PDA | Original |
| 1130 | [Vault Invariant Harness](exercises/p1130_vault_invariant_harness.md) | Hard | Anchor 1.x, LiteSVM, invariant testing, share vault (ERC-4626 style), exchange rate, rounding direction, donation (inflation) attack, seeded random operations, before/after snapshots | Original |
| 1131 | [CPI Failure-Path Tests](exercises/p1131_cpi_failure_path_tests.md) | Hard | Anchor 1.x, LiteSVM, failure-path testing, exact error numbers, Anchor constraint errors (`token::mint`, `token::authority`, `has_one`), SPL Token errors propagated through CPI, `transfer_checked`, PDA signer, atomicity | Original |
| 1132 | [Chunked Work With a Cursor](exercises/p1132_chunked_work_with_cursor.md) | Hard | Anchor 1.x, LiteSVM, `remaining_accounts`, cursor in account state, resumable batch jobs, transaction account and size limits, compute-unit ceilings, `Account::try_from`, `exit` | Original |
| 1133 | [Stablecoin Issuer With Minter Quotas, Pause and Blacklist](exercises/p1133_stablecoin_minter_quotas.md) | Medium | Anchor 1.x, `InterfaceAccount`, SPL Token and Token-2022, mint and freeze authority PDA, role checks, per-minter allowance, pause flag, freeze-based blacklist, LiteSVM | Original |
| 1134 | [Linear Payment Streams With Deposit, Withdraw and Cancel](exercises/p1134_payment_stream_program.md) | Medium | Anchor 1.x, token vault PDA, `transfer_checked` CPI with PDA signer seeds, linear accrual, `Clock`, `emit!` events, `dup` accounts, LiteSVM | Original |
| 1135 | [Reading a Pyth Price Account Safely](exercises/p1135_oracle_staleness_and_confidence.md) | Hard | Anchor 1.x, `UncheckedAccount`, hand-written byte layout (Pyth `PriceUpdateV2`), owner check, verification level, staleness, confidence interval, decimal exponent scaling, return data, LiteSVM | Original |
| 1136 | [Lending Market With a Cumulative Borrow Index](exercises/p1136_lending_interest_index.md) | Hard | Anchor 1.x, cumulative borrow index, debt in index units (scaled debt), fixed-point `u128` math, rounding direction, health check after accrual, `Clock`, LiteSVM | Original |
| 1137 | [An m-of-n Multisig with Proposals](exercises/p1137_multisig_proposal_execution.md) | Hard | Anchor, multisig, proposals and approvals, execute-once, PDA vault, `invoke_signed` through `CpiContext`, stale proposals, enum accounts, LiteSVM | Original |
| 1138 | [Timelocked Config Changes](exercises/p1138_timelocked_config_changes.md) | Medium | Anchor, timelock, queue/cancel/execute, Clock sysvar, two-step admin hand-over, checked time arithmetic, enum accounts, LiteSVM | Original |
| 1139 | [Signed Vouchers: Reading the Ed25519 Instruction](exercises/p1139_ed25519_signature_introspection.md) | Hard | Anchor, Ed25519 program, instructions sysvar, instruction introspection, signed messages, replay protection, sysvar spoofing, LiteSVM | Original |
| 1140 | [A Tokenised Fund's Redemption Queue](exercises/p1140_rwa_redemption_queue.md) | Hard | Anchor, SPL Token CPI, escrow, FIFO queue, NAV pricing, rounding, `close`, PDA signer, liquidity, LiteSVM | Original |
| 1141 | [Send SOL and Check the Result with @solana/kit](exercises/p1141_kit_transfer_and_confirm.md) | Easy | `@solana/kit` transaction messages, signers, System program transfer, fees, rent-exempt minimum, LiteSVM | Original |
| 1142 | [Derive PDAs, Bumps and Associated Token Accounts in TypeScript](exercises/p1142_kit_pda_and_ata_addresses.md) | Medium | program derived addresses, seeds, canonical bump, associated token accounts, `@solana/kit` address codecs, Web Crypto SHA-256, LiteSVM | Original |
| 1143 | [Encode an Anchor Instruction by Hand With Kit Codecs](exercises/p1143_kit_encode_anchor_instruction.md) | Medium | Anchor instruction discriminator, SHA-256, Borsh little-endian arguments, `@solana/kit` struct codecs, account metas and roles, instruction dispatch, LiteSVM | Original |
| 1144 | [Decode Program Accounts With Kit Struct Codecs and Filter Them](exercises/p1144_kit_decode_program_accounts.md) | Medium | account layout, Anchor account discriminator, `@solana/kit` struct codecs, owner and size checks, `getProgramAccounts` filters (`dataSize`, `memcmp`), base58, LiteSVM | Original |
| 1145 | [Size a Transaction by Simulation: Compute-Unit Limit and Priority Fee](exercises/p1145_kit_compute_budget_and_priority_fee.md) | Medium | ComputeBudget program, `SetComputeUnitLimit`, `SetComputeUnitPrice`, `simulateTransaction`, compute units consumed, priority fee rounding, base fee per signature, LiteSVM | Original |
| 1146 | [Turn Transaction Logs Into Typed Events and Errors](exercises/p1146_kit_parse_program_events.md) | Hard | Anchor events (`Program data:`), event discriminators, base64, Kit struct decoders, program invocation stack in logs, custom program errors, log truncation, LiteSVM | Original |
| 1147 | [Slot Stream Gaps and Rollback](exercises/p1147_slot_stream_gaps_and_rollback.md) | Hard | state machine over a stream, commitment levels, fork rollback, gap detection with the parent slot, `Vec::split_off`, `BTreeMap::retain` | Original |
| 1148 | [Transaction Landing with Retries](exercises/p1148_transaction_landing_retry.md) | Hard | async retry loop, blockhash expiry, read order (height before status), exponential backoff, error classification, result cache keyed by signature, Tokio paused clock | Original |
| 1149 | [An Idempotent Token Transfer Indexer](exercises/p1149_idempotent_transfer_indexer.md) | Hard | SPL Token instruction decoding, idempotent upsert with the `BTreeMap` entry API, dead-letter queue, gap backfill with `parent_slot`, bounded retries, failed transactions, inner instructions | Original |
| 1150 | [A Custody Withdrawal State Machine](exercises/p1150_custody_withdrawal_state_machine.md) | Hard | state machine, idempotency keys, fund reservation, write-ahead signature, ambiguous send, blockhash expiry, reconciliation, traits for signer and chain | Original |

<!-- PROBLEM_TABLE:END -->
