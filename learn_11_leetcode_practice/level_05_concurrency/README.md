# Level 5: Concurrency & Thread Safety (problems 0401-0450)

> Focus: `thread::spawn` and `thread::scope`, `Send`/`Sync`, `Arc`, `Mutex`, `RwLock`, `Condvar`, `mpsc`
> channels, worker pools, atomics and `Ordering`, lock-free queues, actors.

Concurrency is where trading and protocol back ends test whether you can share data between threads
without races. One trading-execution role lists "lock-free queues, memory layout, zero-copy message handling" ([Blockchain.com](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)),
and a write-up of Rust interviews names a follow-up that says "run this across eight worker threads" ([techinterview.org](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).
Most of the 50 problems are original and use data from real systems: account balances and ledger
transfers, Solana-style read and write sets, order books and fills, log lines, Merkle leaves, request
metrics and connection pools. Problems 0426-0430 rewrite classic LeetCode concurrency puzzles in that
setting. Each problem's **Real-world context** section names the job requirement it trains.

## Prerequisites

- Levels 1-4, or chapters 1-15 of [The Rust Book](https://doc.rust-lang.org/book/): this level needs
  moves and `Drop` guards (level 2), traits and `dyn Trait` (level 3), and `Result`, closures and
  collections such as `HashMap`, `VecDeque` and `BinaryHeap` (level 4).
- Read [Book chapter 16](https://doc.rust-lang.org/book/ch16-00-concurrency.html) before problem 0401,
  [21.2](https://doc.rust-lang.org/book/ch21-02-multithreaded.html) before 0416 and the
  [Nomicon chapter on atomics](https://doc.rust-lang.org/nomicon/atomics.html) before 0421.

## What you will practice

- Threads, `move` closures and borrowing local data with scoped threads:
  [Book 16.1](https://doc.rust-lang.org/book/ch16-01-threads.html),
  [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html).
- `Send` and `Sync`, and why `Rc` is not `Arc`:
  [Book 16.4](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html),
  [`Send`](https://doc.rust-lang.org/std/marker/trait.Send.html),
  [`Sync`](https://doc.rust-lang.org/std/marker/trait.Sync.html).
- Shared state with `Arc<Mutex<T>>` and `RwLock`, mutex poisoning, lock ordering and deadlock:
  [Book 16.3](https://doc.rust-lang.org/book/ch16-03-shared-state.html),
  [`Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html),
  [`RwLock`](https://doc.rust-lang.org/std/sync/struct.RwLock.html).
- Channels, backpressure, pipelines, actors and shutdown by closing the sender:
  [Book 16.2](https://doc.rust-lang.org/book/ch16-02-message-passing.html),
  [`std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/index.html),
  [`sync_channel`](https://doc.rust-lang.org/std/sync/mpsc/fn.sync_channel.html).
- Worker pools, graceful shutdown and surviving a panicking job:
  [Book 21.2](https://doc.rust-lang.org/book/ch21-02-multithreaded.html),
  [21.3](https://doc.rust-lang.org/book/ch21-03-graceful-shutdown-and-cleanup.html),
  [`catch_unwind`](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html).
- Blocking and coordination with `Condvar`, `Barrier` and `OnceLock`:
  [`Condvar`](https://doc.rust-lang.org/std/sync/struct.Condvar.html),
  [`Barrier`](https://doc.rust-lang.org/std/sync/struct.Barrier.html),
  [`OnceLock`](https://doc.rust-lang.org/std/sync/struct.OnceLock.html).
- Atomics, `Ordering`, compare-and-swap loops, spin locks and a lock-free ring buffer:
  [`std::sync::atomic`](https://doc.rust-lang.org/std/sync/atomic/index.html),
  [`Ordering`](https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html),
  [Nomicon: atomics](https://doc.rust-lang.org/nomicon/atomics.html).

## Roadmap

| Problems | Theme |
| -------- | ----- |
| 0401-0410 | Threads and locks: `spawn`/`join`, `move` closures, `thread::scope`, `Send`/`Sync`, `Arc<Mutex<T>>`, `RwLock`, poisoning, lock ordering, sharded locks |
| 0411-0417 | Channels and pools: `mpsc`, `sync_channel` backpressure, fan-out/fan-in, pipelines, shutdown by `Drop`, worker pools with results and panics |
| 0418-0425 | `Condvar`, `Barrier`, `OnceLock` and atomics: blocking queue, phases, `Relaxed` counters, `Acquire`/`Release`, CAS loops, spin lock |
| 0426-0430 | Classic LeetCode concurrency puzzles with `Mutex` and `Condvar`: print in order, FooBar, zero-even-odd, H2O, FizzBuzz |
| 0431-0435 | Shared structures: thread-safe LRU cache, sharded map, connection pools, event bus |
| 0436-0440 | Parallel work on domain data: signature checks, Sealevel-style scheduler, read/write set conflicts, Block-STM-style optimistic execution, Merkle leaf hashing |
| 0441-0450 | Take-homes and designs: rolling metrics, stream processor, eight workers, SPSC ring buffer, MPMC queue, work stealing, merge by sequence number, actors, matching gateway |

## How to work on a problem

```bash
cd learn_11_leetcode_practice/level_05_concurrency

cargo test practice::p0401      # run the tests for the problem you are solving
cargo test solutions::p0401     # run the tests against the reference solution
```

1. Read the statement in `exercises/` (click a problem in the table below).
2. Write your code in the file with the same name in `src/practice/`: replace each `todo!(...)`. **Do not edit the tests.**
3. Run `cargo test practice::pNNNN` until every test passes. Some tests stop with a timeout message instead of hanging when a solution deadlocks or forgets to close a channel. A few cannot: in 0408, 0409, 0418 and 0425 a lock-order bug, a missing `notify` or a missing unlock makes the test hang. If `cargo test` stops printing, press Ctrl-C and look for that bug.
4. Open the **Answer** section at the bottom of the Markdown file to compare.

## Problems

<!-- PROBLEM_TABLE:START -->

| # | Problem | Difficulty | Topics | Source |
| --- | ------- | ---------- | ------ | ------ |
| 0401 | [Spawn and Join a Parallel Sum](exercises/p0401_spawn_and_join_sum.md) | Easy | `thread::spawn`, `JoinHandle::join`, chunking, owned data for `'static` threads, `checked_add` | Original |
| 0402 | [Fix: Move Closures Into Threads](exercises/p0402_move_closures_into_threads.md) | Easy | `move` closures, E0373, E0382, `'static` bound of `thread::spawn`, cloning per thread, `Copy` vs moved captures | Original |
| 0403 | [Scoped Threads Over Slices](exercises/p0403_scoped_threads_over_slices.md) | Medium | `thread::scope`, borrowing local data across threads, `chunks`, `chunks_mut`, `Sync`/`Send` bounds | Original |
| 0404 | [Send and Sync Assertions](exercises/p0404_send_sync_assertions.md) | Medium | auto traits `Send` and `Sync`, `Rc` vs `Arc`, `Cell`/`RefCell` vs `Mutex`, recursion over a type model | Original |
| 0405 | [A Shared Counter With Arc and Mutex](exercises/p0405_arc_mutex_counter.md) | Medium | `Arc<Mutex<T>>`, shared ownership across threads, lost updates, `Clone` on a handle, `thread::spawn` + `join` | Original |
| 0406 | [A Hot Config Behind an RwLock](exercises/p0406_rwlock_hot_config.md) | Medium | `RwLock`, read vs write guards, `try_read`/`try_write`, torn reads, closures that run under a lock | Original |
| 0407 | [Recover a Poisoned Mutex](exercises/p0407_recover_poisoned_mutex.md) | Medium | mutex poisoning, `PoisonError::into_inner`, `Mutex::clear_poison`, errors instead of panics, recovery policies | Original |
| 0408 | [Deadlock-Free Transfers](exercises/p0408_deadlock_free_transfers.md) | Medium | lock ordering, deadlock, `Vec<Mutex<u64>>`, `MutexGuard`, `checked_sub`/`checked_add`, atomic state transitions | Original |
| 0409 | [Shared Ledger Invariants](exercises/p0409_shared_ledger_invariants.md) | Hard | atomic multi-account batches, lock ordering, consistent snapshots, supply conservation, all-or-nothing updates, `BTreeSet`/`BTreeMap` | Original |
| 0410 | [Sharded Account Locks](exercises/p0410_sharded_account_locks.md) | Medium | `Mutex`, lock sharding, lock ordering, deadlock, `thread::scope`, consistent snapshots | Original |
| 0411 | [MPSC Producer-Consumer](exercises/p0411_mpsc_producer_consumer.md) | Easy | `std::sync::mpsc`, `Sender::clone`, closing a channel, `thread::scope`, `try_iter` | Original |
| 0412 | [Bounded Channel and Backpressure](exercises/p0412_bounded_channel_backpressure.md) | Medium | `sync_channel`, backpressure, load shedding, `try_send`, `TrySendError`, `AtomicU64` | Original |
| 0413 | [Fan-Out, Fan-In](exercises/p0413_fan_out_fan_in.md) | Medium | fan-out/fan-in, `mpsc`, `thread::scope`, borrowing in workers, deterministic merge | Original |
| 0414 | [Parse, Validate, Apply Pipeline](exercises/p0414_parse_validate_apply_pipeline.md) | Medium | pipeline stages, `sync_channel`, channel closing, error passthrough, `thread::scope` | Original |
| 0415 | [Graceful Shutdown by Drop](exercises/p0415_graceful_shutdown_by_drop.md) | Medium | `Drop`, closing a channel, `JoinHandle::join`, `Option::take`, background worker | Original |
| 0416 | [A Fixed Worker Pool](exercises/p0416_fixed_worker_pool.md) | Medium | thread pool, `Box<dyn FnOnce() + Send>`, `Arc<Mutex<Receiver>>`, shutdown, lock guard scope | Original |
| 0417 | [Worker Pool with Results and Panics](exercises/p0417_worker_pool_results_and_panics.md) | Hard | `catch_unwind`, panic payloads, `JoinHandle`-style result handles, `mpsc`, generic jobs | Original |
| 0418 | [A Blocking Queue with Condvar](exercises/p0418_blocking_queue_condvar.md) | Medium | `Mutex`, `Condvar`, `wait_while`, spurious wakeups, `Arc`, blocking vs polling | Original |
| 0419 | [Lock-Step Rounds with a Barrier](exercises/p0419_barrier_phases.md) | Medium | `Barrier`, `BarrierWaitResult::is_leader`, `thread::scope`, phased parallel simulation | Original |
| 0420 | [One-Time Config with OnceLock](exercises/p0420_oncelock_global_config.md) | Medium | `OnceLock`, `get_or_init`, `set`, lazy statics, first-writer-wins initialisation | Original |
| 0421 | [Request Metrics with Relaxed Atomics](exercises/p0421_relaxed_atomic_counter.md) | Medium | `AtomicU64`, `fetch_add`, `fetch_max`, `swap`, `Ordering::Relaxed`, lost updates | Original |
| 0422 | [Publish Data Behind a Flag (Acquire/Release)](exercises/p0422_acquire_release_publish.md) | Medium | `Ordering::Acquire`, `Ordering::Release`, happens-before, message passing, single-slot mailbox | Original |
| 0423 | [A Bounded ID Allocator with Compare-and-Swap](exercises/p0423_cas_id_allocator.md) | Medium | `compare_exchange_weak`, CAS retry loop, bounded counters, `fetch_add` pitfalls, `Range<u64>` | Original |
| 0424 | [A Lock-Free Requests-per-Second Counter](exercises/p0424_atomic_requests_per_second.md) | Hard | packed atomics, `compare_exchange_weak`, per-second buckets, rolling window, injected clock | Original |
| 0425 | [A Spin Lock from Atomics](exercises/p0425_spin_lock_from_atomics.md) | Hard | `AtomicBool`, `compare_exchange`, `Acquire`/`Release`, RAII guard, `Drop`, `std::hint::spin_loop` | Original |
| 0426 | [Boot Sequence in Order](exercises/p0426_print_in_order.md) | Easy | `Mutex`, `Condvar`, `wait_while`, `FnOnce`, `thread::scope` | [Adapted from LC 1114](https://leetcode.com/problems/print-in-order/) |
| 0427 | [Request and Response in Lockstep](exercises/p0427_print_foobar_alternately.md) | Medium | `Mutex`, `Condvar`, strict alternation between two threads, `impl Fn`, `thread::scope` | [Adapted from LC 1115](https://leetcode.com/problems/print-foobar-alternately/) |
| 0428 | [Slot Numbers With Separators](exercises/p0428_print_zero_even_odd.md) | Medium | `Mutex`, `Condvar`, turn-taking state machine, `step_by`, `thread::scope` | [Adapted from LC 1116](https://leetcode.com/problems/print-zero-even-odd/) |
| 0429 | [Bundles of Two Legs and a Fee](exercises/p0429_building_h2o.md) | Medium | `Mutex`, `Condvar`, quota barrier, `FnOnce`, `MutexGuard`, `thread::scope` | [Adapted from LC 1117](https://leetcode.com/problems/building-h2o/) |
| 0430 | [Fizz Buzz on Four Threads](exercises/p0430_fizz_buzz_multithreaded.md) | Medium | `Mutex`, `Condvar`, shared cursor, `Fn` closures, `thread::scope` | [Adapted from LC 1195](https://leetcode.com/problems/fizz-buzz-multithreaded/) |
| 0431 | [Thread-Safe LRU Cache](exercises/p0431_thread_safe_lru_cache.md) | Medium | `Mutex`, interior mutability, lock scope, `PoisonError`, `Send`/`Sync`, LRU eviction | Original |
| 0432 | [Sharded Concurrent Map](exercises/p0432_sharded_concurrent_map.md) | Medium | lock striping, `Mutex<HashMap>`, `DefaultHasher`, cache-line alignment, atomic read-modify-write, `PoisonError` | Original |
| 0433 | [Blocking Connection Pool](exercises/p0433_blocking_connection_pool.md) | Hard | connection pool, `Mutex`, `Condvar`, RAII guard, `Drop`, `Deref`/`DerefMut`, panic safety | Original |
| 0434 | [Connection Pool With Timeout](exercises/p0434_connection_pool_with_timeout.md) | Medium | `Mutex`, `Condvar::wait_timeout_while`, `Duration`, RAII guard, pool shutdown | Original |
| 0435 | [A Thread-Safe Event Bus](exercises/p0435_thread_event_bus.md) | Medium | `mpsc` channels, `Sender` fan-out, `Mutex<HashMap>`, `retain`, delivery order | Original |
| 0436 | [Parallel Signature Checks](exercises/p0436_parallel_signature_checks.md) | Medium | `thread::scope`, chunking a slice, `AtomicUsize::fetch_min`, early exit, injected closures | Original |
| 0437 | [A Sealevel-Style Scheduler](exercises/p0437_sealevel_style_scheduler.md) | Medium | account locks, conflict batching, `thread::scope`, phases, `HashMap` | Original |
| 0438 | [Read/Write Set Conflicts](exercises/p0438_read_write_set_conflicts.md) | Medium | read and write sets, pairwise comparison, strided work split, `thread::scope`, sorting results | Original |
| 0439 | [Optimistic Parallel Execution](exercises/p0439_optimistic_parallel_execution.md) | Hard | optimistic concurrency, multi-version memory, read-set validation, `thread::scope`, `Mutex` + `Condvar`, `Box<dyn Fn + Send + Sync>` | Original |
| 0440 | [Parallel Leaf Hashing](exercises/p0440_parallel_leaf_hashing.md) | Hard | Merkle tree (RFC 6962), `thread::scope`, atomic work cursor, generics with closures, domain separation | Original |
| 0441 | [Rolling Metrics Aggregator](exercises/p0441_rolling_metrics_aggregator.md) | Medium | ring of per-second buckets, rolling window, injected clock, `Mutex`, shared `&self` API | Original |
| 0442 | [Anomaly Stream Processor](exercises/p0442_anomaly_stream_processor.md) | Hard | `sync_channel` backpressure, producers and one consumer, clean shutdown, rolling per-key state, `thread::scope` | Original |
| 0443 | [Eight-Worker Follow-Up](exercises/p0443_eight_worker_follow_up.md) | Medium | sharding by key, `thread::spawn`, `mpsc` channels, per-worker state without locks, deterministic output | Original |
| 0444 | [SPSC Ring Buffer](exercises/p0444_spsc_ring_buffer.md) | Hard | lock-free queue, `AtomicUsize`, `Ordering::{Acquire, Release, Relaxed}`, `Arc`, single-producer single-consumer ends | Original |
| 0445 | [MPMC Queue](exercises/p0445_mpmc_queue.md) | Medium | `Mutex`, `Condvar`, `wait_while`, bounded blocking queue, close and drain semantics, `notify_one` vs `notify_all` | Original |
| 0446 | [Simple Work Stealing](exercises/p0446_simple_work_stealing.md) | Hard | per-worker deques, work stealing, `thread::scope`, `Mutex<VecDeque>`, termination of a worker loop | Original |
| 0447 | [Sequence-Numbered Merge](exercises/p0447_sequence_numbered_merge.md) | Medium | `AtomicU64::fetch_add`, sequence numbers, k-way merge with `BinaryHeap<Reverse<_>>`, journal validation, deterministic replay | Original |
| 0448 | [Single-Writer Ledger Actor](exercises/p0448_single_writer_ledger_actor.md) | Medium | actor pattern, `mpsc` command channel, request/reply channels, state owned by one thread, graceful shutdown | Original |
| 0449 | [Order Router Actors](exercises/p0449_order_router_actors.md) | Hard | actors connected by channels, pipeline shutdown by closing senders, one thread per market, per-stage state, `JoinHandle` results | Original |
| 0450 | [Matching Gateway](exercises/p0450_matching_gateway.md) | Hard | many producers and one consumer, `sync_channel` backpressure, broadcast to subscribers, pruning dead receivers, explicit shutdown command, sequence numbers | Original |

<!-- PROBLEM_TABLE:END -->
