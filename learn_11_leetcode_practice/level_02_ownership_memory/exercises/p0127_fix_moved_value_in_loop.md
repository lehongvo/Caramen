# Problem 0127: Fix: Moved Value in a Loop

- **Difficulty:** Medium
- **Topics:** borrow checker, E0382, moves in loops, `clone`, `split_last`
- **Source:** Original · [E0382](https://doc.rust-lang.org/error_codes/E0382.html)

## Real-world context

**From interviews:** fixing code the borrow checker rejects, such as pushing to a `Vec` while
iterating it or returning `&str` to a local
([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

Building one event or message per item from a shared tag (a topic, a batch id) hits E0382 the
first time you write it.

## Problem

A batch of order ids must be labelled with one shared tag such as `"vip"`: the result has one
`(id, tag)` pair per id. This function was meant to do that, but the compiler rejects it:

```text
fn tag_all(ids: &[u64], tag: String) -> Vec<(u64, String)> {
    let mut out = Vec::new();
    for id in ids {
        out.push((*id, tag));   // error[E0382]: use of moved value: `tag` (value moved here, in previous iteration of loop)
    }
    out
}
```

The rule that is broken: `String` is not `Copy`, so putting `tag` into the tuple **moves** it,
and a moved value cannot be used again. The loop body runs once per id, so from the second
iteration on `tag` no longer exists.

Write a version that compiles and does what the broken code meant to do. Keep the signature
`tag_all(ids: &[u64], tag: String) -> Vec<(u64, String)>`:

- The output has one pair per id, in the order of `ids`.
- Every item except the last gets a clone of `tag`.
- The **last** item receives `tag` itself (no clone), which saves one allocation.
- If `ids` is empty the result is empty.

## Examples

```text
Input:  ids = [1, 2, 3], tag = "x"
Output: [(1, "x"), (2, "x"), (3, "x")]     (two clones, the last pair owns the original)

Input:  ids = [], tag = "x"
Output: []
```

## Constraints

- `ids` may be empty and may contain repeated ids.
- `tag` may be any string.

## Hints

1. `tag.clone()` fixes the error, but allocates a new `String` for every item, even the last.
2. Move `tag` only once, **outside** the loop: handle the last id separately.
3. `slice::split_last` returns `Option<(&last, &rest)>`.

## Starter code

Write your code in [`src/practice/p0127_fix_moved_value_in_loop.rs`](../src/practice/p0127_fix_moved_value_in_loop.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0127
```

```rust
pub fn tag_all(ids: &[u64], tag: String) -> Vec<(u64, String)> {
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

    #[test]
    fn every_id_gets_the_tag() {
        assert_eq!(
            tag_all(&[1, 2, 3], "x".into()),
            [
                (1, "x".to_string()),
                (2, "x".to_string()),
                (3, "x".to_string())
            ]
        );
    }

    #[test]
    fn empty_ids_give_an_empty_result() {
        assert!(tag_all(&[], "x".into()).is_empty());
    }

    #[test]
    fn last_item_receives_the_original_string() {
        let tag = String::from("vip");
        let p = tag.as_ptr();
        let out = tag_all(&[7], tag);
        assert_eq!((out[0].0, out[0].1.as_ptr()), (7, p)); // the last item got the original String
    }

    #[test]
    fn repeated_ids_keep_their_order() {
        let out = tag_all(&[5, 5, 9], "t".into());
        let ids: Vec<u64> = out.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids, [5, 5, 9]);
    }

    #[test]
    fn items_do_not_share_one_buffer() {
        let mut out = tag_all(&[1, 2], "x".into());
        out[0].1.push('!');
        assert_eq!(out[0].1, "x!");
        assert_eq!(out[1].1, "x");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** split the ids into `rest` and `last`. Loop over `rest` pushing clones, then move the
original `tag` into the pair for `last`.

**Rust concepts:**
- A move out of a variable inside a loop body is an error, because the next iteration would use
  the moved-from variable (E0382). A move after the loop, or in a branch that runs once, is fine.
- `String::clone` allocates and copies the text. Moving the original into the final pair avoids
  one allocation, and the test checks it by comparing the heap pointers.
- `split_last` yields `None` for an empty slice, so the empty case needs no special code and
  `tag` is simply dropped.
- `Vec::with_capacity(ids.len())` allocates the output once.

```rust
pub fn tag_all(ids: &[u64], tag: String) -> Vec<(u64, String)> {
    let mut out = Vec::with_capacity(ids.len());
    if let Some((last, rest)) = ids.split_last() {
        for id in rest {
            out.push((*id, tag.clone()));
        }
        out.push((*last, tag));
    }
    out
}
```

Full tested solution: [`src/solutions/p0127_fix_moved_value_in_loop.rs`](../src/solutions/p0127_fix_moved_value_in_loop.rs)

</details>
