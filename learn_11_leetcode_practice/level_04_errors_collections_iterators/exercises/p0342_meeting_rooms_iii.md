# Problem 0342: Meeting Rooms III

- **Difficulty:** Hard
- **Topics:** two `BinaryHeap`s, `Reverse` for min-heaps, event simulation, sorting by start time, widening to `i64`
- **Source:** [LeetCode 2402. Meeting Rooms III](https://leetcode.com/problems/meeting-rooms-iii/)

## Real-world context

**From interviews:** interviewing.io lists Meeting Rooms among its Rust mock-interview
problems, next to K nearest restaurants and a leaderboard
([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

Handing timed jobs to the lowest-numbered free worker, and delaying a job when every worker is
busy, is the same scheduling shape as signing, settlement or indexer workers. The interview
version asks you to simulate it fast.

## Problem

A building has `n` meeting rooms numbered `0` to `n - 1`. `meetings[i] = [start, end]` is a
request for a meeting during the half-open time interval `[start, end)`: a room whose meeting
ends at time `t` is free again at `t`. All `start` values are different, and the input is not
sorted. Meetings are scheduled by these rules:

1. A meeting that starts at time `s` takes the free room with the **smallest number**.
2. If every room is busy at `s`, the meeting waits and starts as soon as a room becomes free,
   in the room that became free. It keeps its length: a meeting `[start, end]` that really
   starts at `t` ends at `t + (end - start)`. If several rooms become free at the same time,
   the one with the smallest number is used.
3. When a room becomes free and several meetings are waiting, the one with the **earliest
   original start** gets it.

Implement `Solution::most_booked(n: i32, meetings: Vec<Vec<i32>>) -> i32`. It returns the
number of the room that hosted the most meetings. If several rooms tie, return the smallest
room number.

## Examples

```text
Input:  n = 2, meetings = [[8, 9], [0, 6], [1, 4], [3, 7], [2, 3]]
Output: 1
  t=0   [0,6] takes room 0 (until 6)
  t=1   [1,4] takes room 1 (until 4)
  t=2   [2,3] waits: both rooms are busy
  t=3   [3,7] waits too
  t=4   room 1 is free: the earlier request [2,3] gets it, runs 4..5
  t=5   room 1 is free again: [3,7] gets it, runs 5..9 (its length is 4)
  t=8   [8,9]: room 0 has been free since 6, so it takes room 0
  room 0 hosted 2 meetings, room 1 hosted 3

Input:  n = 2, meetings = [[0, 5], [1, 6]]
Output: 0     (one meeting each: a tie goes to the smaller room number)
```

## Constraints

- `1 <= n <= 100`.
- `1 <= meetings.len() <= 10^5`, and `meetings[i].len() == 2`.
- `0 <= start < end <= 5 * 10^5`, and all start times are different.
- Delays add up: with few rooms a meeting can end far after `5 * 10^5`, beyond what an `i32`
  holds. Keep times in `i64`.

## Hints

1. Sort the meetings by start time. Then handle them one by one and keep, for every room,
   whether it is free and until when it is busy.
2. Two min-heaps do the bookkeeping: the free rooms by room number, and the busy rooms by
   `(time they become free, room number)`. `BinaryHeap` is a max-heap, so wrap the items in
   `std::cmp::Reverse`.
3. Before placing a meeting that starts at `s`, move every busy room whose time is `<= s` to
   the free heap. If no room is free, take the busy room that becomes free first and delay the
   meeting to that time.

## Starter code

Write your code in [`src/practice/p0342_meeting_rooms_iii.rs`](../src/practice/p0342_meeting_rooms_iii.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0342
```

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    pub fn most_booked(n: i32, meetings: Vec<Vec<i32>>) -> i32 {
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

    fn most_booked(n: i32, meetings: &[[i32; 2]]) -> i32 {
        Solution::most_booked(n, meetings.iter().map(|m| m.to_vec()).collect())
    }

    #[test]
    fn example_busy_room_one_wins() {
        let meetings = [[8, 9], [0, 6], [1, 4], [3, 7], [2, 3]];
        assert_eq!(most_booked(2, &meetings), 1);
    }

    #[test]
    fn example_tie_goes_to_the_smaller_room() {
        assert_eq!(most_booked(2, &[[0, 5], [1, 6]]), 0);
    }

    #[test]
    fn leetcode_examples() {
        assert_eq!(most_booked(2, &[[0, 10], [1, 5], [2, 7], [3, 4]]), 0);
        assert_eq!(
            most_booked(3, &[[1, 20], [2, 10], [3, 5], [4, 9], [6, 8]]),
            1
        );
    }

    #[test]
    fn one_room_hosts_everything() {
        assert_eq!(most_booked(1, &[[3, 4], [0, 2], [1, 5]]), 0);
    }

    #[test]
    fn unused_rooms_never_win() {
        assert_eq!(most_booked(4, &[[0, 1]]), 0);
        assert_eq!(most_booked(100, &[[5, 6], [6, 7]]), 0);
    }

    #[test]
    fn a_room_is_free_again_at_the_end_time() {
        // [5, 6] starts exactly when room 0 (and room 1) become free: no delay.
        assert_eq!(most_booked(2, &[[0, 5], [5, 6], [1, 3], [3, 5]]), 0);
        // Room 0 is free at 3, so [3, 4] goes there and does not wait for room 1.
        assert_eq!(most_booked(2, &[[0, 3], [1, 10], [3, 4], [4, 5]]), 0);
    }

    #[test]
    fn input_order_does_not_matter() {
        let sorted = [[0, 4], [1, 2], [2, 5], [3, 6], [4, 7], [5, 8]];
        let mut shuffled = sorted;
        shuffled.reverse();
        assert_eq!(most_booked(3, &sorted), 1);
        assert_eq!(most_booked(3, &shuffled), 1);
    }

    #[test]
    fn earlier_request_gets_the_freed_room() {
        // Rooms 0 and 1 are busy until 10 and 11. [2, 3] (length 1) and [3, 20] (length 17) wait.
        // At 10 the earlier request [2, 3] takes room 0 until 11. At 11 both rooms are free, and
        // [3, 20] takes room 0 until 28. Room 0 hosts 3 meetings, room 1 hosts 1.
        let meetings = [[0, 10], [1, 11], [3, 20], [2, 3]];
        assert_eq!(most_booked(2, &meetings), 0);
    }

    #[test]
    fn many_meetings_few_rooms() {
        let meetings: Vec<Vec<i32>> = (0..100_000)
            .map(|i| vec![3 * i, 3 * i + 1 + (i * 37) % 200])
            .collect();
        assert_eq!(Solution::most_booked(10, meetings), 8);
    }

    #[test]
    fn delays_grow_beyond_i32() {
        let meetings: Vec<Vec<i32>> = (0..100_000).map(|i| vec![i, 500_000]).collect();
        assert_eq!(Solution::most_booked(3, meetings), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** process the meetings in start order. Before each meeting, release the busy rooms
that are free by its start time. If a free room exists, the smallest-numbered one hosts the
meeting from its start. Otherwise the busy room that frees first hosts it, and the meeting
ends `end - start` after that moment. Count the meetings per room and pick the room with the
highest count and, on a tie, the lowest number. Processing in start order handles rule 3 by
itself: an earlier request always gets the earlier freed room.

**Complexity:** `O(m log m + m log n)` time for `m` meetings and `n` rooms (the sort and the
heap operations), `O(n + m)` space.

**Rust concepts:**
- [`BinaryHeap`](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html) is a
  max-heap. `Reverse(x)` flips the order, so `BinaryHeap<Reverse<(i64, usize)>>` pops the
  smallest `(time, room)` first. Tuples compare field by field, which gives the tie-break on
  the room number for free.
- `while let Some(&Reverse((free_at, room))) = busy.peek()` looks at the top without removing
  it. Copying the values out ends the borrow before the `pop`.
- `Option::or_else` tries the free heap first and falls back to the busy heap only when
  there is no free room.
- `max_by_key(|&(room, &count)| (count, Reverse(room)))` picks the highest count and, among
  equal counts, the smallest room, because `Reverse` turns "smaller room" into "greater key".
- Delayed end times can exceed `i32::MAX`, so the times are `i64`.

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    pub fn most_booked(n: i32, meetings: Vec<Vec<i32>>) -> i32 {
        let rooms = usize::try_from(n).unwrap_or(0);
        let mut jobs: Vec<(i64, i64)> = meetings
            .iter()
            .filter_map(|meeting| match meeting[..] {
                [start, end] => Some((i64::from(start), i64::from(end))),
                _ => None,
            })
            .collect();
        jobs.sort_unstable();

        let mut free: BinaryHeap<Reverse<usize>> = (0..rooms).map(Reverse).collect();
        let mut busy: BinaryHeap<Reverse<(i64, usize)>> = BinaryHeap::new();
        let mut hosted = vec![0u32; rooms];
        for (start, end) in jobs {
            while let Some(&Reverse((free_at, room))) = busy.peek() {
                if free_at > start {
                    break;
                }
                busy.pop();
                free.push(Reverse(room));
            }
            let Some((room, finish)) = free.pop().map(|Reverse(room)| (room, end)).or_else(|| {
                busy.pop()
                    .map(|Reverse((free_at, room))| (room, free_at + (end - start)))
            }) else {
                break; // n == 0: there is no room at all
            };
            hosted[room] += 1;
            busy.push(Reverse((finish, room)));
        }
        hosted
            .iter()
            .enumerate()
            .max_by_key(|&(room, &count)| (count, Reverse(room)))
            .map_or(-1, |(room, _)| room as i32) // room < n, so it fits an i32
    }
}
```

Full tested solution: [`src/solutions/p0342_meeting_rooms_iii.rs`](../src/solutions/p0342_meeting_rooms_iii.rs)

</details>
