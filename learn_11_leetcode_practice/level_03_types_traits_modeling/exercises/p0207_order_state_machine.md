# Problem 0207: Order State Machine

- **Difficulty:** Medium
- **Topics:** state machine, enums with data, `&mut self` transitions, `Result`, error priority, early `return` in `match`
- **Source:** Original · [The Rust Book 6.2: The match Control Flow Construct](https://doc.rust-lang.org/book/ch06-02-match.html), [The Rust Book 18.3: Implementing an Object-Oriented Design Pattern](https://doc.rust-lang.org/book/ch18-03-oo-design-patterns.html)

## Real-world context

**From job descriptions:** building an "on-chain order book and matching engine in Rust", with risk checks and state transitions ([Startale: Senior Rust Blockchain Engineer](https://startale.com/en/career/4922565008?gh_jid=4922565008)).

A matching engine keeps every resting order in a small state machine: it is new, partly filled,
filled or canceled, and only some events are legal in each state. Replaying the same events must
give the same states, and an illegal event such as a fill after a cancel must be an error, not a
silent change.

## Problem

An `Order` has a total quantity and a state. The state and the error types are already written:

```text
pub enum OrderState {
    New,
    PartiallyFilled { filled: u64 },
    Filled,
    Canceled { filled: u64 },
}

pub enum OrderError { ZeroQuantity, AlreadyFinal, Overfill { remaining: u64 } }
```

```text
  New --fill(part)--> PartiallyFilled --fill(rest)--> Filled
   |  \                    |
   |   +--fill(all)------------------------------->  Filled
   |                       |
   +--cancel--> Canceled { filled: 0 }     +--cancel--> Canceled { filled }
```

`Filled` and `Canceled` are final: no event leaves them. Declare the private fields of `Order`
yourself (the total quantity and the current state) and implement:

```text
impl Order {
    pub fn new(qty: u64) -> Result<Order, OrderError>
    pub fn state(&self) -> OrderState
    pub fn filled(&self) -> u64
    pub fn remaining(&self) -> u64
    pub fn fill(&mut self, qty: u64) -> Result<(), OrderError>
    pub fn cancel(&mut self) -> Result<(), OrderError>
}
```

- `new(qty)` creates a `New` order. A quantity of `0` is `Err(ZeroQuantity)`.
- `state()` returns the current state.
- `filled()` is the quantity filled so far: `0` for `New`, the `filled` field for
  `PartiallyFilled` and `Canceled`, and the total quantity for `Filled`.
- `remaining()` is the quantity that can still be filled: total minus filled for `New` and
  `PartiallyFilled`, and `0` for the two final states.
- `fill(qty)` records a fill. It checks, in this order: the order must not be final
  (`Err(AlreadyFinal)`), `qty` must not be `0` (`Err(ZeroQuantity)`), and `qty` must not exceed
  the remaining quantity (`Err(Overfill { remaining })`, with the remaining quantity before this
  fill). A fill that reaches the total quantity makes the order `Filled`, a smaller one makes it
  `PartiallyFilled` with the new filled quantity.
- `cancel()` turns `New` or `PartiallyFilled` into `Canceled` and keeps the filled quantity.
  Canceling a final order is `Err(AlreadyFinal)`.
- When a method returns an error, the order is exactly as it was before the call.

## Examples

```text
let mut order = Order::new(100)?;     state: New                          filled 0   remaining 100
order.fill(30)   -> Ok(())            state: PartiallyFilled { filled: 30 }   filled 30  remaining 70
order.fill(80)   -> Err(Overfill { remaining: 70 })     (state is unchanged)
order.fill(70)   -> Ok(())            state: Filled                       filled 100 remaining 0
order.cancel()   -> Err(AlreadyFinal)

let mut order = Order::new(100)?;
order.fill(30)   -> Ok(())
order.cancel()   -> Ok(())            state: Canceled { filled: 30 }      filled 30  remaining 0
order.fill(1)    -> Err(AlreadyFinal)

Order::new(0)    -> Err(ZeroQuantity)
```

## Constraints

- The total quantity and every fill quantity are any `u64` values. The sum of the fills of an
  order never exceeds its total quantity, so no overflow can happen if you check `Overfill`
  before adding.

## Hints

1. Start `fill` with a `match` on the state that returns the `filled` quantity so far for
   `New` and `PartiallyFilled`, and returns the error for the final states.
2. Compute the remaining quantity as `total - filled` and compare `qty` with it before you
   add anything: `filled + qty` is then safe.
3. In `cancel`, a `match` that assigns `self.state` in each arm and uses `return Err(..)` in
   the final arm leaves the state untouched on error.

## Starter code

Write your code in [`src/practice/p0207_order_state_machine.rs`](../src/practice/p0207_order_state_machine.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0207
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderState {
    New,
    PartiallyFilled { filled: u64 },
    Filled,
    Canceled { filled: u64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderError {
    ZeroQuantity,
    AlreadyFinal,
    Overfill { remaining: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {}

impl Order {
    pub fn new(qty: u64) -> Result<Order, OrderError> {
        todo!("Write your solution here")
    }

    pub fn state(&self) -> OrderState {
        todo!("Write your solution here")
    }

    pub fn filled(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn remaining(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn fill(&mut self, qty: u64) -> Result<(), OrderError> {
        todo!("Write your solution here")
    }

    pub fn cancel(&mut self) -> Result<(), OrderError> {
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

    fn open(qty: u64) -> Order {
        Order::new(qty).expect("a positive quantity is valid")
    }

    #[test]
    fn a_new_order_has_everything_left_to_fill() {
        let order = open(100);
        assert_eq!(order.state(), OrderState::New);
        assert_eq!(order.filled(), 0);
        assert_eq!(order.remaining(), 100);
    }

    #[test]
    fn a_zero_quantity_order_is_rejected() {
        assert_eq!(Order::new(0), Err(OrderError::ZeroQuantity));
    }

    #[test]
    fn partial_fills_lead_to_filled() {
        let mut order = open(100);
        assert_eq!(order.fill(30), Ok(()));
        assert_eq!(order.state(), OrderState::PartiallyFilled { filled: 30 });
        assert_eq!((order.filled(), order.remaining()), (30, 70));
        assert_eq!(order.fill(50), Ok(()));
        assert_eq!(order.state(), OrderState::PartiallyFilled { filled: 80 });
        assert_eq!(order.fill(20), Ok(()));
        assert_eq!(order.state(), OrderState::Filled);
        assert_eq!((order.filled(), order.remaining()), (100, 0));
    }

    #[test]
    fn one_fill_can_take_the_whole_quantity() {
        let mut order = open(5);
        assert_eq!(order.fill(5), Ok(()));
        assert_eq!(order.state(), OrderState::Filled);
    }

    #[test]
    fn an_overfill_reports_the_remaining_quantity_and_changes_nothing() {
        let mut order = open(100);
        order.fill(30).unwrap();
        assert_eq!(order.fill(80), Err(OrderError::Overfill { remaining: 70 }));
        assert_eq!(order.state(), OrderState::PartiallyFilled { filled: 30 });
        assert_eq!(order.fill(71), Err(OrderError::Overfill { remaining: 70 }));
        assert_eq!(order.fill(70), Ok(()));
        assert_eq!(order.state(), OrderState::Filled);
    }

    #[test]
    fn a_zero_fill_is_rejected_and_changes_nothing() {
        let mut order = open(10);
        assert_eq!(order.fill(0), Err(OrderError::ZeroQuantity));
        assert_eq!(order.state(), OrderState::New);
    }

    #[test]
    fn cancel_keeps_the_filled_quantity() {
        let mut fresh = open(100);
        assert_eq!(fresh.cancel(), Ok(()));
        assert_eq!(fresh.state(), OrderState::Canceled { filled: 0 });
        assert_eq!((fresh.filled(), fresh.remaining()), (0, 0));

        let mut partial = open(100);
        partial.fill(30).unwrap();
        assert_eq!(partial.cancel(), Ok(()));
        assert_eq!(partial.state(), OrderState::Canceled { filled: 30 });
        assert_eq!((partial.filled(), partial.remaining()), (30, 0));
    }

    #[test]
    fn final_orders_accept_no_events() {
        let mut filled = open(10);
        filled.fill(10).unwrap();
        assert_eq!(filled.cancel(), Err(OrderError::AlreadyFinal));
        assert_eq!(filled.fill(1), Err(OrderError::AlreadyFinal));
        assert_eq!(filled.state(), OrderState::Filled);

        let mut canceled = open(10);
        canceled.cancel().unwrap();
        assert_eq!(canceled.cancel(), Err(OrderError::AlreadyFinal));
        assert_eq!(canceled.fill(1), Err(OrderError::AlreadyFinal));
        assert_eq!(canceled.state(), OrderState::Canceled { filled: 0 });
    }

    #[test]
    fn a_final_order_is_reported_before_a_bad_quantity() {
        let mut filled = open(10);
        filled.fill(10).unwrap();
        assert_eq!(filled.fill(0), Err(OrderError::AlreadyFinal));
        assert_eq!(filled.fill(1_000), Err(OrderError::AlreadyFinal));
    }

    #[test]
    fn quantities_near_the_u64_limit_do_not_overflow() {
        let mut order = open(u64::MAX);
        assert_eq!(order.fill(u64::MAX - 1), Ok(()));
        assert_eq!(order.remaining(), 1);
        assert_eq!(order.fill(2), Err(OrderError::Overfill { remaining: 1 }));
        assert_eq!(order.fill(1), Ok(()));
        assert_eq!(order.state(), OrderState::Filled);
        assert_eq!(order.filled(), u64::MAX);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every transition is a `match` on the current state. Validate first, change `self.state`
only at the end, so an error leaves the order untouched.

**Rust concepts:**
- `Filled` has no `filled` field because it always equals the total quantity: one fewer value
  that can disagree with the rest of the order. The state enum is the single source of truth.
- `&mut self` methods return `Result<(), E>` so that an illegal transition is a value the caller
  must handle, not a panic.
- Or-patterns such as `PartiallyFilled { filled } | Canceled { filled }` bind the same name in
  several variants. `Filled | Canceled { .. }` matches a variant and ignores its fields.
- `OrderState` is `Copy`, so `state()` returns it by value and `match self.state` does not
  borrow `self` while the arms assign to it.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderState {
    New,
    PartiallyFilled { filled: u64 },
    Filled,
    Canceled { filled: u64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderError {
    ZeroQuantity,
    AlreadyFinal,
    Overfill { remaining: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    qty: u64,
    state: OrderState,
}

impl Order {
    pub fn new(qty: u64) -> Result<Order, OrderError> {
        if qty == 0 {
            return Err(OrderError::ZeroQuantity);
        }
        Ok(Order {
            qty,
            state: OrderState::New,
        })
    }

    pub fn state(&self) -> OrderState {
        self.state
    }

    pub fn filled(&self) -> u64 {
        match self.state {
            OrderState::New => 0,
            OrderState::PartiallyFilled { filled } | OrderState::Canceled { filled } => filled,
            OrderState::Filled => self.qty,
        }
    }

    pub fn remaining(&self) -> u64 {
        match self.state {
            OrderState::New | OrderState::PartiallyFilled { .. } => self.qty - self.filled(),
            OrderState::Filled | OrderState::Canceled { .. } => 0,
        }
    }

    pub fn fill(&mut self, qty: u64) -> Result<(), OrderError> {
        let filled = match self.state {
            OrderState::New => 0,
            OrderState::PartiallyFilled { filled } => filled,
            OrderState::Filled | OrderState::Canceled { .. } => {
                return Err(OrderError::AlreadyFinal);
            }
        };
        if qty == 0 {
            return Err(OrderError::ZeroQuantity);
        }
        let remaining = self.qty - filled;
        if qty > remaining {
            return Err(OrderError::Overfill { remaining });
        }
        self.state = if qty == remaining {
            OrderState::Filled
        } else {
            OrderState::PartiallyFilled {
                filled: filled + qty,
            }
        };
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), OrderError> {
        self.state = match self.state {
            OrderState::New => OrderState::Canceled { filled: 0 },
            OrderState::PartiallyFilled { filled } => OrderState::Canceled { filled },
            OrderState::Filled | OrderState::Canceled { .. } => {
                return Err(OrderError::AlreadyFinal);
            }
        };
        Ok(())
    }
}
```

Full tested solution: [`src/solutions/p0207_order_state_machine.rs`](../src/solutions/p0207_order_state_machine.rs)

</details>
