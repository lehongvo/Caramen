# Problem 0626: UTXO Coin Selection and Spending

- **Difficulty:** Medium
- **Topics:** UTXO model, coin selection, change outputs, `BTreeMap`, sorting with tie-breakers, validate then mutate
- **Source:** Original · [Bitcoin Developer Guide: Transactions](https://developer.bitcoin.org/devguide/transactions.html), [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html)

## Real-world context

**From job descriptions:** core protocol and payments work with state transitions and settlement
([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).

On a UTXO chain such as Bitcoin, the wallet code picks which unspent outputs to spend and sends
the rest back to the payer as change. The node code then checks the spend and updates the set
of unspent outputs.

## Problem

A UTXO set maps an `OutPoint` (the id of a transaction plus the index of one of its outputs) to
the unspent `TxOut` that lives there: an owner and a value in satoshis. A `Tx` consumes whole
outputs as inputs and creates new outputs. The unclaimed difference between inputs and outputs
is the fee for the miner. The types, `DUST_LIMIT` and `UtxoSet { coins }` are given. Implement
these three methods:

```text
impl UtxoSet {
    pub fn select_coins(&self, owner: &str, target: u64) -> Result<Vec<OutPoint>, UtxoError>
    pub fn build_payment(&self, id: u32, from: &str, to: &str, amount: u64, fee: u64)
        -> Result<Tx, UtxoError>
    pub fn apply(&mut self, tx: &Tx) -> Result<u64, UtxoError>
}
```

**`select_coins` (largest first).** Look only at the coins owned by `owner`. Sort them by value,
largest first; coins of equal value are ordered by `OutPoint` (smaller `txid` first, then
smaller `vout`). Take coins in that order until their total is at least `target`, and return
their outpoints in the order taken. A `target` of 0 selects nothing. If all coins of the owner
together are below `target`, return `InsufficientFunds`.

**`build_payment`.** Pay `amount` from `from` to `to` with a miner fee of `fee`, as transaction
number `id`. The function does not change the set.
- `needed = amount + fee`. If that overflows `u64`, return `Overflow`.
- Select coins of `from` for `needed` with `select_coins` (its error is passed on). These are
  the inputs, in selection order.
- `change = total value of the inputs - needed`.
- Outputs: first `TxOut { owner: to, value: amount }`. Then, only if `change >= DUST_LIMIT`, a
  change output `TxOut { owner: from, value: change }`. A smaller change would cost more to
  spend than it is worth, so it creates no output and simply adds to the miner's fee.

**`apply`.** Check the transaction and, only if it is valid, spend it. Checks, in this order,
and the first failure is returned:
1. No inputs: `NoInputs`.
2. Walk the inputs in order. An outpoint that already appeared earlier in the same transaction
   gives `DuplicateInput(outpoint)`. An outpoint that is not in the set (never created, or
   already spent) gives `UnknownInput(outpoint)`.
3. If the sum of the input values or the sum of the output values overflows `u64`: `Overflow`.
4. If the outputs add up to more than the inputs: `OutputsExceedInputs`.

A valid transaction removes its inputs from the set and inserts output number `i` at
`OutPoint { txid: tx.id, vout: i }`. It returns `Ok(fee)` with `fee = inputs - outputs`. After
any error the set is exactly as it was before the call.

## Examples

```text
alice owns (1,0)=5000, (2,0)=3000, (3,1)=1000; bob owns (4,0)=9000

select_coins("alice", 3500)  ->  Ok([(1,0)])
select_coins("alice", 6000)  ->  Ok([(1,0), (2,0)])
select_coins("alice", 9001)  ->  Err(InsufficientFunds)

build_payment(10, "alice", "bob", 3000, 500)
    ->  Tx { id: 10, inputs: [(1,0)], outputs: [bob 3000, alice 1500] }
build_payment(10, "alice", "bob", 4500, 100)
    ->  Tx { id: 10, inputs: [(1,0)], outputs: [bob 4500] }
        change 400 is below DUST_LIMIT (546), so apply later returns Ok(500)
```

## Constraints

- `DUST_LIMIT` is 546 satoshis.
- Transaction ids are unique, so new outpoints never collide with existing ones.
- For `select_coins` and `build_payment`, the values of one owner's coins add up to at most
  `u64::MAX`. `apply` makes no such assumption.
- Sets are small; a scan over all coins per call is fine.

## Hints

1. Collect the owner's `(OutPoint, value)` pairs into a `Vec` and `sort_by` value descending,
   then `OutPoint` ascending. `Ordering::then` chains the two comparisons.
2. Do all checks in `apply` first and touch the set only afterwards. Then an error cannot
   leave a half-spent set behind.
3. A `HashSet` or `BTreeSet` of outpoints seen so far finds duplicate inputs.

## Starter code

Write your code in [`src/practice/p0626_utxo_select_and_spend.rs`](../src/practice/p0626_utxo_select_and_spend.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0626
```

```rust
use std::collections::{BTreeMap, BTreeSet};

pub const DUST_LIMIT: u64 = 546;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OutPoint {
    pub txid: u32,
    pub vout: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxOut {
    pub owner: String,
    pub value: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub id: u32,
    pub inputs: Vec<OutPoint>,
    pub outputs: Vec<TxOut>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum UtxoError {
    InsufficientFunds,
    Overflow,
    NoInputs,
    DuplicateInput(OutPoint),
    UnknownInput(OutPoint),
    OutputsExceedInputs,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct UtxoSet {
    pub coins: BTreeMap<OutPoint, TxOut>,
}

impl UtxoSet {
    pub fn select_coins(&self, owner: &str, target: u64) -> Result<Vec<OutPoint>, UtxoError> {
        todo!("Write your solution here")
    }

    pub fn build_payment(
        &self,
        id: u32,
        from: &str,
        to: &str,
        amount: u64,
        fee: u64,
    ) -> Result<Tx, UtxoError> {
        todo!("Write your solution here")
    }

    pub fn apply(&mut self, tx: &Tx) -> Result<u64, UtxoError> {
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

    fn op(txid: u32, vout: u32) -> OutPoint {
        OutPoint { txid, vout }
    }

    fn out(owner: &str, value: u64) -> TxOut {
        TxOut {
            owner: owner.to_string(),
            value,
        }
    }

    fn set(coins: &[(u32, u32, &str, u64)]) -> UtxoSet {
        let mut set = UtxoSet::default();
        for (txid, vout, owner, value) in coins {
            set.coins.insert(op(*txid, *vout), out(owner, *value));
        }
        set
    }

    fn wallet() -> UtxoSet {
        set(&[
            (1, 0, "alice", 5000),
            (2, 0, "alice", 3000),
            (3, 1, "alice", 1000),
            (4, 0, "bob", 9000),
        ])
    }

    #[test]
    fn largest_coin_is_taken_first() {
        assert_eq!(wallet().select_coins("alice", 3500), Ok(vec![op(1, 0)]));
    }

    #[test]
    fn more_coins_are_added_until_the_target_is_met() {
        let w = wallet();
        assert_eq!(w.select_coins("alice", 6000), Ok(vec![op(1, 0), op(2, 0)]));
        assert_eq!(
            w.select_coins("alice", 9000),
            Ok(vec![op(1, 0), op(2, 0), op(3, 1)])
        );
        assert_eq!(
            w.select_coins("alice", 9001),
            Err(UtxoError::InsufficientFunds)
        );
    }

    #[test]
    fn equal_values_are_ordered_by_outpoint() {
        let w = set(&[
            (7, 0, "alice", 2000),
            (3, 1, "alice", 2000),
            (3, 0, "alice", 2000),
        ]);
        assert_eq!(w.select_coins("alice", 4000), Ok(vec![op(3, 0), op(3, 1)]));
    }

    #[test]
    fn other_owners_are_ignored_and_zero_selects_nothing() {
        let w = wallet();
        assert_eq!(
            w.select_coins("carol", 1),
            Err(UtxoError::InsufficientFunds)
        );
        assert_eq!(w.select_coins("carol", 0), Ok(vec![]));
        assert_eq!(w.select_coins("bob", 9000), Ok(vec![op(4, 0)]));
    }

    #[test]
    fn payment_gets_a_change_output() {
        let tx = wallet()
            .build_payment(10, "alice", "bob", 3000, 500)
            .unwrap();
        assert_eq!(
            tx,
            Tx {
                id: 10,
                inputs: vec![op(1, 0)],
                outputs: vec![out("bob", 3000), out("alice", 1500)],
            }
        );
    }

    #[test]
    fn payment_spanning_two_inputs() {
        let tx = wallet()
            .build_payment(11, "alice", "bob", 6000, 200)
            .unwrap();
        assert_eq!(tx.inputs, vec![op(1, 0), op(2, 0)]);
        assert_eq!(tx.outputs, vec![out("bob", 6000), out("alice", 1800)]);
    }

    #[test]
    fn dust_change_becomes_extra_fee() {
        let mut w = wallet();
        let tx = w.build_payment(12, "alice", "bob", 4500, 100).unwrap();
        assert_eq!(tx.outputs, vec![out("bob", 4500)]);
        assert_eq!(w.apply(&tx), Ok(500));
    }

    #[test]
    fn change_of_exactly_the_dust_limit_is_kept() {
        let w = set(&[(1, 0, "alice", 1146)]);
        let tx = w.build_payment(13, "alice", "bob", 500, 100).unwrap();
        assert_eq!(tx.outputs, vec![out("bob", 500), out("alice", DUST_LIMIT)]);
        let tx = w.build_payment(13, "alice", "bob", 501, 100).unwrap();
        assert_eq!(tx.outputs, vec![out("bob", 501)]);
    }

    #[test]
    fn payment_errors() {
        let w = wallet();
        assert_eq!(
            w.build_payment(1, "alice", "bob", u64::MAX, 1),
            Err(UtxoError::Overflow)
        );
        assert_eq!(
            w.build_payment(1, "alice", "bob", 9000, 1),
            Err(UtxoError::InsufficientFunds)
        );
    }

    #[test]
    fn applying_a_payment_replaces_inputs_with_outputs() {
        let mut w = wallet();
        let tx = w.build_payment(10, "alice", "bob", 3000, 500).unwrap();
        assert_eq!(w.apply(&tx), Ok(500));
        let expected = set(&[
            (2, 0, "alice", 3000),
            (3, 1, "alice", 1000),
            (4, 0, "bob", 9000),
            (10, 0, "bob", 3000),
            (10, 1, "alice", 1500),
        ]);
        assert_eq!(w, expected);
    }

    #[test]
    fn spending_an_output_twice_fails() {
        let mut w = wallet();
        let tx = w.build_payment(10, "alice", "bob", 3000, 500).unwrap();
        w.apply(&tx).unwrap();
        let after_first = w.clone();
        let replay = Tx { id: 11, ..tx };
        assert_eq!(w.apply(&replay), Err(UtxoError::UnknownInput(op(1, 0))));
        assert_eq!(w, after_first);
    }

    #[test]
    fn duplicate_input_in_one_transaction_is_rejected() {
        let mut w = wallet();
        let before = w.clone();
        let tx = Tx {
            id: 20,
            inputs: vec![op(1, 0), op(1, 0)],
            outputs: vec![out("bob", 9000)],
        };
        assert_eq!(w.apply(&tx), Err(UtxoError::DuplicateInput(op(1, 0))));
        assert_eq!(w, before);
    }

    #[test]
    fn input_problems_are_reported_before_value_problems() {
        let mut w = wallet();
        let before = w.clone();
        let tx = Tx {
            id: 21,
            inputs: vec![op(1, 0), op(9, 9)],
            outputs: vec![out("bob", 1_000_000)],
        };
        assert_eq!(w.apply(&tx), Err(UtxoError::UnknownInput(op(9, 9))));
        let empty = Tx {
            id: 22,
            inputs: vec![],
            outputs: vec![],
        };
        assert_eq!(w.apply(&empty), Err(UtxoError::NoInputs));
        assert_eq!(w, before);
    }

    #[test]
    fn outputs_may_not_exceed_inputs() {
        let mut w = wallet();
        let before = w.clone();
        let tx = Tx {
            id: 23,
            inputs: vec![op(3, 1)],
            outputs: vec![out("bob", 1001)],
        };
        assert_eq!(w.apply(&tx), Err(UtxoError::OutputsExceedInputs));
        assert_eq!(w, before);
    }

    #[test]
    fn value_sums_that_overflow_are_rejected() {
        let mut w = set(&[(1, 0, "alice", u64::MAX), (2, 0, "alice", 1)]);
        let before = w.clone();
        let tx = Tx {
            id: 24,
            inputs: vec![op(1, 0), op(2, 0)],
            outputs: vec![out("bob", 1)],
        };
        assert_eq!(w.apply(&tx), Err(UtxoError::Overflow));
        let tx = Tx {
            id: 25,
            inputs: vec![op(1, 0)],
            outputs: vec![out("bob", u64::MAX), out("bob", 1)],
        };
        assert_eq!(w.apply(&tx), Err(UtxoError::Overflow));
        assert_eq!(w, before);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `select_coins` is a sorted greedy scan. `build_payment` adds the fee, selects and
computes change. `apply` validates in a fixed order and mutates the map only at the end.

**Rust concepts:**
- `sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)))` sorts by one key descending and breaks
  ties with a second key. `OutPoint` derives `Ord`, comparing `txid` and then `vout`.
- `checked_add` and `try_fold` turn overflow into an error instead of a wrap or a panic. This
  matters on a chain: an attacker chooses the values.
- [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) iterates in key
  order, so ties in the coin order are deterministic.
- Validate first, mutate second: the function only writes after every check passed, so no
  rollback code is needed.

```rust
use std::collections::{BTreeMap, BTreeSet};

pub const DUST_LIMIT: u64 = 546;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OutPoint {
    pub txid: u32,
    pub vout: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxOut {
    pub owner: String,
    pub value: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tx {
    pub id: u32,
    pub inputs: Vec<OutPoint>,
    pub outputs: Vec<TxOut>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum UtxoError {
    InsufficientFunds,
    Overflow,
    NoInputs,
    DuplicateInput(OutPoint),
    UnknownInput(OutPoint),
    OutputsExceedInputs,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct UtxoSet {
    pub coins: BTreeMap<OutPoint, TxOut>,
}

impl UtxoSet {
    pub fn select_coins(&self, owner: &str, target: u64) -> Result<Vec<OutPoint>, UtxoError> {
        let mut owned: Vec<(OutPoint, u64)> = self
            .coins
            .iter()
            .filter(|(_, out)| out.owner == owner)
            .map(|(outpoint, out)| (*outpoint, out.value))
            .collect();
        owned.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

        let mut selected = Vec::new();
        let mut total: u64 = 0;
        for (outpoint, value) in owned {
            if total >= target {
                break;
            }
            total += value;
            selected.push(outpoint);
        }
        if total >= target {
            Ok(selected)
        } else {
            Err(UtxoError::InsufficientFunds)
        }
    }

    pub fn build_payment(
        &self,
        id: u32,
        from: &str,
        to: &str,
        amount: u64,
        fee: u64,
    ) -> Result<Tx, UtxoError> {
        let needed = amount.checked_add(fee).ok_or(UtxoError::Overflow)?;
        let inputs = self.select_coins(from, needed)?;
        let total: u64 = inputs
            .iter()
            .map(|outpoint| self.coins[outpoint].value)
            .sum();
        let change = total - needed;

        let mut outputs = vec![TxOut {
            owner: to.to_string(),
            value: amount,
        }];
        if change >= DUST_LIMIT {
            outputs.push(TxOut {
                owner: from.to_string(),
                value: change,
            });
        }
        Ok(Tx {
            id,
            inputs,
            outputs,
        })
    }

    pub fn apply(&mut self, tx: &Tx) -> Result<u64, UtxoError> {
        if tx.inputs.is_empty() {
            return Err(UtxoError::NoInputs);
        }
        let mut seen = BTreeSet::new();
        let mut values = Vec::new();
        for outpoint in &tx.inputs {
            if !seen.insert(*outpoint) {
                return Err(UtxoError::DuplicateInput(*outpoint));
            }
            let coin = self
                .coins
                .get(outpoint)
                .ok_or(UtxoError::UnknownInput(*outpoint))?;
            values.push(coin.value);
        }
        let total_in = values.iter().try_fold(0u64, |sum, v| sum.checked_add(*v));
        let total_out = tx
            .outputs
            .iter()
            .try_fold(0u64, |sum, out| sum.checked_add(out.value));
        let (Some(total_in), Some(total_out)) = (total_in, total_out) else {
            return Err(UtxoError::Overflow);
        };
        if total_out > total_in {
            return Err(UtxoError::OutputsExceedInputs);
        }

        for outpoint in &tx.inputs {
            self.coins.remove(outpoint);
        }
        for (vout, out) in tx.outputs.iter().enumerate() {
            let outpoint = OutPoint {
                txid: tx.id,
                vout: vout as u32,
            };
            self.coins.insert(outpoint, out.clone());
        }
        Ok(total_in - total_out)
    }
}
```

Full tested solution: [`src/solutions/p0626_utxo_select_and_spend.rs`](../src/solutions/p0626_utxo_select_and_spend.rs)

</details>
