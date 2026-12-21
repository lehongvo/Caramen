# Problem 0129: The Longer of Two Strings

- **Difficulty:** Easy
- **Topics:** lifetimes, lifetime annotations, `&str`, borrowing
- **Source:** Original · [The Rust Book 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)

## Real-world context

**From job descriptions:** "Strong Rust programming skills, including ownership, borrowing, and
lifetimes" ([Upwork: Rust Blockchain Engineer, verification/escrow marketplace](https://www.upwork.com/freelance-jobs/apply/Rust-Blockchain-Engineer-Verification-Escrow-Marketplace_~022113633810982208774/)).

Choosing between two borrowed inputs, such as the same setting read from two config sources or
the same error text in two RPC responses, without copying either one requires naming the
lifetime. This exact function is a standard interview warm-up.

## Problem

Implement this function:

```text
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str
```

It returns whichever input has more bytes (compare with `str::len`). When both have the same
length it returns `a`. The result is one of the two inputs themselves, not a copy: nothing is
allocated.

The lifetime `'a` on all three references is the point of this problem. The compiler cannot
know at the call site which input you return, so the signature promises that the result is
valid only as long as **both** inputs are. If one input is a short-lived local, the result may
not be used after that local is gone.

## Examples

```text
longer("abc", "de")  ->  "abc"
longer("a", "bc")    ->  "bc"
longer("ab", "cd")   ->  "ab"      (a tie returns the first argument, the very same slice)

longer("rate limited", "rate limited: retry after 2s")  ->  "rate limited: retry after 2s"
```

## Constraints

- Either input may be empty.
- Length means bytes, as `str::len` counts them.
- Do not allocate and do not change the signature.

## Hints

1. Compare `a.len()` with `b.len()`.
2. A tie must return `a`, so `b` wins only when it is strictly longer.
3. After your tests pass, delete the `'a` annotations and read the compiler error (E0106).
   Then put them back.

## Starter code

Write your code in [`src/practice/p0129_longest_with_lifetimes.rs`](../src/practice/p0129_longest_with_lifetimes.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0129
```

```rust
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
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
    fn picks_the_longer_string() {
        assert_eq!(longer("abc", "de"), "abc");
        assert_eq!(longer("a", "bc"), "bc");
    }

    #[test]
    fn tie_returns_the_first_argument_itself() {
        let (a, b) = ("ab", "cd");
        assert!(std::ptr::eq(longer(a, b), a));
    }

    #[test]
    fn result_is_valid_while_both_inputs_are_alive() {
        let outer = String::from("long string");
        let len = {
            let inner = String::from("xyz");
            longer(&outer, &inner).len()
        };
        assert_eq!(len, 11);
    }

    #[test]
    fn keeps_the_more_detailed_error_message() {
        let short = "rate limited";
        let detailed = "rate limited: retry after 2s";
        assert_eq!(longer(short, detailed), detailed);
        assert_eq!(longer(detailed, short), detailed);
    }

    #[test]
    fn empty_inputs() {
        assert_eq!(longer("", "x"), "x");
        assert_eq!(longer("", ""), "");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** return `b` only when it is strictly longer than `a`; otherwise return `a`.

**Rust concepts:**
- With two reference parameters the compiler cannot pick the output lifetime by elision, so you
  write it. Using one `'a` for both inputs and the output says the result is valid in the
  region where both inputs are valid.
- The caller sees the shorter of the two input lifetimes. That is why the test
  `result_is_valid_while_both_inputs_are_alive` may use the result only inside the block where
  `inner` is alive.
- Returning a reference needs no allocation and no `clone`: the caller gets a view into data
  that someone else owns.

```rust
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}
```

Full tested solution: [`src/solutions/p0129_longest_with_lifetimes.rs`](../src/solutions/p0129_longest_with_lifetimes.rs)

</details>
