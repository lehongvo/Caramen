# Problem 0086: Happy Number

- **Difficulty:** Easy
- **Topics:** digit squares, cycle detection with two pointers (Floyd), `loop` with `break` value
- **Source:** [LeetCode 202. Happy Number](https://leetcode.com/problems/happy-number/)

## Problem

Start with a positive integer and repeatedly replace it by the **sum of the squares of its
digits**. If this process eventually reaches `1`, the starting number is **happy**. Otherwise the
process loops forever in a cycle that does not contain `1`.

Given `n`, return `true` if it is a happy number and `false` otherwise.

Implement `Solution::is_happy(n: i32) -> bool`.

## Examples

```text
Input:  n = 19
Output: true
Explanation: 1^2 + 9^2 = 82 -> 8^2 + 2^2 = 68 -> 6^2 + 8^2 = 100 -> 1^2 + 0^2 + 0^2 = 1.

Input:  n = 2
Output: false
Explanation: 2 -> 4 -> 16 -> 37 -> 58 -> 89 -> 145 -> 42 -> 20 -> 4 -> ... (a cycle without 1).
```

## Constraints

- `1 <= n <= 2^31 - 1`

## Hints

1. Write a helper `next(n)` that returns the sum of the squares of the digits.
2. To detect a cycle without remembering every value, move a `slow` value one step at a time and a
   `fast` value two steps at a time. If there is a cycle, they will meet.
3. They also "meet" at 1, because `next(1) == 1`. Check which value they met at.

## Starter code

Write your code in [`src/practice/p0086_happy_number.rs`](../src/practice/p0086_happy_number.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0086
```

```rust
pub struct Solution;

impl Solution {
    pub fn is_happy(n: i32) -> bool {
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

    #[test]
    fn example_happy() {
        assert!(Solution::is_happy(19));
    }

    #[test]
    fn example_unhappy() {
        assert!(!Solution::is_happy(2));
    }

    #[test]
    fn one_and_powers_of_ten_are_happy() {
        assert!(Solution::is_happy(1));
        assert!(Solution::is_happy(10));
        assert!(Solution::is_happy(1_000_000_000));
    }

    #[test]
    fn happy_numbers_up_to_50() {
        let happy: Vec<i32> = (1..=50).filter(|&n| Solution::is_happy(n)).collect();
        assert_eq!(happy, vec![1, 7, 10, 13, 19, 23, 28, 31, 32, 44, 49]);
    }

    #[test]
    fn largest_input() {
        // 2147483647 -> 260 -> 40 -> 16 -> ... joins the 4 -> 16 -> 37 cycle.
        assert!(!Solution::is_happy(i32::MAX));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Floyd's cycle detection. `slow` advances by one application of `next`, `fast` by two.
The sequence always ends up in a cycle (the cycle `{1}` for happy numbers), and `fast` catches up
with `slow` inside it. The number is happy exactly when they meet at `1`.

**Complexity:** `O(log n)` time per step, and only a small number of steps (values quickly drop
below 243 = 3 * 9^2), `O(1)` space.

**Rust concepts:**
- `loop { ... if slow == fast { break slow == 1; } }` returns the answer straight from the loop.
- Floyd's algorithm needs no collection. (Level 4 shows the alternative with a `HashSet` of seen values.)
- An `i32` has at most 10 digits, so `next` never returns more than `10 * 9^2 = 810`: no overflow
  is possible.

```rust
pub struct Solution;

impl Solution {
    pub fn is_happy(n: i32) -> bool {
        fn next(mut x: i32) -> i32 {
            let mut sum = 0;
            while x > 0 {
                let d = x % 10;
                sum += d * d;
                x /= 10;
            }
            sum
        }
        let mut slow = n;
        let mut fast = next(n);
        loop {
            if slow == fast {
                break slow == 1;
            }
            slow = next(slow);
            fast = next(next(fast));
        }
    }
}
```

Full tested solution: [`src/solutions/p0086_happy_number.rs`](../src/solutions/p0086_happy_number.rs)

</details>
