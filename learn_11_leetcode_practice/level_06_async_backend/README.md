# Level 6: Async Rust & Backend Services (problems 0501-0550)

> Focus: `Future`, `Poll` and `Waker` by hand, Tokio tasks and channels, `select!`, timeouts,
> cancellation and graceful shutdown, retries, circuit breakers, rate limiters, caches, HTTP and
> JSON parsing, JSON-RPC batches, x402 (HTTP 402) payments, Axum routers, middleware and shared
> state, repositories, pools, job queues, indexers.

Backend and infrastructure jobs run on async Rust. One backend role names its stack as "Tokio, Axum, Tonic, Hyper, Bytes, Serde, Tracing" ([Tubi](https://job-boards.greenhouse.io/tubitv/jobs/7476853)),
and a stablecoin backend role describes a "real-time settlement engine reconciling on-chain and off-chain" ([The Crypto Recruiters](https://arc.dev/remote-jobs/j/the-crypto-recruiters-senior-backend-engineer-rust-stablecoin-platform-mwyx6bpvrx)).
The 50 problems are original and use data from real systems: slots and lamports, RPC endpoints and
JSON-RPC responses, Geyser account updates, ledger rows and payouts. You start by writing a
`Future` and an executor yourself, then build the pieces of a service on Tokio and Axum, and you
finish with an indexer and a settlement engine. Each problem's **Real-world context** section
names the job requirement it trains.

## Prerequisites

- Levels 4 and 5, or [Book chapter 9](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
  (errors, `?`), [chapter 10](https://doc.rust-lang.org/book/ch10-00-generics.html) (generics and
  traits) and [chapter 16](https://doc.rust-lang.org/book/ch16-00-concurrency.html) (threads,
  channels, `Mutex`, `Arc`).
- Read [Book chapter 17](https://doc.rust-lang.org/book/ch17-00-async-await.html) and the
  [`std::future::Future`](https://doc.rust-lang.org/std/future/trait.Future.html) page before
  problem 0501, the [Tokio tutorial](https://tokio.rs/tokio/tutorial) before 0506 and the
  [Axum docs](https://docs.rs/axum/latest/axum/) before 0531.
- This level uses external crates, listed in its `Cargo.toml`. The first `cargo test` downloads and
  compiles them: you need internet once and it takes about a minute.
  - [`tokio`](https://docs.rs/tokio/latest/tokio/): the async runtime, with the `full` and `test-util` features.
  - [`axum`](https://docs.rs/axum/latest/axum/): the web framework used for routers, extractors and middleware.
  - [`tower`](https://docs.rs/tower/latest/tower/): `Service` and `ServiceExt::oneshot`, which the tests use to call a router without opening a port.
  - [`http-body-util`](https://docs.rs/http-body-util/latest/http_body_util/): reads response bodies in those tests.
  - [`serde`](https://docs.rs/serde/latest/serde/) and [`serde_json`](https://docs.rs/serde_json/latest/serde_json/): decode and build JSON.
- Problems 0501-0505 use only the standard library, so you see `Future`, `Poll` and `Waker` from
  the inside before Tokio does that work for you.

## What you will practice

- Futures from the inside: implement `Future` and `Poll`, wake a task with a `Waker`, write a tiny
  `block_on`, and see why `Pin` exists:
  [`Future`](https://doc.rust-lang.org/std/future/trait.Future.html),
  [`Wake`](https://doc.rust-lang.org/std/task/trait.Wake.html),
  [`std::pin`](https://doc.rust-lang.org/std/pin/index.html),
  [Async Book](https://rust-lang.github.io/async-book/).
- Tasks and channels: `tokio::spawn`, `JoinHandle`, and the `mpsc`, `oneshot`, `broadcast` and `watch` channels:
  [Tokio: spawning](https://tokio.rs/tokio/tutorial/spawning),
  [Tokio: channels](https://tokio.rs/tokio/tutorial/channels),
  [`tokio::sync`](https://docs.rs/tokio/latest/tokio/sync/index.html).
- Racing, timeouts, cancellation and graceful shutdown with `select!` and `timeout`:
  [Tokio: select](https://tokio.rs/tokio/tutorial/select),
  [Tokio: graceful shutdown](https://tokio.rs/tokio/topics/shutdown),
  [`tokio::time::timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html).
- Bounded concurrency and blocking work: `JoinSet`, `Semaphore`, `spawn_blocking`, and why a `std`
  `MutexGuard` must not live across an `.await`:
  [`JoinSet`](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html),
  [`Semaphore`](https://docs.rs/tokio/latest/tokio/sync/struct.Semaphore.html),
  [`spawn_blocking`](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html).
- Resilience and caching: retries with backoff, circuit breakers, rate limiters, TTL caches,
  singleflight, and testing time with a paused clock:
  [`tokio::time`](https://docs.rs/tokio/latest/tokio/time/index.html),
  [`OnceCell`](https://docs.rs/tokio/latest/tokio/sync/struct.OnceCell.html),
  [Tokio: testing](https://tokio.rs/tokio/topics/testing).
- HTTP and JSON, then Axum: parse a request head and JSON by hand, dispatch JSON-RPC 2.0 batches,
  then use `Router`, extractors, `State`, middleware and `IntoResponse`, up to an x402 payment gate:
  [`axum::Router`](https://docs.rs/axum/latest/axum/routing/struct.Router.html),
  [`axum::extract`](https://docs.rs/axum/latest/axum/extract/index.html),
  [`middleware::from_fn`](https://docs.rs/axum/latest/axum/middleware/fn.from_fn.html),
  [`serde_json::Value`](https://docs.rs/serde_json/latest/serde_json/enum.Value.html),
  [JSON-RPC 2.0](https://www.jsonrpc.org/specification),
  [x402](https://github.com/coinbase/x402).
- Stores, pools and queues: transactions that roll back on `Drop`, optimistic concurrency, an async
  connection pool, a job queue with a dead-letter queue:
  [`Drop`](https://doc.rust-lang.org/std/ops/trait.Drop.html),
  [`tokio::sync::Mutex`](https://docs.rs/tokio/latest/tokio/sync/struct.Mutex.html).
- Indexers and settlement: dedup a stream, resume from a checkpoint, roll back on a reorg,
  reconcile two sources: [`mpsc`](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html),
  [`Vec::split_off`](https://doc.rust-lang.org/std/vec/struct.Vec.html).

## Roadmap

| Problems | Theme |
| -------- | ----- |
| 0501-0505 | Futures by hand with only `std`: `Future`, `Poll`, `Waker`, a `block_on`, `Pin`, an async state machine |
| 0506-0510 | Tokio tasks and channels: `spawn`, `JoinHandle`, `mpsc`, `oneshot`, `broadcast`, `watch` |
| 0511-0517 | `select!`, timeouts, graceful shutdown, `JoinSet`, backpressure, `Mutex` across `.await`, `spawn_blocking` |
| 0518-0522 | Resilience: retry with backoff and jitter, retryable errors, circuit breaker, reconnect with heartbeat, idempotency keys |
| 0523-0529 | Rate limiters, TTL cache, singleflight, log batcher |
| 0530-0538 | HTTP and JSON parsing, an x402 payment gate (HTTP 402), a JSON-RPC batch dispatcher, Axum routers, middleware, shared state, pagination and errors |
| 0539-0550 | Repositories, connection pool, job queue, pub/sub, event sourcing, metrics, RPC failover, indexers, settlement engine |

## How to work on a problem

```bash
cd learn_11_leetcode_practice/level_06_async_backend

cargo test practice::p0501      # run the tests for the problem you are solving
cargo test solutions::p0501     # run the tests against the reference solution
```

1. Read the statement in `exercises/` (click a problem in the table below).
2. Write your code in the file with the same name in `src/practice/`: replace each `todo!(...)`. **Do not edit the tests.**
3. Run `cargo test practice::pNNNN` until every test passes. The first run also downloads and compiles the crates from Prerequisites.
4. Open the **Answer** section at the bottom of the Markdown file to compare.

Most of the Tokio tests use `#[tokio::test(start_paused = true)]`: time is virtual in those tests, so sleeps and timeouts finish instantly and the timing assertions are exact.

## Problems

<!-- PROBLEM_TABLE:START -->

| # | Problem | Difficulty | Topics | Source |
| --- | ------- | ---------- | ------ | ------ |
| 0501 | [A Countdown Future by Hand](exercises/p0501_future_by_hand.md) | Easy | `Future`, `Poll`, `Context`, `Waker::wake_by_ref`, `Pin<&mut Self>` | Original |
| 0502 | [A Tiny Executor, `block_on` with a Thread Waker](exercises/p0502_block_on_with_waker.md) | Medium | `Future::poll`, `Waker`, `std::task::Wake`, `thread::park`/`unpark`, `pin!` | Original |
| 0503 | [Why `Pin` Exists](exercises/p0503_pin_and_self_reference.md) | Medium | `Pin`, `Unpin`, `PhantomPinned`, self-referential values, `Box::pin`, `pin!`, `Cell` | Original |
| 0504 | [Join vs Sequential Await](exercises/p0504_join_vs_sequential_await.md) | Medium | concurrency without threads, `join_all`, `Poll`, `Pin<Box<F>>`, lazy `async fn`, virtual time | Original |
| 0505 | [Write the Async State Machine by Hand](exercises/p0505_async_state_machine_desugar.md) | Hard | `async fn` desugaring, state machines, `Poll`, enum states, cancellation by drop | Original |
| 0506 | [Spawn Tasks and Join Their Handles](exercises/p0506_spawn_and_join_handles.md) | Medium | `tokio::spawn`, `JoinHandle`, `JoinError`, `abort`, panics in tasks, `start_paused` | Original |
| 0507 | [A Worker Task Fed by an `mpsc` Channel](exercises/p0507_mpsc_worker_task.md) | Medium | `tokio::sync::mpsc`, actor pattern, handle struct, `Sender::clone`, channel close, `JoinHandle<T>` | Original |
| 0508 | [Request and Reply over `oneshot`](exercises/p0508_oneshot_request_response.md) | Medium | `tokio::sync::oneshot`, request/response over `mpsc`, actor client, dropped replies, `tokio::join!` | Original |
| 0509 | [Broadcast Price Updates to Many Subscribers](exercises/p0509_broadcast_price_updates.md) | Medium | `tokio::sync::broadcast`, fan-out, `RecvError::Lagged`, `RecvError::Closed`, slow consumers, pub/sub | Original |
| 0510 | [Watch Config Reload](exercises/p0510_watch_config_reload.md) | Medium | `tokio::sync::watch`, `send_if_modified`, `borrow_and_update`, `changed`, task shutdown | Original |
| 0511 | [Race RPC Endpoints](exercises/p0511_race_rpc_endpoints.md) | Medium | `tokio::select!`, `biased;`, branch preconditions, `pin!`, cancellation by drop, hedged requests | Original |
| 0512 | [Timeouts Everywhere](exercises/p0512_timeouts_everywhere.md) | Medium | `tokio::time::timeout`, nested deadlines, graceful degradation, `tokio::join!`, health checks | Original |
| 0513 | [Graceful Shutdown](exercises/p0513_graceful_shutdown.md) | Hard | cooperative cancellation, `watch<bool>`, `select!` with `biased;`, `mpsc::Receiver::close`, drain with a deadline, `timeout_at` | Original |
| 0514 | [Bounded Concurrency with JoinSet](exercises/p0514_bounded_concurrency_joinset.md) | Hard | `JoinSet`, `Semaphore`, `acquire_owned`, task ids, panic isolation, cancellation on drop | Original |
| 0515 | [Async Backpressure with a Slow Consumer](exercises/p0515_async_backpressure_slow_consumer.md) | Medium | bounded `mpsc` channel, `send` vs `try_send` vs `send_timeout`, backpressure, load shedding, closed channels | Original |
| 0516 | [No `std` Mutex Across an Await](exercises/p0516_no_std_mutex_across_await.md) | Medium | `std::sync::Mutex`, `MutexGuard` is not `Send`, holding locks across `.await`, short critical sections, snapshot then await | Original |
| 0517 | [`spawn_blocking` for CPU Work](exercises/p0517_spawn_blocking_cpu_work.md) | Medium | `tokio::task::spawn_blocking`, blocking the executor, `JoinError` from panics, eager vs lazy futures, result ordering | Original |
| 0518 | [Retry with Backoff and Jitter](exercises/p0518_retry_with_backoff_and_jitter.md) | Medium | async retry loop, exponential backoff, full jitter, saturating arithmetic, `tokio::time::sleep`, generic closures that return futures | Original |
| 0519 | [Retry Only Retryable Errors](exercises/p0519_retry_only_retryable_errors.md) | Medium | error classification, custom error enums, `Display` and `std::error::Error`, `matches!`, `Retry-After`, async retry loop without panics | Original |
| 0520 | [Circuit Breaker](exercises/p0520_circuit_breaker.md) | Hard | state machine, closed / open / half-open, `std::sync::Mutex` never held across `.await`, RAII guard for cancellation, `tokio::time::Instant` | Original |
| 0521 | [Reconnect with Heartbeat](exercises/p0521_reconnect_with_heartbeat.md) | Hard | WebSocket-style session, heartbeat (ping / pong timeout), reconnect with backoff, sequence gaps, `tokio::select!`, `tokio::sync::mpsc`, paused Tokio clock | Original |
| 0522 | [Idempotency Keys](exercises/p0522_idempotency_keys.md) | Medium | idempotent API, `HashMap` entry API, `std::sync::Mutex` never held across `.await`, error-to-status mapping, `FnOnce` closure returning a future | Original |
| 0523 | [Fixed Window Rate Limiter](exercises/p0523_fixed_window_rate_limiter.md) | Medium | rate limiting, fixed window counter, per-key state in a `HashMap`, `tokio::time::Instant`, `Mutex`, evicting idle keys with `retain` | Original |
| 0524 | [Sliding Window Rate Limiter](exercises/p0524_sliding_window_rate_limiter.md) | Medium | rate limiting, sliding window log, `VecDeque` as a timestamp queue, `tokio::time::Instant`, `Mutex<HashMap>`, `HashMap::retain` | Original |
| 0525 | [Token Bucket per Key](exercises/p0525_token_bucket_per_key.md) | Hard | token bucket, lazy refill with a carried remainder, weighted requests, `checked_sub`, `Mutex<HashMap>`, async `acquire` with `tokio::time::sleep` | Original |
| 0526 | [Outbound Rate Pacing for an Exchange](exercises/p0526_outbound_rate_pacing.md) | Medium | `tokio::time::sleep_until`, paused test clock, `tokio::sync::Mutex` fairness, sliding window, cancellation safety | Original |
| 0527 | [A TTL Cache with an Injected Clock](exercises/p0527_ttl_cache.md) | Medium | `HashMap`, `Duration`, lazy expiry, injected `Clock` trait, `Borrow<Q>` lookups | Original |
| 0528 | [Singleflight, One Fetch for Many Waiters](exercises/p0528_singleflight_coalescing.md) | Hard | request coalescing, cache stampede, `tokio::sync::OnceCell`, `Arc`, cancellation safety, std `Mutex` vs `.await` | Original |
| 0529 | [A Log Batcher That Flushes on Size or Time](exercises/p0529_log_batcher_size_or_time.md) | Medium | `tokio::select!`, `mpsc::Receiver`, `sleep_until`, batching, `std::mem::take`, paused test clock | Original |
| 0530 | [Parse an HTTP Request Head](exercises/p0530_http_request_parse.md) | Medium | wire framing, `&[u8]`, `str::split_once`, slice patterns with `let ... else`, `eq_ignore_ascii_case`, strict parsing | Original |
| 0531 | [HTTP 402 Payment Gate](exercises/p0531_http_402_payment_gate.md) | Hard | Axum `middleware::from_fn_with_state`, `route_layer`, HTTP 402, x402 headers, `serde` camelCase, nonce replay protection, idempotency keys, `Mutex` never held across `.await` | Original |
| 0532 | [A JSON Tokenizer](exercises/p0532_json_tokenizer.md) | Medium | lexer, `char_indices`, `Peekable`, byte offsets, escape sequences, UTF-16 surrogate pairs, number grammar | Original |
| 0533 | [Parse JSON into a Value Tree](exercises/p0533_json_value_parser.md) | Hard | recursive descent, `enum` trees, `BTreeMap`, `Peekable`, recursion depth limit, integer vs float numbers | Original |
| 0534 | [JSON-RPC 2.0 Batch Dispatcher](exercises/p0534_json_rpc_batch_dispatcher.md) | Medium | JSON-RPC 2.0, `serde_json::Value`, absent vs `null`, batch and notification rules, error codes, `tokio::spawn`, `JoinHandle`, panic isolation | Original |
| 0535 | [Account Routes with Path Parameters](exercises/p0535_router_with_path_params.md) | Medium | Axum `Router`, `Path` extractor, typed path parameters, route precedence, fallback, `IntoResponse` | Original |
| 0536 | [Auth and Logging Middleware](exercises/p0536_middleware_chain.md) | Medium | Axum `middleware::from_fn`, `from_fn_with_state`, layer order, `route_layer`, request extensions, bearer tokens | Original |
| 0537 | [Shared Ledger State in Axum Handlers](exercises/p0537_handlers_with_shared_state.md) | Medium | Axum `State`, `Arc<AppState>`, `Send` + `Sync`, `std::sync::Mutex`, `AtomicU64`, not holding a guard across `.await`, `Json` bodies | Original |
| 0538 | [Cursor Pagination and Error-to-Status Mapping](exercises/p0538_cursor_pagination_and_errors.md) | Hard | cursor pagination, `Query` extractor, `impl IntoResponse` for an error enum, `From` + `?`, trait objects as router state, validating untrusted input without panics | Original |
| 0539 | [In-Memory Ledger Store with Commit and Rollback](exercises/p0539_repository_with_transactions.md) | Medium | transactions, atomic commit, rollback on `Drop`, read-your-writes, `tokio::sync::Mutex::lock_owned`, `OwnedMutexGuard`, RAII | Original |
| 0540 | [Optimistic Concurrency with Version Checks](exercises/p0540_optimistic_concurrency.md) | Medium | compare-and-swap on a version column, lost updates, retry loop, `async fn` in traits, generic async functions, error enums | Original |
| 0541 | [Async Connection Pool](exercises/p0541_async_connection_pool.md) | Hard | `tokio::sync::Semaphore`, `OwnedSemaphorePermit`, RAII guard with `Drop`, `Deref`/`DerefMut`, cancel safety, `timeout`, FIFO fairness | Original |
| 0542 | [Job Queue with Retries and a Dead-Letter Queue](exercises/p0542_job_queue_dead_letter.md) | Hard | delay queue, exponential backoff, dead-letter queue, `AsyncFnMut` closures, `tokio::time::Instant` and `sleep_until`, saturating `Duration` arithmetic, interior mutability | Original |
| 0543 | [A Topic Pub/Sub Bus](exercises/p0543_topic_pub_sub.md) | Medium | `tokio::sync::mpsc`, shared state behind `Arc<Mutex<_>>`, fan-out, cleanup of dead subscribers | Original |
| 0544 | [Event-Sourced Balances](exercises/p0544_event_sourcing_projection.md) | Medium | event sourcing, state machine with `enum`, atomic updates, `impl Future` in traits, paging an async store | Original |
| 0545 | [Rolling Latency Histograms](exercises/p0545_latency_metrics_p99.md) | Medium | histogram buckets, nearest-rank percentiles, rolling window, `tokio::time::Instant` with a paused clock, timing an async call | Original |
| 0546 | [An RPC Client with Failover](exercises/p0546_rpc_client_failover.md) | Medium | `tokio::time::timeout`, failure classification, endpoint health with a cool-down, `serde` decoding of JSON-RPC responses, `impl Future` in traits | Original |
| 0547 | [Dedup a Geyser Account Stream](exercises/p0547_geyser_update_dedup.md) | Medium | `mpsc` pipeline with backpressure, ordering by `(slot, write_version)`, decoding fixed-layout account data, `split_first_chunk` | Original |
| 0548 | [A Slot Indexer that Resumes from a Checkpoint](exercises/p0548_slot_indexer_with_checkpoint.md) | Medium | resumable async loops, checkpoints, skipped slots, atomic commit, error propagation with `?`, `RangeInclusive` | Original |
| 0549 | [A Reorg-Aware Indexer](exercises/p0549_reorg_aware_indexer.md) | Hard | fork handling, rollback, bounded history, planning before mutating, `Vec::split_off`, async store trait | Original |
| 0550 | [A Settlement Reconciliation Engine](exercises/p0550_settlement_engine.md) | Hard | reconciliation, paginated async fetch, retry with exponential backoff, error classification, `HashMap` grouping, slice patterns | Original |

<!-- PROBLEM_TABLE:END -->
