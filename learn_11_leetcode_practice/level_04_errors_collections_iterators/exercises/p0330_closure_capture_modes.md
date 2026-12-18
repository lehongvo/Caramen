# Problem 0330: Closure Capture Modes

- **Difficulty:** Medium
- **Topics:** closures, `Fn`, `FnMut`, `FnOnce`, `move`, `impl Fn` return types, `Box<dyn FnMut>`, static vs dynamic dispatch
- **Source:** Original · [Rust Book 13.1: Closures](https://doc.rust-lang.org/book/ch13-01-closures.html), [`std::ops::FnOnce`](https://doc.rust-lang.org/std/ops/trait.FnOnce.html), [Rust Book 18.2: Trait Objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)

## Real-world context

**From interviews:** Rust interview questions on traits and generics, including `impl Trait`
versus `dyn Trait` ([techinterview.org: Rust Interview Questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

Transaction pipelines are wired with callbacks: a filter that decides what to keep, a counter
that numbers requests, a one-time notification when the first transfer is confirmed, and a hook
list that fans every transfer out to subscribers. Which of `Fn`, `FnMut` and `FnOnce` a
callback needs decides how it may capture its environment, and whether it can be stored as
`Box<dyn ...>`.

## Problem

The types `Transfer { from, to, amount, memo }` and `Receipt { memo, amount }` are written.
Implement:

```text
pub fn min_amount_filter(min: u64) -> impl Fn(&Transfer) -> bool
pub fn sequence_generator(start: u64) -> impl FnMut() -> u64
pub fn deferred_receipt(transfer: Transfer) -> impl FnOnce() -> Receipt

impl Hooks {
    pub fn on_every_transfer(&mut self, handler: impl FnMut(&Transfer) + 'static)
    pub fn on_next_transfer(&mut self, handler: impl FnOnce(&Transfer) + 'static)
    pub fn dispatch(&mut self, transfer: &Transfer)
}
```

- `min_amount_filter(min)` returns a closure that is `true` for transfers whose `amount` is at
  least `min`. It only reads what it captured, so it is an `Fn`: it can be called any number of
  times, also through a shared reference.
- `sequence_generator(start)` returns a closure that yields `start`, `start + 1`, `start + 2`,
  ... one value per call. It changes its own state, so it is an `FnMut`. At `u64::MAX` it
  stays there instead of overflowing.
- `deferred_receipt(transfer)` returns a closure that, when called, builds a `Receipt` holding
  the transfer's `memo` and `amount`. The `memo` is **moved** into the receipt, not cloned, so
  the closure is an `FnOnce`: it can run once.
- `Hooks` keeps two kinds of handlers. `dispatch(&transfer)` calls every `on_every_transfer`
  handler in registration order, then every pending `on_next_transfer` handler in
  registration order, and then forgets the one-shot handlers. A one-shot handler registered
  after a `dispatch` runs on the next `dispatch`. Handlers are stored as boxed trait objects.

## Examples

```text
let keep = min_amount_filter(100);
keep(&transfer_of(99))  -> false        keep(&transfer_of(100)) -> true

let mut next_id = sequence_generator(7);
next_id(), next_id(), next_id()         -> 7, 8, 9

let settle = deferred_receipt(Transfer { from: "alice", to: "bob", amount: 50, memo: "rent" });
settle()                                -> Receipt { memo: "rent", amount: 50 }

hooks.on_next_transfer(log "once");  hooks.on_every_transfer(log "every");
hooks.dispatch(&t); hooks.dispatch(&t)  -> log: ["every", "once", "every"]
```

## Constraints

- Do not clone the `memo`. Do not use `RefCell`, `Rc` or `Mutex` inside the solution.
- Handlers do not return values and never panic.

## Hints

1. Every `Fn` is also an `FnMut`, and every `FnMut` is also an `FnOnce`. The bound on the
   function says what the callee needs, not what the closure happens to be.
2. `move` makes a closure take ownership of what it uses. For `sequence_generator`, put the
   counter in a local `let mut` first, and let the closure own it.
3. A `Box<dyn FnOnce(..)>` can be called by value (`handler(arg)`). `Vec::drain(..)` hands the
   boxes out by value, which also empties the vector.

## Starter code

Write your code in [`src/practice/p0330_closure_capture_modes.rs`](../src/practice/p0330_closure_capture_modes.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0330
```

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Transfer {
    pub from: String,
    pub to: String,
    pub amount: u64,
    pub memo: String,
}

#[derive(Debug, PartialEq)]
pub struct Receipt {
    pub memo: String,
    pub amount: u64,
}

pub fn min_amount_filter(min: u64) -> impl Fn(&Transfer) -> bool {
    |_transfer| todo!()
}

pub fn sequence_generator(start: u64) -> impl FnMut() -> u64 {
    || todo!()
}

pub fn deferred_receipt(transfer: Transfer) -> impl FnOnce() -> Receipt {
    || todo!()
}

#[derive(Default)]
pub struct Hooks {}

impl Hooks {
    pub fn on_every_transfer(&mut self, handler: impl FnMut(&Transfer) + 'static) {
        todo!("Write your solution here")
    }

    pub fn on_next_transfer(&mut self, handler: impl FnOnce(&Transfer) + 'static) {
        todo!("Write your solution here")
    }

    pub fn dispatch(&mut self, transfer: &Transfer) {
        todo!("Write your solution here")
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    fn transfer(amount: u64) -> Transfer {
        Transfer {
            from: "alice".into(),
            to: "bob".into(),
            amount,
            memo: "rent".into(),
        }
    }

    type Log = Rc<RefCell<Vec<String>>>;

    fn count_matching(transfers: &[Transfer], keep: &impl Fn(&Transfer) -> bool) -> usize {
        transfers.iter().filter(|t| keep(t)).count()
    }

    #[test]
    fn filter_keeps_transfers_at_or_above_the_minimum() {
        let keep = min_amount_filter(100);
        assert!(!keep(&transfer(99)));
        assert!(keep(&transfer(100)));
        assert!(keep(&transfer(u64::MAX)));
    }

    #[test]
    fn filter_can_be_shared_between_two_passes() {
        let transfers = [transfer(5), transfer(50), transfer(500)];
        let keep = min_amount_filter(50);
        assert_eq!(count_matching(&transfers, &keep), 2);
        assert_eq!(count_matching(&transfers, &keep), 2);
    }

    #[test]
    fn sequence_counts_up_from_start() {
        let mut next_id = sequence_generator(7);
        assert_eq!(next_id(), 7);
        assert_eq!(next_id(), 8);
        assert_eq!(next_id(), 9);
    }

    #[test]
    fn sequences_do_not_share_state() {
        let mut a = sequence_generator(0);
        let mut b = sequence_generator(100);
        assert_eq!((a(), b(), a(), b()), (0, 100, 1, 101));
    }

    #[test]
    fn sequence_sticks_at_the_maximum() {
        let mut next_id = sequence_generator(u64::MAX - 1);
        assert_eq!(next_id(), u64::MAX - 1);
        assert_eq!(next_id(), u64::MAX);
        assert_eq!(next_id(), u64::MAX);
    }

    #[test]
    fn deferred_receipt_moves_the_memo_into_the_receipt() {
        let settle = deferred_receipt(transfer(50));
        let receipt = settle();
        assert_eq!(
            receipt,
            Receipt {
                memo: "rent".into(),
                amount: 50
            }
        );
    }

    #[test]
    fn every_handlers_run_in_registration_order_on_each_dispatch() {
        let log = Log::default();
        let mut hooks = Hooks::default();
        for name in ["a", "b"] {
            let log = Rc::clone(&log);
            hooks.on_every_transfer(move |t| log.borrow_mut().push(format!("{name}:{}", t.amount)));
        }
        hooks.dispatch(&transfer(1));
        hooks.dispatch(&transfer(2));
        assert_eq!(*log.borrow(), ["a:1", "b:1", "a:2", "b:2"]);
    }

    #[test]
    fn an_every_handler_keeps_its_own_running_state() {
        let latest_total = Rc::new(Cell::new(0));
        let mut hooks = Hooks::default();
        let mut total = 0;
        let sink = Rc::clone(&latest_total);
        hooks.on_every_transfer(move |t| {
            total += t.amount;
            sink.set(total);
        });
        for amount in [10, 20, 30] {
            hooks.dispatch(&transfer(amount));
        }
        assert_eq!(latest_total.get(), 60);
    }

    #[test]
    fn a_one_shot_handler_runs_once_and_may_consume_what_it_owns() {
        let log = Log::default();
        let mut hooks = Hooks::default();
        let owned_note = String::from("first confirmation");
        let sink = Rc::clone(&log);
        hooks.on_next_transfer(move |_| sink.borrow_mut().push(owned_note));
        hooks.dispatch(&transfer(1));
        hooks.dispatch(&transfer(2));
        assert_eq!(*log.borrow(), ["first confirmation"]);
    }

    #[test]
    fn every_handlers_run_before_one_shot_handlers() {
        let log = Log::default();
        let mut hooks = Hooks::default();
        let sink = Rc::clone(&log);
        hooks.on_next_transfer(move |_| sink.borrow_mut().push("once".into()));
        let sink = Rc::clone(&log);
        hooks.on_every_transfer(move |_| sink.borrow_mut().push("every".into()));
        hooks.dispatch(&transfer(1));
        hooks.dispatch(&transfer(2));
        assert_eq!(*log.borrow(), ["every", "once", "every"]);
    }

    #[test]
    fn a_one_shot_registered_later_waits_for_the_next_dispatch() {
        let log = Log::default();
        let mut hooks = Hooks::default();
        hooks.dispatch(&transfer(1));
        let sink = Rc::clone(&log);
        hooks.on_next_transfer(move |t| sink.borrow_mut().push(format!("saw {}", t.amount)));
        assert!(log.borrow().is_empty());
        hooks.dispatch(&transfer(2));
        hooks.dispatch(&transfer(3));
        assert_eq!(*log.borrow(), ["saw 2"]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each factory returns a `move` closure that owns the data it needs. `Hooks` stores
handlers in two `Vec`s of boxed trait objects, and `dispatch` calls the `FnMut` ones through
`&mut` and consumes the `FnOnce` ones with `drain`.

**Rust concepts:**
- The capture mode is inferred from the body. Reading a captured value makes the closure `Fn`,
  mutating it makes it `FnMut`, moving it out makes it `FnOnce`. `move` only decides *how* the
  value gets into the closure (by value instead of by reference).
- [`impl Fn`](https://doc.rust-lang.org/book/ch13-01-closures.html) in return position hides
  the unnameable closure type and keeps static dispatch: the call can be inlined.
- `Box<dyn FnMut(&Transfer)>` is dynamic dispatch. It lets one `Vec` hold closures of
  different types. The `'static` bound on the registration methods is what lets the box
  outlive the call.
- Calling `Box<dyn FnOnce>` moves the closure, so each one-shot handler runs at most once.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Transfer {
    pub from: String,
    pub to: String,
    pub amount: u64,
    pub memo: String,
}

#[derive(Debug, PartialEq)]
pub struct Receipt {
    pub memo: String,
    pub amount: u64,
}

pub fn min_amount_filter(min: u64) -> impl Fn(&Transfer) -> bool {
    move |transfer| transfer.amount >= min
}

pub fn sequence_generator(start: u64) -> impl FnMut() -> u64 {
    let mut next = start;
    move || {
        let id = next;
        next = next.saturating_add(1);
        id
    }
}

pub fn deferred_receipt(transfer: Transfer) -> impl FnOnce() -> Receipt {
    move || Receipt {
        memo: transfer.memo,
        amount: transfer.amount,
    }
}

type EveryHandler = Box<dyn FnMut(&Transfer)>;
type NextOnlyHandler = Box<dyn FnOnce(&Transfer)>;

#[derive(Default)]
pub struct Hooks {
    every: Vec<EveryHandler>,
    next_only: Vec<NextOnlyHandler>,
}

impl Hooks {
    pub fn on_every_transfer(&mut self, handler: impl FnMut(&Transfer) + 'static) {
        self.every.push(Box::new(handler));
    }

    pub fn on_next_transfer(&mut self, handler: impl FnOnce(&Transfer) + 'static) {
        self.next_only.push(Box::new(handler));
    }

    pub fn dispatch(&mut self, transfer: &Transfer) {
        for handler in &mut self.every {
            handler(transfer);
        }
        for handler in self.next_only.drain(..) {
            handler(transfer);
        }
    }
}
```

Full tested solution: [`src/solutions/p0330_closure_capture_modes.rs`](../src/solutions/p0330_closure_capture_modes.rs)

</details>
