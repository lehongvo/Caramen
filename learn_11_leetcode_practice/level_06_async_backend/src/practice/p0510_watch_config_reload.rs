// ==================================================================
// PRACTICE 0510: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0510_watch_config_reload.md
// Run the tests:          cargo test practice::p0510
// ==================================================================

//! # Problem 0510: Watch Config Reload
//!
//! - **Difficulty:** Medium
//! - **Topics:** `tokio::sync::watch`, `send_if_modified`, `borrow_and_update`, `changed`, task shutdown
//! - **Source:** Original · [`tokio::sync::watch`](https://docs.rs/tokio/latest/tokio/sync/watch/index.html), [`watch::Receiver::changed`](https://docs.rs/tokio/latest/tokio/sync/watch/struct.Receiver.html#method.changed)
//!
//! ## Real-world context
//!
//! **From job descriptions:** a Rust backend stack of "Tokio, Axum, Tonic, Hyper, Bytes, Serde, Tracing"
//! with PostgreSQL, Redis and an event-driven design ([Tubi: Senior Software Engineer (Rust)](https://job-boards.greenhouse.io/tubitv/jobs/7476853)).
//!
//! Long-running services such as an RPC gateway or an indexer reload settings (the RPC URL, the retry
//! budget) without a restart. A `watch` channel is the standard way to hand the newest value to many
//! tasks: each task only cares about the latest config, never about the history.
//!
//! ## Problem
//!
//! A `ConfigPublisher` owns the live `Config` inside a `tokio::sync::watch` channel. Workers hold a
//! `watch::Receiver<Config>` and apply every new config. Implement:
//!
//! ```text
//! impl ConfigPublisher {
//!     pub fn new(initial: Config) -> ConfigPublisher
//!     pub fn current(&self) -> Config
//!     pub fn subscribe(&self) -> watch::Receiver<Config>
//!     pub fn reload(&self, new: Config) -> bool
//! }
//! pub async fn run_worker(rx: watch::Receiver<Config>, applied: mpsc::UnboundedSender<Config>)
//! ```
//!
//! - `current` returns a clone of the latest config. `subscribe` returns a new receiver that
//!   already counts the current config as seen.
//! - `reload` replaces the config and wakes every receiver, but only if `new` differs from the
//!   current config. It returns `true` when it replaced the config and `false` when it changed
//!   nothing (then no receiver is woken). It must also work when no receiver exists.
//! - `run_worker` sends to `applied`, in this order: the config the receiver sees when the worker
//!   starts (including a reload that happened after the receiver was created but before the worker
//!   ran), then every later config. A `watch` channel stores one value, so if several reloads
//!   happen before the worker gets to run, it applies only the newest one. A single reload is
//!   never applied twice.
//! - `run_worker` returns when the publisher is dropped (after applying the last config it had not
//!   yet seen) or when `applied` has no receiver any more.
//!
//! ## Examples
//!
//! ```text
//! publisher = ConfigPublisher::new(A)      worker started with publisher.subscribe()
//! applied receives: A
//!
//! publisher.reload(B)  -> true             applied receives: B
//! publisher.reload(B)  -> false            nothing is sent
//!
//! publisher.reload(C); publisher.reload(D)   (no await between the two calls)
//! applied receives: D                        (C is skipped: only the latest value is kept)
//!
//! drop(publisher)                          the worker returns, `applied` is closed
//! ```
//!
//! ## Constraints
//!
//! - One publisher, any number of workers. `Config` is small and cheap to clone.
//! - Do not keep the guard returned by `borrow()` alive across an `.await`: it holds a read lock
//!   that blocks `reload`.
//!
//! ## Hints
//!
//! 1. `watch::Sender::send_if_modified` runs a closure on the stored value and wakes the receivers
//!    only if the closure returns `true`.
//! 2. `Receiver::borrow_and_update` reads the value and marks it as seen. Plain `borrow` does not,
//!    so the next `changed().await` would return immediately for a value you already applied.
//! 3. `Receiver::changed` returns `Err` once the `Sender` is gone. Loop: apply the value, then
//!    wait for the next change.
use tokio::sync::{mpsc, watch};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub rpc_url: String,
    pub max_retries: u32,
}

pub struct ConfigPublisher {}

impl ConfigPublisher {
    pub fn new(initial: Config) -> ConfigPublisher {
        todo!("Write your solution here")
    }

    pub fn current(&self) -> Config {
        todo!("Write your solution here")
    }

    pub fn subscribe(&self) -> watch::Receiver<Config> {
        todo!("Write your solution here")
    }

    pub fn reload(&self, new: Config) -> bool {
        todo!("Write your solution here")
    }
}

pub async fn run_worker(mut rx: watch::Receiver<Config>, applied: mpsc::UnboundedSender<Config>) {
    todo!("Write your solution here")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tokio::task::JoinHandle;
    use tokio::time::{sleep, timeout};

    fn cfg(url: &str, max_retries: u32) -> Config {
        Config {
            rpc_url: url.into(),
            max_retries,
        }
    }

    /// Starts a worker on a fresh receiver. The paused clock lets the timeouts below fail
    /// instantly instead of hanging the test when the worker misbehaves.
    fn start(publisher: &ConfigPublisher) -> (JoinHandle<()>, mpsc::UnboundedReceiver<Config>) {
        let (applied, applied_rx) = mpsc::unbounded_channel();
        let worker = tokio::spawn(run_worker(publisher.subscribe(), applied));
        (worker, applied_rx)
    }

    async fn next(applied_rx: &mut mpsc::UnboundedReceiver<Config>) -> Option<Config> {
        timeout(Duration::from_secs(5), applied_rx.recv())
            .await
            .expect("the worker applied nothing")
    }

    /// Lets every ready task run until all of them wait again.
    async fn settle() {
        sleep(Duration::from_millis(1)).await;
    }

    #[tokio::test(start_paused = true)]
    async fn worker_applies_the_current_config_first() {
        let publisher = ConfigPublisher::new(cfg("https://rpc-a", 3));
        let (_worker, mut applied_rx) = start(&publisher);
        assert_eq!(next(&mut applied_rx).await, Some(cfg("https://rpc-a", 3)));
    }

    #[tokio::test(start_paused = true)]
    async fn worker_applies_each_reload_in_turn() {
        let publisher = ConfigPublisher::new(cfg("https://rpc-a", 3));
        let (_worker, mut applied_rx) = start(&publisher);
        next(&mut applied_rx).await;

        assert!(publisher.reload(cfg("https://rpc-b", 3)));
        assert_eq!(next(&mut applied_rx).await, Some(cfg("https://rpc-b", 3)));
        assert!(publisher.reload(cfg("https://rpc-b", 5)));
        assert_eq!(next(&mut applied_rx).await, Some(cfg("https://rpc-b", 5)));
        assert_eq!(publisher.current(), cfg("https://rpc-b", 5));
    }

    #[tokio::test(start_paused = true)]
    async fn reload_with_an_equal_config_wakes_nobody() {
        let publisher = ConfigPublisher::new(cfg("https://rpc-a", 3));
        let mut rx = publisher.subscribe();

        assert!(!publisher.reload(cfg("https://rpc-a", 3)));
        assert!(!rx.has_changed().unwrap());

        assert!(publisher.reload(cfg("https://rpc-a", 4)));
        assert!(rx.has_changed().unwrap());
        assert_eq!(*rx.borrow_and_update(), cfg("https://rpc-a", 4));
    }

    #[tokio::test(start_paused = true)]
    async fn reload_works_without_any_receiver() {
        let publisher = ConfigPublisher::new(cfg("https://rpc-a", 3));
        assert!(publisher.reload(cfg("https://rpc-b", 3)));
        assert_eq!(publisher.current(), cfg("https://rpc-b", 3));
        // A receiver created later starts from the latest value.
        assert_eq!(*publisher.subscribe().borrow(), cfg("https://rpc-b", 3));
    }

    #[tokio::test(start_paused = true)]
    async fn quick_reloads_collapse_into_the_latest_config() {
        let publisher = ConfigPublisher::new(cfg("https://rpc-a", 3));
        let (_worker, mut applied_rx) = start(&publisher);
        next(&mut applied_rx).await;

        // No await between the reloads, so the worker cannot run in between.
        publisher.reload(cfg("https://rpc-c", 3));
        publisher.reload(cfg("https://rpc-d", 3));
        assert_eq!(next(&mut applied_rx).await, Some(cfg("https://rpc-d", 3)));

        settle().await;
        assert!(
            applied_rx.try_recv().is_err(),
            "the skipped config must not appear"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_change_made_before_the_worker_runs_is_applied_once() {
        let publisher = ConfigPublisher::new(cfg("https://rpc-a", 3));
        let (applied, mut applied_rx) = mpsc::unbounded_channel();
        let rx = publisher.subscribe();
        publisher.reload(cfg("https://rpc-b", 3)); // the receiver has not seen this yet
        let _worker = tokio::spawn(run_worker(rx, applied));

        assert_eq!(next(&mut applied_rx).await, Some(cfg("https://rpc-b", 3)));
        settle().await;
        assert!(applied_rx.try_recv().is_err(), "applied twice in a row");

        publisher.reload(cfg("https://rpc-c", 3));
        assert_eq!(next(&mut applied_rx).await, Some(cfg("https://rpc-c", 3)));
    }

    #[tokio::test(start_paused = true)]
    async fn last_reload_is_applied_before_the_worker_stops() {
        let publisher = ConfigPublisher::new(cfg("https://rpc-a", 3));
        let (worker, mut applied_rx) = start(&publisher);
        next(&mut applied_rx).await;

        publisher.reload(cfg("https://rpc-b", 3));
        drop(publisher);

        assert_eq!(next(&mut applied_rx).await, Some(cfg("https://rpc-b", 3)));
        assert_eq!(next(&mut applied_rx).await, None);
        timeout(Duration::from_secs(5), worker)
            .await
            .expect("the worker never returned")
            .unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn worker_stops_when_nobody_reads_applied_configs() {
        let publisher = ConfigPublisher::new(cfg("https://rpc-a", 3));
        let (worker, mut applied_rx) = start(&publisher);
        next(&mut applied_rx).await;
        drop(applied_rx);

        publisher.reload(cfg("https://rpc-b", 3));
        timeout(Duration::from_secs(5), worker)
            .await
            .expect("the worker never returned")
            .unwrap();
    }
}
