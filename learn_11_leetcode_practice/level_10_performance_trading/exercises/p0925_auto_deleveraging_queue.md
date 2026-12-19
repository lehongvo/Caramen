# Problem 0925: Auto-Deleveraging Queue

- **Difficulty:** Hard
- **Topics:** perpetual futures, auto-deleveraging (ADL), insurance fund waterfall, exact fraction comparison, `u128`, checked arithmetic, `sort_by`
- **Source:** Original · [Binance: What Is Auto-Deleveraging (ADL) and How Does It Work?](https://www.binance.com/en/support/faq/360033525471), [OKX: Auto-deleveraging (ADL)](https://www.okx.com/help/iv-introduction-to-auto-deleveraging-adl), [`slice::sort_by`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by)

## Real-world context

**From job descriptions:** an exchange engine role lists "ADL waterfall, ecosystem insurance fund mechanics" ([OKX: Rust Developer, Exchange OS Trading Engine](https://job-boards.greenhouse.io/okx/jobs/8014194003)).

When a liquidated account loses more than its margin, the venue first uses the insurance fund.
If the fund cannot take over the position, the venue force-closes the most profitable and most
leveraged traders on the other side at the bankrupt position's price. The ranking is what the
five-bar ADL indicator in an exchange UI shows; the order, the ties and the partial fills have
to be exactly right because real money moves.

## Problem

Model a linear perpetual with prices in integer ticks and sizes in lots, so a profit is
`ticks * lots` and the insurance fund and balances are in the same unit. `Side`, `Bankrupt`,
`Counterparty`, `ForcedClose`, `AdlOutcome` and `AdlError` are given. Implement two functions:

```text
pub fn adl_queue(bankrupt_side: Side, counterparties: &[Counterparty], mark: u64)
    -> Result<Vec<u32>, AdlError>
pub fn auto_deleverage(bankrupt: &Bankrupt, insurance_fund: u64,
    counterparties: &[Counterparty], mark: u64) -> Result<AdlOutcome, AdlError>
```

**Ranking (Binance).** Only profitable positions on the **opposite** side of the bankrupt
position can be deleveraged. For such a position, at the mark price:

```text
upnl      = (mark - entry_price) * size   for a long,  (entry_price - mark) * size   for a short
PNL%      = upnl / (size * mark)
leverage  = (size * mark) / (balance + upnl)
ranking   = PNL% * leverage
```

The first position in the queue has the **highest** ranking. Note that `size * mark` cancels,
so `ranking = upnl / (balance + upnl)`: a smaller profit on a thin balance outranks a larger
profit on a fat one.

**`adl_queue`** returns the `id`s of the eligible counterparties, best ranking first.

- Eligible: `side` differs from `bankrupt_side` and `upnl > 0` at `mark`. Everyone else is left
  out.
- Compare rankings **exactly**: position `a` ranks before `b` when
  `upnl_a * (balance_b + upnl_b) > upnl_b * (balance_a + upnl_a)`. No floats and no rounded
  fixed-point scores (two different rankings can round to the same score). Equal rankings are
  ordered by `id`, smallest first; equal rankings with equal `id` keep their input order.
- `InvalidInput`: `mark == 0`, or **any** counterparty in the slice (eligible or not) with
  `size == 0` or `entry_price == 0`.
- `Overflow`: let `max_upnl` and `max_denominator` be the largest `upnl` and the largest
  `balance + upnl` among the eligible positions; if `max_upnl * max_denominator` does not fit
  in a `u128`, return `Overflow` (a check on the maxima, so it may reject inputs whose actual
  comparisons would fit). With that check passed, no comparison can overflow.

**`auto_deleverage`** runs the waterfall for one bankrupt position (`Bankrupt` holds its `side`,
`size` in lots, `bankruptcy_price` and `book_price`, the best price the order book could close
it at). The ADL counterparties are those of `adl_queue(bankrupt.side, ..)`.

1. `InvalidInput` when `size`, `bankruptcy_price`, `book_price` or `mark` is 0.
2. Closing on the book costs the venue a loss per lot: for a long
   `bankruptcy_price - book_price`, for a short `book_price - bankruptcy_price`, never below 0.
3. The insurance fund absorbs **whole lots only**. If the loss per lot is 0 every lot is
   absorbed for free; otherwise `absorbed_lots = min(size, insurance_fund / loss_per_lot)`.
   `fund_paid = absorbed_lots * loss_per_lot` and `fund_after = insurance_fund - fund_paid`.
4. The remaining `size - absorbed_lots` lots are deleveraged at `bankruptcy_price`: walk the
   queue from the front and close `min(remaining, counterparty.size)` lots of each position,
   pushing a `ForcedClose { id, size, price: bankruptcy_price }`, until nothing remains. Lots
   that are still open when the queue runs out are `unfilled`.
5. When nothing remains after step 3, the counterparties are not looked at, so bad data in
   them is not an error. Otherwise errors from `adl_queue` are returned.

The function reports what to do; it does not change the counterparties. (This waterfall is a
simplification: venues differ on when ADL starts. Binance says ADL happens only if the
insurance fund cannot take over the position; OKX and Bybit use fund thresholds. Closing at
the bankruptcy price is Binance's rule; OKX normally closes at the mark price.)

## Examples

```text
mark 98, bankrupt side Long. Counterparties (id side size entry balance):
  1  Short 10 120  100   upnl 220   PNL% 11/49   leverage 49/16   ranking 11/16 = 0.6875
  2  Short 10 110   20   upnl 120   PNL%  6/49   leverage 7       ranking  6/7  = 0.857
  3  Short  5 150 1000   upnl 260                                 ranking 13/63 = 0.206
  4  Long  10  50   10   same side as the bankrupt position: not eligible
  5  Short 10  90    5   upnl -80: not profitable
  6  Short  3  98    7   upnl 0: not profitable
adl_queue = [2, 1, 3]    (id 3 has the biggest profit and the lowest ranking)

Bankrupt Long 25 lots, bankruptcy price 100, book price 95 (loss 5 per lot), same mark:
  fund 1_000 -> absorbed 25, paid 125, fund_after 875, no closes
  fund 23    -> absorbed 4, paid 20, fund_after 3; closes id 2 x10, id 1 x10, id 3 x1
  fund 0     -> absorbed 0; closes id 2 x10, id 1 x10, id 3 x5, unfilled 0
  fund 4     -> absorbed 0 (less than one lot of loss), fund_after 4; same closes as fund 0
```

## Constraints

- Inputs are full-range `u64` values: the tests include `u64::MAX`. Use `u128` for the profit
  and `checked_mul` where a product can grow.
- Use integer arithmetic only. No floating point anywhere.
- At most a few thousand counterparties.

## Hints

1. Build a list of `(index, upnl, balance + upnl)` for the eligible positions only, check the
   overflow rule once, then `sort_by` with a comparator that cross-multiplies.
2. `Ordering::then` (or `then_with`) chains the tie-break on `id` after the main comparison.
3. Write one private function that returns the ranked indices into the slice, and let both
   public functions use it: `adl_queue` maps them to ids, `auto_deleverage` walks them.

## Starter code

Write your code in [`src/practice/p0925_auto_deleveraging_queue.rs`](../src/practice/p0925_auto_deleveraging_queue.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0925
```

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Long,
    Short,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bankrupt {
    pub side: Side,
    /// Lots left to close.
    pub size: u64,
    /// The price at which the position's margin is exactly gone.
    pub bankruptcy_price: u64,
    /// The best price the order book could close the position at.
    pub book_price: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counterparty {
    pub id: u32,
    pub side: Side,
    pub size: u64,
    pub entry_price: u64,
    /// The balance backing the position.
    pub balance: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ForcedClose {
    pub id: u32,
    pub size: u64,
    pub price: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdlOutcome {
    /// Lots closed without ADL: the insurance fund paid for them, or there was no loss.
    pub absorbed_lots: u64,
    pub fund_paid: u64,
    pub fund_after: u64,
    pub closes: Vec<ForcedClose>,
    /// Lots that neither the fund nor the queue could take.
    pub unfilled: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdlError {
    InvalidInput,
    Overflow,
}

pub fn adl_queue(
    bankrupt_side: Side,
    counterparties: &[Counterparty],
    mark: u64,
) -> Result<Vec<u32>, AdlError> {
    todo!("Write your solution here")
}

pub fn auto_deleverage(
    bankrupt: &Bankrupt,
    insurance_fund: u64,
    counterparties: &[Counterparty],
    mark: u64,
) -> Result<AdlOutcome, AdlError> {
    todo!("Write your solution here")
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const MARK: u64 = 98;

    fn short(id: u32, size: u64, entry_price: u64, balance: u64) -> Counterparty {
        Counterparty {
            id,
            side: Side::Short,
            size,
            entry_price,
            balance,
        }
    }

    fn long(id: u32, size: u64, entry_price: u64, balance: u64) -> Counterparty {
        Counterparty {
            id,
            side: Side::Long,
            size,
            entry_price,
            balance,
        }
    }

    /// The table from the statement.
    fn book() -> Vec<Counterparty> {
        vec![
            short(1, 10, 120, 100),
            short(2, 10, 110, 20),
            short(3, 5, 150, 1000),
            long(4, 10, 50, 10),
            short(5, 10, 90, 5),
            short(6, 3, 98, 7),
        ]
    }

    fn long_bankrupt(size: u64) -> Bankrupt {
        Bankrupt {
            side: Side::Long,
            size,
            bankruptcy_price: 100,
            book_price: 95,
        }
    }

    fn close(id: u32, size: u64, price: u64) -> ForcedClose {
        ForcedClose { id, size, price }
    }

    #[test]
    fn the_queue_ranks_by_profit_over_balance_plus_profit() {
        // Rankings 6/7, 11/16 and 13/63: the biggest absolute profit (id 3) comes last.
        assert_eq!(adl_queue(Side::Long, &book(), MARK), Ok(vec![2, 1, 3]));
    }

    #[test]
    fn only_profitable_positions_on_the_other_side_are_eligible() {
        // A bankrupt short is matched against longs: only id 4 is a profitable long.
        assert_eq!(adl_queue(Side::Short, &book(), MARK), Ok(vec![4]));
        // Nobody profitable: empty queue, not an error.
        let losing = [
            short(1, 10, 90, 100),
            short(2, 5, 98, 100),
            long(3, 5, 99, 5),
        ];
        assert_eq!(adl_queue(Side::Long, &losing, MARK), Ok(vec![]));
        assert_eq!(adl_queue(Side::Long, &[], MARK), Ok(vec![]));
    }

    #[test]
    fn equal_rankings_are_ordered_by_id() {
        // Same fraction 1/2 written two ways, ids out of order in the input.
        let tied = [
            short(9, 10, 108, 100),
            short(4, 5, 108, 50),
            short(6, 10, 108, 100),
        ];
        assert_eq!(adl_queue(Side::Long, &tied, MARK), Ok(vec![4, 6, 9]));
    }

    #[test]
    fn rankings_are_compared_exactly_not_rounded() {
        // id 1: upnl 1 over 3, which is 1/3. id 2: upnl 33_333_333_334 over 100_000_000_001, a
        // hair above 1/3. A score scaled by 10^9 and truncated is 333_333_333 for both.
        let close_call = [
            short(1, 1, 99, 2),
            short(2, 1, 33_333_333_432, 66_666_666_667),
        ];
        assert_eq!(adl_queue(Side::Long, &close_call, MARK), Ok(vec![2, 1]));
        let swapped = [close_call[1], close_call[0]];
        assert_eq!(adl_queue(Side::Long, &swapped, MARK), Ok(vec![2, 1]));
    }

    #[test]
    fn the_queue_rejects_bad_input_and_overflow() {
        assert_eq!(
            adl_queue(Side::Long, &book(), 0),
            Err(AdlError::InvalidInput)
        );
        // Even an ineligible (same side) position with size 0 or entry 0 is invalid input.
        for bad in [long(7, 0, 50, 1), long(7, 1, 0, 1), short(7, 0, 120, 1)] {
            let mut positions = book();
            positions.push(bad);
            assert_eq!(
                adl_queue(Side::Long, &positions, MARK),
                Err(AdlError::InvalidInput)
            );
        }
        // upnl is about 2^128: upnl * (balance + upnl) cannot fit.
        let huge = [short(1, u64::MAX, u64::MAX, 0)];
        assert_eq!(adl_queue(Side::Long, &huge, 1), Err(AdlError::Overflow));
        // A large but safe position still ranks: its ranking is just below 1.
        let big = [short(1, 1 << 20, 1 << 20, 5), short(2, 3, 120, 20)];
        assert_eq!(adl_queue(Side::Long, &big, MARK), Ok(vec![1, 2]));
    }

    #[test]
    fn the_fund_absorbs_the_whole_position_when_it_is_big_enough() {
        // Loss 5 per lot * 25 lots = 125; the fund pays and nobody is deleveraged.
        let outcome = auto_deleverage(&long_bankrupt(25), 1_000, &book(), MARK).unwrap();
        assert_eq!(
            outcome,
            AdlOutcome {
                absorbed_lots: 25,
                fund_paid: 125,
                fund_after: 875,
                closes: vec![],
                unfilled: 0,
            }
        );
        // Exactly enough is enough, and then the counterparties are never read.
        let junk = [short(1, 0, 0, 0)];
        let exact = auto_deleverage(&long_bankrupt(25), 125, &junk, 0);
        assert_eq!(exact, Err(AdlError::InvalidInput));
        let exact = auto_deleverage(&long_bankrupt(25), 125, &junk, MARK).unwrap();
        assert_eq!((exact.fund_paid, exact.fund_after), (125, 0));
    }

    #[test]
    fn an_empty_fund_sends_everything_to_the_queue_at_the_bankruptcy_price() {
        let outcome = auto_deleverage(&long_bankrupt(25), 0, &book(), MARK).unwrap();
        assert_eq!(outcome.absorbed_lots, 0);
        assert_eq!((outcome.fund_paid, outcome.fund_after), (0, 0));
        assert_eq!(
            outcome.closes,
            [close(2, 10, 100), close(1, 10, 100), close(3, 5, 100)]
        );
        assert_eq!(outcome.unfilled, 0);
    }

    #[test]
    fn a_partly_filled_queue_stops_in_the_middle_of_a_position() {
        let outcome = auto_deleverage(&long_bankrupt(13), 0, &book(), MARK).unwrap();
        assert_eq!(outcome.closes, [close(2, 10, 100), close(1, 3, 100)]);
        assert_eq!(outcome.unfilled, 0);
    }

    #[test]
    fn the_fund_pays_whole_lots_and_adl_covers_the_rest() {
        // 23 / 5 = 4 lots for 20, 3 is left over.
        let outcome = auto_deleverage(&long_bankrupt(25), 23, &book(), MARK).unwrap();
        assert_eq!(
            outcome,
            AdlOutcome {
                absorbed_lots: 4,
                fund_paid: 20,
                fund_after: 3,
                closes: vec![close(2, 10, 100), close(1, 10, 100), close(3, 1, 100)],
                unfilled: 0,
            }
        );
        // Less than the loss of one lot: the fund stays untouched.
        let small = auto_deleverage(&long_bankrupt(25), 4, &book(), MARK).unwrap();
        assert_eq!(
            (small.absorbed_lots, small.fund_paid, small.fund_after),
            (0, 0, 4)
        );
        assert_eq!(small.closes.len(), 3);
    }

    #[test]
    fn lots_nobody_can_take_are_reported_as_unfilled() {
        let outcome = auto_deleverage(&long_bankrupt(40), 0, &book(), MARK).unwrap();
        assert_eq!(outcome.closes.iter().map(|c| c.size).sum::<u64>(), 25);
        assert_eq!(outcome.unfilled, 15);
        let alone = auto_deleverage(&long_bankrupt(7), 0, &[long(4, 10, 50, 10)], MARK).unwrap();
        assert!(alone.closes.is_empty());
        assert_eq!(alone.unfilled, 7);
    }

    #[test]
    fn no_loss_on_the_book_means_no_fund_and_no_adl() {
        for book_price in [100, 101, 150] {
            let bankrupt = Bankrupt {
                book_price,
                ..long_bankrupt(25)
            };
            let outcome = auto_deleverage(&bankrupt, 40, &book(), MARK).unwrap();
            assert_eq!(
                outcome,
                AdlOutcome {
                    absorbed_lots: 25,
                    fund_paid: 0,
                    fund_after: 40,
                    closes: vec![],
                    unfilled: 0,
                }
            );
        }
    }

    #[test]
    fn a_bankrupt_short_is_matched_against_profitable_longs() {
        // Loss per lot: book 204 - bankruptcy 200 = 4. The fund of 8 takes 2 lots.
        let bankrupt = Bankrupt {
            side: Side::Short,
            size: 6,
            bankruptcy_price: 200,
            book_price: 204,
        };
        let longs = [
            long(10, 3, 150, 50),
            long(11, 10, 190, 400),
            long(12, 1, 205, 1),
            short(13, 9, 300, 1),
        ];
        // At mark 210: rankings 18/23, 1/3 and 5/6.
        assert_eq!(adl_queue(Side::Short, &longs, 210), Ok(vec![12, 10, 11]));
        let outcome = auto_deleverage(&bankrupt, 8, &longs, 210).unwrap();
        assert_eq!(
            outcome,
            AdlOutcome {
                absorbed_lots: 2,
                fund_paid: 8,
                fund_after: 0,
                closes: vec![close(12, 1, 200), close(10, 3, 200)],
                unfilled: 0,
            }
        );
    }

    #[test]
    fn invalid_bankrupt_positions_and_overflow_are_errors() {
        let ok = long_bankrupt(5);
        let bad = [
            Bankrupt { size: 0, ..ok },
            Bankrupt {
                bankruptcy_price: 0,
                ..ok
            },
            Bankrupt {
                book_price: 0,
                ..ok
            },
        ];
        for bankrupt in bad {
            assert_eq!(
                auto_deleverage(&bankrupt, 100, &book(), MARK),
                Err(AdlError::InvalidInput)
            );
        }
        assert_eq!(
            auto_deleverage(&ok, 100, &book(), 0),
            Err(AdlError::InvalidInput)
        );
        // ADL runs (empty fund) and the queue cannot be ranked without overflow.
        let huge = [short(1, u64::MAX, u64::MAX, 0)];
        assert_eq!(auto_deleverage(&ok, 0, &huge, 1), Err(AdlError::Overflow));
        // Full-range sizes and prices in the bankrupt position itself are fine.
        let giant = Bankrupt {
            side: Side::Long,
            size: u64::MAX,
            bankruptcy_price: u64::MAX,
            book_price: 1,
        };
        let outcome = auto_deleverage(&giant, u64::MAX, &[], MARK).unwrap();
        assert_eq!(outcome.absorbed_lots, 1);
        assert_eq!(outcome.fund_paid, u64::MAX - 1);
        assert_eq!(outcome.fund_after, 1);
        assert_eq!(outcome.unfilled, u64::MAX - 1);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** rank with exact fractions (`upnl` over `balance + upnl`), then run the waterfall:
the fund takes whole lots first, the rest is matched against the queue front to back.

**Rust concepts:**
- Comparing `a/b` with `c/d` by cross-multiplying avoids division and rounding. A single check
  on the maxima proves every product fits in a `u128`, so the comparator can use plain `*`
  inside `sort_by`, which cannot return an error.
- `Ordering::then` composes a lexicographic order: ranking first, `id` second. `sort_by` is
  stable, so equal elements keep their input order
  ([`sort_by`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by)).
- `u64::saturating_sub` expresses "never below 0" for the loss per lot
  ([`saturating_sub`](https://doc.rust-lang.org/std/primitive.u64.html#method.saturating_sub)).
- Separating "decide" from "apply" (the function returns closes instead of mutating positions)
  makes the waterfall easy to test and to replay from a journal.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Long,
    Short,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bankrupt {
    pub side: Side,
    /// Lots left to close.
    pub size: u64,
    /// The price at which the position's margin is exactly gone.
    pub bankruptcy_price: u64,
    /// The best price the order book could close the position at.
    pub book_price: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counterparty {
    pub id: u32,
    pub side: Side,
    pub size: u64,
    pub entry_price: u64,
    /// The balance backing the position.
    pub balance: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ForcedClose {
    pub id: u32,
    pub size: u64,
    pub price: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdlOutcome {
    /// Lots closed without ADL: the insurance fund paid for them, or there was no loss.
    pub absorbed_lots: u64,
    pub fund_paid: u64,
    pub fund_after: u64,
    pub closes: Vec<ForcedClose>,
    /// Lots that neither the fund nor the queue could take.
    pub unfilled: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdlError {
    InvalidInput,
    Overflow,
}

/// Profit of a position at `mark`, 0 when it is not profitable.
fn profit(counterparty: &Counterparty, mark: u64) -> u128 {
    let gap = match counterparty.side {
        Side::Long => mark.saturating_sub(counterparty.entry_price),
        Side::Short => counterparty.entry_price.saturating_sub(mark),
    };
    // (2^64 - 1)^2 fits in a u128.
    u128::from(gap) * u128::from(counterparty.size)
}

/// Indices into `counterparties` of the eligible positions, best ranking first.
fn ranked(
    bankrupt_side: Side,
    counterparties: &[Counterparty],
    mark: u64,
) -> Result<Vec<usize>, AdlError> {
    if mark == 0
        || counterparties
            .iter()
            .any(|c| c.size == 0 || c.entry_price == 0)
    {
        return Err(AdlError::InvalidInput);
    }
    // (index, upnl, balance + upnl). The sum is below 2^128 - 2^64, so it cannot overflow.
    let mut eligible: Vec<(usize, u128, u128)> = counterparties
        .iter()
        .enumerate()
        .filter(|(_, c)| c.side != bankrupt_side)
        .map(|(index, c)| {
            (
                index,
                profit(c, mark),
                profit(c, mark) + u128::from(c.balance),
            )
        })
        .filter(|&(_, upnl, _)| upnl > 0)
        .collect();
    let max_upnl = eligible.iter().map(|e| e.1).max().unwrap_or(0);
    let max_denominator = eligible.iter().map(|e| e.2).max().unwrap_or(0);
    if max_upnl.checked_mul(max_denominator).is_none() {
        return Err(AdlError::Overflow);
    }
    eligible.sort_by(|a, b| {
        // a ranks first when upnl_a / den_a > upnl_b / den_b.
        (b.1 * a.2)
            .cmp(&(a.1 * b.2))
            .then(counterparties[a.0].id.cmp(&counterparties[b.0].id))
    });
    Ok(eligible.into_iter().map(|e| e.0).collect())
}

pub fn adl_queue(
    bankrupt_side: Side,
    counterparties: &[Counterparty],
    mark: u64,
) -> Result<Vec<u32>, AdlError> {
    Ok(ranked(bankrupt_side, counterparties, mark)?
        .into_iter()
        .map(|index| counterparties[index].id)
        .collect())
}

pub fn auto_deleverage(
    bankrupt: &Bankrupt,
    insurance_fund: u64,
    counterparties: &[Counterparty],
    mark: u64,
) -> Result<AdlOutcome, AdlError> {
    if bankrupt.size == 0 || bankrupt.bankruptcy_price == 0 || bankrupt.book_price == 0 || mark == 0
    {
        return Err(AdlError::InvalidInput);
    }
    let loss_per_lot = match bankrupt.side {
        Side::Long => bankrupt
            .bankruptcy_price
            .saturating_sub(bankrupt.book_price),
        Side::Short => bankrupt
            .book_price
            .saturating_sub(bankrupt.bankruptcy_price),
    };
    // Without a loss every lot is absorbed for free (`checked_div` is `None` for a zero divisor).
    let absorbed_lots = insurance_fund
        .checked_div(loss_per_lot)
        .map_or(bankrupt.size, |lots| bankrupt.size.min(lots));
    // absorbed_lots * loss_per_lot <= insurance_fund, so this cannot overflow.
    let fund_paid = absorbed_lots * loss_per_lot;

    let mut remaining = bankrupt.size - absorbed_lots;
    let mut closes = Vec::new();
    if remaining > 0 {
        for index in ranked(bankrupt.side, counterparties, mark)? {
            if remaining == 0 {
                break;
            }
            let counterparty = &counterparties[index];
            let size = remaining.min(counterparty.size);
            closes.push(ForcedClose {
                id: counterparty.id,
                size,
                price: bankrupt.bankruptcy_price,
            });
            remaining -= size;
        }
    }
    Ok(AdlOutcome {
        absorbed_lots,
        fund_paid,
        fund_after: insurance_fund - fund_paid,
        closes,
        unfilled: remaining,
    })
}
```

Full tested solution: [`src/solutions/p0925_auto_deleveraging_queue.rs`](../src/solutions/p0925_auto_deleveraging_queue.rs)

</details>
