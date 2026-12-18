# Problem 0230: A Signer List That Derefs to a Slice

- **Difficulty:** Medium
- **Topics:** `Deref`, deref coercion, newtype with an invariant, read-only slice view, `Result` errors, `HashSet`
- **Source:** Original · [`std::ops::Deref`](https://doc.rust-lang.org/std/ops/trait.Deref.html), [The Rust Book 15.2](https://doc.rust-lang.org/book/ch15-02-deref.html)

## Real-world context

**From interviews:** a bank of the Rust idioms that interviewers ask about most often
([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

A multisig wallet or a validator allow-list is a set of signer keys with rules: not empty, no
duplicates. A newtype enforces the rules, and `Deref` to a slice gives callers `len`, `iter`,
`contains` and indexing without re-implementing them.

## Problem

A `SignerList` wraps a `Vec<Pubkey>` of signers for a multisig. It must never be empty and
never contain the same key twice. The types are given:

```text
pub struct Pubkey(pub [u8; 32]);
pub enum SignerListError { Empty, DuplicateSigner(Pubkey), UnknownSigner(Pubkey) }
pub struct SignerList { keys: Vec<Pubkey> }
```

Implement:

```text
impl SignerList {
    pub fn new(keys: Vec<Pubkey>) -> Result<Self, SignerListError>
    pub fn add(&mut self, key: Pubkey) -> Result<(), SignerListError>
    pub fn remove(&mut self, key: &Pubkey) -> Result<(), SignerListError>
}
impl Deref for SignerList { type Target = [Pubkey]; }
pub fn has_quorum(signers: &[Pubkey], approvals: &[Pubkey], threshold: usize) -> bool
```

- `new` keeps the order of `keys`. An empty `Vec` is `Err(Empty)`. If a key repeats, the error
  is `DuplicateSigner(key)` for the **first** key (reading left to right) that already
  appeared before it.
- `add` appends the key at the end, or returns `Err(DuplicateSigner(key))` if it is already
  there. The list does not change on error.
- `remove` removes the key and keeps the order of the others. A key that is not in the list
  is `Err(UnknownSigner(key))`. Removing the **only** signer is `Err(Empty)`, and the list
  stays as it was. Check `UnknownSigner` first.
- `Deref` makes a `&SignerList` behave like a `&[Pubkey]`: `list.len()`, `list.iter()`,
  `list.contains(&k)`, `list[0]`, `&list[1..]` and passing `&list` to a function that takes
  `&[Pubkey]` all work. There is **no** `DerefMut`: read access is shared, writes go through
  `add` and `remove`, so the rules cannot be broken.
- `has_quorum` is `true` when at least `threshold` **distinct** keys of `approvals` are in
  `signers`. A key that approves twice counts once, and a key that is not a signer counts
  zero times. A `threshold` of `0` is always met.

Without `DerefMut`, a caller cannot overwrite signers through the slice:

```text
let mut list = SignerList::new(vec![a, b]).unwrap();
list[0] = b;     // error[E0594]: cannot assign to data in dereference of `SignerList`
list.sort();     // error[E0596]: cannot borrow data in dereference of `SignerList` as mutable
```

## Examples

```text
SignerList::new(vec![])             ->  Err(Empty)
SignerList::new(vec![a, b, a])      ->  Err(DuplicateSigner(a))
SignerList::new(vec![a, b, c])      ->  Ok(list)   with list.len() == 3, list[1] == b

list.add(d)   ->  Ok(())            list is now [a, b, c, d]
list.add(b)   ->  Err(DuplicateSigner(b))
list.remove(&b)  ->  Ok(())         list is now [a, c, d]
list.remove(&e)  ->  Err(UnknownSigner(e))

has_quorum(&[a, b, c], &[a, a, b], 2)  ->  true     (a and b)
has_quorum(&[a, b, c], &[a, a, a], 2)  ->  false    (only a, counted once)
has_quorum(&[a, b, c], &[a, x, y], 2)  ->  false    (x and y are not signers)
```

## Constraints

- `Pubkey` is `Copy`, `Eq`, `Ord` and `Hash`.
- Do not keep a second copy of the keys: `Deref` returns a view of the stored `Vec`.
- Do not panic.

## Hints

1. `fn deref(&self) -> &[Pubkey]` can return `&self.keys`: a `&Vec<Pubkey>` coerces to a
   `&[Pubkey]`.
2. Inside `add` and `remove`, `self.contains(&key)` and `self.iter()` already work through
   `Deref`. Mutate through `self.keys`.
3. A `HashSet` of the keys seen so far finds the first repeat in one pass: `insert` returns
   `false` for a key that was already there.

## Starter code

Write your code in [`src/practice/p0230_deref_signer_list.rs`](../src/practice/p0230_deref_signer_list.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0230
```

```rust
use std::collections::HashSet;
use std::ops::Deref;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pubkey(pub [u8; 32]);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignerListError {
    Empty,
    DuplicateSigner(Pubkey),
    UnknownSigner(Pubkey),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignerList {
    keys: Vec<Pubkey>,
}

impl SignerList {
    pub fn new(keys: Vec<Pubkey>) -> Result<Self, SignerListError> {
        todo!("Write your solution here")
    }

    pub fn add(&mut self, key: Pubkey) -> Result<(), SignerListError> {
        todo!("Write your solution here")
    }

    pub fn remove(&mut self, key: &Pubkey) -> Result<(), SignerListError> {
        todo!("Write your solution here")
    }
}

impl Deref for SignerList {
    type Target = [Pubkey];

    fn deref(&self) -> &[Pubkey] {
        todo!("Write your solution here")
    }
}

pub fn has_quorum(signers: &[Pubkey], approvals: &[Pubkey], threshold: usize) -> bool {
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

    fn key(n: u8) -> Pubkey {
        Pubkey([n; 32])
    }

    fn list(ns: &[u8]) -> SignerList {
        SignerList::new(ns.iter().map(|&n| key(n)).collect()).unwrap()
    }

    /// A function that takes a plain slice: `&SignerList` must coerce to it.
    fn sum_of_first_bytes(keys: &[Pubkey]) -> u32 {
        keys.iter().map(|k| u32::from(k.0[0])).sum()
    }

    #[test]
    fn new_keeps_the_order_of_the_keys() {
        let signers = SignerList::new(vec![key(3), key(1), key(2)]).unwrap();
        assert_eq!(signers.to_vec(), [key(3), key(1), key(2)]);
    }

    #[test]
    fn new_rejects_an_empty_list() {
        assert_eq!(SignerList::new(vec![]), Err(SignerListError::Empty));
    }

    #[test]
    fn new_reports_the_first_repeated_key() {
        assert_eq!(
            SignerList::new(vec![key(1), key(2), key(1)]),
            Err(SignerListError::DuplicateSigner(key(1)))
        );
        assert_eq!(
            SignerList::new(vec![key(1), key(2), key(2), key(1)]),
            Err(SignerListError::DuplicateSigner(key(2)))
        );
    }

    #[test]
    fn deref_exposes_the_slice_api() {
        // Built directly so that only `Deref` is under test.
        let signers = SignerList {
            keys: vec![key(1), key(2), key(3)],
        };
        assert_eq!(signers.len(), 3);
        assert!(!signers.is_empty());
        assert_eq!(signers.first(), Some(&key(1)));
        assert_eq!(signers.last(), Some(&key(3)));
        assert!(signers.contains(&key(2)));
        assert!(!signers.contains(&key(9)));
        assert_eq!(signers[1], key(2));
        assert_eq!(&signers[1..], [key(2), key(3)]);
        assert_eq!(signers.get(5), None);
        assert_eq!(signers.iter().count(), 3);
    }

    #[test]
    fn a_list_coerces_to_a_slice_argument() {
        let signers = list(&[10, 20, 30]);
        assert_eq!(sum_of_first_bytes(&signers), 60);
        assert_eq!(sum_of_first_bytes(&signers[1..]), 50);
    }

    #[test]
    fn add_appends_at_the_end() {
        let mut signers = list(&[1, 2, 3]);
        assert_eq!(signers.add(key(4)), Ok(()));
        assert_eq!(signers.to_vec(), [key(1), key(2), key(3), key(4)]);
    }

    #[test]
    fn add_rejects_a_duplicate_and_changes_nothing() {
        let mut signers = list(&[1, 2, 3]);
        assert_eq!(
            signers.add(key(2)),
            Err(SignerListError::DuplicateSigner(key(2)))
        );
        assert_eq!(signers.len(), 3);
    }

    #[test]
    fn remove_keeps_the_order_of_the_others() {
        let mut signers = list(&[1, 2, 3, 4]);
        assert_eq!(signers.remove(&key(2)), Ok(()));
        assert_eq!(signers.to_vec(), [key(1), key(3), key(4)]);
        assert_eq!(signers.remove(&key(4)), Ok(()));
        assert_eq!(signers.to_vec(), [key(1), key(3)]);
    }

    #[test]
    fn remove_reports_an_unknown_signer() {
        let mut signers = list(&[1, 2]);
        assert_eq!(
            signers.remove(&key(9)),
            Err(SignerListError::UnknownSigner(key(9)))
        );
        assert_eq!(signers.len(), 2);
    }

    #[test]
    fn the_last_signer_cannot_be_removed() {
        let mut signers = list(&[7]);
        assert_eq!(signers.remove(&key(7)), Err(SignerListError::Empty));
        assert_eq!(signers.to_vec(), [key(7)]);
        assert_eq!(
            signers.remove(&key(8)),
            Err(SignerListError::UnknownSigner(key(8)))
        );
    }

    #[test]
    fn quorum_counts_distinct_valid_approvals() {
        let signers = list(&[1, 2, 3]);
        assert!(has_quorum(&signers, &[key(1), key(1), key(2)], 2));
        assert!(!has_quorum(&signers, &[key(1), key(1), key(1)], 2));
        assert!(!has_quorum(&signers, &[key(1), key(8), key(9)], 2));
        assert!(has_quorum(&signers, &[key(3), key(2), key(1)], 3));
    }

    #[test]
    fn quorum_edge_cases() {
        let signers = list(&[1, 2, 3]);
        assert!(has_quorum(&signers, &[], 0));
        assert!(!has_quorum(&signers, &[], 1));
        assert!(!has_quorum(&signers, &[key(1), key(2), key(3)], 4));
        let plain = vec![key(5), key(6)];
        assert!(has_quorum(&plain, &[key(6)], 1));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the constructor and the mutators keep the two rules true, and `Deref` exposes the
stored keys as a read-only slice. Because the list gives out only `&[Pubkey]`, nobody can
break a rule from outside.

**Rust concepts:**
- [`Deref`](https://doc.rust-lang.org/std/ops/trait.Deref.html) with `Target = [Pubkey]` lets
  method calls and indexing look through the wrapper. `&SignerList` also coerces to
  `&[Pubkey]` wherever a function asks for one (deref coercion), which is why `has_quorum`
  takes a plain slice and accepts both a list and a `Vec`.
- Not implementing `DerefMut` is a design decision: a `&mut [Pubkey]` would allow
  `list[0] = list[1]`, a duplicate signer. Implementing only the shared half keeps the
  invariant.
- `HashSet::insert` returns `false` when the value was present, so the first duplicate shows up
  during the scan.
- `Vec` and `String` use the same trick (`Deref` to `[T]` and `str`): an owning type with a
  borrowed view. Do not use `Deref` to fake inheritance between unrelated types.

```rust
use std::collections::HashSet;
use std::ops::Deref;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pubkey(pub [u8; 32]);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignerListError {
    Empty,
    DuplicateSigner(Pubkey),
    UnknownSigner(Pubkey),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignerList {
    keys: Vec<Pubkey>,
}

impl SignerList {
    pub fn new(keys: Vec<Pubkey>) -> Result<Self, SignerListError> {
        if keys.is_empty() {
            return Err(SignerListError::Empty);
        }
        let mut seen = HashSet::new();
        for key in &keys {
            if !seen.insert(*key) {
                return Err(SignerListError::DuplicateSigner(*key));
            }
        }
        Ok(SignerList { keys })
    }

    pub fn add(&mut self, key: Pubkey) -> Result<(), SignerListError> {
        if self.contains(&key) {
            return Err(SignerListError::DuplicateSigner(key));
        }
        self.keys.push(key);
        Ok(())
    }

    pub fn remove(&mut self, key: &Pubkey) -> Result<(), SignerListError> {
        let index = self
            .iter()
            .position(|signer| signer == key)
            .ok_or(SignerListError::UnknownSigner(*key))?;
        if self.len() == 1 {
            return Err(SignerListError::Empty);
        }
        self.keys.remove(index);
        Ok(())
    }
}

impl Deref for SignerList {
    type Target = [Pubkey];

    fn deref(&self) -> &[Pubkey] {
        &self.keys
    }
}

pub fn has_quorum(signers: &[Pubkey], approvals: &[Pubkey], threshold: usize) -> bool {
    let valid: HashSet<&Pubkey> = approvals
        .iter()
        .filter(|approval| signers.contains(approval))
        .collect();
    valid.len() >= threshold
}
```

Full tested solution: [`src/solutions/p0230_deref_signer_list.rs`](../src/solutions/p0230_deref_signer_list.rs)

</details>
