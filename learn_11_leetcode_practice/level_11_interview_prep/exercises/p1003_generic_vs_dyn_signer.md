# Problem 1003: Generic vs `dyn` Signer

- **Difficulty:** Medium
- **Topics:** traits, static vs dynamic dispatch, `impl Trait`, `&dyn Trait`, `Box<dyn Trait + Send>`, dyn compatibility (E0038), extension traits
- **Source:** Original · [The Rust Book 18.2](https://doc.rust-lang.org/book/ch18-02-trait-objects.html) · [Traits: dyn compatibility](https://doc.rust-lang.org/reference/items/traits.html)

## Real-world context

**From interviews:** a widely read Rust interview guide closes its traits section with the
question that contrasts `impl Trait` with `dyn Trait`, static with dynamic dispatch
([techinterview.org: Rust Interview Questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

A wallet or custody service signs with whatever backend its config selects: a local key, a
hardware module, a dry-run stub. The round asks which of `impl Trait`, `&dyn Trait` and
`Box<dyn Trait + Send>` fits each call site, and why.

## Problem

**Time box:** 40 minutes.

A `Signer` has a public key and signs a message. The two implementations in the starter are
toys so that the problem needs no crypto crate: `SeedSigner` signs with
`sha256(seed || message)` and has public key `sha256(seed)`; `DryRunSigner` always returns an
all-zero signature. Neither is a real signature scheme.

```text
pub trait Signer {
    fn pubkey(&self) -> Pubkey;
    fn sign(&self, message: &[u8]) -> Signature;
}
```

The first draft of this module met three compiler errors. Read them first:

```text
// (a) one function, two concrete types: `impl Trait` names ONE hidden type
fn make_signer(kind: &str, seed: [u8; 32]) -> impl Signer {
    if kind == "dry-run" { DryRunSigner::new(seed) } else { SeedSigner::new(seed) }
}
// error[E0308]: `if` and `else` have incompatible types

// (b) a trait object does not promise `Send` unless you write it
fn sign_on_worker(signer: Box<dyn Signer>, message: Vec<u8>) -> Signed {
    thread::spawn(move || sign_dyn(&*signer, &message)).join().unwrap()
}
// error[E0277]: `dyn Signer` cannot be sent between threads safely

// (c) a generic method cannot be called through a vtable
pub trait Signer {
    fn pubkey(&self) -> Pubkey;
    fn sign(&self, message: &[u8]) -> Signature;
    fn sign_all<I: IntoIterator<Item = Vec<u8>>>(&self, messages: I) -> Vec<Signature>;
}
fn sign_dyn(signer: &dyn Signer, message: &[u8]) -> Signed { /* ... */ }
// error[E0038]: the trait `Signer` is not dyn compatible
//               ...because method `sign_all` has generic type parameters
```

The starter contains the fixed versions of the signatures. Implement:

1. `sign_static(signer: &impl Signer, message: &[u8]) -> Signed`: static dispatch; the compiler
   generates one copy per concrete type.
2. `sign_dyn(signer: &dyn Signer, message: &[u8]) -> Signed`: dynamic dispatch through a vtable.
   Both return `Signed { signer: <pubkey>, signature: <signature of message> }`.
3. `make_signer(kind, seed) -> Option<Box<dyn Signer + Send>>`: `"seed"` gives
   `SeedSigner::new(seed)`, `"dry-run"` gives `DryRunSigner::new(seed)` (the seed bytes are its
   public key), anything else gives `None`. The type is chosen at run time, so the result must be
   a trait object ((a) above).
4. `SignerPool`: a list of boxed signers. `add` appends, `len` and `is_empty` report the count,
   `sign_all(message)` returns one `Signed` per signer **in insertion order**. The pool must be
   `Send` (a pool is moved into a worker thread).
5. `sign_on_worker(signer: Box<dyn Signer + Send>, message: Vec<u8>) -> Signed`: move the signer
   and the message to a new thread, sign there and join. If the worker panics, re-raise the
   panic in the caller with `std::panic::resume_unwind` instead of inventing an error value.
6. The fix for (c) is an extension trait. `SignerExt` is implemented for every `Signer`,
   including `dyn Signer` (that is what `?Sized` in the blanket impl allows). Implement its
   default method `sign_iter`: sign every message of any iterable whose items implement
   `AsRef<[u8]>` and return the signatures in order.

## Examples

```text
seed = [7; 32], message = "transfer 5 SOL to 9xQe"
  SeedSigner pubkey    = 4bb06f8e4e3a7715d201d573d0aa423762e55dabd61a2c02278fa56cc6d294e0   (sha256 of the seed)
  SeedSigner signature = b0eccf8b28010e262b13eaf30a9717705126ec8febea7921a95b1663f8336c0b   (sha256 of seed || message)
  sign_static(&SeedSigner::new(seed), message) == sign_dyn(&SeedSigner::new(seed), message)

make_signer("dry-run", seed) -> Some(signer with pubkey == seed, signature == [0; 32])
make_signer("hsm", seed)     -> None

signer.sign_iter(["a", "b"])                -> [sign(b"a"), sign(b"b")]
signer.sign_iter(Vec::<Vec<u8>>::new())     -> []
```

## Constraints

- `message` may be empty. A pool may be empty.
- `sign_iter` must work on a concrete signer, on `&dyn Signer` and on `Box<dyn Signer + Send>`.

## Follow-ups

1. A hot loop signs 100,000 transactions with one `SeedSigner`; a wallet holds a ledger signer
   and a file signer chosen from config. Which dispatch do you use for each, and what does each
   cost (code size, inlining, an indirect call per method)?
2. Name two other ways to repair the `sign_all` of error (c) and what each one costs the
   callers (hint: `where Self: Sized`, and a non-generic parameter such as `&[&[u8]]`).

## Hints

1. `&impl Signer` is sugar for a generic parameter; `&dyn Signer` is a fat pointer (data
   pointer plus vtable pointer).
2. A `Box<dyn Signer + Send>` coerces to `&dyn Signer` with `signer.as_ref()`.
3. In `SignerExt`, `self.sign(..)` is available because `Signer` is a supertrait.

## Starter code

Write your code in [`src/practice/p1003_generic_vs_dyn_signer.rs`](../src/practice/p1003_generic_vs_dyn_signer.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1003
```

```rust
use crate::hash::sha256;
use std::thread;

pub type Pubkey = [u8; 32];
pub type Signature = [u8; 32];

pub trait Signer {
    fn pubkey(&self) -> Pubkey;
    fn sign(&self, message: &[u8]) -> Signature;
}

/// A public key together with the signature it produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signed {
    pub signer: Pubkey,
    pub signature: Signature,
}

/// Toy signer: public key `sha256(seed)`, signature `sha256(seed || message)`.
pub struct SeedSigner {
    seed: [u8; 32],
}

impl SeedSigner {
    pub fn new(seed: [u8; 32]) -> Self {
        SeedSigner { seed }
    }
}

impl Signer for SeedSigner {
    fn pubkey(&self) -> Pubkey {
        sha256(&self.seed)
    }

    fn sign(&self, message: &[u8]) -> Signature {
        let mut data = self.seed.to_vec();
        data.extend_from_slice(message);
        sha256(&data)
    }
}

/// Signs everything with the all-zero signature. Used for dry runs.
pub struct DryRunSigner {
    pubkey: Pubkey,
}

impl DryRunSigner {
    pub fn new(pubkey: [u8; 32]) -> Self {
        DryRunSigner { pubkey }
    }
}

impl Signer for DryRunSigner {
    fn pubkey(&self) -> Pubkey {
        self.pubkey
    }

    fn sign(&self, _message: &[u8]) -> Signature {
        [0; 32]
    }
}

/// Generic conveniences that cannot live in `Signer` without breaking dyn compatibility.
pub trait SignerExt: Signer {
    fn sign_iter<I>(&self, messages: I) -> Vec<Signature>
    where
        I: IntoIterator,
        I::Item: AsRef<[u8]>,
    {
        todo!("Write your solution here")
    }
}

impl<T: Signer + ?Sized> SignerExt for T {}

pub fn sign_static(signer: &impl Signer, message: &[u8]) -> Signed {
    todo!("Write your solution here")
}

pub fn sign_dyn(signer: &dyn Signer, message: &[u8]) -> Signed {
    todo!("Write your solution here")
}

pub fn make_signer(kind: &str, seed: [u8; 32]) -> Option<Box<dyn Signer + Send>> {
    todo!("Write your solution here")
}

/// Boxed signers of mixed types. Must be `Send`.
#[derive(Default)]
pub struct SignerPool {}

impl SignerPool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, signer: Box<dyn Signer + Send>) {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        todo!("Write your solution here")
    }

    /// One `Signed` per signer, in insertion order.
    pub fn sign_all(&self, message: &[u8]) -> Vec<Signed> {
        todo!("Write your solution here")
    }
}

pub fn sign_on_worker(signer: Box<dyn Signer + Send>, message: Vec<u8>) -> Signed {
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

    const SEED: [u8; 32] = [7; 32];
    const MESSAGE: &[u8] = b"transfer 5 SOL to 9xQe";
    const SEED_PUBKEY: &str = "4bb06f8e4e3a7715d201d573d0aa423762e55dabd61a2c02278fa56cc6d294e0";
    const SEED_SIGNATURE: &str = "b0eccf8b28010e262b13eaf30a9717705126ec8febea7921a95b1663f8336c0b";

    fn hex32(s: &str) -> [u8; 32] {
        let mut out = [0u8; 32];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
        }
        out
    }

    fn assert_send<T: Send>() {}

    #[test]
    fn static_and_dynamic_dispatch_agree_with_the_known_vector() {
        let signer = SeedSigner::new(SEED);
        let expected = Signed {
            signer: hex32(SEED_PUBKEY),
            signature: hex32(SEED_SIGNATURE),
        };
        assert_eq!(sign_static(&signer, MESSAGE), expected);
        assert_eq!(sign_dyn(&signer, MESSAGE), expected);
    }

    #[test]
    fn dry_run_signer_returns_the_zero_signature() {
        let signer = DryRunSigner::new(SEED);
        let expected = Signed {
            signer: SEED,
            signature: [0; 32],
        };
        assert_eq!(sign_static(&signer, MESSAGE), expected);
        assert_eq!(sign_dyn(&signer, b""), expected);
    }

    #[test]
    fn make_signer_chooses_the_type_at_run_time() {
        let seed_signer = make_signer("seed", SEED).unwrap();
        assert_eq!(seed_signer.pubkey(), hex32(SEED_PUBKEY));
        assert_eq!(seed_signer.sign(MESSAGE), hex32(SEED_SIGNATURE));
        let dry = make_signer("dry-run", SEED).unwrap();
        assert_eq!(dry.pubkey(), SEED);
        assert_eq!(dry.sign(MESSAGE), [0; 32]);
        assert!(make_signer("hsm", SEED).is_none());
        assert!(make_signer("", SEED).is_none());
    }

    #[test]
    fn pool_signs_in_insertion_order() {
        let mut pool = SignerPool::new();
        assert!(pool.is_empty());
        assert!(pool.sign_all(MESSAGE).is_empty());
        pool.add(Box::new(DryRunSigner::new([1; 32])));
        pool.add(make_signer("seed", SEED).unwrap());
        pool.add(Box::new(DryRunSigner::new([2; 32])));
        assert_eq!(pool.len(), 3);
        let signed = pool.sign_all(MESSAGE);
        let keys: Vec<Pubkey> = signed.iter().map(|s| s.signer).collect();
        assert_eq!(keys, [[1; 32], hex32(SEED_PUBKEY), [2; 32]]);
        assert_eq!(signed[1].signature, hex32(SEED_SIGNATURE));
        assert_eq!(signed[0].signature, [0; 32]);
    }

    #[test]
    fn pool_can_move_to_another_thread() {
        assert_send::<SignerPool>();
        let mut pool = SignerPool::new();
        pool.add(Box::new(SeedSigner::new(SEED)));
        let signed = thread::spawn(move || pool.sign_all(MESSAGE))
            .join()
            .unwrap();
        assert_eq!(signed.len(), 1);
        assert_eq!(signed[0].signature, hex32(SEED_SIGNATURE));
    }

    #[test]
    fn worker_thread_signs_the_message() {
        let signer = make_signer("seed", SEED).unwrap();
        let signed = sign_on_worker(signer, MESSAGE.to_vec());
        assert_eq!(signed.signer, hex32(SEED_PUBKEY));
        assert_eq!(signed.signature, hex32(SEED_SIGNATURE));
    }

    #[test]
    fn sign_iter_works_for_concrete_dyn_and_boxed_signers() {
        let concrete = SeedSigner::new(SEED);
        let expected = vec![concrete.sign(b"a"), concrete.sign(b"b")];
        assert_eq!(concrete.sign_iter(["a", "b"]), expected);

        let as_dyn: &dyn Signer = &concrete;
        assert_eq!(
            as_dyn.sign_iter(vec![b"a".to_vec(), b"b".to_vec()]),
            expected
        );

        let boxed = make_signer("seed", SEED).unwrap();
        let slices: [&[u8]; 2] = [b"a", b"b"];
        assert_eq!(boxed.sign_iter(slices), expected);
    }

    #[test]
    fn sign_iter_of_nothing_is_empty() {
        let signer = DryRunSigner::new(SEED);
        assert!(signer.sign_iter(Vec::<Vec<u8>>::new()).is_empty());
        assert_eq!(signer.sign_iter(["", ""]), vec![[0; 32]; 2]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one trait, three ways to hold it. The generic function is monomorphised per type and
can be inlined; the `&dyn` function is compiled once and calls through a vtable; the boxed
trait object lets the concrete type be chosen at run time and stored in one `Vec`. The
generic convenience method moves out of the trait into an extension trait so that `Signer`
stays dyn compatible.

**Rust concepts:**
- `impl Trait` in argument position is a generic parameter; in return position it names one
  hidden type ([E0308](https://doc.rust-lang.org/error_codes/E0308.html) when two types are
  returned).
- A trait is dyn compatible when every method can go into a vtable: a method with generic type
  parameters, or with `Self` in its arguments or return type, breaks dyn compatibility unless
  it opts out with `where Self: Sized`; `Sized` as a supertrait also breaks it
  ([E0038](https://doc.rust-lang.org/error_codes/E0038.html);
  [reference](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)).
- Trait objects carry only the traits you list: `dyn Signer` is not `Send`,
  `dyn Signer + Send` is ([E0277](https://doc.rust-lang.org/error_codes/E0277.html)).
- `impl<T: Signer + ?Sized> SignerExt for T {}` gives the generic method to unsized types too, so
  `dyn Signer` gets `sign_iter`. The generic method is monomorphised per iterator type at the
  call site, while the signer behind it stays dynamic.
- `std::panic::resume_unwind(payload)` rethrows a worker's panic payload without printing a
  second panic message.

**What to say in the interview:** "Static dispatch with `impl Signer` when the type is known at
compile time and the call is hot: the compiler generates a copy per type, inlines, and there is
no indirection, at the price of code size and of one concrete type per call site. `&dyn Signer`
when I only need to call it, compiled once, one pointer indirection per method call.
`Box<dyn Signer + Send>` when the concrete type is picked at run time from config or the
values live in one collection, and `+ Send` because the box crosses a thread boundary; a trait
object has no auto traits unless I list them. The first draft of the trait was not dyn
compatible because of a generic method. I could add `where Self: Sized` to that method, which
hides it from trait objects, or move it to an extension trait with a `?Sized` blanket impl so
that concrete types and `dyn Signer` both get it. I chose the extension trait."

```rust
use crate::hash::sha256;
use std::thread;

pub type Pubkey = [u8; 32];
pub type Signature = [u8; 32];

pub trait Signer {
    fn pubkey(&self) -> Pubkey;
    fn sign(&self, message: &[u8]) -> Signature;
}

/// A public key together with the signature it produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signed {
    pub signer: Pubkey,
    pub signature: Signature,
}

/// Toy signer: public key `sha256(seed)`, signature `sha256(seed || message)`.
pub struct SeedSigner {
    seed: [u8; 32],
}

impl SeedSigner {
    pub fn new(seed: [u8; 32]) -> Self {
        SeedSigner { seed }
    }
}

impl Signer for SeedSigner {
    fn pubkey(&self) -> Pubkey {
        sha256(&self.seed)
    }

    fn sign(&self, message: &[u8]) -> Signature {
        let mut data = self.seed.to_vec();
        data.extend_from_slice(message);
        sha256(&data)
    }
}

/// Signs everything with the all-zero signature. Used for dry runs.
pub struct DryRunSigner {
    pubkey: Pubkey,
}

impl DryRunSigner {
    pub fn new(pubkey: [u8; 32]) -> Self {
        DryRunSigner { pubkey }
    }
}

impl Signer for DryRunSigner {
    fn pubkey(&self) -> Pubkey {
        self.pubkey
    }

    fn sign(&self, _message: &[u8]) -> Signature {
        [0; 32]
    }
}

/// Generic conveniences that cannot live in `Signer` without breaking dyn compatibility.
pub trait SignerExt: Signer {
    fn sign_iter<I>(&self, messages: I) -> Vec<Signature>
    where
        I: IntoIterator,
        I::Item: AsRef<[u8]>,
    {
        messages
            .into_iter()
            .map(|message| self.sign(message.as_ref()))
            .collect()
    }
}

impl<T: Signer + ?Sized> SignerExt for T {}

pub fn sign_static(signer: &impl Signer, message: &[u8]) -> Signed {
    Signed {
        signer: signer.pubkey(),
        signature: signer.sign(message),
    }
}

pub fn sign_dyn(signer: &dyn Signer, message: &[u8]) -> Signed {
    Signed {
        signer: signer.pubkey(),
        signature: signer.sign(message),
    }
}

pub fn make_signer(kind: &str, seed: [u8; 32]) -> Option<Box<dyn Signer + Send>> {
    match kind {
        "seed" => Some(Box::new(SeedSigner::new(seed))),
        "dry-run" => Some(Box::new(DryRunSigner::new(seed))),
        _ => None,
    }
}

/// Boxed signers of mixed types. Must be `Send`.
#[derive(Default)]
pub struct SignerPool {
    signers: Vec<Box<dyn Signer + Send>>,
}

impl SignerPool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, signer: Box<dyn Signer + Send>) {
        self.signers.push(signer);
    }

    pub fn len(&self) -> usize {
        self.signers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.signers.is_empty()
    }

    /// One `Signed` per signer, in insertion order.
    pub fn sign_all(&self, message: &[u8]) -> Vec<Signed> {
        self.signers
            .iter()
            .map(|signer| sign_dyn(signer.as_ref(), message))
            .collect()
    }
}

pub fn sign_on_worker(signer: Box<dyn Signer + Send>, message: Vec<u8>) -> Signed {
    thread::spawn(move || sign_dyn(signer.as_ref(), &message))
        .join()
        .unwrap_or_else(|payload| std::panic::resume_unwind(payload))
}
```

Full tested solution: [`src/solutions/p1003_generic_vs_dyn_signer.rs`](../src/solutions/p1003_generic_vs_dyn_signer.rs)

</details>
