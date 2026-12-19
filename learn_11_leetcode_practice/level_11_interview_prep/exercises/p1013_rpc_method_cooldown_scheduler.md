# Problem 1013: RPC Method Cooldown Scheduler

- **Difficulty:** Medium
- **Topics:** greedy scheduling, frequency counting, `BTreeMap`, rate-limit pacing, lifetimes in a return type, thin LeetCode wrapper
- **Source:** [LeetCode 621. Task Scheduler](https://leetcode.com/problems/task-scheduler/)

## Real-world context

**From job descriptions:** Blockhouse's trading-systems role names concurrency, async, order books, rate limit pacing, order reconciliation and reconnect/heartbeat handling ([Blockhouse: Quant Developer, Trading Systems (Rust/C++)](https://freehire.me/jobs/quant-developer-trading-systems-rust-and-c-blockhouse-ojvehhlf)).

A backfill job that has to issue thousands of RPC calls often faces a provider that paces heavy methods such as `getProgramAccounts`: the same method may only be called again after a few idle time slots. Interleaving other methods into those gaps finishes the backlog sooner.

## Problem

**Time box:** 30 minutes.

Time is divided into slots; one RPC call can be issued per slot, or the slot stays idle. Between two calls of the **same** method there must be at least `cooldown` other slots (idle or used by other methods), so their slot numbers differ by at least `cooldown + 1`. Calls to different methods do not constrain each other. The order of the calls in the input does not matter; they can be issued in any order.

Implement `schedule_rpc_calls<'a>(calls: &[&'a str], cooldown: usize) -> Vec<Option<&'a str>>`. It returns one entry per slot, starting at slot 0: `Some(method)` for a call and `None` for an idle slot. The schedule must use the fewest possible slots, and it must be exactly the one produced by this rule, so that the answer is unique:

- Go through the slots in order. In each slot, among the methods that still have calls left and that are not cooling down (never called, or last called at least `cooldown + 1` slots ago), pick the one with the **most calls left**; on a tie pick the method whose name is smaller (byte-wise `str` order).
- If no method can be called, the slot is idle (`None`).
- Stop right after the last call: the schedule never ends with an idle slot.

The LeetCode version is a thin wrapper that is already written for you: `Solution::least_interval(tasks, n)` turns every task letter into a method name, calls your function and returns the length of the schedule.

## Examples

```text
calls = [getBlock, getBlock, getBlock, getTransaction, getTransaction], cooldown = 2
Output: [getBlock, getTransaction, None, getBlock, getTransaction, None, getBlock]   (7 slots)

calls = [b, a, a, c], cooldown = 0
Output: [a, a, b, c]      (a has the most calls left; then a ties with b and c on one call each and a < b < c)

Solution::least_interval(['A','A','A','B','B','B'], 2)  ==  8
Solution::least_interval(['A','A','A','B','B','B'], 0)  ==  6
```

## Constraints

- `0 <= calls.len() <= 10_000`, at most `100` distinct methods, `0 <= cooldown <= 100`.
- Method names are non-empty strings. The result borrows its names from the input.

## Follow-ups

1. The provider needs the calls in the order they were submitted (no reordering). What is the earliest slot for each call now, and how much time does it cost compared with the free order?
2. Each method has its own cooldown (`getProgramAccounts` 5, `getBlock` 1). Does "most calls left first" still give the shortest schedule? Try to build a counterexample.
3. How does this scheduler differ from a token bucket? When would you prefer which?

## Hints

1. Count the calls per method. The method with the most calls decides how many slots you need at least.
2. Remember for every method how many calls are left and in which slot it may be called next.
3. A slot where nothing is ready has to stay idle, but only while calls remain.

## Starter code

Write your code in [`src/practice/p1013_rpc_method_cooldown_scheduler.rs`](../src/practice/p1013_rpc_method_cooldown_scheduler.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1013
```

```rust
use std::collections::BTreeMap;

pub fn schedule_rpc_calls<'a>(calls: &[&'a str], cooldown: usize) -> Vec<Option<&'a str>> {
    todo!("Write your solution here")
}

pub struct Solution;

impl Solution {
    pub fn least_interval(tasks: Vec<char>, n: i32) -> i32 {
        let names: Vec<String> = tasks.iter().map(|task| task.to_string()).collect();
        let calls: Vec<&str> = names.iter().map(String::as_str).collect();
        schedule_rpc_calls(&calls, n as usize).len() as i32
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
    use std::collections::HashMap;

    /// The shortest possible schedule length, from the closed formula for this problem.
    fn minimum_slots(calls: &[&str], cooldown: usize) -> usize {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for &method in calls {
            *counts.entry(method).or_insert(0) += 1;
        }
        let busiest = counts.values().copied().max().unwrap_or(0);
        let tied = counts.values().filter(|&&c| c == busiest).count();
        if busiest == 0 {
            return 0;
        }
        calls.len().max((busiest - 1) * (cooldown + 1) + tied)
    }

    fn assert_valid(calls: &[&str], cooldown: usize, schedule: &[Option<&str>]) {
        let mut want: HashMap<&str, usize> = HashMap::new();
        for &method in calls {
            *want.entry(method).or_insert(0) += 1;
        }
        let mut last_slot: HashMap<&str, usize> = HashMap::new();
        for (slot, entry) in schedule.iter().enumerate() {
            let Some(method) = entry else { continue };
            if let Some(&previous) = last_slot.get(method) {
                assert!(
                    slot - previous > cooldown,
                    "{method} called too early at slot {slot}"
                );
            }
            last_slot.insert(method, slot);
            *want.get_mut(method).expect("unknown method scheduled") -= 1;
        }
        assert!(
            want.values().all(|&left| left == 0),
            "some calls were not scheduled"
        );
        assert!(
            schedule.last().is_none_or(Option::is_some),
            "ends with an idle slot"
        );
        assert_eq!(schedule.len(), minimum_slots(calls, cooldown));
    }

    #[test]
    fn example_two_methods_with_cooldown_two() {
        let calls = [
            "getBlock",
            "getBlock",
            "getBlock",
            "getTransaction",
            "getTransaction",
        ];
        let expected = vec![
            Some("getBlock"),
            Some("getTransaction"),
            None,
            Some("getBlock"),
            Some("getTransaction"),
            None,
            Some("getBlock"),
        ];
        assert_eq!(schedule_rpc_calls(&calls, 2), expected);
    }

    #[test]
    fn zero_cooldown_uses_most_calls_left_then_name_order() {
        let calls = ["b", "a", "a", "c"];
        assert_eq!(
            schedule_rpc_calls(&calls, 0),
            vec![Some("a"), Some("a"), Some("b"), Some("c")]
        );
    }

    #[test]
    fn tie_on_calls_left_goes_to_the_smaller_name() {
        assert_eq!(
            schedule_rpc_calls(&["z", "a"], 1),
            vec![Some("a"), Some("z")]
        );
    }

    #[test]
    fn one_method_leaves_idle_slots_but_never_trails_one() {
        let schedule = schedule_rpc_calls(&["m", "m", "m"], 3);
        assert_eq!(schedule.len(), 9);
        assert_eq!(schedule[0], Some("m"));
        assert_eq!(schedule[4], Some("m"));
        assert_eq!(schedule[8], Some("m"));
        assert_eq!(schedule.iter().filter(|e| e.is_none()).count(), 6);
    }

    #[test]
    fn no_calls_means_no_slots() {
        assert!(schedule_rpc_calls(&[], 5).is_empty());
    }

    #[test]
    fn leetcode_examples() {
        let ab = vec!['A', 'A', 'A', 'B', 'B', 'B'];
        assert_eq!(Solution::least_interval(ab.clone(), 2), 8);
        assert_eq!(Solution::least_interval(ab, 0), 6);
        let many = vec!['A', 'A', 'A', 'A', 'A', 'A', 'B', 'C', 'D', 'E', 'F', 'G'];
        assert_eq!(Solution::least_interval(many, 2), 16);
    }

    #[test]
    fn schedule_is_valid_and_shortest_on_pseudo_random_inputs() {
        let names = [
            "getBlock",
            "getTransaction",
            "getProgramAccounts",
            "getSlot",
            "getBalance",
        ];
        let mut state = 11u64;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) as usize
        };
        for _ in 0..300 {
            let method_count = 1 + next() % names.len();
            let call_count = next() % 40;
            let calls: Vec<&str> = (0..call_count)
                .map(|_| names[next() % method_count])
                .collect();
            let cooldown = next() % 7;
            let schedule = schedule_rpc_calls(&calls, cooldown);
            assert_valid(&calls, cooldown, &schedule);
        }
    }

    #[test]
    fn large_backlog_of_a_single_method() {
        let calls = vec!["getProgramAccounts"; 5_000];
        let schedule = schedule_rpc_calls(&calls, 100);
        assert_eq!(schedule.len(), 4_999 * 101 + 1);
        assert_eq!(schedule.iter().flatten().count(), 5_000);
        assert_eq!(schedule.last(), Some(&Some("getProgramAccounts")));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** simulate slot by slot. A `BTreeMap` counts calls per method and yields them in name order, so scanning in that order and replacing the best candidate only for a strictly larger count implements the tie-break. Each method remembers the first slot where it may be called again (`last slot + cooldown + 1`). The "most calls left first" rule keeps the busiest methods spread out and is known to give the minimum length (it is the standard heap solution of LeetCode 621 without the heap).

**Complexity:** `O(S * m)` time for a schedule of `S` slots and `m` distinct methods (`O(S log m)` with a heap and a cooldown queue), `O(S + m)` space.

**Rust concepts:**
- A returned `Option<&'a str>` borrows from the input slice's items: the lifetime `'a` ties the result to the method names, not to the slice itself.
- [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html) iterates in key order, which gives a deterministic tie-break for free.
- [`Option::is_none_or`](https://doc.rust-lang.org/std/option/enum.Option.html#method.is_none_or) expresses "no best yet, or this one is better".

```rust
use std::collections::BTreeMap;

pub fn schedule_rpc_calls<'a>(calls: &[&'a str], cooldown: usize) -> Vec<Option<&'a str>> {
    let mut counts: BTreeMap<&'a str, usize> = BTreeMap::new();
    for &method in calls {
        *counts.entry(method).or_insert(0) += 1;
    }
    // (method, calls left, first slot where it may be called again), in name order.
    let mut methods: Vec<(&'a str, usize, usize)> = counts
        .into_iter()
        .map(|(method, left)| (method, left, 0))
        .collect();

    let mut left_in_total = calls.len();
    let mut schedule = Vec::with_capacity(calls.len());
    let mut slot = 0;
    while left_in_total > 0 {
        let mut best: Option<usize> = None;
        for (i, &(_, left, ready_at)) in methods.iter().enumerate() {
            if left > 0 && ready_at <= slot && best.is_none_or(|b| left > methods[b].1) {
                best = Some(i);
            }
        }
        match best {
            Some(i) => {
                methods[i].1 -= 1;
                methods[i].2 = slot + cooldown + 1;
                left_in_total -= 1;
                schedule.push(Some(methods[i].0));
            }
            None => schedule.push(None),
        }
        slot += 1;
    }
    schedule
}

pub struct Solution;

impl Solution {
    pub fn least_interval(tasks: Vec<char>, n: i32) -> i32 {
        let names: Vec<String> = tasks.iter().map(|task| task.to_string()).collect();
        let calls: Vec<&str> = names.iter().map(String::as_str).collect();
        schedule_rpc_calls(&calls, n as usize).len() as i32
    }
}
```

Full tested solution: [`src/solutions/p1013_rpc_method_cooldown_scheduler.rs`](../src/solutions/p1013_rpc_method_cooldown_scheduler.rs)

</details>
