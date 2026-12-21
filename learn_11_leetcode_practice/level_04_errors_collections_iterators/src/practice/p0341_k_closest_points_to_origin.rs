// ==================================================================
// PRACTICE 0341: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0341_k_closest_points_to_origin.md
// Run the tests:          cargo test practice::p0341
// ==================================================================

//! # Problem 0341: K Closest Points to Origin
//!
//! - **Difficulty:** Medium
//! - **Topics:** `BinaryHeap` as a bounded max-heap, top-k selection, squared distance, widening to `i64`
//! - **Source:** [LeetCode 973. K Closest Points to Origin](https://leetcode.com/problems/k-closest-points-to-origin/)
//!
//! ## Real-world context
//!
//! **From interviews:** interviewing.io lists K nearest restaurants among its Rust mock-interview
//! problems, next to Meeting Rooms and a leaderboard
//! ([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).
//!
//! Picking the k best of many candidates without sorting all of them is everyday work: the k
//! nearest RPC endpoints on a latency map, the k largest orders in a book, the k slowest requests
//! in a log. The bounded heap is the standard answer.
//!
//! ## Problem
//!
//! A client sits at the origin `(0, 0)` of a 2-D latency map. Each RPC endpoint is a point
//! `[x, y]`. Return the `k` endpoints that are closest to the origin by Euclidean distance.
//!
//! Implement `Solution::k_closest(points: Vec<Vec<i32>>, k: i32) -> Vec<Vec<i32>>`.
//!
//! - The result contains exactly `k` points, taken from `points`. Equal points are different
//!   entries: if the input has the same point twice, both can be part of the result.
//! - The points may be returned in any order.
//! - The `k` closest points are unique as a set: no point outside the result has the same
//!   distance as the farthest point inside it (no tie at the border).
//!
//! ## Examples
//!
//! ```text
//! Input:  points = [[2, 1], [-3, 0], [1, -1], [4, 4]], k = 2
//! Output: [[1, -1], [2, 1]]        (squared distances 2, 5, 9 and 32; any order is fine)
//!
//! Input:  points = [[0, 0], [0, 0], [7, 7]], k = 2
//! Output: [[0, 0], [0, 0]]
//! ```
//!
//! ## Constraints
//!
//! - `1 <= k <= points.len() <= 10^4`.
//! - `points[i].len() == 2` and `-10^4 <= x, y <= 10^4`.
//! - Compare **squared** distances: `x * x + y * y` needs no square root. Compute it in `i64`: one
//!   test uses a coordinate above the limit of 10^4, and its square does not fit in an `i32`.
//!
//! ## Hints
//!
//! 1. The distance order is the same as the squared-distance order, so you never need `sqrt`.
//! 2. Sorting everything costs `O(n log n)`. A max-heap that never holds more than `k` points
//!    does it in `O(n log k)`: push each point, and when the heap has more than `k`, pop the
//!    farthest.
//! 3. `std::collections::BinaryHeap` is a max-heap over any `Ord` type. A tuple
//!    `(squared_distance, index)` keeps the farthest point on top.
use std::collections::BinaryHeap;

pub struct Solution;

impl Solution {
    pub fn k_closest(points: Vec<Vec<i32>>, k: i32) -> Vec<Vec<i32>> {
        todo!("Write your solution here")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pts(list: &[[i32; 2]]) -> Vec<Vec<i32>> {
        list.iter().map(|p| p.to_vec()).collect()
    }

    fn k_closest_sorted(list: &[[i32; 2]], k: i32) -> Vec<Vec<i32>> {
        let mut result = Solution::k_closest(pts(list), k);
        result.sort();
        result
    }

    fn sorted(list: &[[i32; 2]]) -> Vec<Vec<i32>> {
        let mut expected = pts(list);
        expected.sort();
        expected
    }

    #[test]
    fn example_two_of_four() {
        assert_eq!(
            k_closest_sorted(&[[2, 1], [-3, 0], [1, -1], [4, 4]], 2),
            sorted(&[[1, -1], [2, 1]])
        );
    }

    #[test]
    fn equal_points_both_count() {
        assert_eq!(
            k_closest_sorted(&[[0, 0], [0, 0], [7, 7]], 2),
            sorted(&[[0, 0], [0, 0]])
        );
    }

    #[test]
    fn leetcode_examples() {
        assert_eq!(k_closest_sorted(&[[1, 3], [-2, 2]], 1), sorted(&[[-2, 2]]));
        assert_eq!(
            k_closest_sorted(&[[3, 3], [5, -1], [-2, 4]], 2),
            sorted(&[[3, 3], [-2, 4]])
        );
    }

    #[test]
    fn k_equals_the_number_of_points() {
        let all = [[5, 5], [-1, 0], [0, 9], [3, -3]];
        assert_eq!(k_closest_sorted(&all, 4), sorted(&all));
    }

    #[test]
    fn single_point() {
        assert_eq!(k_closest_sorted(&[[-4, 3]], 1), sorted(&[[-4, 3]]));
    }

    #[test]
    fn negative_coordinates_and_both_axes() {
        assert_eq!(
            k_closest_sorted(&[[-5, -5], [0, -6], [-4, 0], [3, 3], [0, 7]], 3),
            sorted(&[[-4, 0], [3, 3], [0, -6]])
        );
    }

    #[test]
    fn extreme_coordinates_of_the_constraints() {
        assert_eq!(
            k_closest_sorted(&[[10_000, 10_000], [-10_000, -10_000], [0, 9_999]], 1),
            sorted(&[[0, 9_999]])
        );
    }

    #[test]
    fn squared_distance_does_not_overflow_i32() {
        // 46_341^2 = 2_147_488_281 > i32::MAX.
        assert_eq!(
            k_closest_sorted(&[[46_341, 0], [0, 1], [-46_341, 5]], 1),
            sorted(&[[0, 1]])
        );
    }

    #[test]
    fn ten_thousand_points() {
        // Distinct distances: the point i has x = +-d with d = (i * 7919) % 10_007 (a permutation
        // of distinct values since 10_007 is prime).
        let points: Vec<Vec<i32>> = (0..10_000i64)
            .map(|i| {
                let d = ((i * 7919) % 10_007) as i32;
                vec![if i % 2 == 0 { d } else { -d }, 0]
            })
            .collect();
        let mut expected = points.clone();
        expected.sort_by_key(|p| p[0].abs());
        expected.truncate(25);
        expected.sort();
        let mut result = Solution::k_closest(points, 25);
        result.sort();
        assert_eq!(result, expected);
    }
}
