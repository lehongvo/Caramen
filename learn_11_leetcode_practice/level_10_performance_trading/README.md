# Level 10: Performance, Systems & Trading Engines (problems 0901-0950)

> Focus: benchmarks and latency percentiles, memory layout (`#[repr(C)]`, cache lines), arenas and
> pools, `unsafe` and FFI, lock-free queues (`UnsafeCell`, atomics), `macro_rules!`, zero-copy
> FIX and binary parsing, order books, matching, risk checks, perpetual futures (funding rate,
> mark price, auto-deleveraging), journals and replay.

Low-latency and exchange teams ask for systems skills that go beyond safe application code. A
trading-execution posting asks for "lock-free queues, memory layout, zero-copy message handling" ([Blockchain.com](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)),
and an on-chain exchange role is about building an "on-chain order book and matching engine in Rust" ([Startale](https://startale.com/en/career/4922565008?gh_jid=4922565008)).
All 50 problems are original and use data from that domain: nanosecond timings, FIX and binary
market-data messages, order flow, fills, price ticks and perpetual positions. Each problem's **Real-world context**
section names the job requirement it trains.

## Prerequisites

- Levels 2 to 5: ownership and `Drop` (level 2), traits and newtypes (level 3), collections and
  error handling (level 4), threads and atomics (level 5), or the matching chapters of
  [The Rust Book](https://doc.rust-lang.org/book/).
- Read [Book 20.1](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html) (unsafe Rust) before
  problem 0913, [Book 20.5](https://doc.rust-lang.org/book/ch20-05-macros.html) (macros) before
  0923 and the [Nomicon chapter on atomics](https://doc.rust-lang.org/nomicon/atomics.html) before
  0920.
- Later problems reuse the reference solution of the problem they build on (`use crate::solutions::...`,
  for example the order-book problems from 0937 on), so each problem can be done on its own.

## What you will practice

- Benchmarks and tail latency, with an injected clock so the arithmetic is testable:
  [`std::time::Instant`](https://doc.rust-lang.org/std/time/struct.Instant.html),
  [`std::hint::black_box`](https://doc.rust-lang.org/std/hint/fn.black_box.html).
- Memory layout, padding and false sharing:
  [Reference: type layout](https://doc.rust-lang.org/reference/type-layout.html),
  [`mem::offset_of!`](https://doc.rust-lang.org/std/mem/macro.offset_of.html),
  [`thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html).
- Arenas, object pools, small-string optimization and const-generic buffers:
  [`std::alloc`](https://doc.rust-lang.org/std/alloc/index.html),
  [Reference: const generics](https://doc.rust-lang.org/reference/items/generics.html#const-generics).
- `unsafe`, raw pointers, `MaybeUninit` and safe wrappers with `// SAFETY:` proofs:
  [The Nomicon](https://doc.rust-lang.org/nomicon/),
  [`MaybeUninit`](https://doc.rust-lang.org/std/mem/union.MaybeUninit.html),
  [`slice::from_raw_parts_mut`](https://doc.rust-lang.org/std/slice/fn.from_raw_parts_mut.html).
- FFI with `extern "C"`, `CStr` and callbacks (the libc functions are already linked by `std`, no
  crate is needed):
  [Nomicon: FFI](https://doc.rust-lang.org/nomicon/ffi.html),
  [`CStr`](https://doc.rust-lang.org/std/ffi/struct.CStr.html).
- Lock-free queues with `UnsafeCell` and atomic memory orderings:
  [`UnsafeCell`](https://doc.rust-lang.org/std/cell/struct.UnsafeCell.html),
  [`Ordering`](https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html).
- Declarative macros with repetition and item generation:
  [Book 20.5](https://doc.rust-lang.org/book/ch20-05-macros.html),
  [Reference: macros by example](https://doc.rust-lang.org/reference/macros-by-example.html).
- Perpetual futures: funding rate from the premium index, a mark price that survives a thin book,
  and the auto-deleveraging queue once the insurance fund is spent:
  [`i128`](https://doc.rust-lang.org/std/primitive.i128.html),
  [`i128::div_euclid`](https://doc.rust-lang.org/std/primitive.i128.html#method.div_euclid).
- Zero-copy FIX and binary frame parsing, then order books and matching engines:
  [`str::split_once`](https://doc.rust-lang.org/std/primitive.str.html#method.split_once),
  [RFC 6455](https://datatracker.ietf.org/doc/html/rfc6455),
  [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html).

## Roadmap

| Problems | Theme |
| -------- | ----- |
| 0901-0904 | Measuring: benchmark harness, latency histogram, tail percentiles, allocation-free hot paths |
| 0905-0912 | Memory layout and allocators: SoA vs AoS, `repr(C)` padding, false sharing, bump arena, allocator, object pool, inline string, const generics |
| 0913-0922 | `unsafe`, FFI and queues: raw pointers, `split_at_mut`, `MaybeUninit`, a tiny `Vec`, `extern "C"`, ring buffer, lock-free SPSC queue, seqlock; then the perpetual funding rate |
| 0923-0927 | Declarative macros and perpetual risk: macro basics, mark price, auto-deleveraging queue, instruction dispatch, `require!` |
| 0928-0936 | Zero-copy parsing and market data: message views, FIX, binary frames, sequence gaps, WebSocket header, L2 deltas, price ticks |
| 0937-0942 | Order book and matching: price levels, price-time priority, limit and market orders, O(1) cancel, IOC / FOK / post-only |
| 0943-0950 | Exchange core: self-trade prevention, risk checks, margin, depth snapshots, replay, market maker quotes, throughput benchmark, capstone |

## How to work on a problem

```bash
cd learn_11_leetcode_practice/level_10_performance_trading

cargo test practice::p0901      # run the tests for the problem you are solving
cargo test solutions::p0901     # run the tests against the reference solution
cargo test --release practice::p0949   # the benchmark-style problem, with optimisations
```

1. Read the statement in `exercises/` (click a problem in the table below).
2. Write your code in the file with the same name in `src/practice/`: replace each `todo!(...)`. **Do not edit the tests.**
3. Run `cargo test practice::pNNNN` until every test passes.
4. Open the **Answer** section at the bottom of the Markdown file to compare.

## Problems

<!-- PROBLEM_TABLE:START -->

| # | Problem | Difficulty | Topics | Source |
| --- | ------- | ---------- | ------ | ------ |
| 0901 | [Benchmark Harness](exercises/p0901_benchmark_harness.md) | Easy | `Instant`, warm-up runs, injected clock, `black_box`, min / median / mean of samples | Original |
| 0902 | [Latency Histogram](exercises/p0902_latency_histogram.md) | Medium | log-linear buckets, `ilog2`, shifts and masks, fixed-size counters, merging histograms | Original |
| 0903 | [Tail Percentiles](exercises/p0903_tail_percentiles.md) | Medium | nearest-rank percentiles, integer ceiling division, p50 / p99 / p99.9, reading percentiles from a histogram | Original |
| 0904 | [Allocation-Free Hot Path](exercises/p0904_allocation_free_hot_path.md) | Medium | heap allocations in loops, `fmt::Write` into a reused `String`, `Vec`-free parsing, `HashMap::get_mut` before `insert` | Original |
| 0905 | [Struct of Arrays vs Array of Structs](exercises/p0905_soa_vs_aos.md) | Medium | array-of-structs vs struct-of-arrays, cache locality, columns that stay in sync, `swap_remove`, `size_of_val` | Original |
| 0906 | [`repr(C)` Alignment and Padding](exercises/p0906_repr_c_alignment_padding.md) | Medium | `#[repr(C)]` layout, alignment, padding bytes, field reordering, `size_of`, `offset_of!` | Original |
| 0907 | [False Sharing and Padding](exercises/p0907_false_sharing_padding.md) | Medium | false sharing, cache lines, `#[repr(align(64))]`, sharded atomic counters, `Ordering::Relaxed`, `thread::scope` | Original |
| 0908 | [Bump Arena](exercises/p0908_bump_arena.md) | Medium | bump allocation, alignment arithmetic, checked arithmetic, handles instead of references, checkpoints and rollback | Original |
| 0909 | [Design Memory Allocator](exercises/p0909_design_memory_allocator.md) | Medium | first-fit allocation, fragmentation, run scanning, `slice::fill`, owner ids per unit | [LC 2502](https://leetcode.com/problems/design-memory-allocator/) |
| 0910 | [An Object Pool with a Free List](exercises/p0910_object_pool_free_list.md) | Medium | object pool, free list, generational handles, `Vec`, `enum` slots, allocation control | Original |
| 0911 | [An Inline Small String](exercises/p0911_inline_small_string.md) | Medium | small-string optimization, `enum` layout, fixed `[u8; N]` buffer, `String` spill, cache locality | Original |
| 0912 | [A Fixed-Capacity Buffer with a Const Generic](exercises/p0912_const_generic_buffer.md) | Medium | const generics `<const N: usize>`, inline arrays, monomorphization, `copy_within`, `partition_point` | Original |
| 0913 | [Raw Pointer Basics](exercises/p0913_raw_pointer_basics.md) | Medium | raw pointers `*const T` / `*mut T`, `unsafe fn`, `ptr.add`, `read`, `write`, `as_ref`, `# Safety` docs, safe wrappers | Original |
| 0914 | [A Safe `split_at_mut`](exercises/p0914_safe_split_at_mut.md) | Hard | safe abstraction over `unsafe`, `slice::from_raw_parts_mut`, aliasing XOR mutability, disjoint `&mut`, `// SAFETY:` proofs | Original |
| 0915 | [Initialize an Array In Place with `MaybeUninit`](exercises/p0915_maybeuninit_array.md) | Hard | `MaybeUninit<T>`, uninitialized memory, drop guard, panic safety, `Infallible`, const generics | Original |
| 0916 | [A Tiny `Vec` on Top of `std::alloc`](exercises/p0916_tiny_vec_with_alloc.md) | Hard | `std::alloc` (`alloc`, `realloc`, `dealloc`, `Layout`), `NonNull<T>`, `PhantomData`, `ptr::read` / `ptr::write`, `Drop`, zero-sized types | Original |
| 0917 | [Call C `strlen` Through FFI](exercises/p0917_ffi_libc_strlen.md) | Medium | FFI, `unsafe extern "C"`, `CStr` / `CString`, NUL termination, `*const c_char`, safe wrappers, `NulError` | Original |
| 0918 | [Expose a Rust Callback to C](exercises/p0918_ffi_extern_c_callback.md) | Medium | `extern "C" fn`, function pointers, `qsort`, `c_void`, trampolines, `FnMut` behind a `*mut c_void` | Original |
| 0919 | [A Ring Buffer on `UnsafeCell`](exercises/p0919_unsafe_cell_ring_buffer.md) | Medium | `UnsafeCell`, `MaybeUninit`, interior mutability, ring buffer, invariants, `Drop` for raw storage | Original |
| 0920 | [A Lock-Free SPSC Queue](exercises/p0920_lock_free_spsc_queue.md) | Hard | atomics, `Ordering::{Acquire, Release, Relaxed}`, single-producer single-consumer, `unsafe impl Sync`, `UnsafeCell`, `MaybeUninit` | Original |
| 0921 | [A Seqlock for Fast Readers](exercises/p0921_seqlock.md) | Hard | seqlock, `AtomicU64`, `fence`, `Ordering::{Acquire, Release, Relaxed}`, single writer, const generics | Original |
| 0922 | [Perpetual Funding Rate](exercises/p0922_perp_funding_rate.md) | Medium | perpetual futures, funding rate, premium index, fixed-point `i64`/`i128`, `clamp`, rounding direction, checked arithmetic | Original |
| 0923 | [First `macro_rules!` Macros](exercises/p0923_macro_rules_basics.md) | Easy | `macro_rules!`, fragment specifiers `expr` and `ident`, `stringify!`, hygiene, several arms | Original |
| 0924 | [Mark Price from the Index](exercises/p0924_mark_price_from_index.md) | Medium | perpetual futures, mark price, median, moving average of the basis, stale feeds, fixed-point `i128`, `div_euclid` | Original |
| 0925 | [Auto-Deleveraging Queue](exercises/p0925_auto_deleveraging_queue.md) | Hard | perpetual futures, auto-deleveraging (ADL), insurance fund waterfall, exact fraction comparison, `u128`, checked arithmetic, `sort_by` | Original |
| 0926 | [An Anchor-Style Instruction Dispatch Macro](exercises/p0926_macro_instruction_dispatch.md) | Medium | `macro_rules!`, repetition `$(...),+`, fragment specifiers, `stringify!`, discriminators, slice patterns | Original |
| 0927 | [The `require!` Macro](exercises/p0927_macro_require.md) | Medium | `macro_rules!`, early `return` from a macro, `Into`, evaluating macro arguments once, `Result` | Original |
| 0928 | [A Zero-Copy Order Message View](exercises/p0928_zero_copy_message_view.md) | Medium | zero-copy parsing, lifetimes, `from_le_bytes`, fixed layouts, unaligned fields, `as_chunks` | Original |
| 0929 | [Parse FIX Tag=Value Messages](exercises/p0929_fix_tag_value_parse.md) | Medium | `split_once`, `rsplit_once`, borrowed fields, `collect::<Result<Vec<_>, _>>`, error priority | Original |
| 0930 | [FIX BodyLength and CheckSum](exercises/p0930_fix_checksum_body_length.md) | Medium | byte-level parsing, `wrapping_add`, `strip_prefix`, `Option` chains, error priority, UTF-8 byte length | Original |
| 0931 | [Binary Market Data Frames](exercises/p0931_binary_market_data_frames.md) | Hard | length-prefixed framing, partial reads, big-endian decoding, `HashMap` entry API, error priority | Original |
| 0932 | [Sequence Gap Detection and Replay Requests](exercises/p0932_sequence_gap_recovery.md) | Medium | `BTreeMap`, `RangeInclusive`, generics, in-order delivery, gap detection | Original |
| 0933 | [Design an Ordered Stream](exercises/p0933_design_an_ordered_stream.md) | Easy | design, reorder buffer, `Vec<Option<String>>`, `Option::take`, amortised cost | [LC 1656](https://leetcode.com/problems/design-an-ordered-stream/) |
| 0934 | [WebSocket Frame Header](exercises/p0934_websocket_frame_header.md) | Medium | bit masks, big-endian integers, `Result` error enums, streaming parsers, slice patterns | Original |
| 0935 | [L2 Book From Deltas](exercises/p0935_l2_book_from_deltas.md) | Medium | `BTreeMap`, snapshot plus incremental updates, sequence numbers, idempotent replay, `Result` | Original |
| 0936 | [Fixed-Point Price Ticks](exercises/p0936_fixed_point_price_ticks.md) | Medium | fixed-point decimals, checked arithmetic, `u128` intermediates, rounding modes, `Result` error enums | Original |
| 0937 | [Order Book Levels With BTreeMap](exercises/p0937_order_book_levels_btreemap.md) | Medium | `BTreeMap`, ordered iteration, range queries, invariants (no empty levels), `checked_sub` | Original |
| 0938 | [Price-Time Priority](exercises/p0938_price_time_priority.md) | Medium | `VecDeque`, FIFO queues inside a `BTreeMap`, partial fills, `front_mut` | Original |
| 0939 | [Limit Order Matching](exercises/p0939_limit_order_matching.md) | Medium | matching loop, crossing the spread, price improvement, resting the remainder, `while` with `let ... else` | Original |
| 0940 | [Market Orders And Partial Fills](exercises/p0940_market_order_partial_fills.md) | Medium | walking the book, partial fills, budget-limited buys, integer division, `u128` accumulators | Original |
| 0941 | [Constant-Time Cancel](exercises/p0941_constant_time_cancel.md) | Hard | slab allocation with a free list, index-based doubly linked list, `HashMap` order index, cancel/replace priority rules, invariants | Original |
| 0942 | [IOC, FOK And Post-Only Orders](exercises/p0942_ioc_fok_post_only.md) | Hard | time-in-force rules, enum dispatch, pre-trade checks without mutation, atomic accept/reject, `Iterator::take_while` | Original |
| 0943 | [Self-Trade Prevention](exercises/p0943_self_trade_prevention.md) | Medium | order book, price-time priority, self-trade prevention, `BTreeMap`, `VecDeque`, `Entry` API | Original |
| 0944 | [Risk Checks and a Kill Switch](exercises/p0944_risk_checks_kill_switch.md) | Medium | pre-trade risk, checked arithmetic, widening casts, `HashMap::entry`, error priority, state machine | Original |
| 0945 | [Margin and Liquidation Price](exercises/p0945_margin_and_liquidation_price.md) | Hard | perpetual futures, margin, fixed-point basis points, checked arithmetic, `u128`/`i128`, rounding direction | Original |
| 0946 | [L2 Depth Snapshot](exercises/p0946_l2_depth_snapshot.md) | Medium | market data, L2 aggregation, `BTreeMap` ordering, `Entry` API, snapshot diff | Original |
| 0947 | [Journal and Replay](exercises/p0947_journal_and_replay.md) | Hard | write-ahead journal, binary framing, CRC-32, little-endian encoding, torn writes, deterministic replay, `split_first_chunk` | Original |
| 0948 | [Market Maker Quotes](exercises/p0948_market_maker_quotes.md) | Medium | market making, inventory skew, integer rounding (floor and ceil), `i128` checked arithmetic, post-only clamp, `div_euclid` | Original |
| 0949 | [Matching Throughput Benchmark](exercises/p0949_matching_throughput_benchmark.md) | Medium | benchmarking, injected clock, nearest-rank percentiles, throughput, warm-up, `u128` arithmetic | Original |
| 0950 | [Exchange Core Capstone](exercises/p0950_exchange_core_capstone.md) | Hard | system design, text protocol parsing, pipeline composition, write-ahead journal, risk reservation, market data feed, deterministic replay | Original |

<!-- PROBLEM_TABLE:END -->
