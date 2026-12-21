# Problem 0139: Audit Drop Order

- **Difficulty:** Medium
- **Topics:** `Drop`, drop order, `Rc<RefCell<..>>`, `Vec` and iterators that consume values
- **Source:** Original · [The Rust Book 15.3](https://doc.rust-lang.org/book/ch15-03-drop.html), [Reference: destructors](https://doc.rust-lang.org/reference/destructors.html)

## Real-world context

**From job descriptions:** custom `Drop` implementations and the boundary between safe and
`unsafe` code ([Orion Innovation: Rust Systems Engineer](https://jobgether.com/offer/6a75fa11490731f1e18a8f0c-rust-systems-engineer)).

Drop order decides when locks are released, files flushed and connections returned to a pool.
Auditors and interviewers ask about it.

## Problem

`Noisy` is a value that records its own destruction. Several `Noisy` values share one `Log`
(an `Rc<RefCell<Vec<String>>>`: `Rc` is a shared pointer and `RefCell` lets you push to the
`Vec` through it, see [Book 15.4](https://doc.rust-lang.org/book/ch15-04-rc.html) and
[15.5](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html)). The type, its
constructor and the `Log` alias are given:

```text
pub type Log = Rc<RefCell<Vec<String>>>;
pub struct Noisy { pub name: String, pub log: Log }
impl Noisy { pub fn new(name: &str, log: &Log) -> Self }
```

Implement these three pieces:

- `impl Drop for Noisy`: `drop` pushes the string `"drop <name>"` onto the log. For the name
  `"a"` the entry is `"drop a"`.
- `pub fn drop_reversed(items: Vec<Noisy>)`: drops the items **last first**. A `Vec` normally
  drops its elements first to last, so you have to take them out yourself.
- `pub fn keep_one(items: Vec<Noisy>, keep: &str) -> Option<Noisy>`: returns the first item
  whose `name` equals `keep`, or `None` if there is no such item. Every other item is dropped
  in its original order **before the function returns**. The returned item is not dropped.

The tests also audit the rules of the language that you rely on:

- Local variables drop in the reverse order of their declaration.
- A `Vec` drops its elements in index order, and a struct drops its fields in declaration order.
- `let _ = Noisy::new(..);` drops the new value immediately, while `let _guard = Noisy::new(..);`
  keeps it until the end of the scope. (`let _ = x;` on an existing variable `x` does nothing:
  it neither moves nor drops `x`.) Shadowing a variable does not drop the old value.

## Examples

```text
Input:  { let _a = Noisy::new("a", &log); let _b = Noisy::new("b", &log); }
Log:    ["drop b", "drop a"]

Input:  drop_reversed(vec![Noisy::new("a", &log), Noisy::new("b", &log), Noisy::new("c", &log)])
Log:    ["drop c", "drop b", "drop a"]

Input:  keep_one(vec![Noisy::new("a", &log), Noisy::new("b", &log), Noisy::new("c", &log)], "b")
Output: Some(Noisy "b")   Log: ["drop a", "drop c"]   (then "drop b" when the result is dropped)

Input:  keep_one(vec![Noisy::new("a", &log)], "z")
Output: None              Log: ["drop a"]
```

## Constraints

- Names may repeat. `keep_one` keeps only the first match and drops the later duplicates.
- `items` may be empty.

## Hints

1. `self.log.borrow_mut().push(...)` appends to the shared log, even though `drop` only has
   `&mut self`.
2. `Vec::into_iter().rev()` yields the elements last first. A value that is consumed and not
   stored anywhere is dropped right away.
3. `Iterator::find` takes ownership of every element it looks at. The elements it rejects are
   dropped, and the iterator itself is dropped when the statement ends.

## Starter code

Write your code in [`src/practice/p0139_drop_order_audit.rs`](../src/practice/p0139_drop_order_audit.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0139
```

```rust
use std::cell::RefCell;
use std::rc::Rc;

pub type Log = Rc<RefCell<Vec<String>>>;

pub struct Noisy {
    pub name: String,
    pub log: Log,
}

impl Noisy {
    pub fn new(name: &str, log: &Log) -> Self {
        Self {
            name: name.into(),
            log: Rc::clone(log),
        }
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        let _ = (&self.name, &self.log); // placeholder: write the Drop logic here
    }
}

pub fn drop_reversed(items: Vec<Noisy>) {
    todo!("Write your solution here")
}

pub fn keep_one(items: Vec<Noisy>, keep: &str) -> Option<Noisy> {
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

    fn entries(log: &Log) -> Vec<String> {
        log.borrow().clone()
    }

    fn abc(log: &Log) -> Vec<Noisy> {
        vec![
            Noisy::new("a", log),
            Noisy::new("b", log),
            Noisy::new("c", log),
        ]
    }

    #[test]
    fn locals_drop_in_reverse_declaration_order() {
        let log = Log::default();
        {
            let _a = Noisy::new("a", &log);
            let _b = Noisy::new("b", &log);
        }
        assert_eq!(entries(&log), ["drop b", "drop a"]);
    }

    #[test]
    fn vec_drops_elements_in_index_order() {
        let log = Log::default();
        drop(abc(&log));
        assert_eq!(entries(&log), ["drop a", "drop b", "drop c"]);
    }

    #[test]
    fn let_underscore_drops_immediately() {
        let log = Log::default();
        let _ = Noisy::new("now", &log);
        assert_eq!(entries(&log), ["drop now"]); // `let _ =` drops immediately
    }

    #[test]
    fn named_binding_lives_until_the_end_of_the_scope() {
        let log = Log::default();
        {
            let _guard = Noisy::new("guard", &log);
            assert!(entries(&log).is_empty());
        }
        assert_eq!(entries(&log), ["drop guard"]);
    }

    #[test]
    fn struct_fields_drop_in_declaration_order() {
        struct Pair {
            _first: Noisy,
            _second: Noisy,
        }
        let log = Log::default();
        drop(Pair {
            _first: Noisy::new("first", &log),
            _second: Noisy::new("second", &log),
        });
        assert_eq!(entries(&log), ["drop first", "drop second"]);
    }

    #[test]
    fn shadowing_does_not_drop_the_old_value() {
        let log = Log::default();
        {
            let _x = Noisy::new("old", &log);
            let _x = Noisy::new("new", &log);
            assert!(entries(&log).is_empty());
        }
        assert_eq!(entries(&log), ["drop new", "drop old"]);
    }

    #[test]
    fn drop_reversed_drops_last_item_first() {
        let log = Log::default();
        drop_reversed(abc(&log));
        assert_eq!(entries(&log), ["drop c", "drop b", "drop a"]);
    }

    #[test]
    fn drop_reversed_handles_empty_and_single_item_vectors() {
        let log = Log::default();
        drop_reversed(Vec::new());
        assert!(entries(&log).is_empty());
        drop_reversed(vec![Noisy::new("only", &log)]);
        assert_eq!(entries(&log), ["drop only"]);
    }

    #[test]
    fn keep_one_drops_the_others_before_returning() {
        let log = Log::default();
        let kept = keep_one(abc(&log), "b");
        assert_eq!(entries(&log), ["drop a", "drop c"]);
        assert_eq!(kept.as_ref().map(|n| n.name.as_str()), Some("b"));
        drop(kept);
        assert_eq!(entries(&log).last().map(String::as_str), Some("drop b"));
    }

    #[test]
    fn keep_one_without_a_match_drops_everything() {
        let log = Log::default();
        assert!(keep_one(vec![Noisy::new("a", &log)], "z").is_none());
        assert_eq!(entries(&log), ["drop a"]);
    }

    #[test]
    fn keep_one_keeps_only_the_first_duplicate() {
        let log = Log::default();
        let items = vec![
            Noisy::new("x", &log),
            Noisy::new("b", &log),
            Noisy::new("b", &log),
        ];
        let kept = keep_one(items, "b");
        assert_eq!(entries(&log), ["drop x", "drop b"]);
        assert!(kept.is_some());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** push a log line in `drop`; consume the vector through an iterator so that elements
are dropped in the order you choose.

**Rust concepts:**
- `Drop::drop` runs when the owner goes out of scope. Locals drop in reverse order of
  declaration, which is why the last guard you take is the first one released.
- `items.into_iter().rev().for_each(drop)` moves each element into `drop`, last first.
- `items.into_iter().find(..)` drops each rejected element as soon as the predicate returns
  `false`, and the rest of the iterator is dropped before the function returns. The order of
  the log entries is therefore the original order.
- `Rc<RefCell<..>>` lets many owners push to one log. `Rc::clone` copies the pointer, not the log.

```rust
use std::cell::RefCell;
use std::rc::Rc;

pub type Log = Rc<RefCell<Vec<String>>>;

pub struct Noisy {
    pub name: String,
    pub log: Log,
}

impl Noisy {
    pub fn new(name: &str, log: &Log) -> Self {
        Self {
            name: name.into(),
            log: Rc::clone(log),
        }
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        self.log.borrow_mut().push(format!("drop {}", self.name));
    }
}

pub fn drop_reversed(items: Vec<Noisy>) {
    items.into_iter().rev().for_each(drop);
}

pub fn keep_one(items: Vec<Noisy>, keep: &str) -> Option<Noisy> {
    items.into_iter().find(|item| item.name == keep)
}
```

Full tested solution: [`src/solutions/p0139_drop_order_audit.rs`](../src/solutions/p0139_drop_order_audit.rs)

</details>
