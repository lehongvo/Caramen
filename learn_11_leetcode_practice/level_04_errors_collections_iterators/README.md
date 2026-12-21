# Level 4: Errors, Collections & Iterators (problems 0301-0350)

> Focus: `Result` and `?`, custom error types, `From`, no-panic code, checked arithmetic and
> `TryFrom` casts, iterator adapters, closures, `HashMap`/`BTreeMap`/`HashSet`/`VecDeque`/`BinaryHeap`,
> sorting and `partition_point`, small in-memory systems.

Rust services that touch money and untrusted input must fail with an error and never crash. One
Senior Rust Systems Engineer posting calls the no-panic rule "non-negotiable" ([Parry Labs](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073)),
and data roles ask you to "Parse and transform Solana transaction and account data from Geyser gRPC feeds" ([Keel](https://jobs.solana.com/companies/keel-2-223619e8-bc7d-4566-961e-25fbf15295e3/jobs/60575554-defi-data-engineer)).
That work is `Result`, checked arithmetic, iterators and the standard collections. The problems use
decimal amounts, CSV payment rows, a stablecoin reserve ledger, trades, order books, signatures, slots
and candles; ten of them (in 0337-0347) are LeetCode problems, linked in the table. Each problem's **Real-world context**
section names the job requirement it trains.

## Prerequisites

- Levels 1-3, or chapters 1-10 of [The Rust Book](https://doc.rust-lang.org/book/) (traits and
  generics from [chapter 10](https://doc.rust-lang.org/book/ch10-00-generics.html) are used
  throughout).
- Read [Book chapter 9](https://doc.rust-lang.org/book/ch09-00-error-handling.html) before problem
  0301, [13.2](https://doc.rust-lang.org/book/ch13-02-iterators.html) before 0313,
  [8.3](https://doc.rust-lang.org/book/ch08-03-hash-maps.html) before 0314 and
  [13.1](https://doc.rust-lang.org/book/ch13-01-closures.html) before 0330.

## What you will practice

- Errors as values: `Result`, `?`, `Option`, custom error enums, `Display`, `From`, `Error::source`:
  [Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html),
  [`std::error::Error`](https://doc.rust-lang.org/std/error/trait.Error.html),
  [`From`](https://doc.rust-lang.org/std/convert/trait.From.html).
- No-panic code on untrusted input: `slice::get`, `first_chunk`, `split_first_chunk`, errors that
  carry a position: [Book 9.3](https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html),
  [slice methods](https://doc.rust-lang.org/std/primitive.slice.html).
- Checked integer math, `u128` intermediates, rounding direction, fixed-point money and `TryFrom`
  casts: [`u64` methods](https://doc.rust-lang.org/std/primitive.u64.html),
  [`TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html).
- Iterator pipelines: `filter`, `map`, `fold`, `scan`, `windows`, `flat_map`, `collect` into a
  `Result`: [Book 13.2](https://doc.rust-lang.org/book/ch13-02-iterators.html),
  [`Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html).
- Closures and custom iterators: `Fn`, `FnMut`, `FnOnce`, `Peekable`, extension traits, lazy
  evaluation: [Book 13.1](https://doc.rust-lang.org/book/ch13-01-closures.html),
  [`FnMut`](https://doc.rust-lang.org/std/ops/trait.FnMut.html),
  [`Peekable`](https://doc.rust-lang.org/std/iter/struct.Peekable.html).
- `HashMap`, `HashSet` and the entry API for grouping, counting and deduplicating:
  [Book 8.3](https://doc.rust-lang.org/book/ch08-03-hash-maps.html),
  [`Entry`](https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html),
  [`HashSet`](https://doc.rust-lang.org/std/collections/struct.HashSet.html).
- `BTreeMap`, `VecDeque` and `BinaryHeap` with `Reverse`, used to build caches, schedulers and order
  backlogs: [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html),
  [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html),
  [`BinaryHeap`](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html).
- Sorting and binary search: `sort_by`, `Ordering::then_with`, `sort_by_cached_key`,
  `partition_point`: [`Ordering`](https://doc.rust-lang.org/std/cmp/enum.Ordering.html),
  [slice methods](https://doc.rust-lang.org/std/primitive.slice.html).

## Roadmap

| Problems | Theme |
| -------- | ----- |
| 0301-0308 | Errors without panics: fixed-point parsing, `?`, `Display` + `Error`, `From`, `source()`, `Option` vs `Result`, `collect` into `Result`, no-panic indexing |
| 0309-0312 | Money arithmetic: `checked_*`, multiply before divide, rounding direction, `TryFrom` casts |
| 0313-0325 | Iterators and collections: adapters, `HashMap`/`entry`, `BTreeMap`, `HashSet`, `VecDeque`, `BinaryHeap`, `fold`/`scan`, `windows`, `flat_map`, multi-key sort, `partition_point` |
| 0326-0331 | Custom iterators and closures: pagination, `Peekable`, batching, lazy input, `Fn`/`FnMut`/`FnOnce`, `sort_by_cached_key` |
| 0332-0336 | Take-home style tasks: payment engine, CSV rows with line errors, ledger reconciliation, matching fills to orders |
| 0337-0347 | LeetCode design and heap problems: time-based store, snapshot array, a stablecoin reserve ledger (original), accounts merge, top-k, meeting rooms, TTL, LRU and LFU caches, stock price with corrections, order backlog |
| 0348-0350 | Original designs: leaderboard, signature index by account, OHLCV candles |

## How to work on a problem

```bash
cd learn_11_leetcode_practice/level_04_errors_collections_iterators

cargo test practice::p0301      # run the tests for the problem you are solving
cargo test solutions::p0301     # run the tests against the reference solution
```

1. Read the statement in `exercises/` (click a problem in the table below).
2. Write your code in the file with the same name in `src/practice/`: replace each `todo!(...)`. **Do not edit the tests.**
3. Run `cargo test practice::pNNNN` until every test passes.
4. Open the **Answer** section at the bottom of the Markdown file to compare.

## Problems

<!-- PROBLEM_TABLE:START -->

| # | Problem | Difficulty | Topics | Source |
| --- | ------- | ---------- | ------ | ------ |
| 0301 | [Parse a Decimal Amount into Fixed-Point](exercises/p0301_parse_decimal_amount.md) | Medium | `Result`, custom error enum, `str::split_once`, `checked_mul`, fixed-point money, no `f64` | Original |
| 0302 | [Config Lines with the `?` Operator](exercises/p0302_config_lines_with_question_mark.md) | Easy | `Result`, `?` operator, `ok_or`, `map_err`, `split_once`, `rsplit_once`, `lines` | Original |
| 0303 | [A Custom Error Type with `Display` and `Error`](exercises/p0303_custom_parse_error.md) | Easy | error enum, `impl Display`, `impl std::error::Error`, `Box<dyn Error>`, slice patterns | Original |
| 0304 | [`From` Impls that Make `?` Convert Errors](exercises/p0304_from_impls_for_error_conversion.md) | Medium | `From`, `?` operator conversion, `ParseIntError`, `Utf8Error`, application error enum | Original |
| 0305 | [Walk the `source()` Chain of an Error](exercises/p0305_error_source_chain.md) | Medium | `Error::source`, `dyn Error`, `iter::successors`, `downcast_ref`, error context | Original |
| 0306 | [Option or Result?](exercises/p0306_option_or_result.md) | Easy | `Option` vs `Result`, `ok_or_else`, `?` on both, `checked_sub`, `Result<Option<_>, _>` | Original |
| 0307 | [Collect into a `Result`, or Partition the Good from the Bad](exercises/p0307_collect_and_partition_results.md) | Medium | `collect::<Result<Vec<_>, _>>`, `partition`, `flatten` on `Result`, `filter_map`, iterator adapters | Original |
| 0308 | [Decode an Instruction Without Panicking](exercises/p0308_no_panic_indexing.md) | Medium | `slice::get`, `first_chunk`, `split_first_chunk`, `from_le_bytes`, `?` on `Option`, no-panic code | Original |
| 0309 | [Checked Fee Math with a `MathError`](exercises/p0309_checked_fee_math.md) | Medium | `checked_mul`, `checked_div`, `checked_add`, `checked_sub`, `ok_or`, `try_fold`, error enum | Original |
| 0310 | [Multiply Before Divide](exercises/p0310_multiply_before_divide.md) | Easy | `u128` intermediates, overflow, order of integer operations, `checked_add`, `u64::try_from` | Original |
| 0311 | [Rounding Direction](exercises/p0311_rounding_direction.md) | Medium | rounding down vs up, `u128::div_ceil`, `enum` parameters, basis points, invariants | Original |
| 0312 | [Narrowing Casts with TryFrom](exercises/p0312_narrowing_casts_with_try_from.md) | Medium | `as` truncation, `TryFrom`/`try_from`, `usize`, `checked_add`, `slice::get`, `to_le_bytes` | Original |
| 0313 | [Volume by Token Pipeline](exercises/p0313_volume_by_token_pipeline.md) | Easy | iterator adapters, `filter`, `map`, `sum`, `fold`, `reduce`, ties in `max_by_key`, explicit lifetimes | Original |
| 0314 | [Group Trades by User](exercises/p0314_group_trades_by_user.md) | Medium | `HashMap`, grouping with `entry`, borrowed keys and values, unordered iteration, `sort_by` with tie-breaks | Original |
| 0315 | [Entry API Counters](exercises/p0315_entry_api_counters.md) | Medium | `HashMap::entry`, `or_insert`, `and_modify`, counters, keep-first vs keep-last, borrowed keys | Original |
| 0316 | [Ordered Balances with BTreeMap](exercises/p0316_ordered_balances_btreemap.md) | Medium | `BTreeMap`, sorted iteration, `FromIterator`, range queries, `Bound`, prefix scans | Original |
| 0317 | [Unique Signers with HashSet](exercises/p0317_unique_signers_hashset.md) | Medium | `HashSet`, membership tests, `insert` returning `bool`, set intersection, `flat_map`, explicit lifetimes | Original |
| 0318 | [Moving Average over a Price Window](exercises/p0318_moving_average_vecdeque.md) | Easy | `VecDeque`, sliding window, `push_back` / `pop_front`, running sum, `u128` accumulator | Original |
| 0319 | [Top K Tokens by Volume](exercises/p0319_top_k_tokens_binary_heap.md) | Medium | `BinaryHeap`, `Reverse`, min-heap of size K, tuple ordering, tie-breaking | Original |
| 0320 | [Running Balance with `fold` and `scan`](exercises/p0320_running_balance_scan.md) | Medium | `Iterator::fold`, `Iterator::scan`, tuple accumulator, early termination, `checked_add_signed` | Original |
| 0321 | [Price Changes with `windows` and `zip`](exercises/p0321_price_changes_with_windows.md) | Medium | `slice::windows`, `Iterator::zip`, `skip`, aligned series, `windows(0)` panic | Original |
| 0322 | [Flatten Block Instructions](exercises/p0322_flatten_block_instructions.md) | Medium | `flat_map`, nested iterators, `move` closures, `enumerate`, borrowed output rows | Original |
| 0323 | [Dedup Events by Key](exercises/p0323_dedup_events_by_key.md) | Medium | `HashSet::insert`, stateful `filter`, generic key closure, borrowed keys, lifetimes | Original |
| 0324 | [Order the Mempool by Fee, then Arrival Time](exercises/p0324_sort_by_fee_then_time.md) | Medium | `sort_by`, `Ordering::then` / `then_with`, multi-key sort, tie-breaking, EIP-1559 priority fee | Original |
| 0325 | [First Transaction at or after a Slot](exercises/p0325_first_tx_at_or_after_slot.md) | Medium | `slice::partition_point`, binary search, duplicates in sorted data, half-open ranges | Original |
| 0326 | [Paginating Iterator](exercises/p0326_paginating_iterator.md) | Medium | custom `Iterator`, lazy evaluation, page cursors, `VecDeque`, `NonZeroUsize` | Original |
| 0327 | [Peekable Tokenizer](exercises/p0327_peekable_tokenizer.md) | Medium | `Peekable`, `char_indices`, `next_if`, lexing, error enums with positions, `u64` overflow | Original |
| 0328 | [Batch Iterator](exercises/p0328_batch_iterator.md) | Medium | iterator adapters, extension traits, blanket `impl`, `by_ref`, `Write::write_all`, `NonZeroUsize` | Original |
| 0329 | [Lazy Large Input](exercises/p0329_lazy_large_input.md) | Medium | lazy iterator chains, `filter_map`, `take`, `min_by_key`, `Reverse`, `IntoIterator`, `AsRef<str>`, constant memory | Original |
| 0330 | [Closure Capture Modes](exercises/p0330_closure_capture_modes.md) | Medium | closures, `Fn`, `FnMut`, `FnOnce`, `move`, `impl Fn` return types, `Box<dyn FnMut>`, static vs dynamic dispatch | Original |
| 0331 | [Sort by Cached Key](exercises/p0331_sort_by_cached_key.md) | Medium | `sort_by_cached_key`, `sort_by_key`, `Reverse`, stable sort, `Option` ordering, `FnMut` callbacks | Original |
| 0332 | [Payment Engine, Part 1: Deposits and Withdrawals](exercises/p0332_payment_engine_deposits_withdrawals.md) | Medium | fixed-point money, `checked_add`/`checked_sub`, `BTreeMap`, `HashSet`, `BufRead::lines`, error enums, no-panic state changes | Original |
| 0333 | [Payment Engine, Part 2: Disputes, Resolves, Chargebacks](exercises/p0333_payment_engine_disputes.md) | Hard | state machine, error priority, `HashMap::get_mut`, disjoint field borrows, checked arithmetic, no-panic lookups, account locking | Original |
| 0334 | [CSV Rows with Line Errors](exercises/p0334_csv_rows_with_line_errors.md) | Medium | `Result`, custom error enum, `Display`, `map_err`, `str::lines`, `enumerate`, `impl Iterator` | Original |
| 0335 | [Reconcile Two Ledgers](exercises/p0335_reconcile_two_ledgers.md) | Medium | `BTreeMap`, `entry` API, `Option` totals, `u128` sums, `filter_map`, sorted output | Original |
| 0336 | [Match Fills to Orders](exercises/p0336_match_fills_to_orders.md) | Medium | `HashMap<&str, _>`, `HashSet`, `Ordering`, `get_mut`, order reconciliation, widening `u32` to `u64` | Original |
| 0337 | [Time Based Key-Value Store](exercises/p0337_time_based_key_value_store.md) | Medium | `HashMap`, `entry().or_default()`, `Vec` of versions, `partition_point` (binary search), `Default` | [LC 981](https://leetcode.com/problems/time-based-key-value-store/) |
| 0338 | [Snapshot Array](exercises/p0338_snapshot_array.md) | Medium | copy-on-write history, per-index `Vec` of versions, `partition_point`, `last_mut`, struct state | [LC 1146](https://leetcode.com/problems/snapshot-array/) |
| 0339 | [Stablecoin Reserve Ledger](exercises/p0339_stablecoin_reserve_ledger.md) | Medium | `Result` for every rejection, `BTreeMap`, `VecDeque` FIFO queue, `checked_add`, `impl Iterator` return, sorting with `Reverse`, report building | Original |
| 0340 | [Accounts Merge](exercises/p0340_accounts_merge.md) | Medium | union-find (disjoint sets), `HashMap` entry API, `BTreeSet` for sorted unique values, grouping by root | [LC 721](https://leetcode.com/problems/accounts-merge/) |
| 0341 | [K Closest Points to Origin](exercises/p0341_k_closest_points_to_origin.md) | Medium | `BinaryHeap` as a bounded max-heap, top-k selection, squared distance, widening to `i64` | [LC 973](https://leetcode.com/problems/k-closest-points-to-origin/) |
| 0342 | [Meeting Rooms III](exercises/p0342_meeting_rooms_iii.md) | Hard | two `BinaryHeap`s, `Reverse` for min-heaps, event simulation, sorting by start time, widening to `i64` | [LC 2402](https://leetcode.com/problems/meeting-rooms-iii/) |
| 0343 | [Design Authentication Manager](exercises/p0343_design_authentication_manager.md) | Medium | TTL expiry, `HashMap`, `BTreeMap` ordered by expiry, lazy eviction, class design | [LC 1797](https://leetcode.com/problems/design-authentication-manager/) |
| 0344 | [LRU Cache](exercises/p0344_lru_cache.md) | Medium | `HashMap`, doubly linked list in a `Vec` (arena indices), sentinel node, eviction policy, design | [LC 146](https://leetcode.com/problems/lru-cache/) |
| 0345 | [LFU Cache](exercises/p0345_lfu_cache.md) | Hard | `HashMap`, `BTreeMap` as a priority index, composite keys, eviction policy, design | [LC 460](https://leetcode.com/problems/lfu-cache/) |
| 0346 | [Stock Price Fluctuation](exercises/p0346_stock_price_fluctuation.md) | Medium | `BTreeMap`, multiset of prices, corrections to earlier records, `derive(Default)`, design | [LC 2034](https://leetcode.com/problems/stock-price-fluctuation/) |
| 0347 | [Number of Orders in the Backlog](exercises/p0347_number_of_orders_in_the_backlog.md) | Medium | `BinaryHeap`, `Reverse`, `PeekMut`, order matching, price priority, modular arithmetic | [LC 1801](https://leetcode.com/problems/number-of-orders-in-the-backlog/) |
| 0348 | [Leaderboard Top N](exercises/p0348_leaderboard_top_n.md) | Medium | `BTreeSet` with a composite key, `Reverse`, keeping two indexes in sync, tie-breaking, design | Original |
| 0349 | [Index Signatures by Account](exercises/p0349_index_signatures_by_account.md) | Medium | secondary index, `HashMap` of `BTreeMap`, range queries, idempotent ingestion, `u64` slots | Original |
| 0350 | [OHLCV Candles from Trades](exercises/p0350_ohlcv_candles_from_trades.md) | Medium | time bucketing, `BTreeMap` with `entry`, ordering by `(timestamp, sequence)`, gap filling, market data | Original |

<!-- PROBLEM_TABLE:END -->
