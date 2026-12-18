// ==================================================================
// PRACTICE 0415: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0415_graceful_shutdown_by_drop.md
// Run the tests:          cargo test practice::p0415
// ==================================================================

//! # Problem 0415: Graceful Shutdown by Drop
//!
//! - **Difficulty:** Medium
//! - **Topics:** `Drop`, closing a channel, `JoinHandle::join`, `Option::take`, background worker
//! - **Source:** Original · [The Rust Book 20.3](https://doc.rust-lang.org/book/ch20-03-graceful-shutdown-and-cleanup.html), [`Drop`](https://doc.rust-lang.org/std/ops/trait.Drop.html)
//!
//! ## Real-world context
//!
//! **From interviews:** scratch-building tasks such as a worker pool and a retry queue
//! ([Bobby Interview Notes: Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).
//!
//! Every background worker needs an answer to two questions: how does it stop, and what happens to
//! the work that is still queued? In Rust the answer is usually RAII: dropping the handle closes
//! the channel, the worker drains what is left, and `drop` waits for it.
//!
//! ## Problem
//!
//! `BatchWriter` is a log batcher. Callers hand it lines with `log`; one background worker thread
//! groups the lines into batches of `batch_size` and pushes every batch to a shared sink. The
//! type `WorkerGone` and the `Sink` alias are given. Implement:
//!
//! ```text
//! impl BatchWriter {
//!     pub fn new(batch_size: usize, sink: Sink) -> BatchWriter
//!     pub fn log(&self, line: &str) -> Result<(), WorkerGone>
//!     pub fn finish(self) -> usize
//! }
//! impl Drop for BatchWriter { fn drop(&mut self) }
//! ```
//!
//! - `new` starts the worker thread. It reads lines from a channel in order. Whenever it holds
//!   `batch_size` lines it pushes them to the sink as one `Vec<String>` (one batch).
//! - `log` queues one line for the worker. It is `&self`, so several threads can log at once
//!   through a shared reference. It returns `Err(WorkerGone)` if the worker has stopped.
//! - When no more lines can ever arrive, the worker pushes the **partial batch** it still holds
//!   (only if it is not empty) and ends. It never pushes an empty batch.
//! - Dropping a `BatchWriter` shuts the worker down gracefully: lines already queued are all
//!   written, the partial batch is flushed, and `drop` returns only **after** the worker has ended.
//!   So right after the writer is dropped, the sink holds every line that was logged.
//! - `finish(self)` does the same shutdown explicitly and returns the total number of lines the
//!   worker wrote. The `Drop` that runs afterwards at the end of `finish` must do nothing harmful.
//! - `drop` must never panic.
//!
//! ## Examples
//!
//! ```text
//! batch_size = 3, lines "l1" .. "l7" logged, then the writer is dropped
//! sink = [["l1","l2","l3"], ["l4","l5","l6"], ["l7"]]
//!
//! batch_size = 3, six lines logged, then dropped    -> two batches, no empty batch
//! batch_size = 3, nothing logged, then dropped      -> sink = []
//! batch_size = 2, four lines logged, finish()       -> returns 4, sink holds [[..,..],[..,..]]
//! ```
//!
//! ## Constraints
//!
//! - `batch_size >= 1`.
//! - Any number of threads may call `log` concurrently; lines of one thread keep their order.
//!
//! ## Hints
//!
//! 1. The worker loop `for line in receiver` ends when every `Sender` is dropped, after it has
//!    delivered the messages that were already queued. That is exactly the drain you need.
//! 2. `drop` gets `&mut self`, so it cannot move a field out. Store the `Sender` and the
//!    `JoinHandle` in `Option`s and use `Option::take`.
//! 3. Order matters in `drop`: close the channel **first**, then join. Joining first waits
//!    forever for a worker that is waiting for you.
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};

/// Where finished batches go.
pub type Sink = Arc<Mutex<Vec<Vec<String>>>>;

#[derive(Debug, PartialEq, Eq)]
pub struct WorkerGone;

pub struct BatchWriter {}

impl BatchWriter {
    pub fn new(batch_size: usize, sink: Sink) -> BatchWriter {
        todo!("Write your solution here")
    }

    pub fn log(&self, line: &str) -> Result<(), WorkerGone> {
        todo!("Write your solution here")
    }

    pub fn finish(mut self) -> usize {
        todo!("Write your solution here")
    }
}

impl Drop for BatchWriter {
    fn drop(&mut self) {
        let _ = &*self;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Duration;

    /// Runs `f` on its own thread and fails the test instead of hanging when it never returns.
    fn finishes<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(f());
        });
        match rx.recv_timeout(Duration::from_secs(20)) {
            Ok(value) => value,
            Err(RecvTimeoutError::Timeout) => {
                panic!("no result after 20 seconds: a worker was never told to stop")
            }
            Err(RecvTimeoutError::Disconnected) => panic!("the code under test panicked"),
        }
    }

    /// Creates a writer, lets `use_writer` log through it, drops it and returns what the sink holds.
    fn batches_after_drop(
        batch_size: usize,
        use_writer: impl FnOnce(&BatchWriter) + Send + 'static,
    ) -> Vec<Vec<String>> {
        finishes(move || {
            let sink: Sink = Arc::new(Mutex::new(Vec::new()));
            let writer = BatchWriter::new(batch_size, Arc::clone(&sink));
            use_writer(&writer);
            drop(writer);
            // Right after `drop` the worker has ended: nothing else can still be written.
            sink.lock().unwrap().clone()
        })
    }

    fn lines(n: usize) -> Vec<String> {
        (1..=n).map(|i| format!("l{i}")).collect()
    }

    fn log_all(writer: &BatchWriter, lines: &[String]) {
        for line in lines {
            writer.log(line).unwrap();
        }
    }

    #[test]
    fn example_full_batches_then_the_remainder_on_drop() {
        let input = lines(7);
        let batches = batches_after_drop(3, move |w| log_all(w, &input));
        assert_eq!(
            batches,
            [vec!["l1", "l2", "l3"], vec!["l4", "l5", "l6"], vec!["l7"]]
        );
    }

    #[test]
    fn exact_multiple_leaves_no_empty_batch() {
        let input = lines(6);
        let batches = batches_after_drop(3, move |w| log_all(w, &input));
        assert_eq!(batches, [vec!["l1", "l2", "l3"], vec!["l4", "l5", "l6"]]);
    }

    #[test]
    fn dropping_an_idle_writer_writes_nothing() {
        assert!(batches_after_drop(3, |_| {}).is_empty());
    }

    #[test]
    fn batch_size_one_writes_each_line_alone() {
        let input = lines(3);
        let batches = batches_after_drop(1, move |w| log_all(w, &input));
        assert_eq!(batches, [vec!["l1"], vec!["l2"], vec!["l3"]]);
    }

    #[test]
    fn drop_waits_until_everything_queued_is_written() {
        let input = lines(2_000);
        let expected = input.clone();
        let batches = batches_after_drop(64, move |w| log_all(w, &input));
        assert_eq!(batches.len(), 2_000usize.div_ceil(64));
        assert!(batches[..batches.len() - 1].iter().all(|b| b.len() == 64));
        let flat: Vec<String> = batches.into_iter().flatten().collect();
        assert_eq!(flat, expected);
    }

    #[test]
    fn finish_reports_the_number_of_lines_written() {
        let (written, batches) = finishes(|| {
            let sink: Sink = Arc::new(Mutex::new(Vec::new()));
            let writer = BatchWriter::new(2, Arc::clone(&sink));
            log_all(&writer, &lines(5));
            let written = writer.finish();
            let batches = sink.lock().unwrap().clone();
            (written, batches)
        });
        assert_eq!(written, 5);
        assert_eq!(batches, [vec!["l1", "l2"], vec!["l3", "l4"], vec!["l5"]]);
    }

    #[test]
    fn finish_on_an_idle_writer_returns_zero() {
        let written = finishes(|| BatchWriter::new(4, Arc::new(Mutex::new(Vec::new()))).finish());
        assert_eq!(written, 0);
    }

    #[test]
    fn several_threads_can_log_through_one_shared_writer() {
        let batches = batches_after_drop(10, |writer| {
            thread::scope(|scope| {
                for t in 0..4 {
                    scope.spawn(move || {
                        for i in 0..25 {
                            writer.log(&format!("t{t}-{i}")).unwrap();
                        }
                    });
                }
            });
        });
        let flat: Vec<String> = batches.into_iter().flatten().collect();
        assert_eq!(flat.len(), 100);
        for t in 0..4 {
            let own: Vec<&String> = flat
                .iter()
                .filter(|l| l.starts_with(&format!("t{t}-")))
                .collect();
            let expected: Vec<String> = (0..25).map(|i| format!("t{t}-{i}")).collect();
            assert_eq!(own, expected.iter().collect::<Vec<_>>());
        }
    }

    #[test]
    fn writers_do_not_share_state() {
        finishes(|| {
            let sink_a: Sink = Arc::new(Mutex::new(Vec::new()));
            let sink_b: Sink = Arc::new(Mutex::new(Vec::new()));
            let a = BatchWriter::new(2, Arc::clone(&sink_a));
            let b = BatchWriter::new(2, Arc::clone(&sink_b));
            a.log("a1").unwrap();
            b.log("b1").unwrap();
            b.log("b2").unwrap();
            drop(a);
            drop(b);
            assert_eq!(*sink_a.lock().unwrap(), [vec!["a1"]]);
            assert_eq!(*sink_b.lock().unwrap(), [vec!["b1", "b2"]]);
        });
    }
}
