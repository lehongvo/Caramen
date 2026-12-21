# Level 9: Solana Program Development (problems 0801-0850)

> Focus: the account model with checked lamport math, Borsh and transaction wire formats, PDAs and CPI,
> the Anchor security checks (`Signer`, `has_one`, owner, discriminator), SPL Token, DeFi programs, LiteSVM tests.

Solana program jobs test what happens inside the program. A security tooling role asks for Anchor
with "PDAs, CPI, account constraints" ([Asymmetric Research](https://jobs.solana.com/companies/asymmetric-research-2/jobs/55491829-rust-security-tooling-automation-engineer)),
and the Solana Foundation's program engineer role lists "state compression, account metering, and program optimization"
([Solana Foundation](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).
This level has two parts. 17 problems are plain Rust on a std-only model of Solana's data structures:
accounts and lamports, Borsh, compact-u16, transaction messages, PDA derivation with a real ed25519 curve check,
associated token addresses, zero-copy token accounts and compute budgets. The other 33 are real Anchor 1.2
programs that you compile and run in LiteSVM, an in-process Solana VM. Each problem's **Real-world context**
section names the job requirement it trains.

## Prerequisites

- Levels 1-4, or [Book chapters 4-10](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html):
  slices and borrowing for the byte cursor in 0803, [enums](https://doc.rust-lang.org/book/ch06-00-enums.html)
  before 0801, [error handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html) before 0802 and
  [generics and traits](https://doc.rust-lang.org/book/ch10-00-generics.html) before 0803.
- Level 7 (bytes, endianness, varints, SHA-256) helps for 0803-0810 and 0823. `src/hash.rs` gives you a
  SHA-256, so this level also works on its own.
- For the Anchor problems (0811 and later): the Solana CLI / Agave tools, which provide `cargo build-sbf`
  ([install guide](https://docs.anza.xyz/cli/install); check it with `cargo build-sbf --version`). The programs
  were tested with Agave 4.1.2 (`solana-cargo-build-sbf 4.1.0`, platform-tools v1.54, Rust 1.89), Anchor 1.2.2
  and LiteSVM 0.18.4; use Agave 4.1 or newer. The first `cargo build-sbf` downloads the platform tools, so it needs a network connection. The workflow
  below uses `cargo` only, so the `anchor` CLI is not needed.
- Read the [Anchor docs](https://www.anchor-lang.com/docs) basics before 0811: the
  [program structure](https://www.anchor-lang.com/docs/basics/program-structure) page, then
  [PDAs](https://www.anchor-lang.com/docs/basics/pda) before 0823 and [CPI](https://www.anchor-lang.com/docs/basics/cpi)
  before 0827. The API docs are at [docs.rs/anchor-lang](https://docs.rs/anchor-lang/1.2.2/anchor_lang/) and
  [docs.rs/litesvm](https://docs.rs/litesvm/0.18.4/litesvm/). If you know Anchor 0.x: `CpiContext::new` now takes the
  program id (`program.key()`), `Context` has one lifetime, and duplicate mutable `Account<T>` fields are rejected
  for you (see 0818).

## What you will practice

- Accounts, lamports and checked arithmetic that never lets a balance wrap or fall below the rent-exempt minimum:
  [`u64::checked_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_add),
  [`u64::saturating_sub`](https://doc.rust-lang.org/std/primitive.u64.html#method.saturating_sub),
  [`Pubkey`](https://docs.rs/solana-pubkey/latest/solana_pubkey/struct.Pubkey.html).
- Borsh encoding and hostile input, reading bytes without panicking:
  [borsh.io](https://borsh.io/),
  [`slice::split_first_chunk`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first_chunk),
  [`u64::from_le_bytes`](https://doc.rust-lang.org/std/primitive.u64.html#method.from_le_bytes).
- Transaction wire formats: compact-u16 lengths, message headers, account keys, instructions, v0 messages with
  address lookup tables and the 1232-byte packet limit
  (the [versioned transactions](https://docs.anza.xyz/proposals/versioned-transactions) design shows the layout).
- Anchor account validation, the checks that audits look for: signer, owner, writable, `has_one`, type cosplay,
  re-initialization, closing, duplicate mutable accounts, `remaining_accounts`:
  [account constraints](https://www.anchor-lang.com/docs/references/account-constraints),
  [account types](https://www.anchor-lang.com/docs/references/account-types),
  [Sealevel Attacks](https://github.com/coral-xyz/sealevel-attacks). Background:
  [Neodyme's common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls),
  [Helius's program security guide](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security).
- PDAs, bumps, seed design and CPI with `invoke_signed`:
  [Anchor PDAs](https://www.anchor-lang.com/docs/basics/pda),
  [`Pubkey::find_program_address`](https://docs.rs/solana-pubkey/latest/solana_pubkey/struct.Pubkey.html),
  [`CpiContext`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/context/struct.CpiContext.html).
- SPL Token, associated token accounts and Token-2022 extensions: the TLV account layout, transfer fees and
  default-frozen accounts for a KYC-gated (permissioned) mint:
  [`anchor_spl::token`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token/index.html),
  [`anchor_spl::token_2022`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token_2022/index.html),
  [`transfer_fee`](https://docs.rs/spl-token-2022/latest/spl_token_2022/extension/transfer_fee/index.html).
- DeFi building blocks (escrow, vesting, AMM, lending, order book) with `u128` intermediates, explicit rounding
  direction and time from the `Clock` sysvar:
  [`u128`](https://doc.rust-lang.org/std/primitive.u128.html),
  [`Clock`](https://docs.rs/solana-clock/latest/solana_clock/struct.Clock.html),
  [sysvars](https://docs.anza.xyz/runtime/sysvars).
- Testing a program the way auditors do, with real transactions in an in-process VM, and compute budgets:
  [LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html),
  [Anchor testing with LiteSVM](https://www.anchor-lang.com/docs/testing/litesvm),
  [`solana-compute-budget-interface`](https://docs.rs/solana-compute-budget-interface/latest/solana_compute_budget_interface/).

## Roadmap

| Problems | Theme |
| -------- | ----- |
| 0801-0804 | Plain Rust: the account model, checked lamport transfers, Borsh encoding, Token-2022 extensions read from raw account bytes |
| 0805-0810 | Plain Rust: instruction dispatch, Anchor discriminators, compact-u16, parsing transaction messages, resolving accounts, v0 messages with address lookup tables |
| 0811-0822 | Anchor: the security checks (owner, signer, writable, `has_one`, type cosplay, re-initialization, closing, duplicate accounts, `remaining_accounts`, sysvars, checked math) and a full counter program |
| 0823-0830 | PDAs and CPI: bump search, canonical bumps and seed collisions (plain Rust 0823-0825), then Anchor vaults, arbitrary CPI, `invoke_signed`, stale data after CPI, re-entrancy |
| 0831-0837 | SPL Token: mint, delegates, burn and freeze, Token-2022 transfer fees (Anchor 0831-0833, 0835); associated token addresses, zero-copy account views and transfers decoded from a transaction (plain Rust 0834, 0836, 0837) |
| 0838-0847 | Anchor DeFi programs: escrow, staking rewards, vesting, constant-product swap, a KYC-gated Token-2022 mint, slippage guards, lending and liquidation, two-step authority, session keys, subscriptions |
| 0848-0850 | Compute budget estimation (plain Rust), then the capstones: audit a program with six planted vulnerabilities and build an on-chain order book |

## How to work on a problem

Plain Rust problems (0801-0810, 0823-0825, 0834, 0836, 0837, 0848) work like level 2:

```bash
cd learn_11_leetcode_practice/level_09_solana_programs

cargo test practice::p0801      # run the tests for the problem you are solving
cargo test solutions::p0801     # run the tests against the reference solution
```

Every other problem is an Anchor program in the `anchor/` Cargo workspace (0811-0822, 0826-0833, 0835,
0838-0847, 0849, 0850). Each one is a crate: your starter in `anchor/practice/pNNNN_name/` (package
`pNNNN_name_practice`) and the reference in `anchor/solutions/pNNNN_name/`. Build, then test, inside `anchor/`:

```bash
cd learn_11_leetcode_practice/level_09_solana_programs/anchor

cargo build-sbf --manifest-path practice/p0811_owner_check/Cargo.toml   # compile your program
cargo test -p p0811_owner_check_practice                                 # run it in LiteSVM

cargo build-sbf --manifest-path solutions/p0811_owner_check/Cargo.toml   # compile the reference
cargo test -p p0811_owner_check                                          # run it in LiteSVM
```

1. Read the statement in `exercises/` (click a problem in the table below).
2. Write your code: for a plain Rust problem in the file with the same name in `src/practice/`, for an Anchor
   problem in `anchor/practice/pNNNN_name/src/lib.rs`. Replace each `todo!(...)`. **Do not edit the tests.**
3. Plain Rust: run `cargo test practice::pNNNN` until every test passes. Anchor: run `cargo build-sbf` and then
   `cargo test -p pNNNN_name_practice`, and **rebuild with `cargo build-sbf` after every change**. The tests load
   `target/deploy/<package>.so` and stop with a message that names the build command if the file is missing or
   older than `src/lib.rs`.
4. The first Anchor build compiles Anchor and LiteSVM and takes several minutes; later builds are faster.
   `Cargo.lock` pins versions that build with the platform tools above; if you run `cargo update`, rebuild and rerun
   the tests to make sure nothing moved. Run the `cargo` commands inside `anchor/`, which is its own Cargo workspace: `cargo test` in the
   level directory does not run the Anchor tests, and `cargo test` in `anchor/` without `-p` would try
   every crate (66 programs). The tests look for the program in `anchor/target/deploy/`, so do not set `CARGO_TARGET_DIR`.
5. Problem 0849 is different: its starter is a working program with six planted vulnerabilities, not `todo!()`
   stubs. Read it, find the bugs and fix them in place until the attack tests pass. Problem 0850 is an on-chain
   order book that you build from stubs.
6. Open the **Answer** section at the bottom of the Markdown file to compare. For an Anchor problem it links to the
   reference program in `anchor/solutions/`.

## Problems

<!-- PROBLEM_TABLE:START -->

| # | Problem | Difficulty | Topics | Source |
| --- | ------- | ---------- | ------ | ------ |
| 0801 | [Account Fields and Rent](exercises/p0801_account_fields_and_rent.md) | Easy | Solana account model, lamports, rent-exempt minimum, `enum`, `saturating_sub`, `match` | Original |
| 0802 | [Checked Lamport Transfer](exercises/p0802_checked_lamport_transfer.md) | Medium | `checked_sub`, `checked_add`, `Result`, atomic updates, rent-state transitions, Solana lamports | Original |
| 0803 | [Borsh Primitives](exercises/p0803_borsh_primitives.md) | Medium | Borsh, little-endian integers, traits, const generics, slice cursor (`&mut &[u8]`), UTF-8, hostile input | Original |
| 0804 | [Token-2022 Extension TLV](exercises/p0804_token2022_extension_tlv.md) | Medium | zero-copy parsing, TLV encoding, memory layout, lifetimes, iterators, untrusted lengths, Token-2022 extensions | Original |
| 0805 | [Instruction Dispatch](exercises/p0805_instruction_dispatch.md) | Medium | instruction data, tag byte, `split_first`, `match`, `map_err`, error priority, atomic state updates | Original |
| 0806 | [Anchor Discriminators](exercises/p0806_anchor_discriminator.md) | Easy | SHA-256 prefixes, `[u8; 8]`, `split_first_chunk`, instruction routing, type cosplay | Original |
| 0807 | [Compact-u16 Length Prefixes](exercises/p0807_compact_u16_shortvec.md) | Medium | variable-length integers, bit manipulation, length-prefixed framing, `chunks`, error priority | Original |
| 0808 | [Parse a Legacy Transaction Message](exercises/p0808_transaction_message_parse.md) | Medium | binary parsing, cursor pattern, `split_first_chunk`, `as_chunks`, `From` for errors, wire formats | Original |
| 0809 | [Resolve Instruction Accounts](exercises/p0809_resolve_instruction_accounts.md) | Medium | account model, signer and writable privileges, index validation, `Result` collection, `Iterator::any` | Original |
| 0810 | [v0 Messages and Address Lookup Tables](exercises/p0810_v0_message_lookup_tables.md) | Medium | binary parsing, versioned wire formats, address lookup tables, account ordering, packet-size limits, `HashMap`, `HashSet` | Original |
| 0811 | [Owner Check on a Price Feed](exercises/p0811_owner_check.md) | Medium | Anchor, account owner check, `UncheckedAccount`, `AccountDeserialize`, custom errors, LiteSVM | Original |
| 0812 | [Signer Check on a Treasury Withdrawal](exercises/p0812_signer_check.md) | Easy | Anchor, `Signer`, missing signer check, `has_one`, direct lamport transfer, rent-exempt minimum, LiteSVM | Original |
| 0813 | [Writable Check on a Credit Transfer](exercises/p0813_writable_check.md) | Easy | Anchor, `#[account(mut)]`, writable accounts, `ConstraintMut`, checked arithmetic, LiteSVM | Original |
| 0814 | [Data Matching with `has_one` on a Subscription Plan](exercises/p0814_has_one_data_matching.md) | Medium | Anchor, `has_one`, data matching, `ConstraintHasOne`, custom constraint errors, CPI to the System Program, LiteSVM | Original |
| 0815 | [Type Cosplay Defense for a Points Admin](exercises/p0815_type_cosplay_defense.md) | Medium | Anchor, type cosplay, account discriminator, `Discriminator`, `Owner`, `AccountDeserialize`, generics with trait bounds, LiteSVM | Original |
| 0816 | [Initialize Once, Stop the Re-initialization Attack](exercises/p0816_init_once_and_reinit_attack.md) | Medium | Anchor, account initialization, re-initialization attack, discriminator as initialized marker, `AccountSerialize`, raw account data, LiteSVM | Original |
| 0817 | [Safe Account Closing and the Revival Attack](exercises/p0817_safe_close_and_revival.md) | Hard | Anchor, closing accounts, revival attack, closed-account discriminator, direct lamport transfer, `AccountDeserialize`, multi-instruction transactions, LiteSVM | Original |
| 0818 | [Rejecting the Same Mutable Account Twice](exercises/p0818_duplicate_mutable_accounts.md) | Medium | Anchor, duplicate mutable accounts, account aliasing, zero-copy `AccountLoader`, slices and `contains`, checked arithmetic, LiteSVM | Original |
| 0819 | [Remaining Accounts Validation](exercises/p0819_remaining_accounts_validation.md) | Medium | Anchor, `ctx.remaining_accounts`, `Account::try_from`, `Account::exit`, duplicate accounts, custom errors, LiteSVM | Original |
| 0820 | [Sysvar Clock Checks](exercises/p0820_sysvar_clock_checks.md) | Medium | Anchor, sysvars, `Clock`, `UncheckedAccount`, address check, checked time arithmetic, closing accounts, LiteSVM | Original |
| 0821 | [Checked Math and Casts](exercises/p0821_checked_math_and_casts.md) | Medium | Anchor, checked arithmetic, `u128` intermediates, `u64::try_from`, rounding direction, signed deltas, custom errors, LiteSVM | Original |
| 0822 | [Counter Program, End to End](exercises/p0822_counter_program_end_to_end.md) | Hard | Anchor, account constraints (`init`, `mut`, `has_one`, `close`), signer check, owner and discriminator checks, rent, checked math, instruction dispatch, LiteSVM | Original |
| 0823 | [Find Program Address](exercises/p0823_find_program_address.md) | Medium | PDAs, seeds, bump search, SHA-256 preimage, `Result` vs `Option`, slices of slices | Original |
| 0824 | [Bump Canonicalization](exercises/p0824_bump_canonicalization.md) | Medium | PDAs, canonical bump, `create_program_address`, attack surface, error priority, `Result` | Original |
| 0825 | [Seed Design and Collisions](exercises/p0825_seed_design_and_collisions.md) | Medium | PDAs, seed collisions, prefix-free sets, slice comparison, ranges, `Option` | Original |
| 0826 | [Per-User PDA Vault](exercises/p0826_per_user_pda_vault.md) | Hard | Anchor, PDAs, `seeds` and `bump` constraints, canonical bump, rent-exempt minimum, lamports of a program-owned account, `Lamports`, LiteSVM | Original |
| 0827 | [CPI Program ID Check](exercises/p0827_cpi_program_id_check.md) | Medium | Anchor, cross-program invocation (CPI), arbitrary CPI, program id check, hand-built SPL Token `Transfer` instruction, `UncheckedAccount`, SPL Token accounts, LiteSVM | Original |
| 0828 | [Treasury Payouts Signed by a PDA](exercises/p0828_invoke_signed_pda_authority.md) | Medium | Anchor, `invoke_signed`, PDA signer seeds, SPL Token CPI, account constraints, checked math, LiteSVM | Original |
| 0829 | [A Reserve Pool That Reads Fresh Balances After a CPI](exercises/p0829_reload_after_cpi.md) | Medium | Anchor, stale account data, `Account::reload`, SPL Token CPI, post-condition checks, checked math, LiteSVM | Original |
| 0830 | [Claim Hooks With a Depth Cap and a Re-entrancy Lock](exercises/p0830_cpi_depth_and_reentrancy.md) | Hard | Anchor, CPI into the same program, `get_stack_height`, re-entrancy lock, `Account::exit` and `reload`, `remaining_accounts`, LiteSVM | Original |
| 0831 | [A Capped Token With a PDA Mint Authority](exercises/p0831_spl_mint_and_mint_to.md) | Medium | Anchor, SPL Token mint, mint authority PDA, `mint_to` CPI, supply cap, `set_authority`, LiteSVM | Original |
| 0832 | [Pull Payments With an SPL Token Delegate](exercises/p0832_spl_transfer_and_delegates.md) | Medium | Anchor, SPL Token `approve`, `revoke`, delegated `transfer_checked`, PDA as delegate, account constraints, LiteSVM | Original |
| 0833 | [Freeze, Thaw and Burn Under a PDA Freeze Authority](exercises/p0833_spl_burn_freeze_thaw.md) | Medium | Anchor, SPL Token freeze authority, `freeze_account`, `thaw_account`, `burn`, frozen account rules, LiteSVM | Original |
| 0834 | [Associated Token Address](exercises/p0834_associated_token_address.md) | Medium | SPL Token, Token-2022, associated token accounts, PDA derivation, `HashSet`, `Result` | Original |
| 0835 | [Token-2022 Transfer-Fee Math and Exact-Net Payments](exercises/p0835_token2022_transfer_fee.md) | Hard | Anchor, Token-2022, transfer-fee extension, round-up fee math, `u128` arithmetic, fee schedule by epoch, `transfer_checked_with_fee`, LiteSVM | Original |
| 0836 | [Zero-Copy Account View](exercises/p0836_zero_copy_account_view.md) | Hard | zero-copy parsing, memory layout, lifetimes, checked arithmetic, untrusted lengths, SPL token account layout | Original |
| 0837 | [Token Transfers from a Transaction](exercises/p0837_token_transfers_from_tx.md) | Hard | transaction decoding, inner instructions (CPI), address lookup tables, SPL Token and System instruction layouts, little-endian integers, error priority | Original |
| 0838 | [Escrow Program](exercises/p0838_escrow_program.md) | Medium | Anchor, escrow, PDA vault, SPL token CPI, `invoke_signed`, `has_one`, `close`, LiteSVM | Original |
| 0839 | [Staking Rewards Per Share](exercises/p0839_staking_rewards_per_share.md) | Medium | Anchor, reward accumulator, fixed-point `u128` math, rounding, checked arithmetic, lamports of a program-owned account, LiteSVM | Original |
| 0840 | [Vesting Claims](exercises/p0840_vesting_claims.md) | Medium | Anchor, token vesting, cliff + linear unlock, `Clock` sysvar, PDA vault, SPL token CPI, checked math, LiteSVM | Original |
| 0841 | [Constant-Product Swap](exercises/p0841_constant_product_swap.md) | Medium | Anchor, AMM, x*y=k, swap fee in basis points, rounding direction, `u128` math, PDA signer, SPL token CPI, LiteSVM | Original |
| 0842 | [KYC-Gated Token-2022 Mint](exercises/p0842_kyc_gated_token2022_mint.md) | Hard | Anchor, Token-2022, `DefaultAccountState` extension, freeze and thaw, PDA as freeze authority, `invoke_signed`, `seeds` and `has_one` constraints, LiteSVM | Original |
| 0843 | [Slippage and Frontrun Guard](exercises/p0843_slippage_frontrun_guard.md) | Hard | Anchor, sandwich attack, slippage limit (`min_out`), expected-price check, basis-point tolerance, `u128` math, LiteSVM | Original |
| 0844 | [Lending Health, Oracle Staleness and Liquidation](exercises/p0844_lending_health_and_liquidation.md) | Hard | Anchor, oracle freshness, health factor, liquidation, `has_one`, `u128` math, `Clock`, LiteSVM | Original |
| 0845 | [Two-Step Authority Transfer](exercises/p0845_upgrade_authority_two_step.md) | Medium | Anchor, `has_one`, `Signer`, `Option` state, `Clock`, PDA singleton, custom errors, LiteSVM | Original |
| 0846 | [Session Keys](exercises/p0846_session_keys.md) | Hard | Anchor, PDAs, delegated keys, `has_one`, `close`, lamports of a program-owned account, `Clock`, LiteSVM | Original |
| 0847 | [Recurring Subscriptions with a Token Delegate](exercises/p0847_recurring_subscriptions.md) | Hard | Anchor, SPL Token `approve`/`revoke`/`transfer`, PDA signer seeds, `invoke_signed` through `CpiContext`, schedules with `Clock`, `has_one`, `close`, LiteSVM | Original |
| 0848 | [Compute Budget Estimation](exercises/p0848_compute_budget_estimation.md) | Medium | compute units, priority fees, `ComputeBudget` instructions, ceiling division with `u128`, saturating arithmetic, error priority, `enum` | Original |
| 0849 | [Audit, Find the Bugs](exercises/p0849_audit_find_the_bugs.md) | Hard | Anchor security review, missing signer, `has_one`, owner check, type cosplay, re-initialization, duplicate mutable accounts, LiteSVM attack tests | Original |
| 0850 | [An On-Chain Order Book (CLOB)](exercises/p0850_onchain_clob_program.md) | Hard | Anchor, central limit order book, price-time priority, partial fills, bounded account size, `Vec` insertion with `partition_point`, LiteSVM | Original |

<!-- PROBLEM_TABLE:END -->
