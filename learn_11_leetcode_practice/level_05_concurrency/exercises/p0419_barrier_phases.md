# Problem 0419: Lock-Step Rounds with a Barrier

- **Difficulty:** Medium
- **Topics:** `Barrier`, `BarrierWaitResult::is_leader`, `thread::scope`, phased parallel simulation
- **Source:** Original · [`std::sync::Barrier`](https://doc.rust-lang.org/std/sync/struct.Barrier.html), [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html)

## Real-world context

**From interviews:** a concurrency round where the interviewer says to "run this across eight
worker threads" ([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

When the work has rounds, such as a replayable simulation or a staged batch job, the threads
must agree where a round ends. A `Barrier` is the tool: nobody starts phase two until everybody
has finished phase one.

## Problem

A gossip ring has `n` RPC nodes. Node `i` holds a latency estimate in milliseconds. In every
round, each node replaces its estimate with the floor of the average of three values: its own,
its left neighbour's (`(i + n - 1) % n`) and its right neighbour's (`(i + 1) % n`). **All three
values are the estimates from the start of the round**, not values that a neighbour has already
updated in this round.

Implement:

```text
pub fn simulate(initial: &[u64], rounds: usize) -> Simulation

pub struct Simulation {
    pub estimates: Vec<u64>,     // every node's estimate after the last round
    pub round_totals: Vec<u64>,  // round_totals[r] = sum of all estimates after round r
}
```

Run **one scoped thread per node** and synchronise the rounds with a `Barrier`: each round has a
read phase and a write phase, and no thread may enter the next phase before all threads have
finished the current one. After each round exactly one thread (the barrier leader) records the
total in `round_totals`.

- `rounds == 0`: `estimates` equals `initial` and `round_totals` is empty.
- `initial` empty: `estimates` is empty and `round_totals` has `rounds` zeros. No threads are
  needed.
- With one node, both neighbours are the node itself. With two nodes, left and right are the
  same node.

## Examples

```text
simulate(&[90, 0, 0, 0], 1)
  node 0: (0 + 90 + 0) / 3 = 30, node 1: (90 + 0 + 0) / 3 = 30,
  node 2: (0 + 0 + 0) / 3 = 0,   node 3: (0 + 0 + 90) / 3 = 30
Output: estimates [30, 30, 0, 30], round_totals [90]

simulate(&[90, 0, 0, 0], 3)
Output: estimates [23, 23, 20, 23], round_totals [90, 90, 89]
```

## Constraints

- `0 <= initial.len() <= 64` and every estimate is at most `1_000_000_000_000`, so sums fit in
  `u64`.
- `0 <= rounds <= 1000`.
- The result must equal the sequential computation for every run. A missing barrier makes it
  differ from run to run.

## Hints

1. Per round, a node needs two barrier waits: one between "everybody has read the old values"
   and "somebody writes a new value", and one between "everybody has written" and "somebody
   reads in the next round".
2. `Barrier::wait` returns a `BarrierWaitResult`. Exactly one of the `n` threads gets
   `is_leader() == true` for each wait, which is a free way to pick the thread that records the
   total.
3. Threads share the estimates through `&` references inside `thread::scope`. Each estimate
   needs interior mutability, for example one `Mutex<u64>` per node.

## Starter code

Write your code in [`src/practice/p0419_barrier_phases.rs`](../src/practice/p0419_barrier_phases.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0419
```

```rust
use std::sync::{Barrier, Mutex};
use std::thread;

#[derive(Debug, PartialEq, Eq)]
pub struct Simulation {
    pub estimates: Vec<u64>,
    pub round_totals: Vec<u64>,
}

pub fn simulate(initial: &[u64], rounds: usize) -> Simulation {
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

    /// The same rule, computed on one thread with a fresh vector per round.
    fn reference(initial: &[u64], rounds: usize) -> Simulation {
        let n = initial.len();
        let mut estimates = initial.to_vec();
        let mut round_totals = Vec::new();
        for _ in 0..rounds {
            estimates = (0..n)
                .map(|i| (estimates[(i + n - 1) % n] + estimates[i] + estimates[(i + 1) % n]) / 3)
                .collect();
            round_totals.push(estimates.iter().sum());
        }
        Simulation {
            estimates,
            round_totals,
        }
    }

    #[test]
    fn example_one_round() {
        let sim = simulate(&[90, 0, 0, 0], 1);
        assert_eq!(sim.estimates, vec![30, 30, 0, 30]);
        assert_eq!(sim.round_totals, vec![90]);
    }

    #[test]
    fn example_three_rounds() {
        let sim = simulate(&[90, 0, 0, 0], 3);
        assert_eq!(sim.estimates, vec![23, 23, 20, 23]);
        assert_eq!(sim.round_totals, vec![90, 90, 89]);
    }

    #[test]
    fn zero_rounds_returns_the_input_unchanged() {
        let sim = simulate(&[120, 80, 200], 0);
        assert_eq!(sim.estimates, vec![120, 80, 200]);
        assert!(sim.round_totals.is_empty());
    }

    #[test]
    fn empty_ring_has_a_zero_total_per_round() {
        let sim = simulate(&[], 3);
        assert!(sim.estimates.is_empty());
        assert_eq!(sim.round_totals, vec![0, 0, 0]);
    }

    #[test]
    fn one_node_keeps_its_estimate() {
        let sim = simulate(&[777], 5);
        assert_eq!(sim.estimates, vec![777]);
        assert_eq!(sim.round_totals, vec![777; 5]);
    }

    #[test]
    fn two_nodes_use_the_same_neighbour_on_both_sides() {
        let sim = simulate(&[1000, 10], 1);
        assert_eq!(sim.estimates, vec![340, 670]);
        assert_eq!(sim.round_totals, vec![1010]);
    }

    #[test]
    fn six_nodes_four_rounds_match_the_hand_computation() {
        let sim = simulate(&[120, 80, 200, 40, 160, 100], 4);
        assert_eq!(sim.estimates, vec![115, 115, 117, 115, 115, 113]);
        assert_eq!(sim.round_totals, vec![698, 696, 693, 690]);
    }

    #[test]
    fn eight_threads_match_the_sequential_reference() {
        let initial: Vec<u64> = (0..8).map(|i| 1_000 * (i * i + 1)).collect();
        assert_eq!(simulate(&initial, 100), reference(&initial, 100));
    }

    #[test]
    fn sixteen_threads_many_rounds_match_the_sequential_reference() {
        let initial: Vec<u64> = (0..16).map(|i| (i * 7919 + 13) % 5000).collect();
        for _ in 0..5 {
            assert_eq!(simulate(&initial, 200), reference(&initial, 200));
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every node thread loops over the rounds. It reads its two neighbours and itself and
computes its next value. The first `barrier.wait()` makes sure everybody has finished reading
before anybody overwrites a value. After writing, the second `wait()` makes sure everybody has
written before the next round reads. The leader of the second wait sums the estimates and
pushes the total; the next write phase cannot start before the leader arrives at the first wait
of the next round, so the total is never mixed with half-updated values.

**Complexity:** `O(rounds * n)` work spread over `n` threads, `O(n)` space.

**Rust concepts:**
- `Barrier::new(n)` blocks the first `n - 1` callers of `wait` until the `n`-th arrives, then
  releases all of them. It can be reused for the next round.
- `thread::scope` lets the threads borrow the slots, totals and barrier from the caller's stack,
  no `Arc` needed, and joins them before it returns.
- A `Mutex<u64>` per slot is only there to satisfy the type system. The barrier decides who
  reads and who writes in each phase, so the locks are never contended.

```rust
use std::sync::{Barrier, Mutex};
use std::thread;

#[derive(Debug, PartialEq, Eq)]
pub struct Simulation {
    pub estimates: Vec<u64>,
    pub round_totals: Vec<u64>,
}

pub fn simulate(initial: &[u64], rounds: usize) -> Simulation {
    let n = initial.len();
    if n == 0 {
        return Simulation {
            estimates: Vec::new(),
            round_totals: vec![0; rounds],
        };
    }
    let slots: Vec<Mutex<u64>> = initial.iter().map(|&v| Mutex::new(v)).collect();
    let totals = Mutex::new(Vec::with_capacity(rounds));
    let barrier = Barrier::new(n);
    let read = |i: usize| *slots[i].lock().expect("slot mutex poisoned");

    thread::scope(|scope| {
        for i in 0..n {
            let (slots, totals, barrier, read) = (&slots, &totals, &barrier, &read);
            scope.spawn(move || {
                for _ in 0..rounds {
                    // Read phase: only reads happen between the previous write phase and here.
                    let next = (read((i + n - 1) % n) + read(i) + read((i + 1) % n)) / 3;
                    barrier.wait();
                    // Write phase: everybody has finished reading the old values.
                    *slots[i].lock().expect("slot mutex poisoned") = next;
                    if barrier.wait().is_leader() {
                        let total: u64 = (0..n).map(read).sum();
                        totals.lock().expect("totals mutex poisoned").push(total);
                    }
                }
            });
        }
    });

    Simulation {
        estimates: (0..n).map(read).collect(),
        round_totals: totals.into_inner().expect("totals mutex poisoned"),
    }
}
```

Full tested solution: [`src/solutions/p0419_barrier_phases.rs`](../src/solutions/p0419_barrier_phases.rs)

</details>
