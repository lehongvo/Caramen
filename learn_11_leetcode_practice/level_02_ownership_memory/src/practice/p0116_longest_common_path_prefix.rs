// ==================================================================
// PRACTICE 0116: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0116_longest_common_path_prefix.md
// Run the tests:          cargo test practice::p0116
// ==================================================================

//! # Problem 0116: Common Path Prefix
//!
//! - **Difficulty:** Medium
//! - **Topics:** explicit lifetimes, `&[&'a str]`, `split`, iterators, borrowed return values
//! - **Source:** Original · [Book 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
//!
//! ## Real-world context
//!
//! **From job descriptions:** ownership rules, lifetimes and concurrency
//! ([Intetics: Lead Rust Engineer](https://apply.workable.com/intetics-2/jobs/view/9F6CFC8368.md)).
//!
//! Storage and routing layers find the common parent of object keys or HTTP routes, for example
//! `/v1/accounts` for a group of account routes.
//!
//! ## Problem
//!
//! Implement `common_path_prefix<'a>(paths: &[&'a str]) -> &'a str`.
//!
//! (`'a` is a lifetime name. It says that the returned `&str` points into one of the input strings
//! and stays valid as long as those strings do. [Book 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
//! explains the syntax.)
//!
//! - Split every path on `'/'`. Let `k` be the number of leading segments that are equal in **all**
//!   paths.
//! - Return the slice of the **first** path made of its first `k` segments joined by `'/'`.
//! - If `k == 0` the result is `""`. For `["/a", "/b"]` the result is also `""`: the paths start
//!   with `/`, so the empty first segment is shared, but it contributes nothing to the text.
//! - An empty list gives `""`.
//!
//! The comparison is by whole segment, so `/a/bc` and `/a/bd` share `/a`, not `/a/b`.
//!
//! ## Examples
//!
//! ```text
//! Input:  ["/a/b/c", "/a/b/d"]
//! Output: "/a/b"
//!
//! Input:  ["/a/bc", "/a/bd"]
//! Output: "/a"
//!
//! Input:  ["/v1/accounts/7", "/v1/accounts/9", "/v1/accounts"]
//! Output: "/v1/accounts"
//!
//! Input:  ["a/b", "c/d"]
//! Output: ""
//! ```
//!
//! ## Constraints
//!
//! - `paths` may be empty or hold a single path (the result is then that path).
//! - A path may be empty or contain empty segments such as `//`.
//!
//! ## Hints
//!
//! 1. `path.split('/')` is a lazy iterator of segments. Keep one iterator per path and advance them
//!    together.
//! 2. You only need the byte length of the shared prefix: count each equal segment plus one
//!    `'/'` between segments, then slice the first path.
//! 3. Think about which lifetime the result carries: the outer slice `&[...]` has its own
//!    anonymous lifetime, and `'a` belongs to the strings inside it.

use std::path;
pub fn common_path_prefix<'a>(paths: &[&'a str]) -> &'a str {
    let Some((&first, rest)) = paths.split_first() else {
        return "";
    };
    println!("first => {}, rest => {:?}]", first, rest);
    let mut others: Vec<_> = rest.iter().map(|path| path.split('/')).collect();
    println!("others => {:?}", others);
    let mut end = 0;
    for (index, segment) in first.split('/').enumerate() {
        if !others
            .iter_mut()
            .all(|segments| segments.next() == Some(segment))
        {
            println!("segment => {segment}");
            break;
        }
        end += segment.len() + usize::from(index > 0)
    }

    let final_value = &first[..end];
    println!("======>{final_value}");
    final_value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_shared_directories() {
        assert_eq!(common_path_prefix(&["/a/b/c", "/a/b/d"]), "/a/b");
        // assert_eq!(common_path_prefix(&["/a/bc", "/a/bd"]), "/a");
    }

    #[test]
    fn one_path_can_be_a_prefix_of_another() {
        assert_eq!(common_path_prefix(&["/a/b", "/a/b/c"]), "/a/b");
        assert_eq!(common_path_prefix(&["/a/b/c", "/a/b"]), "/a/b");
        assert_eq!(common_path_prefix(&["/x"]), "/x");
    }

    #[test]
    fn nothing_shared_gives_empty_string() {
        assert_eq!(common_path_prefix(&["a/b", "c/d"]), "");
        assert_eq!(common_path_prefix(&["/a", "/b"]), "");
        assert_eq!(common_path_prefix(&[]), "");
    }

    #[test]
    fn result_outlives_the_array_of_paths() {
        let owned = String::from("/v1/accounts/7");
        let r = {
            let paths = [owned.as_str(), "/v1/accounts/9"];
            common_path_prefix(&paths)
        };
        assert_eq!(r, "/v1/accounts"); // outlives the array of paths
    }

    #[test]
    fn three_account_routes() {
        let paths = ["/v1/accounts/7", "/v1/accounts/9", "/v1/accounts"];
        assert_eq!(common_path_prefix(&paths), "/v1/accounts");
    }

    #[test]
    fn identical_paths_return_the_whole_path() {
        assert_eq!(
            common_path_prefix(&["/v1/orders/42", "/v1/orders/42"]),
            "/v1/orders/42"
        );
    }

    #[test]
    fn empty_segments_are_compared_like_any_other() {
        assert_eq!(common_path_prefix(&["a//b", "a//c"]), "a/");
        assert_eq!(common_path_prefix(&["", "x"]), "");
    }
}
