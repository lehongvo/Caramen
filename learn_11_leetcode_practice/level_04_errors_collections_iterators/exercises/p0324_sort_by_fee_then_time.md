# Problem 0324: Order the Mempool by Fee, then Arrival Time

- **Difficulty:** Medium
- **Topics:** `sort_by`, `Ordering::then` / `then_with`, multi-key sort, tie-breaking, EIP-1559 priority fee
- **Source:** Original · [EIP-1559](https://eips.ethereum.org/EIPS/eip-1559), [`slice::sort_by`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by)

## Real-world context

**From job descriptions:** a production engineering role on a sequencer, next to root-cause debugging
([Matter Labs: Senior SE, Production](https://jobs.ashbyhq.com/matter-labs/3f9c88b4-ae4e-4075-bec8-4f7d3cf8bcff)).

A sequencer or block builder picks the pending transactions that go into the next block. Its
order must be fully deterministic: two nodes holding the same pool must produce the same block.

## Problem

A `PendingTx` has a `signature`, a `max_fee_per_gas`, a `max_priority_fee_per_gas` and the time
`received_at` when the pool first saw it. Under EIP-1559 the block has a `base_fee` that every
included transaction must pay, and the miner or sequencer keeps only the tip on top of it.

Implement two functions.

`effective_tip(tx: &PendingTx, base_fee: u64) -> Option<u64>`:

- If `tx.max_fee_per_gas < base_fee` the transaction cannot pay the base fee: return `None`.
- Otherwise the tip is `min(max_priority_fee_per_gas, max_fee_per_gas - base_fee)`.

`block_order(txs: &[PendingTx], base_fee: u64) -> Vec<&PendingTx>` returns the
transactions that can pay the base fee, in inclusion order:

1. higher effective tip first;
2. on equal tips, earlier `received_at` first;
3. if still equal, `signature` in ascending string order.

A transaction whose `max_fee_per_gas` equals `base_fee` is included with a tip of `0`.

## Examples

```text
base_fee = 10

sig  max_fee  max_priority  received_at  tip
a    50       5             7            min(5, 40) = 5
b    12       5             1            min(5, 2)  = 2
c     9       9             2            None (9 < 10): not included
d    30       5             3            min(5, 20) = 5
e    10       4             0            min(4, 0)  = 0

block_order -> [d, a, b, e]     (d and a tie at tip 5; d arrived earlier)
```

## Constraints

- `txs` may be empty. Signatures are unique.
- All fees are `u64`; `max_fee_per_gas - base_fee` must not underflow.
- The input slice is not modified; the output holds references into it.

## Hints

1. `Ordering::then` / `then_with` chain comparisons: the second one only matters when the first
   returned `Equal`. Reverse a key by swapping the operands: `b.tip.cmp(&a.tip)`.
2. `sort_by_key` is awkward here: a key like `&tx.signature` cannot borrow from the element.
   `sort_by` with a comparator has no such limit.
3. Compute each tip once (for example collect `(tip, tx)` pairs) before sorting.

## Starter code

Write your code in [`src/practice/p0324_sort_by_fee_then_time.rs`](../src/practice/p0324_sort_by_fee_then_time.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0324
```

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct PendingTx {
    pub signature: String,
    pub max_fee_per_gas: u64,
    pub max_priority_fee_per_gas: u64,
    pub received_at: u64,
}

pub fn effective_tip(tx: &PendingTx, base_fee: u64) -> Option<u64> {
    todo!("Write your solution here")
}

pub fn block_order(txs: &[PendingTx], base_fee: u64) -> Vec<&PendingTx> {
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

    fn tx(signature: &str, max_fee: u64, max_priority: u64, received_at: u64) -> PendingTx {
        PendingTx {
            signature: signature.into(),
            max_fee_per_gas: max_fee,
            max_priority_fee_per_gas: max_priority,
            received_at,
        }
    }

    fn signatures(ordered: &[&PendingTx]) -> Vec<String> {
        ordered.iter().map(|t| t.signature.clone()).collect()
    }

    fn example() -> Vec<PendingTx> {
        vec![
            tx("a", 50, 5, 7),
            tx("b", 12, 5, 1),
            tx("c", 9, 9, 2),
            tx("d", 30, 5, 3),
            tx("e", 10, 4, 0),
        ]
    }

    #[test]
    fn tip_is_capped_by_the_room_above_the_base_fee() {
        assert_eq!(effective_tip(&tx("a", 50, 5, 0), 10), Some(5));
        assert_eq!(effective_tip(&tx("b", 12, 5, 0), 10), Some(2));
    }

    #[test]
    fn tip_is_none_below_the_base_fee_and_zero_at_it() {
        assert_eq!(effective_tip(&tx("c", 9, 9, 0), 10), None);
        assert_eq!(effective_tip(&tx("e", 10, 4, 0), 10), Some(0));
    }

    #[test]
    fn tip_handles_the_largest_fees() {
        assert_eq!(
            effective_tip(&tx("x", u64::MAX, u64::MAX, 0), 0),
            Some(u64::MAX)
        );
        assert_eq!(effective_tip(&tx("y", u64::MAX, 7, 0), u64::MAX), Some(0));
    }

    #[test]
    fn example_order() {
        let txs = example();
        assert_eq!(signatures(&block_order(&txs, 10)), ["d", "a", "b", "e"]);
    }

    #[test]
    fn equal_tip_and_time_fall_back_to_the_signature() {
        let txs = vec![tx("zz", 20, 3, 5), tx("aa", 20, 3, 5), tx("mm", 20, 3, 4)];
        assert_eq!(signatures(&block_order(&txs, 1)), ["mm", "aa", "zz"]);
    }

    #[test]
    fn a_huge_priority_fee_does_not_beat_real_headroom() {
        // "greedy" offers 1000 as priority but can only pay 3 above the base fee.
        let txs = vec![tx("greedy", 13, 1000, 0), tx("modest", 40, 5, 9)];
        assert_eq!(signatures(&block_order(&txs, 10)), ["modest", "greedy"]);
    }

    #[test]
    fn all_below_the_base_fee_gives_an_empty_block() {
        let txs = vec![tx("a", 1, 1, 0), tx("b", 2, 2, 0)];
        assert!(block_order(&txs, 3).is_empty());
        assert!(block_order(&[], 3).is_empty());
    }

    #[test]
    fn result_does_not_depend_on_the_input_order() {
        let mut txs = example();
        let expected = signatures(&block_order(&txs, 10));
        txs.reverse();
        assert_eq!(signatures(&block_order(&txs, 10)), expected);
        txs.rotate_left(2);
        assert_eq!(signatures(&block_order(&txs, 10)), expected);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `filter_map` the transactions that can pay the base fee into `(tip, tx)` pairs, sort the
pairs with a three-level comparator and drop the tips.

**Complexity:** `O(n log n)` time, `O(n)` space.

**Rust concepts:**
- [`checked_sub`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_sub) turns the
  "does it pay the base fee" test and the subtraction into one `Option`.
- [`Ordering::then_with`](https://doc.rust-lang.org/std/cmp/enum.Ordering.html#method.then_with)
  builds multi-key comparators; the closure runs only on a tie.
- A comparator that ends in a unique key (the signature) is a total order, so the result does not
  depend on the input order or on sort stability.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct PendingTx {
    pub signature: String,
    pub max_fee_per_gas: u64,
    pub max_priority_fee_per_gas: u64,
    pub received_at: u64,
}

pub fn effective_tip(tx: &PendingTx, base_fee: u64) -> Option<u64> {
    let headroom = tx.max_fee_per_gas.checked_sub(base_fee)?;
    Some(headroom.min(tx.max_priority_fee_per_gas))
}

pub fn block_order(txs: &[PendingTx], base_fee: u64) -> Vec<&PendingTx> {
    let mut priced: Vec<(u64, &PendingTx)> = txs
        .iter()
        .filter_map(|tx| effective_tip(tx, base_fee).map(|tip| (tip, tx)))
        .collect();
    priced.sort_by(|(tip_a, a), (tip_b, b)| {
        tip_b
            .cmp(tip_a)
            .then(a.received_at.cmp(&b.received_at))
            .then_with(|| a.signature.cmp(&b.signature))
    });
    priced.into_iter().map(|(_, tx)| tx).collect()
}
```

Full tested solution: [`src/solutions/p0324_sort_by_fee_then_time.rs`](../src/solutions/p0324_sort_by_fee_then_time.rs)

</details>
