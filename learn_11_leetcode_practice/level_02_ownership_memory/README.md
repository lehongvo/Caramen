# Level 2: Ownership & Memory Management (problems 0101-0150)

> Focus: moves, `Copy` vs `Clone`, borrowing, slices, borrow-checker fixes, lifetimes, `Drop` and
> RAII guards, `Box`, `Rc`, `RefCell`, `Weak`, `Cow`.

Every Rust job checks this level. Job descriptions ask for "Strong Rust programming skills,
including ownership, borrowing, and lifetimes" ([Upwork, 2026](https://www.upwork.com/freelance-jobs/apply/Rust-Blockchain-Engineer-Verification-Escrow-Marketplace_~022113633810982208774/))
and "zero-copy message handling" ([Blockchain.com](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)),
and interviews ask you to fix code the borrow checker rejects. All 50 problems are original and use
data from real systems: Solana accounts and lamports, transactions, order books, log lines and
network frames. Each problem's **Real-world context** section names the job requirement it trains.

## Prerequisites

- Level 1, plus these parts of [The Rust Book](https://doc.rust-lang.org/book/) that level 1 does not
  cover: [chapters 5](https://doc.rust-lang.org/book/ch05-00-structs.html) and
  [6](https://doc.rust-lang.org/book/ch06-00-enums.html) (structs, enums),
  [chapter 8](https://doc.rust-lang.org/book/ch08-00-common-collections.html) (`Vec`, `String`, `HashMap`),
  [9.1-9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html) (`Result` and `?`)
  and [13.1-13.2](https://doc.rust-lang.org/book/ch13-01-closures.html) (closures and iterators).
- Read [Book chapter 4](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html) before
  problem 0101, [10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html) before 0106 and
  [chapter 15](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html) before 0137.

## What you will practice

- Moves, `Copy` and `Clone`, references and the borrowing rules:
  [Book 4.1](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html),
  [4.2](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html).
- Slices and zero-copy parsing: [Book 4.3](https://doc.rust-lang.org/book/ch04-03-slices.html).
- Fixing borrow-checker errors E0499, E0502, E0382 and E0515:
  [error code index](https://doc.rust-lang.org/error_codes/error-index.html).
- Lifetime annotations, elision and structs that borrow:
  [Book 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html),
  [Reference: lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html).
- `Box`, `Drop`, `Rc`, `RefCell`, `Weak`:
  [Book chapter 15](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html).
- `Cow`, `mem::take`, `mem::swap` and `mem::replace`:
  [`std::borrow::Cow`](https://doc.rust-lang.org/std/borrow/enum.Cow.html),
  [`std::mem`](https://doc.rust-lang.org/std/mem/index.html).

## Roadmap

| Problems | Theme |
| -------- | ----- |
| 0101-0110 | Moves, `Copy` vs `Clone`, `&` and `&mut`, `Option::take`, `mem::swap`, `&str` vs `String` |
| 0111-0122 | Slices and buffers: zero-copy parsing, `split_at_mut`, `chunks`, `retain`/`drain`/`dedup`, buffer reuse, UTF-8 boundaries |
| 0123-0128 | Interview tasks: fix code the borrow checker rejects |
| 0129-0136 | Lifetimes: annotations, borrowing structs, elision, `impl Iterator`, `'static`, zero-copy views |
| 0137-0150 | Heap and shared ownership: `Box`, `Drop` guards, `Rc`, `RefCell`, `Weak`, `Cow`, `mem::take`, arenas |

## How to work on a problem

```bash
cd learn_11_leetcode_practice/level_02_ownership_memory

cargo test practice::p0101      # run the tests for the problem you are solving
cargo test solutions::p0101     # run the tests against the reference solution
```

1. Read the statement in `exercises/` (click a problem in the table below).
2. Write your code in the file with the same name in `src/practice/`: replace each `todo!(...)`. **Do not edit the tests.**
3. Run `cargo test practice::pNNNN` until every test passes.
4. Open the **Answer** section at the bottom of the Markdown file to compare.

## Problems

<!-- PROBLEM_TABLE:START -->

| # | Problem | Difficulty | Topics | Source |
| --- | ------- | ---------- | ------ | ------ |
| 0101 | [Move a Transaction](exercises/p0101_move_a_transaction.md) | Easy | moves, ownership transfer, destructuring, `format!` | Original |
| 0102 | [Copy vs Clone Amounts](exercises/p0102_copy_vs_clone_amounts.md) | Easy | `Copy`, `Clone`, newtypes, iterators, `format!` | Original |
| 0103 | [Give Ownership Back](exercises/p0103_give_ownership_back.md) | Easy | ownership transfer, returning owned values, tuples, wrapping arithmetic | Original |
| 0104 | [Borrow to Sum Balances](exercises/p0104_borrow_to_sum_balances.md) | Easy | shared references, slices, `checked_add`, `Option`, `try_fold` | Original |
| 0105 | [Mutate Through a Mutable Reference](exercises/p0105_mutate_through_mut_ref.md) | Easy | `&mut` references, `Result`, `checked_sub`, early return | Original |
| 0106 | [Unique Signers as References](exercises/p0106_unique_signers_as_refs.md) | Easy | `&str` views, lifetime elision, `HashSet`, iterators | Original |
| 0107 | [Accept a Pending Authority](exercises/p0107_option_take_pending_authority.md) | Easy | `Option::take`, `&mut self`, two-step handover, `Result` | Original |
| 0108 | [Swap Without Copying](exercises/p0108_swap_two_balances.md) | Easy | `std::mem::swap`, disjoint `&mut` borrows, slices, bounds checks | Original |
| 0109 | [Normalize a Ticker](exercises/p0109_str_vs_string_api.md) | Easy | `&str` vs `String`, deref coercion, `trim`, `strip_prefix`, `to_ascii_uppercase` | Original |
| 0110 | [First Field of a Log Line](exercises/p0110_first_field_of_log_line.md) | Easy | string slices, lifetime elision, `split_once`, zero-copy parsing | Original |
| 0111 | [Split Key-Value Pairs](exercises/p0111_split_key_value_pairs.md) | Easy | borrowed slices, lifetime elision, `split`, `split_once`, `trim` | Original |
| 0112 | [Trim and Validate an Address](exercises/p0112_trim_and_validate_address.md) | Easy | `&str` slices, `trim`, `chars`, `Result`, returning a borrowed value | Original |
| 0113 | [Read a u32 at an Offset](exercises/p0113_read_u32_at_offset.md) | Easy | `slice::get`, `checked_add`, `try_into`, `u32::from_le_bytes`, no-panic code | Original |
| 0114 | [Two Mutable Accounts at Once](exercises/p0114_split_at_mut_transfer.md) | Medium | `&mut` aliasing, `split_at_mut`, disjoint borrows, `Result`, checked arithmetic | Original |
| 0115 | [Batch Requests](exercises/p0115_chunk_transactions_into_batches.md) | Easy | slices, `chunks`, generics, borrowed sub-slices, guarding a panicking API | Original |
| 0116 | [Common Path Prefix](exercises/p0116_longest_common_path_prefix.md) | Medium | explicit lifetimes, `&[&'a str]`, `split`, iterators, borrowed return values | Original |
| 0117 | [Deduplicate Slots in Place](exercises/p0117_dedup_sorted_slots_in_place.md) | Easy | `Vec::dedup`, in-place mutation, `&mut Vec`, capacity | Original |
| 0118 | [Prune Expired Orders](exercises/p0118_retain_valid_orders.md) | Easy | `Vec::retain`, in-place filtering, closures that capture `&mut`, order books | Original |
| 0119 | [Drain Processed Items](exercises/p0119_drain_processed_queue.md) | Easy | `Vec::drain`, moving out of a `Vec`, ownership hand-off, no cloning | Original |
| 0120 | [Reuse a Frame Buffer](exercises/p0120_reuse_frame_buffer.md) | Medium | buffer reuse, `Vec::clear`, `u16::to_be_bytes`, returning a borrow of `self`, capacity | Original |
| 0121 | [Build a CSV Line](exercises/p0121_build_csv_line_with_capacity.md) | Easy | `String::with_capacity`, `push`, `push_str`, CSV quoting, `std::fmt::Write` | Original |
| 0122 | [Truncate a Memo Safely](exercises/p0122_truncate_memo_on_char_boundary.md) | Medium | UTF-8, `str::is_char_boundary`, string slicing, byte vs char | Original |
| 0123 | [Fix: Push While Iterating](exercises/p0123_fix_push_while_iterating.md) | Medium | borrow checker, E0502, shared vs mutable borrows, iterator invalidation, `Vec::extend` | Original |
| 0124 | [Fix: Return a Reference to a Local](exercises/p0124_fix_return_ref_to_local.md) | Medium | borrow checker, E0515, dangling references, owned vs borrowed returns, lifetime elision | Original |
| 0125 | [Fix: Two Mutable Borrows in a Map](exercises/p0125_fix_two_mut_borrows_in_map.md) | Medium | borrow checker, E0499, `HashMap::get_mut`, sequential borrows, validate-then-mutate | Original |
| 0126 | [Fix: Borrow Across a Method Call](exercises/p0126_fix_borrow_across_method_call.md) | Medium | borrow checker, E0502, `&mut self` methods, disjoint field borrows, refactoring | Original |
| 0127 | [Fix: Moved Value in a Loop](exercises/p0127_fix_moved_value_in_loop.md) | Medium | borrow checker, E0382, moves in loops, `clone`, `split_last` | Original |
| 0128 | [Fix: Closure Capture Conflict](exercises/p0128_fix_closure_capture_conflict.md) | Medium | borrow checker, E0502, closures, capture by reference, shared mutable state | Original |
| 0129 | [The Longer of Two Strings](exercises/p0129_longest_with_lifetimes.md) | Easy | lifetimes, lifetime annotations, `&str`, borrowing | Original |
| 0130 | [A Tokenizer That Borrows](exercises/p0130_tokenizer_struct_with_lifetime.md) | Medium | struct with a lifetime parameter, `&'a str`, slicing, `trim_start`, `split_at` | Original |
| 0131 | [Lifetime Elision in Methods](exercises/p0131_lifetime_elision_methods.md) | Medium | lifetime elision, `&self` methods, `Option<&str>`, one explicit lifetime | Original |
| 0132 | [Iterate Records Without Copying](exercises/p0132_borrowed_record_iterator.md) | Medium | `impl Iterator`, lifetime capture in edition 2024, `lines`, `trim`, lazy iterators | Original |
| 0133 | [Two Distinct Lifetimes](exercises/p0133_two_distinct_lifetimes.md) | Medium | multiple lifetime parameters, independent lifetimes, `Option<&str>`, lookup | Original |
| 0134 | [Static Error Messages](exercises/p0134_static_error_messages.md) | Easy | `'static`, string literals, `match`, `format!` | Original |
| 0135 | [A Zero-Copy Account View](exercises/p0135_borrowed_account_view.md) | Medium | zero-copy parsing, lifetimes in structs, `&[u8; 32]`, `split_first_chunk`, `from_le_bytes` | Original |
| 0136 | [Parse a Payment CSV Row](exercises/p0136_zero_copy_csv_row.md) | Medium | borrowed fields, lifetimes in structs and results, `split`, `trim`, `parse`, slice patterns | Original |
| 0137 | [Put a Large Buffer on the Heap](exercises/p0137_box_a_large_buffer.md) | Easy | `Box`, heap vs stack, `Vec::into_boxed_slice`, `TryFrom` for boxed arrays | Original |
| 0138 | [A Recursive Instruction Tree](exercises/p0138_recursive_instruction_tree.md) | Medium | recursive enums, `Box`, `Vec`, `checked_sub`, `try_fold`, pattern matching | Original |
| 0139 | [Audit Drop Order](exercises/p0139_drop_order_audit.md) | Medium | `Drop`, drop order, `Rc<RefCell<..>>`, `Vec` and iterators that consume values | Original |
| 0140 | [An RAII Lock Guard](exercises/p0140_raii_lock_guard.md) | Medium | RAII, `Drop`, `Cell`, guard types with a lifetime, `std::mem::forget` | Original |
| 0141 | [A Rollback Guard](exercises/p0141_rollback_guard.md) | Hard | `Drop`, guard with `&mut` borrow, snapshot and rollback, `?` operator, `mem::take` | Original |
| 0142 | [A Buffer Pool That Refills Itself](exercises/p0142_buffer_pool_return_on_drop.md) | Hard | object pool, `Drop`, `Rc<RefCell<..>>`, `mem::take`, LIFO reuse | Original |
| 0143 | [Share One Config](exercises/p0143_rc_shared_config.md) | Easy | `Rc`, shared ownership, `Rc::clone`, `Rc::strong_count`, `Rc::ptr_eq` | Original |
| 0144 | [Log Through a Shared Reference](exercises/p0144_refcell_logger.md) | Easy | interior mutability, `RefCell`, `&self` methods, struct holding a reference | Original |
| 0145 | [Borrow Without Panicking](exercises/p0145_try_borrow_without_panic.md) | Medium | `RefCell`, `try_borrow` / `try_borrow_mut`, no-panic error handling, `Result` | Original |
| 0146 | [Weak Subscribers](exercises/p0146_weak_subscriber_list.md) | Medium | `Rc`, `Weak`, `Rc::downgrade`, `upgrade`, `retain`, pub/sub | Original |
| 0147 | [Allocate Only When Needed](exercises/p0147_cow_normalize_only_when_needed.md) | Medium | `Cow<'_, str>`, borrowed vs owned data, zero-copy fast path, `trim`, `replace` | Original |
| 0148 | [Take the Whole Pending Queue](exercises/p0148_mem_take_pending_queue.md) | Easy | `std::mem::take`, `std::mem::replace`, moving out of `&mut`, `Default` | Original |
| 0149 | [Shared Account Data and Duplicate Accounts](exercises/p0149_shared_account_data_refcell.md) | Hard | `Rc<RefCell<..>>`, `Rc::ptr_eq`, aliasing, `try_borrow_mut`, checked arithmetic, no-panic code | Original |
| 0150 | [Indices Instead of References](exercises/p0150_arena_indices_instead_of_refs.md) | Hard | arena layout, `Copy` index handles, graph reachability, cycle detection, `Vec` of `Vec`s | Original |

<!-- PROBLEM_TABLE:END -->
