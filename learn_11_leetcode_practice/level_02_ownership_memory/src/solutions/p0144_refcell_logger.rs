//! # Problem 0144: Log Through a Shared Reference
//!
//! - **Difficulty:** Easy
//! - **Topics:** interior mutability, `RefCell`, `&self` methods, struct holding a reference
//! - **Source:** Original · [The Rust Book 15.5](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html)
//!
//! ## Real-world context
//!
//! **From interviews:** ownership rules, move vs `Copy` vs `Clone`, lifetime elision and smart
//! pointers
//! ([techinterview.org: Rust interview questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).
//!
//! Components that log or collect metrics are called through `&self`. Interior mutability lets them
//! record data without requiring `&mut` everywhere.
//!
//! ## Problem
//!
//! A `Logger` collects log lines in a `RefCell<Vec<String>>` (the field is already declared for
//! you). Every method takes `&self`, never `&mut self`, so many components can share one logger.
//!
//! - `Logger::new() -> Logger` creates an empty logger.
//! - `log(&self, msg: &str)` appends `msg` as a new line.
//! - `lines(&self) -> Vec<String>` returns a copy of all lines, oldest first.
//! - `count(&self) -> usize` returns how many lines have been logged.
//!
//! A `Processor` is given: it holds a name and a shared reference to a `Logger`. Implement
//! `process(&self, slot: u64) -> u64`. It logs the line `"<name> processed slot <slot>"` and
//! returns `slot * 2`.
//!
//! ## Examples
//!
//! ```text
//! logger = Logger::new()
//! logger.log("start")
//! logger.lines() -> ["start"],  logger.count() -> 1
//!
//! logger = Logger::new()
//! a = Processor { name: "a", logger: &logger }
//! b = Processor { name: "b", logger: &logger }
//! a.process(1) -> 2,  b.process(5) -> 10
//! logger.lines() -> ["a processed slot 1", "b processed slot 5"]
//! ```
//!
//! ## Constraints
//!
//! - `slot` is at most `u64::MAX / 2`, so doubling it never overflows.
//! - Lines keep the order in which they were logged, across all processors.
//!
//! ## Hints
//!
//! 1. `RefCell::borrow_mut()` returns a guard that derefs to the `Vec`. The borrow ends when the
//!    guard is dropped.
//! 2. `lines()` cannot hand out a reference into the `RefCell`, because the borrow guard dies at
//!    the end of the method. Return an owned `Vec` instead.
// @solution-start remove
//!
//! ## Solution
//!
//! **Idea:** push into the `Vec` through `borrow_mut()`, and read through `borrow()`.
//!
//! **Rust concepts:**
//! - `RefCell<T>` moves the borrow check from compile time to run time. Calling `borrow_mut()`
//!   on a shared `&RefCell<T>` is allowed, and it panics only if another borrow is still alive.
//!   Here every guard is a temporary, so no two borrows ever overlap.
//! - Two `Processor`s can hold `&Logger` at the same time, because shared references may alias.
//!   The mutation happens inside the `RefCell`, not through the reference.
// @solution-end
use std::cell::RefCell;

#[derive(Default)]
pub struct Logger {
    lines: RefCell<Vec<String>>,
}

impl Logger {
    pub fn new() -> Self {
        // @solution-start
        Self::default()
        // @solution-end
    }

    pub fn log(&self, msg: &str) {
        // @solution-start
        self.lines.borrow_mut().push(msg.to_string());
        // @solution-end
    }

    pub fn lines(&self) -> Vec<String> {
        // @solution-start
        self.lines.borrow().clone()
        // @solution-end
    }

    pub fn count(&self) -> usize {
        // @solution-start
        self.lines.borrow().len()
        // @solution-end
    }
}

pub struct Processor<'a> {
    pub name: &'static str,
    pub logger: &'a Logger,
}

impl Processor<'_> {
    pub fn process(&self, slot: u64) -> u64 {
        // @solution-start
        self.logger
            .log(&format!("{} processed slot {slot}", self.name));
        slot * 2
        // @solution-end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_log_and_read_back() {
        let logger = Logger::new();
        logger.log("start");
        assert_eq!(
            (logger.lines(), logger.count()),
            (vec!["start".to_string()], 1)
        );
    }

    #[test]
    fn two_processors_share_one_logger() {
        let logger = Logger::new();
        let a = Processor {
            name: "a",
            logger: &logger,
        };
        let b = Processor {
            name: "b",
            logger: &logger,
        };
        assert_eq!((a.process(1), b.process(5)), (2, 10));
        assert_eq!(logger.lines(), ["a processed slot 1", "b processed slot 5"]);
    }

    #[test]
    fn new_logger_is_empty() {
        assert_eq!(Logger::new().count(), 0);
    }

    #[test]
    fn lines_is_a_snapshot() {
        let logger = Logger::new();
        logger.log("one");
        let before = logger.lines();
        logger.log("two");
        assert_eq!(before, ["one"]);
        assert_eq!(logger.lines(), ["one", "two"]);
    }
}
