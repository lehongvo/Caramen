# Level 13: Solidity Advanced (problems 1201-1250)

> Focus: advanced Foundry testing (invariants, differential fuzzing, offline forks, scripts), DeFi math
> (lending, AMMs, vaults, oracles), stablecoins and RWA, cross-chain messaging, upgrades and governance,
> and Hardhat 3 with TypeScript and viem.

Smart contract job posts ask for "Foundry (preferred) or Hardhat, fork tests, fuzzing and invariants"
([CoinList](https://web3.career/senior-smart-contract-engineer-coinlist/155815)), and many also want the
contracts wired to off-chain code: "You will work in Solidity with Hardhat or Foundry, connect contracts to
backend services through Ethers or Web3" ([KOR Protocol](https://web3.career/senior-smart-contract-engineer-kor-protocol/156733)).
This level goes past level 08: the problems follow the designs of Compound, Aave, Uniswap, Curve,
Chainlink, Circle and Safe, real standards (ERC-4626, ERC-7540, Permit2, EIP-7702), and real
OpenZeppelin 5.6 contracts. Each problem's **Real-world context** section names the job requirement it
trains.

## Prerequisites

- Level 08 (EVM & Solidity), above all its Solidity part (0726-0750).
- The [Solidity documentation](https://docs.soliditylang.org/en/latest/), in particular
  [Layout of State Variables in Storage](https://docs.soliditylang.org/en/latest/internals/layout_in_storage.html).
- The [Foundry testing guide](https://www.getfoundry.sh/forge/testing).
- For 1239-1250: the [TypeScript handbook](https://www.typescriptlang.org/docs/handbook/intro.html),
  [Hardhat 3: getting started](https://hardhat.org/docs/getting-started) and
  [viem: getting started](https://viem.sh/docs/getting-started).

## What you will practice

- Invariant campaigns with handlers and ghost variables, differential fuzzing, offline forks and
  mutation-killing tests ([Foundry testing](https://www.getfoundry.sh/forge/testing),
  [invariant testing](https://www.getfoundry.sh/guides/invariant-testing)).
- Storage-safe upgrades, beacon fleets, governance with a timelock, multisig guards and CREATE3
  ([storage layout](https://docs.soliditylang.org/en/latest/internals/layout_in_storage.html),
  [OpenZeppelin governance](https://docs.openzeppelin.com/contracts/5.x/governance)).
- Lending math: full-precision `mulDiv`, rate models, borrow indexes, liquidations, Dutch auctions and
  guarded price feeds ([Chainlink L2 sequencer feeds](https://docs.chain.link/data-feeds/l2-sequencer-feeds)).
- AMM and vault math: Uniswap v3 ticks, v4 hook permissions, the StableSwap invariant, ERC-4626 strategies
  and routers ([Uniswap v4 hooks](https://docs.uniswap.org/contracts/v4/concepts/hooks),
  [OpenZeppelin ERC-4626](https://docs.openzeppelin.com/contracts/5.x/erc4626)).
- Stablecoins, RWA and payments: minter allowances, proof of reserve, compliance modules, asynchronous
  redemption, signature transfers, payment streams and escrow ([ERC-7540](https://eips.ethereum.org/EIPS/eip-7540)).
- Cross-chain messaging: trusted peers, ordered nonces, rate limits, burn-and-mint tokens and L2 withdrawals.
- Hardhat 3 with TypeScript and viem: Ignition deployments, signing permits and EIP-7702 authorizations,
  indexing events and decoding errors ([Ignition](https://hardhat.org/ignition/docs/getting-started),
  [EIP-2612](https://eips.ethereum.org/EIPS/eip-2612), [EIP-7702](https://eips.ethereum.org/EIPS/eip-7702),
  [node:test](https://nodejs.org/api/test.html)).

## Roadmap

| Problems | Theme |
| -------- | ----- |
| 1201-1208 | Advanced Foundry: invariant handlers, differential fuzzing, offline forks, gas budgets, scripts, storage checks, mutation-killing tests, precise events and reverts |
| 1209-1214 | Lending: `mulDiv`, rate models, index accrual, liquidations, Dutch auctions, Chainlink guards |
| 1215-1220 | AMMs and vaults: Uniswap v3 ticks, v4 hooks, StableSwap, ERC-4626 strategies and routers, manipulation-resistant oracles |
| 1221-1228 | Stablecoins, RWA and payments: minters, proof of reserve, compliance, ERC-7540, Permit2, streams, escrow, fee-on-transfer tokens |
| 1229-1233 | Cross-chain: endpoints with nonces, rate limits, burn-and-mint bridges, L2 withdrawals, batched messages |
| 1234-1238 | Upgrades and governance: beacon fleets, Governor and Timelock, multisig guards, CREATE3, circuit breakers |
| 1239-1250 | Hardhat 3, TypeScript and viem: Ignition, permit and EIP-7702 signing, Merkle claims, a reorg-safe indexer, time travel, error decoding, deploy scripts |

## How to work on a problem

```bash
cd learn_11_leetcode_practice/level_13_solidity_advanced

# Solidity problems 1201-1238 (Foundry, inside solidity/)
cd solidity
forge test --match-path src/practice/p1201_handler_invariant_ghost_variables.sol -vv
forge test --match-path 'src/solutions/*'      # run the reference solutions

# TypeScript problems 1239-1250 (Hardhat 3 + viem, inside ts/)
cd ../ts
npm ci                                         # once: installs Hardhat 3, viem and TypeScript
npx hardhat build                              # once: compiles the given contracts in contracts/
node --test src/practice/p1239_hardhat_first_viem_test.ts
node --test src/solutions/p1239_hardhat_first_viem_test.ts   # the reference solution
```

1. Read the statement in `exercises/` (click a problem in the table below).
2. Write your code in the file with the same name: for 1201-1238 in `solidity/src/practice/pNNNN_name.sol`
   (replace each `revert("Write your solution here");`), for 1239-1250 in `ts/src/practice/pNNNN_name.ts`
   (replace each `throw new Error("Write your solution here");`). **Do not edit the tests**: they live in
   the same file, below your code.
3. Run the `forge test --match-path` or `node --test` command above with your file's name until every
   test passes. Add `-vv` to `forge test` to see the revert reason of a failing test.
4. Open the **Answer** section at the bottom of the Markdown file to compare.

You need Foundry 1.11 or newer for 1201-1238 and Node.js 22 or newer for 1239-1250. Problem 1203 loads a
recorded chain state from `solidity/test-data/`, so it needs no RPC endpoint. Build outputs are ignored by
git and safe to delete: `out/` and `cache/` in `solidity/`, and `node_modules/` (a few hundred MB),
`artifacts/`, `cache/` and `types/` in `ts/`.

## Problems

<!-- PROBLEM_TABLE:START -->

| # | Problem | Difficulty | Topics | Source |
| --- | ------- | ---------- | ------ | ------ |
| 1201 | [Handler-Based Invariant Campaign for a Lending Pool (Ghost Variables)](exercises/p1201_handler_invariant_ghost_variables.md) | Medium | Foundry invariant tests, handler contract, ghost variables, `bound`, `try`/`catch` exploration, `targetSelector`, mutation check | Original |
| 1202 | [Differential Fuzzing of Square Root and mulDiv Against a Slow Reference](exercises/p1202_differential_fuzz_math.md) | Hard | differential testing, reference implementation, 512-bit `mulDiv`, integer square root, boundary inputs derived from a fuzz seed, `try`/`catch`, mutation check | Original |
| 1203 | [Offline Fork with `vm.loadAllocs`: a Liquidation Bot Against a Recorded Snapshot](exercises/p1203_offline_fork_with_allocs.md) | Medium | `vm.loadAllocs`, recorded state, `vm.warp` and `vm.roll`, liquidation maths (close factor, bonus, collateral cap), stale price guard, interfaces to deployed contracts | Original |
| 1204 | [Gas Budget for a Batch Transfer (`gasleft()` and gas snapshots)](exercises/p1204_gas_snapshot_budget.md) | Medium | gas budgets in tests, `gasleft()`, `vm.snapshotState`/`vm.revertToState`, storage writes in loops, `SafeERC20`, token `Transfer` logs | Original |
| 1205 | [A `forge script` Deployment with Deterministic Addresses](exercises/p1205_forge_script_deploy_sequence.md) | Medium | `forge script`, `vm.startBroadcast`, CREATE2 deployments with salts, address prediction, idempotent and resumable scripts, wiring contracts together, ownership hand-over, environment variables | Original |
| 1206 | [Prove an Upgrade Keeps Storage (`vm.load`, ERC-7201, a Reordered Field)](exercises/p1206_storage_layout_upgrade_check.md) | Hard | storage layout, packed slots, mapping slots, `vm.load`, ERC-7201 namespaced storage, UUPS upgrades, `reinitializer`, upgrade review | Original |
| 1207 | [Write Tests That Kill Every Mutant of a Fee Calculator](exercises/p1207_mutation_killing_tests.md) | Hard | mutation testing, test adequacy, boundary values, rounding direction, order of operations, exact revert data, equivalent implementations | Original |
| 1208 | [Precise Event and Revert Checks (`expectEmit`, Recorded Logs, Custom Errors with Arguments)](exercises/p1208_precise_events_and_reverts.md) | Medium | `vm.expectEmit` flags, topics versus data, indexed event arguments, `vm.recordLogs`, custom errors with arguments, exact and partial revert matching, `tx.origin` versus `msg.sender` | Original |
| 1209 | [Full-Precision `mulDiv` with a Rounding-Up Variant](exercises/p1209_full_math_mul_div.md) | Hard | `mulmod`, 512-bit intermediate product, exact division with a modular inverse, rounding direction, custom errors, differential fuzzing against OpenZeppelin `Math.mulDiv` | Original |
| 1210 | [Kinked Borrow Rate Model with Per-Second Rates](exercises/p1210_kinked_interest_rate_model.md) | Medium | utilisation, piecewise-linear interest curve with a kink, annual versus per-second rates in WAD, rounding down, supply rate and reserve factor, custom errors, fuzzing monotonicity | Original |
| 1211 | [Lending Market with a Borrow Index and an Exchange Rate](exercises/p1211_lending_market_index_accrual.md) | Hard | per-second interest accrual, borrow index, exchange rate between deposit shares and assets, reserve factor, rounding direction, zero-floor subtraction, `vm.warp`, fuzzing monotonic state | Original |
| 1212 | [Liquidation with a Dynamic Close Factor and Bad-Debt Write-Off](exercises/p1212_liquidation_close_factor_bad_debt.md) | Hard | liquidation, health factor, close factor that depends on health, liquidation bonus, collateral-capped seizure, bad debt, reserves as a first-loss buffer, socialised loss, events | Original |
| 1213 | [Dutch Auction for Seized Collateral](exercises/p1213_dutch_auction_liquidation.md) | Hard | Dutch auction, linear price decay with a floor, start premium over an oracle price, partial fills, rounding in the buyer's disfavour, slippage guard, shortfall as bad debt, refund of surplus collateral | Original |
| 1214 | [Chainlink Price Feed Consumer with Sequencer and Staleness Guards](exercises/p1214_chainlink_feed_guards.md) | Medium | Chainlink `AggregatorV3Interface`, staleness and heartbeat, `answeredInRound`, decimals scaling, L2 sequencer uptime feed and grace period, error priority, custom errors, `vm.warp` | Original |
| 1215 | [Concentrated Liquidity Tick Math (Q64.96)](exercises/p1215_concentrated_liquidity_tick_math.md) | Hard | ticks and sqrt prices in Q64.96 fixed point, bit decomposition, rounding direction, 512-bit `mulDiv`, binary search over a monotonic function, liquidity position amounts, Foundry fuzz tests | Original |
| 1216 | [Hook Permissions in Address Bits and a CREATE2 Salt Search](exercises/p1216_hook_permission_address_bits.md) | Medium | bit flags in an address, `uint160` masks, struct encoding and decoding, CREATE2 address formula, brute-force salt mining (HookMiner pattern), Foundry `etch` and `computeCreate2Address` | Original |
| 1217 | [StableSwap Invariant D and Swap Output with Newton's Method](exercises/p1217_stableswap_invariant_newton.md) | Hard | Curve StableSwap invariant, integer Newton iteration, stopping rule and iteration cap, rounding in favour of the pool, amplification, Foundry fuzz and property tests | Original |
| 1218 | [ERC-4626 Vault with a Strategy, Harvest and a Performance Fee in Shares](exercises/p1218_vault_strategy_harvest_fees.md) | Hard | ERC-4626 (OpenZeppelin 5.x hooks), debt accounting for a strategy, harvesting gain and loss, performance fee paid by minting shares, virtual-share offset, rounding down for the fee recipient, `Ownable`, `vm.expectEmit` and fuzz tests | Original |
| 1219 | [ERC-4626 Router with Slippage Limits](exercises/p1219_vault_router_slippage.md) | Medium | ERC-4626 deposit, mint, withdraw and redeem, slippage limits (min shares out, max assets in, max shares in, min assets out), allowances and `SafeERC20.forceApprove`, never leaving tokens in a router, rounding and `previewMint` | Original |
| 1220 | [Manipulation-Resistant Oracle (Spot vs TWAP) with a Flash-Loan Test](exercises/p1220_manipulation_resistant_oracle.md) | Medium | price oracle manipulation, flash loans, cumulative-price TWAP, deviation band between spot and TWAP, staleness, fail-closed oracles, Foundry `warp`, `expectRevert` and fuzz tests | Original |
| 1221 | [Fiat-Backed Stablecoin with Minter Allowances](exercises/p1221_fiat_token_minter_allowances.md) | Medium | ERC-20 `_update` hook, role-based access, minter allowances, blacklist, pause, custom errors, Foundry `expectRevert` and `expectEmit` | Original |
| 1222 | [Proof-of-Reserve Mint Gate](exercises/p1222_proof_of_reserve_mint_gate.md) | Medium | Chainlink-style reserve feed, staleness limit, decimals scaling, mint gate, custom errors, Foundry `warp` and fuzzing | Original |
| 1223 | [Modular Compliance for a Permissioned Token](exercises/p1223_compliance_modules_permissioned_token.md) | Hard | ERC-3643 modular compliance, `canTransfer` and transfer hooks, country rules, holder cap, daily limit, swap-and-pop removal, access control, Foundry `warp` | Original |
| 1224 | [Asynchronous Redemption Vault (ERC-7540 Style)](exercises/p1224_async_redeem_vault_erc7540.md) | Hard | ERC-7540 asynchronous redemption, ERC-4626 accounting, request, fulfil and claim, operators, NAV excluding claimable assets, rounding, custom errors | Original |
| 1225 | [Permit2-Style Signature Transfer](exercises/p1225_permit2_signature_transfer.md) | Hard | EIP-712 typed data, nested struct hashing, domain separator, unordered nonce bitmap, deadlines, spender binding, `ecrecover`, Foundry `vm.sign` and `vm.etch` | Original |
| 1226 | [Linear Payment Streams](exercises/p1226_linear_payment_streams.md) | Medium | linear streaming, accrued balance, partial withdrawals, cancel with a fair split, pull payments, checks-effects-interactions, `SafeERC20`, Foundry `warp` and fuzzing | Original |
| 1227 | [Escrow with an Arbiter, Disputes and Timeouts](exercises/p1227_escrow_with_disputes.md) | Hard | escrow state machine, partial releases, arbiter resolution, timeout paths, checks-effects-interactions, zero-value transfers, `SafeERC20`, Foundry `warp` and re-entrancy tests | Original |
| 1228 | [Fee-on-Transfer-Safe Vault](exercises/p1228_fee_on_transfer_safe_vault.md) | Medium | fee-on-transfer tokens, balance-difference accounting, share pricing order, slippage guard, re-entrancy through token callbacks, `ReentrancyGuard`, `SafeERC20`, Foundry fuzzing | Original |
| 1229 | [Cross-Chain Endpoint with Trusted Peers and Ordered Nonces](exercises/p1229_crosschain_message_nonces.md) | Medium | cross-chain messaging, trusted peers, per-lane nonces, replay protection, checks-effects-interactions, custom errors, Foundry `recordLogs` | Original |
| 1230 | [Per-Lane Token-Bucket Rate Limits on a Bridge](exercises/p1230_rate_limited_bridge.md) | Medium | token bucket, lazy refill, per-lane limits, lock-and-release bridge, `SafeERC20`, rollback on failure, Foundry `vm.warp` | Original |
| 1231 | [Burn-and-Mint Bridge Token with an Authenticated Message](exercises/p1231_burn_and_mint_bridge_token.md) | Medium | burn-and-mint bridging, ERC-7802 style mint/burn roles, message authentication, shared decimals and dust, supply conservation, custom errors | Original |
| 1232 | [L2 Withdrawals: Prove Against a Root, Finalise After the Challenge Period](exercises/p1232_l2_withdrawal_challenge_period.md) | Hard | optimistic rollup withdrawals, posted roots, Merkle proofs, challenge period, guardian veto, re-proving, griefing, reentrancy, Foundry `vm.warp` | Original |
| 1233 | [Batched Cross-Chain Messages Committed in a Merkle Root](exercises/p1233_merkle_batched_messages.md) | Hard | Merkle batches, domain-separated leaf and node hashes, positional proofs, execute-once bookkeeping, low-level calls, retryable failures, reentrancy | Original |
| 1234 | [Upgrade a Fleet of Beacon Proxies in One Transaction](exercises/p1234_beacon_proxy_fleet_upgrade.md) | Medium | beacon proxy, ERC-1967 beacon slot, upgrade access control, factory registry, `reinitializer`, paged migration, `type(uint256).max` ranges | Original |
| 1235 | [A Governor and a Timelock: Propose, Vote, Queue, Execute](exercises/p1235_governor_timelock_lifecycle.md) | Hard | on-chain governance, `ERC20Votes` checkpoints, snapshot voting weight, quorum, proposal state machine, `TimelockController` batches, CEI around external calls | Original |
| 1236 | [A Transaction Guard for a Multisig: No `delegatecall`, Allowlisted Selectors](exercises/p1236_multisig_transaction_guard.md) | Hard | Safe transaction guard, `delegatecall` takeover, selector allowlist, MultiSend batches, ERC-165, anti-lockout rules, stack depth | Original |
| 1237 | [CREATE3 Factory: One Address on Every Chain](exercises/p1237_create3_deterministic_deploy.md) | Hard | CREATE3, CREATE2, contract nonce starts at 1 (EIP-161), RLP-derived addresses, minimal proxy init code, salt namespacing, inline assembly | Original |
| 1238 | [Circuit Breaker with a Fast Guardian and a Slow Admin](exercises/p1238_emergency_pause_roles.md) | Medium | role separation, custom errors, `constant`, time-delayed state transitions, `block.timestamp`, fuzzing and handler-based invariants | Original |
| 1239 | [Your First Hardhat 3 Test with viem](exercises/p1239_hardhat_first_viem_test.md) | Easy | Hardhat 3, viem, `network.create`, typed contract instances, events, custom errors, `node:test` | Original |
| 1240 | [Deploy and Wire Two Contracts with an Ignition Module](exercises/p1240_ignition_deploy_module.md) | Medium | Hardhat Ignition, `buildModule`, module parameters, `m.call`, `after` ordering, typed deployment results | Original |
| 1241 | [Deploy a UUPS Proxy with Ignition and Upgrade It to V2](exercises/p1241_ignition_uups_upgrade.md) | Medium | Hardhat Ignition, UUPS proxy (ERC-1822, ERC-1967), `m.contractAt`, `m.encodeFunctionCall`, `upgradeToAndCall`, `reinitializer`, implementation slot, upgrade tests | Original |
| 1242 | [Sign an EIP-2612 Permit with viem and Submit It Gaslessly](exercises/p1242_viem_permit_signature.md) | Medium | EIP-2612 `permit`, EIP-712 typed data, `signTypedData`, ERC-5267 `eip712Domain`, signature splitting, nonces, deadlines on chain time, relayers | Original |
| 1243 | [Sign a Permit2 Batch Transfer in TypeScript and Execute It](exercises/p1243_viem_permit2_batch.md) | Hard | Permit2 `SignatureTransfer`, EIP-712 typed data with struct arrays, `spender` binding, unordered nonce bitmap, bit operations on `bigint`, viem `signTypedData` | Original |
| 1244 | [Sign an EIP-7702 Authorization and Send a Type-4 Batch Call](exercises/p1244_viem_eip7702_authorization.md) | Hard | EIP-7702 set-code transactions (type 4), authorization tuples, delegation indicator `0xef0100`, authorization nonce rule, viem `signAuthorization`, `authorizationList`, ABI encoding of structs, batching | Original |
| 1245 | [Merkle Airdrop Claims from an Off-Chain Tree](exercises/p1245_merkle_claims_offchain_tree.md) | Medium | Merkle tree, `keccak256`, ABI encoding, sorted-pair hashing, double-hashed leaves, proofs, claim bitmap, viem | Original |
| 1246 | [Reorg-Safe Event Indexer](exercises/p1246_reorg_safe_event_indexer.md) | Hard | `getLogs` pagination, confirmation depth, block-hash checkpoints, chain reorganisations, `evm_snapshot`/`evm_revert`, viem | Original |
| 1247 | [Time-Travel Tests for a Vesting Contract](exercises/p1247_time_travel_vesting_tests.md) | Medium | Hardhat network helpers, `time.increaseTo`, `time.setNextBlockTimestamp`, snapshots, vesting schedules, cliff boundaries, viem | Original |
| 1248 | [Decode Revert Data into Custom Errors](exercises/p1248_decode_custom_errors.md) | Medium | revert data, custom errors, `Error(string)`, `Panic(uint256)`, `decodeErrorResult`, viem error causes, user-facing messages | Original |
| 1249 | [Estimate the L1 Data Fee on a Simulated OP Chain](exercises/p1249_op_chain_l1_fee_estimate.md) | Hard | OP Stack fees, L1 data fee, Fjord FastLZ estimator, `GasPriceOracle` predeploy, `L1Block`, `serializeTransaction`, Hardhat `chainType: "op"`, `setStorageAt` | Original |
| 1250 | [A Deploy Script with Config Variables and an Address Book](exercises/p1250_deploy_script_with_config_variables.md) | Hard | Hardhat 3 configuration variables, `ResolvedConfigurationVariable`, secrets handling, idempotent deployments, address book JSON, atomic file writes, viem | Original |

<!-- PROBLEM_TABLE:END -->
