# Level 11: Interview Practice (problems 1001-1050)

> Focus: interview rounds for Rust blockchain jobs under a time box: fixing ownership, lifetime and
> `Send`/`Sync` errors live, DSA in crypto clothing, Tokio rounds (`select!`, timeouts, actors),
> take-homes, code review of planted bugs, Solana and EVM domain rounds, system design in code.

Levels 2-10 teach the skills; this level practises showing them in an interview. Interview reports
describe the same pattern again and again: you fix borrow-checker errors live, then hear a follow-up
such as "run this across eight worker threads" ([techinterview.org](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)),
and trading teams test "ownership, borrowing, concurrency and unsafe code" ([Blockchain.com](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).
Every problem is one round or one take-home: a **Time box**, a statement written the way an
interviewer gives it, tests that play the interviewer's checks, and a `## Follow-ups` section with
the questions that come next. The problems use the data of the companies that ask them: mempools and
fee rates, nonces, blocks and reorgs, order books, deposits and withdrawals, Solana accounts and
ERC-20 allowances. Each problem's **Real-world context** section names the interview or job
requirement it trains.

## Prerequisites

- Levels 2-10. Each round leans on earlier levels: round 1 on levels 2-4, round 2 on levels 4 and 7,
  round 3 on levels 5 and 6, rounds 4 and 5 on levels 6-9, round 6 on levels 8 and 9, round 7 on all
  of them.
- Re-read [Book chapter 16](https://doc.rust-lang.org/book/ch16-00-concurrency.html) and the
  [Tokio tutorial](https://tokio.rs/tokio/tutorial) before problem 1019.
- This level uses the same crates as level 6, listed in its `Cargo.toml`: [`tokio`](https://docs.rs/tokio/latest/tokio/)
  (with `full` and `test-util`), [`axum`](https://docs.rs/axum/latest/axum/),
  [`tower`](https://docs.rs/tower/latest/tower/), [`http-body-util`](https://docs.rs/http-body-util/latest/http_body_util/),
  [`serde`](https://docs.rs/serde/latest/serde/) and [`serde_json`](https://docs.rs/serde_json/latest/serde_json/).
  The first `cargo test` downloads and compiles them once.

## What you will practice

- Reading compiler errors aloud and fixing them: moves and borrows, lifetimes, dyn compatibility,
  `Send` and `Sync`, and a `unsafe` cast with its `// SAFETY:` argument:
  [Rust error codes index](https://doc.rust-lang.org/error_codes/error-index.html),
  [Book 16.4: `Send` and `Sync`](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html),
  [Reference: dyn compatibility](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility).
- Classic algorithms in a blockchain setting: topological order, two heaps, a monotonic deque,
  Bellman-Ford with a hop limit and with negative cycles, k-way merge, a Fenwick tree. Eight of them
  wrap a LeetCode signature so you can also submit there:
  [`BinaryHeap`](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html),
  [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html).
- Async rounds: timeouts with retries and an in-flight cap, a nonce manager, ordered parallel
  fetches, an actor with `oneshot` replies, a cancel-safe `select!` loop, broadcast lag, leases with
  fencing tokens:
  [`tokio::select!` cancellation safety](https://docs.rs/tokio/latest/tokio/macro.select.html#cancellation-safety),
  [`tokio::sync`](https://docs.rs/tokio/latest/tokio/sync/index.html).
- Take-homes modelled on real assignments: a Merkle tree service, an EVM precompile, an event
  indexer with reorgs, a block cache proxy, an order-matching CLI, a frame parser, a withdrawal
  pipeline and a deposit watcher:
  [Axum](https://docs.rs/axum/latest/axum/),
  [Book chapter 11: testing](https://doc.rust-lang.org/book/ch11-00-testing.html).
- Code review: start from code that compiles and runs, find the planted bugs, fix them and explain
  each one (overflow, missing account checks, a lock held across `.await`, stale state after a call,
  signature replay, allocations on a hot path):
  [Clippy lints](https://rust-lang.github.io/rust-clippy/master/index.html),
  [Neodyme: Solana common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls).
- Solana and EVM domain rounds: priority fees and compute units, sandwich bounds, liquidation
  scans, the ERC-20 approve race, PDA seed collisions:
  [EIP-20](https://eips.ethereum.org/EIPS/eip-20),
  [Anchor PDAs](https://www.anchor-lang.com/docs/basics/pda).
- System design written as code: wallet tiers, an RPC gateway, a double-entry exchange ledger, and
  a repo round on a small codebase:
  [techinterview.org: designing a crypto exchange](https://www.techinterview.org/post/3233474481/system-design-design-coinbase-crypto-exchange-wallet-custody-trading-engine-blockchain-integration-compliance-security/).

## Roadmap

| Problems | Theme |
| -------- | ----- |
| 1001-1008 | Round 1, Rust live coding: move, borrow or clone, lifetimes, generic vs `dyn`, library vs application errors, iterator rewrites, `Rc` to `Arc`, `Send`/`Sync` fixes, a checked POD cast |
| 1009-1018 | Round 2, DSA at crypto firms: block templates by fee rate, transaction order, fee medians, sliding-window max, RPC cooldowns, bridge routes, conversion rates, arbitrage cycles, merged trade feeds, balance range queries |
| 1019-1025 | Round 3, concurrency and async: retry with timeout and a cap, nonce manager, ordered parallel fetch, signer actor, cancel-safe `select!`, broadcast lag resync, leases with fencing tokens |
| 1026-1033 | Round 4, take-homes: Merkle tree service, custom precompile, batch event indexer, block cache proxy, order-matching CLI, async frame parser, withdrawal pipeline, deposit watcher |
| 1034-1040 | Round 5, code review: fee math overflow, missing account checks, dispute state bugs, lock across `.await`, stale state after a call, signature replay, hot-path allocations |
| 1041-1046 | Round 6, Solana and EVM domain: priority fee quote, compute budget refactor, sandwich profit bound, liquidation scan, ERC-20 approve race, PDA seed collision hunt |
| 1047-1050 | Round 7, system design and the repo round: wallet tier rebalancer, RPC gateway, exchange double-entry ledger, capstone |

## How to work on a problem

```bash
cd learn_11_leetcode_practice/level_11_interview_prep

cargo test practice::p1001      # run the tests for the problem you are solving
cargo test solutions::p1001     # run the tests against the reference solution
```

1. Read the statement in `exercises/` (click a problem in the table below) and start a timer for
   the **Time box**. Say your plan out loud, as you would to an interviewer, before you type.
2. Write your code in the file with the same name in `src/practice/`: replace each `todo!(...)`.
   **Do not edit the tests.** Problems marked `**Review task:**` have no `todo!()`: the starter
   compiles and runs but has the number of bugs the statement gives. Find and fix them.
3. Run `cargo test practice::pNNNN` until every test passes. Note how long it took.
4. Answer each question in `## Follow-ups` out loud or in a few written lines, then open the
   **Answer** section at the bottom of the Markdown file to compare.

Most async tests use `#[tokio::test(start_paused = true)]`: time is virtual, so sleeps and timeouts
finish instantly and the timing assertions are exact.

## Interview playbook

**How the process usually runs.** Freelance vetting for Solana work at Lemon.io combines a technical
interview (account model, PDAs, CPI, compute units, priority fees, common attacks) with a practice
challenge that includes live coding and a security review of the interviewer's program
([Lemon.io](https://lemon.io/for-developers/solana-developer-jobs/)). Rust teams often let the
candidate explain a short program with the documentation open, because reading docs and trait
bounds is part of the job ([corrode.dev](https://corrode.dev/blog/hiring-rust-engineers/)).
Rounds 1, 3 and 5 of this level train exactly that: explain, then fix.

**AI in interviews.** Policies differ by company, so ask before the interview. Coinbase added "AI
Fluency" signals to its whole engineering loop in March 2026 and runs a repo-based AI round
([AlgoMonster](https://algo.monster/ai-coding-interview/coinbase)); other employers, such as most
investment banks, prohibit AI tools in interviews, and take-homes most often say to use whatever
tools you normally would ([techinterview.org](https://www.techinterview.org/post/3233474911/ai-tool-policy-tracker-tech-companies-2026/)).
Solve each problem here without AI first; then try it with an assistant and practise reviewing its
output, since that is what an AI round grades.

**Explaining a project.** Pick one problem per round and prepare a two-minute story: the
requirement, the design choice and its trade-off, the bug you hit and the test that caught it, and
what you would change with more time. The take-homes (1026-1033) and the capstone (1050) are the
best material because their statements list what reviewers look for.

**Behavioural questions.** Prepare short, true examples for: a production incident and how you
found the cause, a disagreement about a design, a security issue you caught in review, and a
deadline you missed or renegotiated. Answer with the situation, what you did, and the measurable
result.

**Upwork and freelance checklist.**
- A portfolio of two or three finished repositories with a README, tests and CI: a Solana program
  with LiteSVM tests (level 9), a Foundry project with fuzz and invariant tests (level 8) and an
  async Rust service (level 6 or a take-home from this level).
- A short write-up for each one: the problem, the risk you guarded against and the numbers
  (compute units, gas, latency) you measured.
- Proposals that restate the client's requirement, name the risks (signer and owner checks,
  overflow, reentrancy), and say how you will test and deploy.

## Problems

<!-- PROBLEM_TABLE:START -->

| # | Problem | Difficulty | Topics | Source |
| --- | ------- | ---------- | ------ | ------ |
| 1001 | [Move, Borrow or Clone](exercises/p1001_move_borrow_or_clone.md) | Easy | ownership, moves, shared and mutable borrows, `Clone` cost, E0382, E0499, E0502, E0505, E0507 | Original |
| 1002 | [Lifetimes in a Config Parser](exercises/p1002_lifetimes_in_a_config_parser.md) | Medium | lifetimes, zero-copy parsing, lifetime elision, structs that borrow, E0106, E0515, E0597 | Original |
| 1003 | [Generic vs `dyn` Signer](exercises/p1003_generic_vs_dyn_signer.md) | Medium | traits, static vs dynamic dispatch, `impl Trait`, `&dyn Trait`, `Box<dyn Trait + Send>`, dyn compatibility (E0038), extension traits | Original |
| 1004 | [Library vs Application Errors](exercises/p1004_library_vs_app_errors.md) | Medium | `std::error::Error`, `source()`, `From` and `?`, error context, error chains, `downcast_ref`, `Result` without panics | Original |
| 1005 | [Loop to Iterator Rewrite](exercises/p1005_loop_to_iterator_rewrite.md) | Medium | iterator chains, `flat_map`, `filter_map`, `scan`, `reduce`, laziness, custom iterator adapters, extension traits | Original |
| 1006 | [Single-Thread to Multi-Thread Registry](exercises/p1006_single_to_multi_thread_registry.md) | Medium | `Rc`, `RefCell`, `Arc`, `Mutex`, interior mutability, `Send` and `Sync`, observer pattern, never calling callbacks under a lock | Original |
| 1007 | [Send and Sync Compile Fixes](exercises/p1007_send_sync_compile_fixes.md) | Hard | `Send`, `Sync`, auto traits, `Arc`, atomics, trait-object bounds, `Box<dyn Error + Send + Sync>`, E0277 | Original |
| 1008 | [Checked POD Cast](exercises/p1008_checked_pod_cast.md) | Hard | `unsafe`, `slice::from_raw_parts`, alignment, size checks, plain-old-data (`Pod`) marker trait, zero-copy parsing, SAFETY comments | Original |
| 1009 | [Block Template by Fee Rate](exercises/p1009_block_template_by_feerate.md) | Hard | greedy selection, dependency DAG, ancestor packages, exact fee-rate comparison with `u128`, `HashMap` | Original |
| 1010 | [Transaction Dependency Order](exercises/p1010_tx_dependency_order.md) | Medium | topological sort, Kahn's algorithm, `BinaryHeap` with `Reverse`, cycle reporting, thin LeetCode wrapper | [LC 210](https://leetcode.com/problems/course-schedule-ii/) |
| 1011 | [Median Priority Fee Stream](exercises/p1011_median_priority_fee_stream.md) | Hard | two heaps, `BinaryHeap` with `Reverse`, running median, integer rounding without overflow, thin LeetCode wrapper | [LC 295](https://leetcode.com/problems/find-median-from-data-stream/) |
| 1012 | [Sliding Window Max Price](exercises/p1012_sliding_window_max_price.md) | Hard | monotonic deque, `VecDeque`, sliding window, overflow-safe `i128` comparison, thin LeetCode wrapper | [LC 239](https://leetcode.com/problems/sliding-window-maximum/) |
| 1013 | [RPC Method Cooldown Scheduler](exercises/p1013_rpc_method_cooldown_scheduler.md) | Medium | greedy scheduling, frequency counting, `BTreeMap`, rate-limit pacing, lifetimes in a return type, thin LeetCode wrapper | [LC 621](https://leetcode.com/problems/task-scheduler/) |
| 1014 | [Cheapest Bridge Route](exercises/p1014_cheapest_bridge_route.md) | Medium | shortest path with a hop limit, Bellman-Ford layers, deterministic tie-breaking, `Option`, thin LeetCode wrapper | [LC 787](https://leetcode.com/problems/cheapest-flights-within-k-stops/) |
| 1015 | [Token Conversion Rates](exercises/p1015_token_conversion_rates.md) | Medium | graph search, weighted edges, inverse rates, `HashMap` interning, `f64` tolerance, thin LeetCode wrapper | [LC 399](https://leetcode.com/problems/evaluate-division/) |
| 1016 | [Arbitrage Cycle Detection](exercises/p1016_arbitrage_cycle_detection.md) | Hard | Bellman-Ford, negative cycles, logarithms, predecessor walk, `f64` precision, tolerance | Original |
| 1017 | [Merge Exchange Trade Feeds](exercises/p1017_merge_exchange_trade_feeds.md) | Hard | k-way merge, `BinaryHeap` with `Reverse`, struct with a lifetime, input validation with `Result`, thin LeetCode wrapper | [LC 23](https://leetcode.com/problems/merge-k-sorted-lists/) |
| 1018 | [Balance Range Queries](exercises/p1018_balance_range_queries.md) | Medium | Fenwick tree (binary indexed tree), prefix sums, lowest set bit, `i128` deltas, checked transfers, thin LeetCode wrapper | [LC 307](https://leetcode.com/problems/range-sum-query-mutable/) |
| 1019 | [Async RPC Client with Timeout, Retry and an In-Flight Cap](exercises/p1019_async_client_retry_timeout_cap.md) | Medium | `tokio::time::timeout`, `Semaphore`, retry classification, capped exponential backoff, paused test clock, traits with `async` methods | Original |
| 1020 | [Concurrent Nonce Manager](exercises/p1020_concurrent_nonce_manager.md) | Medium | shared state behind a `Mutex`, RAII lease guard with `Drop`, `BTreeSet`, no lock across `.await`, `tokio::spawn`, EVM account nonces | Original |
| 1021 | [Ordered Parallel Block Fetch](exercises/p1021_ordered_parallel_block_fetch.md) | Medium | `JoinSet`, bounded concurrency, reorder buffer (`BTreeMap`), `mpsc` backpressure, error ordering, paused test clock | Original |
| 1022 | [Signer Actor with Oneshot Replies](exercises/p1022_signer_actor_with_oneshot.md) | Medium | actor pattern, `mpsc` plus `oneshot` request/response, `timeout`, cancellation of queued work, no lock across `.await`, `JoinHandle` | Original |
| 1023 | [Cancel-Safe select! Loop](exercises/p1023_cancel_safe_select_loop.md) | Hard | `tokio::select!` in a loop, cancellation safety, `read_exact` vs `read_buf`, state that survives a dropped future, `Interval`, `io::duplex`, paused test clock | Original |
| 1024 | [Broadcast Lag Resync](exercises/p1024_broadcast_lag_resync.md) | Hard | `tokio::sync::broadcast`, `RecvError::Lagged`, snapshot plus sequenced deltas, gap detection, replace-not-merge, order book replica | Original |
| 1025 | [Lease with Fencing Tokens](exercises/p1025_lease_with_fencing_tokens.md) | Hard | TTL lease, strictly increasing fencing tokens, stale-leader writes, `sleep_until`, paused clock and `advance`, `Mutex` outside `.await` | Original |
| 1026 | [Merkle Tree Service Take-Home](exercises/p1026_merkle_tree_service_take_home.md) | Hard | append-only Merkle tree, zero hashes, const generics, `Axum` routes and extractors, `Arc<RwLock<_>>`, `tower` `oneshot` tests, all-or-nothing batch writes | Original |
| 1027 | [Custom Precompile Take-Home](exercises/p1027_custom_precompile_take_home.md) | Hard | EVM precompiles, trait objects, `dyn` registry, gas metering, big-endian `U256` output, error priority | Original |
| 1028 | [Batch Event Indexer Take-Home](exercises/p1028_batch_event_indexer_take_home.md) | Hard | log decoding, event sourcing, reorg handling, undo by inverse events, atomic apply, `BTreeMap`, error enums | Original |
| 1029 | [Block Cache Proxy Take-Home](exercises/p1029_block_cache_proxy_take_home.md) | Hard | LRU cache, cache invalidation, reorg window, async trait with `impl Future`, `Arc<Mutex<_>>` without holding a guard across `.await`, Axum `Path`, `tower` `oneshot` tests | Original |
| 1030 | [Order Matching CLI Take-Home](exercises/p1030_order_matching_cli_take_home.md) | Hard | limit order book, price-time priority, `BTreeMap` of `VecDeque` levels, partial fills, IOC and GFD, text protocol parsing, exact output format | Original |
| 1031 | [Async Frame Parser Take-Home](exercises/p1031_async_frame_parser_take_home.md) | Hard | length-prefixed framing, Tokio `AsyncRead`, partial reads, cancel safety, bounded buffering, sequence numbers with wraparound, error stickiness | Original |
| 1032 | [Withdrawal Pipeline Take-Home](exercises/p1032_withdrawal_pipeline_take_home.md) | Hard | payment state machine, idempotency keys, reserve-then-settle accounting, persist-before-side-effect, crash recovery, ports and fakes (`Store`, `Signer`, `Chain`) | Original |
| 1033 | [Deposit Watcher With Confirmations](exercises/p1033_deposit_watcher_confirmations.md) | Hard | confirmation depth, reorg rollback, idempotent ledger keyed by deposit id, at-least-once block delivery, `HashMap`, error enums, state that survives a restart | Original |
| 1034 | [Review: Fee Math Overflow](exercises/p1034_review_fee_math_overflow.md) | Medium | code review, checked arithmetic, `as` casts, `u128` widening, round-up division, `TryFrom`, money in integers | Original |
| 1035 | [Review: Missing Account Checks](exercises/p1035_review_missing_account_checks.md) | Medium | code review, Solana account validation, signer check, owner check, data matching, type cosplay, atomic failure | Original |
| 1036 | [Review: Dispute State Bugs](exercises/p1036_review_dispute_state_bugs.md) | Medium | code review, state machine, payment engine, disputes and chargebacks, `HashMap`, disjoint field borrows, atomic failure | Original |
| 1037 | [Review: Lock Across Await](exercises/p1037_review_lock_across_await.md) | Hard | code review, async Rust, `std::sync::MutexGuard` across `.await`, `Send` futures, lock ordering, deadlock, reserve-then-compensate | Original |
| 1038 | [Review: Stale State After a Call](exercises/p1038_review_stale_state_after_call.md) | Hard | code review, Solana CPI, stale account data, `reload`, balance deltas, transfer-fee tokens, share accounting | Original |
| 1039 | [Review: Signature Replay](exercises/p1039_review_signature_replay.md) | Medium | code review, signed messages, replay protection, chain id, domain separation, nonces, fixed-width encoding | Original |
| 1040 | [Review: Hot-Path Allocations](exercises/p1040_review_hot_path_allocations.md) | Medium | code review, hot-path allocations, `clone` in loops, reusing buffers, `Vec::clear`, `VecDeque::retain`, `BTreeMap` entries, matching engine | Original |
| 1041 | [Priority Fee Quote](exercises/p1041_priority_fee_quote.md) | Medium | integer math, ceiling division, `u128` intermediates, percentiles, `Result` | Original |
| 1042 | [Compute Budget Refactor](exercises/p1042_compute_budget_refactor.md) | Hard | compute units, PDA derivation cost, bump seeds, logging cost, hashing cost, refactoring against a budget | Original |
| 1043 | [Sandwich Profit Bound](exercises/p1043_sandwich_profit_bound.md) | Hard | constant-product AMM, integer math in `u128`, monotone predicate, binary search, MEV | Original |
| 1044 | [Liquidation Candidate Scan](exercises/p1044_liquidation_candidate_scan.md) | Hard | DeFi lending math, health factor, close factor, fixed-point rounding, `u128`, sorting with ties | Original |
| 1045 | [ERC-20 Approve Race](exercises/p1045_erc20_approve_race.md) | Medium | ERC-20 allowances, front-running, atomic state changes, `BTreeMap`, simulation by cloning | Original |
| 1046 | [PDA Seed Collision Hunt](exercises/p1046_pda_seed_collision_hunt.md) | Hard | PDA seeds, ambiguous concatenation, enumeration, injective encoding, `HashSet` | Original |
| 1047 | [Wallet Tier Rebalancer](exercises/p1047_wallet_tier_rebalancer.md) | Medium | system design in code, hot/warm/cold custody, plan then apply, approvals over a digest, `HashSet`, atomic updates | Original |
| 1048 | [RPC Gateway Design](exercises/p1048_rpc_gateway_design.md) | Hard | system design in code, JSON-RPC 2.0, token bucket, circuit breaker, failover, idempotency, `dyn Trait`, `serde_json::Value` | Original |
| 1049 | [Exchange Double-Entry Ledger](exercises/p1049_exchange_double_entry_ledger.md) | Hard | system design in code, double-entry bookkeeping, idempotency keys, all-or-nothing validation, `HashMap`, audit queries | Original |
| 1050 | [Repo Round Capstone](exercises/p1050_repo_round_capstone.md) | Hard | repo round, bug hunt, feature work, review comment, idempotency, `trait Store`, modules, AI-assisted workflow | Original |

<!-- PROBLEM_TABLE:END -->
