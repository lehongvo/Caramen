# Problem 0647: Payment Channel, Latest State Wins

- **Difficulty:** Medium
- **Topics:** state channels, nonces, conservation of funds, dispute windows, `checked_add`, error priority
- **Source:** Original · [`u64::checked_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_add), [The Rust Book 6.2: `match`](https://doc.rust-lang.org/book/ch06-02-match.html)

## Real-world context

**From job descriptions:** Rust payments protocol work covering payment channels and settlement
([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

Two parties trade signed balance updates off-chain and only touch the chain to close. When one
side goes offline or submits an old state, the contract must settle from the newest state it
was shown, and the payout must add up to what was deposited.

## Problem

Alice (`a`) and Bob (`b`) open a channel with deposits. Each off-chain update is a
`ChannelState { channel_id, nonce, balance_a, balance_b }`. Signatures are modelled by the two
flags of a `SignedState`, so this problem is about the settlement rules, not cryptography.
`DISPUTE_WINDOW` is 10 (slots).

```text
impl Channel {
    pub fn new(id: u64, deposit_a: u64, deposit_b: u64) -> Result<Channel, ChannelError>
    pub fn start_close(&mut self, now: u64) -> Result<(), ChannelError>
    pub fn submit(&mut self, update: &SignedState, now: u64) -> Result<(), ChannelError>
    pub fn finalize(&mut self, now: u64) -> Result<Settlement, ChannelError>
}
```

- `new` creates a channel whose **capacity** is `deposit_a + deposit_b` (`Overflow` if that does
  not fit in a `u64`). Its best known state is `nonce 0` with the two deposits as balances.
- `start_close(now)` opens the dispute window: it records `now` as the start. Errors:
  `AlreadySettled`, then `AlreadyClosing`.
- The window **ends** at `start + DISPUTE_WINDOW` (use `saturating_add`). It is open while
  `now < end`.
- `submit` offers a signed state while the window is open. It checks, in this order:
  `AlreadySettled`; `NotClosing` (no `start_close` yet); `DisputeWindowOver` (`now >= end`);
  `WrongChannel` (`channel_id` differs); `MissingSignature` (either flag is false);
  `NotConserved` (`balance_a + balance_b` is not exactly the capacity, an overflowing sum also
  counts); `Stale { current_nonce }` (the nonce is not **strictly greater** than the best
  known nonce). Otherwise the update becomes the new best state. Submission order does not
  matter: the highest nonce always ends up as the best state.
- `finalize(now)` pays out the best state: `AlreadySettled`, `NotClosing`, then
  `DisputeWindowOpen` while `now < end`. On success the channel is settled, and the result is
  `Settlement { to_a, to_b }` taken from the best state.

## Examples

```text
new(7, 60, 40)                  -> capacity 100, best = nonce 0, a=60, b=40
start_close(100)                -> window is [100, 110)
submit(nonce 1: a=50, b=50, at 101)  -> Ok
submit(nonce 2: a=30, b=70, at 102)  -> Ok
submit(nonce 1 again, at 103)        -> Err(Stale { current_nonce: 2 })
finalize(109)                        -> Err(DisputeWindowOpen)
finalize(110)                        -> Ok(Settlement { to_a: 30, to_b: 70 })

submit(nonce 3: a=60, b=60, at 105)  -> Err(NotConserved)   (120 != 100)
```

## Constraints

- `now` never decreases between calls.
- All amounts are `u64`. No call may panic on overflow.

## Hints

1. Keep the best state as a plain `ChannelState`, initialised to nonce 0. Then "strictly
   greater than the best nonce" is the only comparison `submit` needs.
2. Compute the window end once in a private helper that returns `Option<u64>` (`None` before
   `start_close`); `submit` and `finalize` both use it.

## Starter code

Write your code in [`src/practice/p0647_payment_channel_latest_state.rs`](../src/practice/p0647_payment_channel_latest_state.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0647
```

```rust
pub const DISPUTE_WINDOW: u64 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelState {
    pub channel_id: u64,
    pub nonce: u64,
    pub balance_a: u64,
    pub balance_b: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignedState {
    pub state: ChannelState,
    pub signed_by_a: bool,
    pub signed_by_b: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Settlement {
    pub to_a: u64,
    pub to_b: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ChannelError {
    Overflow,
    AlreadySettled,
    NotClosing,
    AlreadyClosing,
    DisputeWindowOver,
    DisputeWindowOpen,
    WrongChannel,
    MissingSignature,
    NotConserved,
    Stale { current_nonce: u64 },
}

pub struct Channel {}

impl Channel {
    pub fn new(id: u64, deposit_a: u64, deposit_b: u64) -> Result<Channel, ChannelError> {
        todo!("Write your solution here")
    }

    pub fn start_close(&mut self, now: u64) -> Result<(), ChannelError> {
        todo!("Write your solution here")
    }

    pub fn submit(&mut self, update: &SignedState, now: u64) -> Result<(), ChannelError> {
        todo!("Write your solution here")
    }

    pub fn finalize(&mut self, now: u64) -> Result<Settlement, ChannelError> {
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

    const ID: u64 = 7;

    fn state(nonce: u64, a: u64, b: u64) -> ChannelState {
        ChannelState {
            channel_id: ID,
            nonce,
            balance_a: a,
            balance_b: b,
        }
    }

    fn signed(nonce: u64, a: u64, b: u64) -> SignedState {
        SignedState {
            state: state(nonce, a, b),
            signed_by_a: true,
            signed_by_b: true,
        }
    }

    fn channel() -> Channel {
        Channel::new(ID, 60, 40).unwrap()
    }

    #[test]
    fn the_newest_state_is_paid_out_after_the_window() {
        let mut ch = channel();
        ch.start_close(100).unwrap();
        assert_eq!(ch.submit(&signed(1, 50, 50), 101), Ok(()));
        assert_eq!(ch.submit(&signed(2, 30, 70), 102), Ok(()));
        assert_eq!(
            ch.submit(&signed(1, 50, 50), 103),
            Err(ChannelError::Stale { current_nonce: 2 })
        );
        assert_eq!(ch.finalize(109), Err(ChannelError::DisputeWindowOpen));
        assert_eq!(ch.finalize(110), Ok(Settlement { to_a: 30, to_b: 70 }));
    }

    #[test]
    fn without_updates_the_deposits_are_returned() {
        let mut ch = channel();
        ch.start_close(5).unwrap();
        assert_eq!(ch.finalize(15), Ok(Settlement { to_a: 60, to_b: 40 }));
    }

    #[test]
    fn submission_order_does_not_change_the_outcome() {
        let updates = [signed(1, 90, 10), signed(2, 55, 45), signed(3, 20, 80)];
        let orders = [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ];
        for order in orders {
            let mut ch = channel();
            ch.start_close(0).unwrap();
            for (step, &i) in order.iter().enumerate() {
                let _ = ch.submit(&updates[i], step as u64);
            }
            assert_eq!(
                ch.finalize(10),
                Ok(Settlement { to_a: 20, to_b: 80 }),
                "order {order:?}"
            );
        }
    }

    #[test]
    fn an_equal_nonce_does_not_replace_the_best_state() {
        let mut ch = channel();
        ch.start_close(0).unwrap();
        ch.submit(&signed(4, 10, 90), 1).unwrap();
        assert_eq!(
            ch.submit(&signed(4, 99, 1), 2),
            Err(ChannelError::Stale { current_nonce: 4 })
        );
        assert_eq!(
            ch.submit(&signed(0, 60, 40), 2),
            Err(ChannelError::Stale { current_nonce: 4 })
        );
        assert_eq!(ch.finalize(10), Ok(Settlement { to_a: 10, to_b: 90 }));
    }

    #[test]
    fn states_that_create_or_destroy_money_are_rejected() {
        let mut ch = channel();
        ch.start_close(0).unwrap();
        assert_eq!(
            ch.submit(&signed(1, 60, 60), 1),
            Err(ChannelError::NotConserved)
        );
        assert_eq!(
            ch.submit(&signed(1, 30, 30), 1),
            Err(ChannelError::NotConserved)
        );
        assert_eq!(
            ch.submit(&signed(1, u64::MAX, 101), 1),
            Err(ChannelError::NotConserved)
        );
        assert_eq!(ch.finalize(10), Ok(Settlement { to_a: 60, to_b: 40 }));
    }

    #[test]
    fn both_signatures_and_the_right_channel_are_required() {
        let mut ch = channel();
        ch.start_close(0).unwrap();
        let mut only_a = signed(1, 50, 50);
        only_a.signed_by_b = false;
        let mut only_b = signed(1, 50, 50);
        only_b.signed_by_a = false;
        assert_eq!(ch.submit(&only_a, 1), Err(ChannelError::MissingSignature));
        assert_eq!(ch.submit(&only_b, 1), Err(ChannelError::MissingSignature));
        let mut other = signed(1, 50, 50);
        other.state.channel_id = 8;
        assert_eq!(ch.submit(&other, 1), Err(ChannelError::WrongChannel));
        // The channel id is checked before the signatures.
        other.signed_by_a = false;
        assert_eq!(ch.submit(&other, 1), Err(ChannelError::WrongChannel));
    }

    #[test]
    fn the_dispute_window_boundaries_are_exact() {
        let mut ch = channel();
        assert_eq!(
            ch.submit(&signed(1, 50, 50), 0),
            Err(ChannelError::NotClosing)
        );
        assert_eq!(ch.finalize(1000), Err(ChannelError::NotClosing));
        ch.start_close(100).unwrap();
        assert_eq!(ch.start_close(101), Err(ChannelError::AlreadyClosing));
        assert_eq!(ch.submit(&signed(1, 50, 50), 109), Ok(()));
        assert_eq!(
            ch.submit(&signed(2, 40, 60), 110),
            Err(ChannelError::DisputeWindowOver)
        );
        assert_eq!(ch.finalize(110), Ok(Settlement { to_a: 50, to_b: 50 }));
    }

    #[test]
    fn a_settled_channel_accepts_nothing_more() {
        let mut ch = channel();
        ch.start_close(0).unwrap();
        ch.finalize(10).unwrap();
        assert_eq!(ch.finalize(11), Err(ChannelError::AlreadySettled));
        assert_eq!(ch.start_close(12), Err(ChannelError::AlreadySettled));
        assert_eq!(
            ch.submit(&signed(1, 50, 50), 12),
            Err(ChannelError::AlreadySettled)
        );
    }

    #[test]
    fn opening_with_overflowing_deposits_fails() {
        assert_eq!(
            Channel::new(1, u64::MAX, 1).err(),
            Some(ChannelError::Overflow)
        );
        let mut ch = Channel::new(1, u64::MAX, 0).unwrap();
        ch.start_close(0).unwrap();
        assert_eq!(
            ch.finalize(10),
            Ok(Settlement {
                to_a: u64::MAX,
                to_b: 0
            })
        );
    }

    #[test]
    fn the_payout_always_adds_up_to_the_deposits() {
        let capacity = 1_000;
        let mut ch = Channel::new(ID, 400, 600).unwrap();
        ch.start_close(50).unwrap();
        for nonce in 1..=20u64 {
            let a = (nonce * 37) % (capacity + 1);
            let _ = ch.submit(&signed(nonce, a, capacity - a), 55);
            let _ = ch.submit(&signed(nonce, a, capacity - a + 1), 55);
        }
        let settlement = ch.finalize(60).unwrap();
        assert_eq!(settlement.to_a + settlement.to_b, capacity);
        assert_eq!(settlement.to_a, (20 * 37) % (capacity + 1));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the contract never trusts the order in which parties reveal states. It keeps one
best state, accepts only fully signed states that conserve the deposit, and replaces the best
state only by a strictly higher nonce. After the dispute window, the best state is the payout.
An old state replayed by a cheating party is just `Stale`.

**Rust concepts:**
- [`u64::checked_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_add)
  makes the conservation check safe against overflow: `None` can never equal `Some(capacity)`.
- `Option<u64>` for the close time encodes "not closing yet" without a separate boolean.
- An error enum with data (`Stale { current_nonce }`) lets callers react to the failure.
- Checks run before any field is assigned, so an `Err` leaves the channel unchanged.

```rust
pub const DISPUTE_WINDOW: u64 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelState {
    pub channel_id: u64,
    pub nonce: u64,
    pub balance_a: u64,
    pub balance_b: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignedState {
    pub state: ChannelState,
    pub signed_by_a: bool,
    pub signed_by_b: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Settlement {
    pub to_a: u64,
    pub to_b: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ChannelError {
    Overflow,
    AlreadySettled,
    NotClosing,
    AlreadyClosing,
    DisputeWindowOver,
    DisputeWindowOpen,
    WrongChannel,
    MissingSignature,
    NotConserved,
    Stale { current_nonce: u64 },
}

pub struct Channel {
    id: u64,
    capacity: u64,
    best: ChannelState,
    closing_started_at: Option<u64>,
    settled: bool,
}

impl Channel {
    pub fn new(id: u64, deposit_a: u64, deposit_b: u64) -> Result<Channel, ChannelError> {
        let capacity = deposit_a
            .checked_add(deposit_b)
            .ok_or(ChannelError::Overflow)?;
        Ok(Channel {
            id,
            capacity,
            best: ChannelState {
                channel_id: id,
                nonce: 0,
                balance_a: deposit_a,
                balance_b: deposit_b,
            },
            closing_started_at: None,
            settled: false,
        })
    }

    pub fn start_close(&mut self, now: u64) -> Result<(), ChannelError> {
        if self.settled {
            return Err(ChannelError::AlreadySettled);
        }
        if self.closing_started_at.is_some() {
            return Err(ChannelError::AlreadyClosing);
        }
        self.closing_started_at = Some(now);
        Ok(())
    }

    pub fn submit(&mut self, update: &SignedState, now: u64) -> Result<(), ChannelError> {
        if self.settled {
            return Err(ChannelError::AlreadySettled);
        }
        let end = self.window_end().ok_or(ChannelError::NotClosing)?;
        if now >= end {
            return Err(ChannelError::DisputeWindowOver);
        }
        let state = update.state;
        if state.channel_id != self.id {
            return Err(ChannelError::WrongChannel);
        }
        if !(update.signed_by_a && update.signed_by_b) {
            return Err(ChannelError::MissingSignature);
        }
        if state.balance_a.checked_add(state.balance_b) != Some(self.capacity) {
            return Err(ChannelError::NotConserved);
        }
        if state.nonce <= self.best.nonce {
            return Err(ChannelError::Stale {
                current_nonce: self.best.nonce,
            });
        }
        self.best = state;
        Ok(())
    }

    pub fn finalize(&mut self, now: u64) -> Result<Settlement, ChannelError> {
        if self.settled {
            return Err(ChannelError::AlreadySettled);
        }
        let end = self.window_end().ok_or(ChannelError::NotClosing)?;
        if now < end {
            return Err(ChannelError::DisputeWindowOpen);
        }
        self.settled = true;
        Ok(Settlement {
            to_a: self.best.balance_a,
            to_b: self.best.balance_b,
        })
    }

    fn window_end(&self) -> Option<u64> {
        self.closing_started_at
            .map(|start| start.saturating_add(DISPUTE_WINDOW))
    }
}
```

Full tested solution: [`src/solutions/p0647_payment_channel_latest_state.rs`](../src/solutions/p0647_payment_channel_latest_state.rs)

</details>
