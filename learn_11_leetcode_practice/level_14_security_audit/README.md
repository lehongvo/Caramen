# Level 14: Security & Audit (problems 1301-1350)

> Focus: exploit-then-fix work on EVM and Solana code, replays of real hacks, fuzz and invariant campaigns
> that find bugs, and the report side of auditing: severity, triage, fix review and time-boxed audits.

Security roles ask you to "Review smart contract changes and upgrades before they ship, across Solidity (EVM), Rust (Solana), and Soroban (Stellar)."
([Rain](https://jobs.ashbyhq.com/rain/aa39ee38-a16f-4538-9137-fa517c66fd6b)) and want "Smart contract or onchain security experience, particularly on Solana or another SVM chain"
([Jito Labs](https://jobs.ashbyhq.com/jito-labs/4422a816-97a3-444c-96ef-b37a6c5e59df)). This level trains both
chains: you write the attack, prove it profits, then fix the code until the same attack fails and honest users
still work. Real incidents (Euler, Curve/Vyper, Nomad, Beanstalk, Wormhole, Cashio, Mango) are rebuilt in
reduced form, and each problem's **Real-world context** section names the job requirement or post-mortem it
comes from.

## Prerequisites

- Level 08 and level 13 for the Solidity problems, level 09 and level 12 for the Solana problems. Do the
  branch you know first; the two halves of this level are independent.
- The [Solidity security considerations](https://docs.soliditylang.org/en/latest/security-considerations.html)
  and the [Foundry invariant testing guide](https://www.getfoundry.sh/guides/invariant-testing).
- For Solana: [Sealevel Attacks](https://github.com/coral-xyz/sealevel-attacks),
  [Neodyme's common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls) and the
  [Helius program security guide](https://www.helius.dev/blog/a-hitchhikers-guide-to-solana-program-security).

## What you will practice

- EVM attack classes: cross-function and read-only reentrancy, unprotected initializers, signature replay,
  rounding, oracle manipulation, `delegatecall` clobbers, sandwiches, denial of service and storage collisions
  ([security considerations](https://docs.soliditylang.org/en/latest/security-considerations.html),
  [OpenZeppelin utilities](https://docs.openzeppelin.com/contracts/5.x/api/utils)).
- Solana attack classes: arbitrary CPI, shared PDAs, missing `has_one`, account revival, type cosplay, sysvar
  spoofing, Token-2022 pitfalls, stale oracles, `realloc` refunds and PDA signer misuse
  ([Sealevel Attacks](https://github.com/coral-xyz/sealevel-attacks),
  [solana-lints](https://github.com/crytic/solana-lints)).
- Replays of real hacks on both chains, reduced to the bug that mattered ([rekt.news](https://rekt.news/leaderboard/)).
- Fuzzing that finds bugs: invariant campaigns, differential fuzzing, stateful fuzzing, access-control matrices,
  property tests for programs and compute-exhaustion probes
  ([invariant testing](https://www.getfoundry.sh/guides/invariant-testing),
  [`LiteSVM`](https://docs.rs/litesvm/0.18.4/litesvm/)).
- Signing safely: Safe transaction hashes, decoding `execTransaction` calls, timelock queues and upgrade
  simulation before signing ([Safe](https://docs.safe.global/home/what-is-safe)).
- The report side: severity matrices, audit reports, triage of AI tool findings and fix reviews
  ([Code4rena severity](https://docs.code4rena.com/awarding/judging-criteria/severity-categorization),
  [Immunefi severity](https://immunefi.com/immunefi-vulnerability-severity-classification-system-v2-3/)).

## Roadmap

| Problems | Theme |
| -------- | ----- |
| 1301-1312 | EVM exploit and fix: reentrancy, initializers, signature replay, rounding, oracles, `delegatecall`, sandwiches, denial of service, storage collisions |
| 1313-1324 | Solana exploit and fix: arbitrary CPI, shared PDAs, `has_one`, revival, type cosplay, sysvar spoofing, Token-2022 pitfalls, stale oracles, `realloc`, PDA signers |
| 1325-1332 | Real hacks replayed: Euler, Curve/Vyper, Nomad, Wormhole, Cashio, Mango, Beanstalk, and verifying a Safe transaction hash |
| 1333-1340 | Finding bugs with tests: invariant campaigns, differential and stateful fuzzing, access matrices, program property fuzzing, compute probes, upgrade simulation, PoC from a finding |
| 1341-1346 | The audit report: severity, reports, AI tool triage, fix review, multisig calls, timelock queues |
| 1347-1350 | Capstones: lending, Anchor vault and bridge mini audits, and a time-boxed stake-pool audit |

## How to work on a problem

```bash
cd learn_11_leetcode_practice/level_14_security_audit

# Rust report problems 1331, 1341-1346, 1350
cargo test practice::p1341      # run the tests for the problem you are solving
cargo test solutions::p1341     # run the tests against the reference solution

# Solidity problems (Foundry, inside solidity/)
cd solidity
forge test --match-path src/practice/p1301_cross_function_reentrancy.sol -vv
forge test --match-path 'src/solutions/*'      # run the reference solutions

# Anchor and Pinocchio problems 1313-1324, 1328-1330, 1335, 1338, 1348 (inside anchor/)
cd ../anchor
cargo build-sbf --manifest-path practice/p1313_arbitrary_cpi_fake_token_program/Cargo.toml   # compile yours
cargo test -p p1313_arbitrary_cpi_fake_token_program_practice                                 # run it in LiteSVM
```

1. Read the statement in `exercises/` (click a problem in the table below). It says which kind of problem it is:
   an **exploit** (write the attack; the tests check that the attacker profits), a **fix** (the starter is
   vulnerable code with a `Review task` line; the tests check that the attack fails and the honest flow still
   works) or a **report** problem in Rust.
2. Write your code in the file with the same name: `src/practice/`, `solidity/src/practice/` or
   `anchor/practice/pNNNN_name/src/lib.rs`. Replace each `todo!(...)` or `revert("Write your solution here");`,
   or fix the planted bugs in a fix problem. **Do not edit the tests.**
3. Run the matching command above until every test passes. For a program, **rebuild with `cargo build-sbf`
   after every change**: the tests load `anchor/target/deploy/<package>.so`.
4. Open the **Answer** section at the bottom of the Markdown file to compare.

Run the Anchor commands inside `anchor/`, which is its own Cargo workspace, and do not set `CARGO_TARGET_DIR`.
Build outputs are ignored by git and safe to delete: `target/` (several GB for `anchor/`), and `out/` and
`cache/` in `solidity/`.

## Problems

<!-- PROBLEM_TABLE:START -->

| # | Problem | Difficulty | Topics | Source |
| --- | ------- | ---------- | ------ | ------ |
| 1301 | [Cross-Function Reentrancy (Exploit, then Fix)](exercises/p1301_cross_function_reentrancy.md) | Medium | reentrancy across functions, shared storage, per-function `nonReentrant`, checks-effects-interactions, low-level `call`, `try`/`catch`, Foundry exploit tests | Original |
| 1302 | [Read-Only Reentrancy, Borrowing Against a Price Read Mid-Withdrawal](exercises/p1302_read_only_reentrancy_price.md) | Medium | read-only reentrancy, inconsistent state in `view` functions, LP token pricing, lending collateral, ETH callbacks, Foundry exploit tests | Original |
| 1303 | [Unprotected Initializer, Proxy and Implementation Takeover](exercises/p1303_unprotected_initializer_takeover.md) | Medium | initializers, ERC-1967 proxies, implementation lock, front-running a deployment, `abi.encodeCall`, Foundry `expectRevert` and `prank` | Original |
| 1304 | [Signature Replay Across Calls and Chains (Exploit, then Fix)](exercises/p1304_crosschain_signature_replay.md) | Medium | signature replay, EIP-712 domain (chain id and verifying contract), nonces, `ecrecover` via OpenZeppelin `ECDSA`, `try`/`catch`, Foundry `vm.sign` and `vm.chainId` | Original |
| 1305 | [Rounding in the User's Favour, Free Withdrawals Drain a Vault (Exploit, then Fix)](exercises/p1305_rounding_direction_drain.md) | Hard | share-vault maths, rounding direction (`floor` vs `ceil`), withdraw burning zero shares, `Math.mulDiv`, repeated small calls, Foundry exploit and fuzz tests | Original |
| 1306 | [Spot-Price Oracle Manipulation with a Flash Loan](exercises/p1306_spot_price_oracle_manipulation.md) | Hard | AMM spot price as an oracle, flash loans, collateral valuation, undercollateralised borrowing, `approve` flows, Foundry exploit and fuzz tests | Original |
| 1307 | [Delegatecall Storage Clobber: Exploit and Fix](exercises/p1307_delegatecall_storage_clobber.md) | Medium | `delegatecall`, storage slots and state-variable order, ownership takeover, exploit and fix tests, Foundry `expectEmit` | Original |
| 1308 | [Sandwich a Swap With No Slippage Limit, Then Fix the Pool](exercises/p1308_missing_slippage_sandwich.md) | Medium | sandwich attack, MEV, slippage limit (`minAmountOut`), swap deadline, constant-product AMM, custom errors, exploit and fix tests in Foundry | Original |
| 1309 | [Unbounded Loop Denial of Service in a Reward Distribution](exercises/p1309_unbounded_loop_denial_of_service.md) | Medium | denial of service, unbounded loops, block and transaction gas limit, pull over push, reward-per-share accumulator, Foundry gas assertions | Original |
| 1310 | [Push-Payment Denial of Service in an Auction](exercises/p1310_push_payment_revert_dos.md) | Medium | denial of service with a failed call, push vs pull payments, withdraw pattern, contracts that reject ETH, checks-effects-interactions, exploit and fix tests in Foundry | Original |
| 1311 | [Unchecked Call Return Values in an Escrow](exercises/p1311_unchecked_call_return_value.md) | Medium | unchecked low-level `call`, ERC-20 tokens that return `false` or nothing, `SafeERC20`, custom errors, checks-effects-interactions, Foundry mock tokens | Original |
| 1312 | [Upgrade Storage Collision Exploit](exercises/p1312_upgrade_storage_collision_exploit.md) | Hard | UUPS upgrades, storage layout between versions, reused storage slots, leftover storage values, privilege escalation after an upgrade, `vm.load`, exploit tests in Foundry | Original |
| 1313 | [Arbitrary CPI and the Fake Token Program](exercises/p1313_arbitrary_cpi_fake_token_program.md) | Medium | Anchor, arbitrary CPI, `invoke`, `Program<'info, T>`, program id validation, exploit then fix, LiteSVM | Original |
| 1314 | [One PDA Authority for Every User](exercises/p1314_shared_pda_across_users.md) | Medium | Anchor, PDA seeds, shared PDA authority, `invoke_signed`, token account authority, exploit then fix, LiteSVM | Original |
| 1315 | [Missing `has_one`, Drain Every Vault](exercises/p1315_missing_has_one_drain.md) | Medium | Anchor, missing authority check, `has_one`, PDA `seeds` constraint, signer versus authority, exploit, lamport transfers, LiteSVM | Original |
| 1316 | [Closed Account Revival](exercises/p1316_closed_account_revival.md) | Hard | Anchor, closing accounts, revival attack, `AccountsClose`, same-transaction instruction sequences, rent-exempt minimum, exploit then fix, LiteSVM | Original |
| 1317 | [Type Cosplay in a Pinocchio Program](exercises/p1317_pinocchio_type_cosplay.md) | Hard | Pinocchio, native program, account type discriminator, type cosplay, raw account data, exploit then fix, LiteSVM | Original |
| 1318 | [A Fake Instructions Sysvar](exercises/p1318_instructions_sysvar_spoof.md) | Hard | Anchor, instructions sysvar, instruction introspection, flash loans, sysvar address check, exploit then fix, LiteSVM | Original |
| 1319 | [Transfer Fee Ignored in Deposit Accounting](exercises/p1319_transfer_fee_ignored_accounting.md) | Medium | Anchor, Token-2022 transfer fee extension, `InterfaceAccount`, `reload`, vault solvency, LiteSVM | Original |
| 1320 | [Token Program Mismatch Bypasses the Transfer Hook](exercises/p1320_token_program_mismatch_bypass.md) | Hard | Anchor, Token-2022 transfer hook, `Interface<TokenInterface>`, `mint::token_program`, account confusion, exploit and fix, LiteSVM | Original |
| 1321 | [Dangerous Mint Extensions on Collateral](exercises/p1321_dangerous_mint_extensions_check.md) | Medium | Anchor, Token-2022 extensions, permanent delegate, freeze authority, transfer hook, `StateWithExtensions`, LiteSVM | Original |
| 1322 | [Borrowing Against a Stale Oracle](exercises/p1322_stale_oracle_borrow.md) | Medium | Anchor, oracle staleness, `Clock` sysvar, exploit and fix, bad debt, LiteSVM | Original |
| 1323 | [Realloc Refund to a Caller-Chosen Account](exercises/p1323_realloc_lamport_drain.md) | Medium | Anchor, `realloc` constraint, rent refund on shrink, `has_one`, sponsored accounts, lamport accounting, LiteSVM | Original |
| 1324 | [PDA Signer Lent to a Caller-Chosen Account](exercises/p1324_pda_signer_privilege_escalation.md) | Hard | Anchor, PDA signer, `invoke_signed` CPI, confused deputy, account binding (`address`), SPL Token vaults, exploit and fix, LiteSVM | Original |
| 1325 | [Euler Finance Replay: Donate Yourself Underwater, Then Liquidate](exercises/p1325_euler_donation_liquidation_replay.md) | Hard | incident replay, lending health checks, self-leverage, liquidation discount, flash loans, missing invariant check, exploit and fix tests in Foundry | Original |
| 1326 | [Curve and Vyper Replay: The Lock That Did Not Lock Across Functions](exercises/p1326_vyper_lock_reentrancy_replay.md) | Hard | incident replay, cross-function reentrancy, reentrancy locks, stale share price, callback during ETH payout, exploit and fix tests in Foundry | Original |
| 1327 | [Nomad Bridge Replay: The Zero Root That Proved Every Message](exercises/p1327_nomad_zero_root_replay.md) | Medium | incident replay, bridge message verification, Merkle proofs, `mapping` default values, initialisation bugs, exploit and fix tests in Foundry | Original |
| 1328 | [Wormhole Replay, the Fake Instructions Sysvar](exercises/p1328_wormhole_sysvar_spoof_replay.md) | Hard | Anchor, incident replay, instruction introspection, instructions sysvar layout, account validation, bridge, LiteSVM | Original |
| 1329 | [Cashio Replay, a Collateral Chain With No Trusted Root](exercises/p1329_cashio_fake_collateral_replay.md) | Hard | Anchor, incident replay, account validation, chain of trust, PDA seeds, stablecoin minting, `has_one`, LiteSVM | Original |
| 1330 | [Mango Replay, Pump a Thin Market and Borrow Against the Gain](exercises/p1330_mango_oracle_pump_replay.md) | Hard | Anchor, incident replay, oracle manipulation, thin liquidity, perpetuals, unrealized PnL as collateral, constant product, LiteSVM | Original |
| 1331 | [Verify a Safe Transaction Hash Before Signing](exercises/p1331_safe_tx_hash_verification.md) | Hard | EIP-712 typed data, ABI word encoding, Keccak-256 (`crate::hash`), byte-slice parsing, enums with data | Original |
| 1332 | [Beanstalk Replay: A Flash Loan Buys the Governance Vote](exercises/p1332_beanstalk_flash_governance_replay.md) | Hard | incident replay, governance attacks, flash loans, voting power snapshots, voting delay, `Checkpoints`, exploit and fix tests in Foundry | Original |
| 1333 | [Invariant Campaign That Finds a Planted Staking Bug](exercises/p1333_invariant_campaign_finds_bug.md) | Medium | invariant testing, handler contracts, ghost variables, `bound`, `targetSelector`, reward-per-share staking accounting, solvency invariants | Original |
| 1334 | [Differential Fuzz Test for an Optimised AMM Math Library](exercises/p1334_differential_fuzz_finds_divergence.md) | Medium | differential fuzzing, `staticcall` and raw return data, revert data comparison, boundary-relation inputs, unchecked arithmetic, unsafe downcasts, constant-product swap math | Original |
| 1335 | [Property Fuzzing an Anchor Share Vault](exercises/p1335_property_fuzz_anchor_vault.md) | Hard | Anchor, property-based testing, fuzzing, seeded PRNG, invariants, share accounting, rounding direction, test-case shrinking, LiteSVM | Original |
| 1336 | [Stateful Fuzzing of an AMM Pair: Constant Product Must Not Shrink](exercises/p1336_stateful_fuzz_amm_k_invariant.md) | Hard | stateful fuzzing, invariant testing, transition properties (before and after), constant-product AMM, value per LP share, rounding direction, mutation testing | Original |
| 1337 | [Access Control Matrix Test That Finds the Open Function](exercises/p1337_access_control_matrix_tests.md) | Medium | access control review, role-based permissions, matrix testing, `vm.prank`, state snapshots (`vm.snapshotState`), low-level `call` and revert data, OpenZeppelin `AccessControl` | Original |
| 1338 | [Compute Exhaustion Probe](exercises/p1338_compute_exhaustion_probe.md) | Hard | Anchor, compute units, denial of service, unbounded loops, binary search, paging, LiteSVM | Original |
| 1339 | [Simulate a Proxy Upgrade on Recorded State Before Signing It](exercises/p1339_upgrade_simulation_before_signing.md) | Hard | UUPS proxy upgrades, ERC-1967 implementation slot, storage layout shifts, reinitializers, protocol invariants before and after, state snapshots, pre-signing review | Original |
| 1340 | [Proof of Concept From a Written Finding, Then the Fix](exercises/p1340_poc_from_finding_report.md) | Hard | audit finding to proof of concept, exploit and fix in one file, withdrawal queues, share accounting, `vm.warp`, `vm.prank`, exact revert data | Original |
| 1341 | [Classify Findings with a Severity Matrix](exercises/p1341_severity_matrix_classifier.md) | Medium | fieldless enums, `Ord` derive, lookup tables, `match`, sorting with tie-breakers | Original |
| 1342 | [Build and Validate an Audit Report](exercises/p1342_finding_report_builder.md) | Medium | validation with `Result`, slice patterns, `rsplit_once`, `chars().count()`, sorting, `String` building | Original |
| 1343 | [Triage the Findings of an AI Audit Tool](exercises/p1343_ai_findings_triage.md) | Medium | `BTreeMap` grouping, `Option` early returns, `std::cmp::Reverse`, `sort_by_key`, matching on strings | Original |
| 1344 | [Review a Fix and Catch Regressions](exercises/p1344_fix_review_regression_check.md) | Medium | `Option` combinators, slices of structs, derived `Ord`, set-style comparisons with `contains`, sorting | Original |
| 1345 | [Decode a Multisig execTransaction Call](exercises/p1345_multisig_calldata_decoder.md) | Hard | ABI decoding of dynamic `bytes`, offsets and bounds checks, `checked_add`, `split_first_chunk`, `as_chunks`, enums with `Ord` | Original |
| 1346 | [Audit a Timelock Queue](exercises/p1346_timelock_queue_audit.md) | Medium | Keccak-256 function selectors, `saturating_*` arithmetic, enums with data, filtering and sorting, `split_first_chunk` | Original |
| 1347 | [Lending Protocol Mini Audit (Four Planted Bugs)](exercises/p1347_lending_protocol_mini_audit.md) | Hard | smart contract audit, lending protocol, cross-function reentrancy, unchecked ERC-20 return values, unprotected initializer, stale oracle price, exploit tests, Foundry `warp`, `prank` and `deal` | Original |
| 1348 | [Anchor Vault Mini Audit](exercises/p1348_anchor_vault_mini_audit.md) | Hard | Anchor security review, missing `has_one`, Token-2022 transfer fee accounting, PDA signer confusion, dangerous mint extensions, LiteSVM attack tests | Original |
| 1349 | [Bridge Mini Audit (Four Planted Bugs in Two Contracts)](exercises/p1349_bridge_mini_audit.md) | Hard | smart contract audit, lock-and-mint bridge, guardian signatures, token addresses without code, access control, duplicate signers, domain separation, incident replay (Qubit 2022), Foundry `recordLogs`, `sign` and `chainId` | Original |
| 1350 | [Capstone, a Time-Boxed Audit of a Stake Pool](exercises/p1350_timed_audit_with_report.md) | Hard | auditing a Rust model of a program, proof-of-concept scripts as `fn` pointers, structured findings, the severity matrix of problem 1341 | Original |

<!-- PROBLEM_TABLE:END -->
