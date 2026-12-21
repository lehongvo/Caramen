# Level 8: EVM & Solidity (problems 0701-0750)

> Focus: Part A (Rust) rebuilds the EVM's mechanics: Keccak-256, ABI and RLP encoding, 256-bit
> integers, typed transactions and EIP-7702, block access lists, storage layout, addresses and signatures,
> gas and call contexts. Part B (Solidity, tested with Foundry) writes real contracts: tokens, permissioned
> (ERC-3643) tokens, cross-chain intents, EIP-7702 delegation, proxies, DeFi math, fuzz tests, audits.

EVM work has two halves: knowing how the machine encodes, stores and prices things, and writing
contracts that survive an attacker. A core-protocol listing at Ritual centres on "EVM internals, Geth/Reth, precompiles, consensus" ([Ritual](https://weworkremotely.com/listings/ritual-core-protocol-engineer)),
and Upwork's guide to hiring smart-contract developers tells clients to check "security testing, gas optimization, and successful deployment on mainnet" ([Upwork](https://www.upwork.com/hire/smart-contracts-freelancers/cost/)).
Interview banks such as [RareSkills' Solidity questions](https://rareskills.io/post/solidity-interview-questions)
run from Easy to Advanced over storage layout, ABI, proxies and reentrancy. Problems 0701-0725 are
Rust, 0726-0750 are Solidity. All 50 problems are original and use data and formats from real systems:
Keccak test vectors, ABI and RLP encodings, EIP-7702 transactions, EIP-1967 and ERC-7201 storage slots,
ERC-20/721/4626 and ERC-3643 interfaces, ERC-7683 cross-chain orders, and the designs behind staking pools, constant-product AMMs and lending markets. Each
problem's **Real-world context** section names the job requirement it trains.

## Prerequisites

- Part A (Rust): Levels 3 and 4, or chapters [6](https://doc.rust-lang.org/book/ch06-00-enums.html),
  [8](https://doc.rust-lang.org/book/ch08-00-common-collections.html) and
  [9](https://doc.rust-lang.org/book/ch09-00-error-handling.html) of The Rust Book. Read
  [Book 18.2](https://doc.rust-lang.org/book/ch18-02-trait-objects.html) before 0725. The Rust part
  needs no crates.
- Part B (Solidity): no earlier Solidity is assumed. Read
  [Introduction to Smart Contracts](https://docs.soliditylang.org/en/latest/introduction-to-smart-contracts.html)
  and [Solidity by Example](https://docs.soliditylang.org/en/latest/solidity-by-example.html) before 0726,
  and the [Foundry testing overview](https://getfoundry.sh/forge/testing) before 0729.
- Part B needs Foundry: [install it](https://getfoundry.sh/introduction/installation) and check
  `forge --version`.

## What you will practice

- Keccak-256, function selectors, ABI encoding and decoding, and RLP:
  [Solidity ABI specification](https://docs.soliditylang.org/en/latest/abi-spec.html),
  [NIST FIPS 202](https://csrc.nist.gov/pubs/fips/202/final),
  [ethereum.org: RLP](https://ethereum.org/developers/docs/data-structures-and-encoding/rlp/).
- 256-bit integers built from `u64` limbs, with checked and wrapping arithmetic:
  [`overflowing_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.overflowing_add),
  [`checked_mul`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_mul),
  [Book: integer overflow](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow).
- Typed transactions (EIP-2718), EIP-7702 authorizations and delegated EOAs, and block-level access
  lists that let a client run transactions in parallel:
  [EIP-2718](https://eips.ethereum.org/EIPS/eip-2718),
  [EIP-7702](https://eips.ethereum.org/EIPS/eip-7702),
  [EIP-7928](https://eips.ethereum.org/EIPS/eip-7928).
- Storage layout, slot formulas and proxy slots, in Rust (0709-0715) and in Solidity proxies (0741, 0743):
  [layout in storage](https://docs.soliditylang.org/en/latest/internals/layout_in_storage.html),
  [EIP-1967](https://eips.ethereum.org/EIPS/eip-1967),
  [ERC-7201](https://eips.ethereum.org/EIPS/eip-7201).
- Addresses and signatures: CREATE and CREATE2, EIP-55 checksums, EIP-712 typed data, low-s checks,
  `ecrecover` and nonces:
  [EIP-55](https://eips.ethereum.org/EIPS/eip-55),
  [EIP-712](https://eips.ethereum.org/EIPS/eip-712),
  [EIP-2612](https://eips.ethereum.org/EIPS/eip-2612).
- EVM execution: a stack machine, memory and storage gas, `CALL` vs `DELEGATECALL` vs `STATICCALL`:
  [ethereum.org: the EVM](https://ethereum.org/developers/docs/evm/),
  [ethereum.org: gas](https://ethereum.org/developers/docs/gas/),
  [EIP-2929](https://eips.ethereum.org/EIPS/eip-2929).
- Solidity contracts and token standards: visibility, modifiers, custom errors, events, `receive` and
  `fallback`, ERC-20, ERC-721, ERC-4626, and the permissioned ERC-3643 standard for real-world assets:
  [Solidity: contracts](https://docs.soliditylang.org/en/latest/contracts.html),
  [ERC-20](https://eips.ethereum.org/EIPS/eip-20),
  [ERC-4626](https://eips.ethereum.org/EIPS/eip-4626),
  [ERC-3643](https://eips.ethereum.org/EIPS/eip-3643).
- Contract security and DeFi math: reentrancy, `tx.origin`, signature replay, vault inflation, AMM
  swaps, TWAP oracles, flash loans, lending and liquidation:
  [Solidity: security considerations](https://docs.soliditylang.org/en/latest/security-considerations.html),
  [OpenZeppelin Contracts](https://docs.openzeppelin.com/contracts/5.x/),
  [ERC-3156](https://eips.ethereum.org/EIPS/eip-3156).
- Foundry tests: `expectRevert`, `prank`, `expectEmit`, `vm.sign`, fuzz tests, invariant tests:
  [testing](https://getfoundry.sh/forge/testing),
  [fuzz testing](https://getfoundry.sh/forge/fuzz-testing),
  [invariant testing](https://getfoundry.sh/forge/invariant-testing).

## Roadmap

| Problems | Theme |
| -------- | ----- |
| 0701-0708 | Hashing and encoding in Rust: Keccak-256, selectors, ABI encode and decode, `encodePacked` collisions, `U256`, block access list conflicts |
| 0709-0715 | Storage, transactions and proxies in Rust: slot packing, mapping and array slots, typed transactions with EIP-7702 authorizations, EIP-1967, ERC-7201, collision and selector-clash detectors |
| 0716-0720 | Serialization, addresses and signatures in Rust: RLP, CREATE and CREATE2, EIP-55, EIP-712, low-s malleability |
| 0721-0725 | Execution simulators in Rust: stack machine, memory and storage gas, call contexts, reentrancy |
| 0726-0734 | Solidity basics and tokens: modifiers and errors, events, `receive`/`fallback`, ERC-20, permit, ERC-721, a permissioned ERC-3643 token, ERC-4626, roles |
| 0735-0743 | Security, intents and upgradeability: reentrancy and `tx.origin` fixes, ERC-7683 intent settlement, signed mints, Merkle airdrop, gas tuning, UUPS, an EIP-7702 batch executor, minimal proxies |
| 0744-0750 | DeFi, tests and audit: staking rewards, AMM, TWAP, flash loan, lending, fuzz and invariant suite, audit capstone |

## How to work on a problem

```bash
cd learn_11_leetcode_practice/level_08_evm_solidity

# Part A: Rust problems 0701-0725
cargo test practice::p0701      # run the tests for the problem you are solving
cargo test solutions::p0701     # run the tests against the reference solution

# Part B: Solidity problems 0726-0750 (run inside solidity/)
cd solidity
forge test --match-path src/practice/p0726_visibility_modifiers_errors.sol -vv
forge test --match-path 'src/solutions/*'      # run the reference solutions
```

1. Read the statement in `exercises/` (click a problem in the table below).
2. Write your code in the file with the same name: for 0701-0725 in `src/practice/pNNNN_name.rs`
   (replace each `todo!(...)`), for 0726-0750 in `solidity/src/practice/pNNNN_name.sol` (replace each
   `revert("Write your solution here");`). **Do not edit the tests**: the Solidity tests live in the
   same file, below the contract.
3. Run `cargo test practice::pNNNN` (Rust) or the `forge test --match-path` command above with your
   file's name (Solidity) until every test passes. Add `-vv` to see the revert reason of a failing test.
4. Open the **Answer** section at the bottom of the Markdown file to compare.

Later Rust problems call the given `keccak256` in `src/hash.rs`, so you can work on them before you
finish 0701.

Problem 0750 is an audit capstone: its starter contains the five planted bugs instead of
`revert("Write your solution here");` stubs. Read the contract, then fix it until every exploit test
fails against your version and the honest-user test still passes.

### Running the Solidity tests with Hardhat 3 (optional)

Job posts ask for "Foundry or Hardhat", so `solidity/` also has a Hardhat 3 setup that runs the same
Solidity test files. You need Node.js 22 or newer. Install once, then run:

```bash
cd solidity
npm ci                                                                # once: installs Hardhat 3 and viem
npx hardhat test solidity src/practice/p0726_visibility_modifiers_errors.sol
VARIANT=solutions npx hardhat test solidity                           # every reference solution
```

Foundry stays the main tool of this level. Hardhat runs every test except 0742, whose setup uses the
Foundry-only cheatcode `signAndAttachDelegation`; run 0742 with `forge test`. Level 13 adds TypeScript
tests with Hardhat 3 and viem. Hardhat writes `artifacts/` and `cache/`, and `npm ci` writes
`node_modules/` (about 275 MB); all three are ignored by git and safe to delete.

## Problems

<!-- PROBLEM_TABLE:START -->

| # | Problem | Difficulty | Topics | Source |
| --- | ------- | ---------- | ------ | ------ |
| 0701 | [Keccak-256 from Scratch](exercises/p0701_keccak256_from_scratch.md) | Medium | sponge construction, Keccak-f[1600], `u64::rotate_left`, little-endian lanes, padding | Original |
| 0702 | [Function Selector](exercises/p0702_function_selector.md) | Easy | `keccak256`, canonical ABI type names, `str` scanning, `slice::get`, lifetimes in return types | Original |
| 0703 | [ABI-Encode Static Types](exercises/p0703_abi_encode_static.md) | Easy | ABI head words, left and right padding, big-endian integers, `match`, slice copies | Original |
| 0704 | [ABI-Encode Dynamic Types](exercises/p0704_abi_encode_dynamic.md) | Medium | head/tail encoding, offsets, length prefixes, 32-byte padding, recursion, `next_multiple_of` | Original |
| 0705 | [ABI-Decode with Validation](exercises/p0705_abi_decode_with_validation.md) | Hard | `Result`, custom error enum, `?`, `slice::get`, `checked_mul`, untrusted input, recursion | Original |
| 0706 | [Why `abi.encodePacked` Can Collide](exercises/p0706_encode_packed_collisions.md) | Medium | packed encoding, hash collisions, `windows`, slice patterns, `char` boundaries, `keccak256` | Original |
| 0707 | [U256 with Checked and Wrapping Arithmetic](exercises/p0707_u256_checked_arithmetic.md) | Hard | multi-limb integers, carry and borrow, `u128` intermediates, `overflowing_*`, `Option`, `TryFrom` | Original |
| 0708 | [Block Access List Conflicts](exercises/p0708_block_access_list_conflicts.md) | Hard | EIP-7928 block-level access lists, read/write conflict detection, dependency layering, `BTreeMap` and `BTreeSet`, checking a parallel schedule against sequential execution | Original |
| 0709 | [Storage Packing Layout](exercises/p0709_storage_packing_layout.md) | Medium | `enum` with data, recursion, `match`, slot arithmetic, `div_ceil`, EVM storage layout | Original |
| 0710 | [Mapping and Array Slots](exercises/p0710_mapping_and_array_slots.md) | Medium | `keccak256`, byte padding, `enum` with borrowed data, 256-bit slot arithmetic, slices | Original |
| 0711 | [Typed Transaction Envelope and EIP-7702 Authorizations](exercises/p0711_typed_tx_envelope_eip7702.md) | Medium | EIP-2718 type byte routing, EIP-7702 authorization tuples, strict RLP field decoding, keccak signing hashes, error priority, enum with a borrowed payload | Original |
| 0712 | [EIP-1967 Proxy Slots](exercises/p0712_eip1967_proxy_slots.md) | Medium | `keccak256`, 256-bit subtraction with borrow, `enum`, `BTreeMap`, `Result`, `Option` | Original |
| 0713 | [ERC-7201 Namespaced Slot](exercises/p0713_erc7201_namespaced_slot.md) | Medium | `keccak256`, 256-bit masking, `str` parsing (`split_once`), hex validation, error `enum` | Original |
| 0714 | [Storage Collision Detector](exercises/p0714_storage_collision_detector.md) | Hard | text parsing, `Result`, interval overlap, `u128` arithmetic, stable sorting, `enum` | Original |
| 0715 | [Selector Clash Detector](exercises/p0715_selector_clash_detector.md) | Medium | `keccak256`, string validation, `BTreeSet`, canonical ABI types, sorting, `Result` | Original |
| 0716 | [RLP Encode and Decode](exercises/p0716_rlp_encode_decode.md) | Hard | binary serialization, recursion, `enum`, checked arithmetic, strict (canonical) decoding, bounded recursion | Original |
| 0717 | [CREATE and CREATE2 Addresses](exercises/p0717_create_and_create2_addresses.md) | Medium | contract address derivation, RLP encoding of an integer, `keccak256`, byte slices and fixed arrays | Original |
| 0718 | [Address from Public Key and EIP-55 Checksum](exercises/p0718_address_and_eip55_checksum.md) | Medium | Ethereum address derivation, EIP-55 mixed-case checksum, hex parsing, `Result` error enums | Original |
| 0719 | [EIP-712 Typed Data Hash](exercises/p0719_eip712_typed_data_hash.md) | Medium | EIP-712, `keccak256`, ABI words, nested structs, replay protection with a domain separator | Original |
| 0720 | [Low-s Signature Malleability Check](exercises/p0720_low_s_malleability_check.md) | Medium | ECDSA malleability, 256-bit big-endian comparison and subtraction, `HashSet`, replay protection | Original |
| 0721 | [An EVM Stack Machine](exercises/p0721_evm_stack_machine.md) | Hard | EVM execution loop, `match` on opcodes, bounded stack, jump destination analysis, `Result` errors | Original |
| 0722 | [Memory Expansion Gas](exercises/p0722_memory_expansion_gas.md) | Medium | EVM gas accounting, quadratic cost, checked arithmetic, `u128` intermediates, `Option` for overflow | Original |
| 0723 | [Cold and Warm Storage Gas](exercises/p0723_cold_warm_storage_gas.md) | Hard | EIP-2929 access sets, EIP-2200 net gas metering, EIP-3529 refunds, `HashMap` and `HashSet` state, signed counters | Original |
| 0724 | [Call Context Simulator](exercises/p0724_call_context_simulator.md) | Hard | `CALL` vs `DELEGATECALL` vs `STATICCALL`, execution context (`msg.sender`, `msg.value`, storage owner), revert by snapshot, recursion with `Result` | Original |
| 0725 | [Reentrancy Simulator](exercises/p0725_reentrancy_simulator.md) | Hard | reentrancy, checks-effects-interactions, reentrancy guard, read-only reentrancy, callbacks with `&mut dyn Trait` | Original |
| 0726 | [Owner-Only Fee Settings with Custom Errors](exercises/p0726_visibility_modifiers_errors.md) | Easy | visibility, `modifier`, custom errors, `constant`, Foundry `expectRevert` and `prank` | Original |
| 0727 | [Auction Bid Events and Indexed Topics](exercises/p0727_events_and_indexed_topics.md) | Easy | `event`, `indexed` parameters, log topics vs data, indexed `string`, Foundry `expectEmit` and `recordLogs` | Original |
| 0728 | [Payment Desk with receive, fallback and payable](exercises/p0728_receive_fallback_payable.md) | Medium | `receive`, `fallback`, `payable`, `msg.value`, low-level `call{value: ...}`, pull payments, checks-effects-interactions | Original |
| 0729 | [ERC-20 Payment Token from Scratch](exercises/p0729_erc20_from_scratch.md) | Medium | ERC-20, `mapping` of `mapping`, allowance accounting, custom errors, events, Foundry fuzz and invariant tests | Original |
| 0730 | [Gasless Approvals with EIP-2612 permit](exercises/p0730_erc20_permit_eip2612.md) | Hard | EIP-2612 `permit`, EIP-712 domain separator and digest, `ecrecover`, nonces, deadlines, signature malleability, Foundry `vm.sign` | Original |
| 0731 | [ERC-721 Tickets with a Safe-Transfer Receiver Check](exercises/p0731_erc721_safe_transfer.md) | Hard | ERC-721, ERC-165, `safeTransferFrom`, `onERC721Received`, `try`/`catch`, `address.code.length`, authorization order | Original |
| 0732 | [Permissioned RWA Token (ERC-3643 Style)](exercises/p0732_permissioned_rwa_token.md) | Hard | ERC-3643 (T-REX) permissioned tokens, identity registry, compliance hooks, agent role, frozen wallets and partial freezes, forced transfer, invariant tests with a handler and ghost variables | Original |
| 0733 | [ERC-4626 Vault with Virtual Shares against the First-Depositor Attack](exercises/p0733_erc4626_vault_inflation_defense.md) | Hard | ERC-4626 share maths, rounding direction, donation (inflation) attack, virtual shares and assets, Foundry fuzz tests | Original |
| 0734 | [Two-Step Ownership and Role-Based Access for a Protocol Config](exercises/p0734_ownable2step_and_roles.md) | Medium | `modifier` with an argument, two-step ownership transfer, role-based access control, custom errors, events, Foundry `recordLogs` | Original |
| 0735 | [Fix the Reentrancy Bank (Checks-Effects-Interactions and a Guard)](exercises/p0735_fix_reentrancy_bank.md) | Medium | reentrancy, checks-effects-interactions, `nonReentrant` modifier, low-level `call`, `try`/`catch`, Foundry exploit tests | Original |
| 0736 | [Fix the `tx.origin` Wallet](exercises/p0736_fix_tx_origin_auth.md) | Easy | `tx.origin` vs `msg.sender`, phishing, access control, low-level `call`, Foundry `prank` with a custom origin | Original |
| 0737 | [Intent Settlement in the Style of ERC-7683](exercises/p0737_intent_settlement_erc7683.md) | Hard | intents and fillers, ERC-7683 gasless order, EIP-712 signed orders, escrow, order status state machine, exactly-once settlement, replay protection, checks-effects-interactions | Original |
| 0738 | [Replay-Safe Signed Allowlist Mints](exercises/p0738_signature_allowlist_nonce_deadline.md) | Medium | `ecrecover`, EIP-191 digests, per-user nonces, deadlines, signature malleability, custom errors | Original |
| 0739 | [Merkle Airdrop Claim Contract](exercises/p0739_merkle_airdrop_contract.md) | Medium | Merkle proofs, sorted-pair hashing, double-hashed leaves, claim-once bookkeeping, custom errors | Original |
| 0740 | [Gas-Optimized Position Book](exercises/p0740_gas_optimized_storage.md) | Medium | storage packing, caching storage reads, `unchecked`, `storage` pointers, Foundry `record`/`accesses` | Original |
| 0741 | [UUPS Upgradeable Vault with an Initializer](exercises/p0741_uups_proxy_with_initializer.md) | Hard | `delegatecall` proxies, EIP-1967 slots, UUPS, initializer vs constructor, `reinitializer`, `immutable` in proxies | Original |
| 0742 | [EIP-7702 Batch Executor for a Delegated EOA](exercises/p0742_eip7702_batch_executor.md) | Hard | EIP-7702 delegation, `address(this)` in delegated code, EIP-712 typed data with arrays, per-account nonces, ERC-7201 namespaced storage, effects before interactions, Foundry `signAndAttachDelegation` | Original |
| 0743 | [EIP-1167 Minimal Proxy Clone Factory](exercises/p0743_minimal_proxy_clones.md) | Hard | EIP-1167 minimal proxy, `create` and `create2` in assembly, `abi.encodePacked`, predicting CREATE2 addresses, `delegatecall` | Original |
| 0744 | [Staking Rewards with a Reward-per-Token Accumulator](exercises/p0744_staking_rewards_per_token.md) | Medium | DeFi staking, reward-per-token accumulator, fixed-point math (1e18), `modifier`, time-based emission, Foundry `warp` and fuzz tests | Original |
| 0745 | [Constant-Product AMM Swap with Fee and Slippage Limit](exercises/p0745_constant_product_amm.md) | Medium | constant-product AMM (`x * y = k`), swap fee in basis points, rounding direction, slippage limit, sandwich attacks, checks-effects-interactions, Foundry fuzz test | Original |
| 0746 | [Cumulative-Price TWAP Oracle](exercises/p0746_twap_oracle.md) | Medium | time-weighted average price (TWAP), cumulative price accumulator, oracle manipulation, fixed-point prices (1e18), `block.timestamp`, Foundry `warp` and fuzz test | Original |
| 0747 | [ERC-3156 Flash Lender and Borrower Callback](exercises/p0747_erc3156_flash_loan.md) | Medium | flash loans, ERC-3156, callbacks into untrusted contracts, `msg.sender` vs initiator checks, fee rounding, custom errors | Original |
| 0748 | [Lending Pool with LTV Limit and Liquidation](exercises/p0748_lending_ltv_liquidation.md) | Hard | over-collateralised lending, loan-to-value (LTV), health factor, liquidation bonus and close factor, oracle prices, rounding direction, checks-effects-interactions | Original |
| 0749 | [Fuzz and Invariant Suite for a Token (Mutation-Tested)](exercises/p0749_fuzz_and_invariant_tests.md) | Hard | Foundry fuzz tests, `bound`, invariant tests with a handler, ghost variables, property-based testing, mutation testing | Original |
| 0750 | [Audit and Fix Capstone: Five Planted Bugs](exercises/p0750_audit_and_fix_capstone.md) | Hard | smart contract audit, reentrancy, access control, `tx.origin`, signature replay across contracts and chains, signature malleability, exploit tests, Foundry `sign`, `prank` and `chainId` | Original |

<!-- PROBLEM_TABLE:END -->
