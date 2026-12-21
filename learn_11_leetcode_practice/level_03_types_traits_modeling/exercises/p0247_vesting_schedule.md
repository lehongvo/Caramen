# Problem 0247: A Vesting Schedule with a Cliff

- **Difficulty:** Medium
- **Topics:** DeFi vesting, widening arithmetic (`u128`), checked narrowing, floor rounding, `checked_sub`, validated constructors
- **Source:** Original · [The Rust Book 3.2, integer overflow](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow), [`TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html)

## Real-world context

**From security reviews:** integer overflow and unsafe casts in token arithmetic ([Neodyme: Solana common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls)).

Vesting contracts for team and investor allocations release a share of a locked total over
time. The product `total * elapsed` overflows `u64` for realistic token amounts, so the math
is widened and every cast back is checked.

## Problem

A `Schedule` locks `total` tokens (raw units) that unlock linearly over `duration` seconds,
starting at the timestamp `start`. A **cliff** of `cliff` seconds delays everything: until
`elapsed >= cliff` nothing is vested, and at the cliff all the tokens that the linear line has
already earned (counted from `start`, not from the cliff) unlock at once. Implement:

```text
impl Schedule {
    pub fn new(total: u64, start: u64, cliff: u64, duration: u64) -> Result<Schedule, VestingError>
    pub fn vested(&self, now: u64) -> u64
}
impl VestingAccount {
    pub fn new(schedule: Schedule) -> VestingAccount
    pub fn claimed(&self) -> u64
    pub fn claim(&mut self, now: u64) -> Result<u64, VestingError>
}
```

`VestingError` is given: `ZeroDuration`, `CliffLongerThanDuration`, `NothingToClaim`. `Schedule` and
`VestingAccount` are empty structs in the starter: declare their private fields yourself.

- `Schedule::new` returns `ZeroDuration` when `duration == 0`. Otherwise it returns
  `CliffLongerThanDuration` when `cliff > duration`. A cliff equal to the duration is allowed
  (everything unlocks at once at the end).
- `vested(now)` uses `elapsed = now - start`, or `0` when `now < start`:
  - `elapsed < cliff` gives `0`.
  - `elapsed >= duration` gives `total`.
  - Otherwise it gives `floor(total * elapsed / duration)`. Rounding down means the schedule
    is never ahead of the exact line.
- `claim(now)` pays out what has vested and was not paid yet, records it and returns it. If
  nothing is claimable it returns `NothingToClaim` and changes nothing. That includes a `now`
  that is earlier than the time of a previous claim: `vested(now)` may then be smaller than
  `claimed`, and the subtraction must not wrap.

## Examples

```text
schedule = Schedule::new(1_000, 100, 30, 100)     // total, start, cliff, duration (seconds)

vested(99)   = 0         before the start
vested(129)  = 0         elapsed 29 is below the cliff
vested(130)  = 300       the cliff unlocks 1_000 * 30 / 100 at once
vested(175)  = 750
vested(200)  = 1_000
vested(5_000) = 1_000

account = VestingAccount::new(schedule)
claim(130) -> Ok(300)            claim(130) -> Err(NothingToClaim)
claim(175) -> Ok(450)            claim(125) -> Err(NothingToClaim)   (time went backwards)
claim(500) -> Ok(250)            claimed() = 1_000

Schedule::new(10, 0, 0, 3): vested(1) = 3, vested(2) = 6, vested(3) = 10   (floor)
```

## Constraints

- `total`, `start`, `now` and the durations can be any `u64`, including `u64::MAX`. No call
  may overflow, wrap or panic.
- Over any sequence of `claim` calls the sum of the payouts never exceeds `total`.

## Hints

1. `now.saturating_sub(start)` handles "before the start" without a branch.
2. `total * elapsed` needs `u128`. After dividing by `duration` the value is at most `total`,
   so `u64::try_from` succeeds. Write the fallback so that a failure unlocks nothing (`0`).
3. `vested.checked_sub(claimed)` is `None` when the clock went backwards, and `0` when
   nothing new has vested. Both mean `NothingToClaim`.

## Starter code

Write your code in [`src/practice/p0247_vesting_schedule.rs`](../src/practice/p0247_vesting_schedule.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0247
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VestingError {
    ZeroDuration,
    CliffLongerThanDuration,
    NothingToClaim,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Schedule {}

impl Schedule {
    pub fn new(
        total: u64,
        start: u64,
        cliff: u64,
        duration: u64,
    ) -> Result<Schedule, VestingError> {
        todo!("Write your solution here")
    }

    pub fn vested(&self, now: u64) -> u64 {
        todo!("Write your solution here")
    }
}

#[derive(Debug)]
pub struct VestingAccount {}

impl VestingAccount {
    pub fn new(schedule: Schedule) -> VestingAccount {
        todo!("Write your solution here")
    }

    pub fn claimed(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn claim(&mut self, now: u64) -> Result<u64, VestingError> {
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

    fn example() -> Schedule {
        Schedule::new(1_000, 100, 30, 100).unwrap()
    }

    #[test]
    fn new_validates_duration_then_cliff() {
        assert_eq!(Schedule::new(1, 0, 0, 0), Err(VestingError::ZeroDuration));
        assert_eq!(Schedule::new(1, 0, 5, 0), Err(VestingError::ZeroDuration));
        assert_eq!(
            Schedule::new(1, 0, 11, 10),
            Err(VestingError::CliffLongerThanDuration)
        );
        assert!(Schedule::new(1, 0, 10, 10).is_ok());
        assert!(Schedule::new(0, 0, 0, 1).is_ok());
    }

    #[test]
    fn nothing_vests_before_the_cliff() {
        let s = example();
        assert_eq!(s.vested(0), 0);
        assert_eq!(s.vested(99), 0);
        assert_eq!(s.vested(100), 0);
        assert_eq!(s.vested(129), 0);
    }

    #[test]
    fn the_cliff_releases_what_the_line_already_earned() {
        let s = example();
        assert_eq!(s.vested(130), 300);
        assert_eq!(s.vested(175), 750);
        assert_eq!(s.vested(199), 990);
        assert_eq!(s.vested(200), 1_000);
        assert_eq!(s.vested(5_000), 1_000);
    }

    #[test]
    fn a_cliff_as_long_as_the_duration_unlocks_everything_at_the_end() {
        let s = Schedule::new(500, 10, 40, 40).unwrap();
        assert_eq!(s.vested(49), 0);
        assert_eq!(s.vested(50), 500);
    }

    #[test]
    fn vesting_rounds_down() {
        let s = Schedule::new(10, 0, 0, 3).unwrap();
        assert_eq!(s.vested(1), 3);
        assert_eq!(s.vested(2), 6);
        assert_eq!(s.vested(3), 10);
    }

    #[test]
    fn four_year_schedule_with_a_one_year_cliff() {
        const YEAR: u64 = 31_536_000;
        const START: u64 = 1_700_000_000;
        const TOTAL: u64 = 100_000_000 * 1_000_000_000;
        let s = Schedule::new(TOTAL, START, YEAR, 4 * YEAR).unwrap();
        assert_eq!(s.vested(START + YEAR - 1), 0);
        assert_eq!(s.vested(START + YEAR), 25_000_000_000_000_000);
        assert_eq!(s.vested(START + 2 * YEAR), 50_000_000_000_000_000);
        assert_eq!(s.vested(START + 3 * YEAR + 12_345), 75_009_786_434_550_989);
        assert_eq!(s.vested(START + 4 * YEAR), TOTAL);
    }

    #[test]
    fn huge_totals_do_not_overflow() {
        let s = Schedule::new(u64::MAX, 0, 0, 1_000).unwrap();
        assert_eq!(s.vested(1), 18_446_744_073_709_551);
        assert_eq!(s.vested(500), 9_223_372_036_854_775_807);
        assert_eq!(s.vested(999), 18_428_297_329_635_842_063);
        assert_eq!(s.vested(1_000), u64::MAX);
    }

    #[test]
    fn timestamps_near_u64_max_do_not_wrap() {
        let s = Schedule::new(1_000, u64::MAX - 10, 0, 100).unwrap();
        assert_eq!(s.vested(0), 0);
        assert_eq!(s.vested(u64::MAX - 11), 0);
        assert_eq!(s.vested(u64::MAX), 100);
    }

    #[test]
    fn vested_is_monotonic_bounded_and_never_ahead_of_the_exact_line() {
        const TOTAL: u64 = 1_000_003;
        const DURATION: u64 = 997;
        let s = Schedule::new(TOTAL, 0, 100, DURATION).unwrap();
        assert_eq!(s.vested(99), 0);
        assert_eq!(s.vested(100), 100_301);
        assert_eq!(s.vested(996), 998_999);
        let mut previous = 0;
        for now in 0..1_200_u64 {
            let v = s.vested(now);
            assert!(v >= previous, "vested went down at {now}");
            assert!(v <= TOTAL);
            let exact_numerator = u128::from(TOTAL) * u128::from(now.min(DURATION));
            assert!(u128::from(v) * u128::from(DURATION) <= exact_numerator);
            previous = v;
        }
        assert_eq!(previous, TOTAL);
    }

    #[test]
    fn claim_pays_only_the_difference() {
        let mut account = VestingAccount::new(example());
        assert_eq!(account.claimed(), 0);
        assert_eq!(account.claim(129), Err(VestingError::NothingToClaim));
        assert_eq!(account.claim(130), Ok(300));
        assert_eq!(account.claim(130), Err(VestingError::NothingToClaim));
        assert_eq!(account.claim(175), Ok(450));
        assert_eq!(account.claimed(), 750);
        assert_eq!(account.claim(500), Ok(250));
        assert_eq!(account.claimed(), 1_000);
        assert_eq!(account.claim(9_999), Err(VestingError::NothingToClaim));
    }

    #[test]
    fn claim_does_not_wrap_when_time_goes_backwards() {
        let mut account = VestingAccount::new(example());
        assert_eq!(account.claim(175), Ok(750));
        assert_eq!(account.claim(125), Err(VestingError::NothingToClaim));
        assert_eq!(account.claim(0), Err(VestingError::NothingToClaim));
        assert_eq!(account.claimed(), 750);
        assert_eq!(account.claim(176), Ok(10));
    }

    #[test]
    fn many_small_claims_add_up_to_exactly_the_total() {
        let schedule = Schedule::new(1_000_003, 0, 100, 997).unwrap();
        let mut account = VestingAccount::new(schedule);
        let mut paid = 0_u64;
        for now in (0..1_300).step_by(7) {
            if let Ok(payout) = account.claim(now) {
                paid += payout;
            }
            assert_eq!(paid, account.claimed());
            assert!(paid <= 1_000_003);
        }
        assert_eq!(paid, 1_000_003);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `vested` is a pure function of time with three phases (before the cliff, linear, done).
`claim` stores how much was paid and pays only the difference.

**Rust concepts:**
- Widening before multiplying: `u128::from(total) * u128::from(elapsed)` cannot overflow,
  because both factors are below `2^64`. The division brings the value back below `total`.
- `u64::try_from` is a checked narrowing cast, unlike `as`, which truncates silently. The
  fallback is the safe side of the failure (nothing unlocked), the same fail-closed rule as for
  slippage bounds.
- Floor division keeps the contract on the protocol's side: the user is never paid early. The
  last claim catches up, because `elapsed >= duration` returns exactly `total`.
- `checked_sub` plus `ok_or` turns a "negative" claim into an error value instead of a wrapped
  `u64`.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VestingError {
    ZeroDuration,
    CliffLongerThanDuration,
    NothingToClaim,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Schedule {
    total: u64,
    start: u64,
    cliff: u64,
    duration: u64,
}

impl Schedule {
    pub fn new(
        total: u64,
        start: u64,
        cliff: u64,
        duration: u64,
    ) -> Result<Schedule, VestingError> {
        if duration == 0 {
            return Err(VestingError::ZeroDuration);
        }
        if cliff > duration {
            return Err(VestingError::CliffLongerThanDuration);
        }
        Ok(Schedule {
            total,
            start,
            cliff,
            duration,
        })
    }

    pub fn vested(&self, now: u64) -> u64 {
        let elapsed = now.saturating_sub(self.start);
        if elapsed < self.cliff {
            0
        } else if elapsed >= self.duration {
            self.total
        } else {
            let earned = u128::from(self.total) * u128::from(elapsed) / u128::from(self.duration);
            // `earned <= total`, so this never fails. If it did, unlock nothing.
            u64::try_from(earned).unwrap_or(0)
        }
    }
}

#[derive(Debug)]
pub struct VestingAccount {
    schedule: Schedule,
    claimed: u64,
}

impl VestingAccount {
    pub fn new(schedule: Schedule) -> VestingAccount {
        VestingAccount {
            schedule,
            claimed: 0,
        }
    }

    pub fn claimed(&self) -> u64 {
        self.claimed
    }

    pub fn claim(&mut self, now: u64) -> Result<u64, VestingError> {
        let vested = self.schedule.vested(now);
        let payout = vested
            .checked_sub(self.claimed)
            .filter(|payout| *payout > 0)
            .ok_or(VestingError::NothingToClaim)?;
        self.claimed = vested;
        Ok(payout)
    }
}
```

Full tested solution: [`src/solutions/p0247_vesting_schedule.rs`](../src/solutions/p0247_vesting_schedule.rs)

</details>
