# Problem 0404: Send and Sync Assertions

- **Difficulty:** Medium
- **Topics:** auto traits `Send` and `Sync`, `Rc` vs `Arc`, `Cell`/`RefCell` vs `Mutex`, recursion over a type model
- **Source:** Original · [The Rust Book 16.4](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html), [Nomicon: Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html), [`std::marker::Send`](https://doc.rust-lang.org/std/marker/trait.Send.html)

## Real-world context

**From interviews:** Rust interviews that ask which types are `Send` or `Sync` and why ([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

The classic review comment on a multi-threaded service is `Rc<RefCell<_>>` cannot be sent between
threads safely (E0277). Knowing the rules for `Rc`, `Arc`, `Cell`, `Mutex`, `RwLock` and channels
lets you pick the right wrapper the first time instead of fighting the compiler.

## Problem

`Send` means a value may be **moved** to another thread. `Sync` means a shared reference `&T` may
be used from several threads (`T: Sync` exactly when `&T: Send`). Both are *auto traits*: the
compiler derives them from the parts of a type, unless a type opts out or restricts them.

This exercise models types as a tree and asks you to apply the standard-library rules. The type
model and the result struct are given:

```text
pub enum Ty { Plain, Owns(Vec<Ty>), Rc(Box<Ty>), Arc(Box<Ty>), Cell(Box<Ty>), RefCell(Box<Ty>),
              Mutex(Box<Ty>), RwLock(Box<Ty>), MutexGuard(Box<Ty>), RawPtr,
              Sender(Box<Ty>), Receiver(Box<Ty>) }
pub struct AutoTraits { pub send: bool, pub sync: bool }
```

Implement:

```text
pub fn auto_traits(ty: &Ty) -> AutoTraits
pub fn can_move_into_spawn(ty: &Ty) -> bool     // `thread::spawn(move || use(value))`
pub fn can_borrow_in_scope(ty: &Ty) -> bool     // `thread::scope(|s| s.spawn(|| use(&value)))`
```

The rules (`T` is the inner type, and "T Send" means `auto_traits(T).send`):

```text
type                   Send                  Sync
Plain                  yes                   yes      (u64, String, Vec<u64>, [u8; 32], ...)
Owns(parts)            all parts Send        all parts Sync   (tuple, struct, Vec<T>, Option<T>)
Rc<T>                  no                    no
Arc<T>                 T Send and T Sync     T Send and T Sync
Cell<T>, RefCell<T>    T Send                no
Mutex<T>               T Send                T Send
RwLock<T>              T Send                T Send and T Sync
MutexGuard<T>          no                    T Sync
RawPtr (*const/*mut)   no                    no
Sender<T>              T Send                T Send
Receiver<T>            T Send                no
```

`Owns(vec![])` (the unit type) is both `Send` and `Sync`. `can_move_into_spawn` is the `Send`
answer and `can_borrow_in_scope` is the `Sync` answer: a scoped thread that borrows a value uses
it through `&T`.

The tests check your model against the real compiler: a small macro asks `rustc` whether a real
type such as `Arc<Mutex<Vec<u64>>>` is `Send`/`Sync` and compares the answer with yours.

## Examples

```text
Rc(Plain)                  -> send: false, sync: false     Rc<u64>
Arc(Plain)                 -> send: true,  sync: true      Arc<u64>
Arc(Cell(Plain))           -> send: false, sync: false     Arc<Cell<u64>>: Arc cannot fix a !Sync payload
Arc(Mutex(Cell(Plain)))    -> send: true,  sync: true      Arc<Mutex<Cell<u64>>>: Mutex makes it Sync
Cell(Plain)                -> send: true,  sync: false     can move to a thread, cannot be shared
MutexGuard(Plain)          -> send: false, sync: true      a guard must be dropped on its own thread
```

## Constraints

- Types are finite trees; the depth is at most 20.
- Only the variants of `Ty` exist; every variant must be handled.

## Hints

1. Recurse first: for the variants with an inner type, call `auto_traits(inner)` and combine the
   two booleans.
2. Several variants share a rule: `Cell` and `RefCell`, `Mutex` and `Sender`, `Rc` and `RawPtr`.
   A `match` with `|` patterns keeps the function short.
3. `Arc<T>` can drop `T` on any thread (needs `T: Send`) and hands `&T` to every holder (needs
   `T: Sync`), so it needs both. `Mutex<T>` only ever lets one thread touch `T` at a time, so
   `T: Send` is enough to share it.

## Starter code

Write your code in [`src/practice/p0404_send_sync_assertions.rs`](../src/practice/p0404_send_sync_assertions.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0404
```

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Ty {
    /// Plain owned data such as `u64`, `String` or `[u8; 32]`.
    Plain,
    /// A tuple, a struct or a container owning these parts.
    Owns(Vec<Ty>),
    Rc(Box<Ty>),
    Arc(Box<Ty>),
    Cell(Box<Ty>),
    RefCell(Box<Ty>),
    Mutex(Box<Ty>),
    RwLock(Box<Ty>),
    MutexGuard(Box<Ty>),
    /// `*const T` or `*mut T`.
    RawPtr,
    Sender(Box<Ty>),
    Receiver(Box<Ty>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutoTraits {
    pub send: bool,
    pub sync: bool,
}

pub fn auto_traits(ty: &Ty) -> AutoTraits {
    todo!("Write your solution here")
}

pub fn can_move_into_spawn(ty: &Ty) -> bool {
    todo!("Write your solution here")
}

pub fn can_borrow_in_scope(ty: &Ty) -> bool {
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
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use std::sync::{Arc, Mutex, MutexGuard, RwLock, mpsc};
    use std::thread;

    /// Asks the compiler whether a real type is `Send` and `Sync`.
    ///
    /// The inherent methods exist only when the bound holds, and inherent methods win over the
    /// trait methods that answer `false`.
    macro_rules! real {
        ($t:ty) => {{
            struct Probe<T>(std::marker::PhantomData<T>);
            #[allow(dead_code)]
            trait Fallback {
                fn send(&self) -> bool {
                    false
                }
                fn sync(&self) -> bool {
                    false
                }
            }
            impl<T> Fallback for Probe<T> {}
            #[allow(dead_code)]
            impl<T: Send> Probe<T> {
                fn send(&self) -> bool {
                    true
                }
            }
            #[allow(dead_code)]
            impl<T: Sync> Probe<T> {
                fn sync(&self) -> bool {
                    true
                }
            }
            let probe = Probe::<$t>(std::marker::PhantomData);
            AutoTraits {
                send: probe.send(),
                sync: probe.sync(),
            }
        }};
    }

    fn rc(t: Ty) -> Ty {
        Ty::Rc(Box::new(t))
    }
    fn arc(t: Ty) -> Ty {
        Ty::Arc(Box::new(t))
    }
    fn cell(t: Ty) -> Ty {
        Ty::Cell(Box::new(t))
    }
    fn refcell(t: Ty) -> Ty {
        Ty::RefCell(Box::new(t))
    }
    fn mutex(t: Ty) -> Ty {
        Ty::Mutex(Box::new(t))
    }
    fn rwlock(t: Ty) -> Ty {
        Ty::RwLock(Box::new(t))
    }
    fn guard(t: Ty) -> Ty {
        Ty::MutexGuard(Box::new(t))
    }
    fn sender(t: Ty) -> Ty {
        Ty::Sender(Box::new(t))
    }
    fn receiver(t: Ty) -> Ty {
        Ty::Receiver(Box::new(t))
    }

    fn agrees(model: Ty, real: AutoTraits) {
        assert_eq!(
            auto_traits(&model),
            real,
            "the model disagrees with the compiler for {model:?}"
        );
    }

    #[test]
    fn plain_data_is_send_and_sync() {
        agrees(Ty::Plain, real!(u64));
        agrees(Ty::Plain, real!(String));
        agrees(Ty::Plain, real!([u8; 32]));
        assert_eq!(
            auto_traits(&Ty::Plain),
            AutoTraits {
                send: true,
                sync: true
            }
        );
    }

    #[test]
    fn rc_is_neither_send_nor_sync() {
        agrees(rc(Ty::Plain), real!(Rc<u64>));
        agrees(rc(mutex(Ty::Plain)), real!(Rc<Mutex<u64>>));
    }

    #[test]
    fn arc_needs_a_send_and_sync_payload() {
        agrees(arc(Ty::Plain), real!(Arc<u64>));
        agrees(arc(cell(Ty::Plain)), real!(Arc<Cell<u64>>));
        agrees(arc(refcell(Ty::Plain)), real!(Arc<RefCell<u64>>));
        agrees(arc(rc(Ty::Plain)), real!(Arc<Rc<u64>>));
        agrees(arc(mutex(cell(Ty::Plain))), real!(Arc<Mutex<Cell<u64>>>));
    }

    #[test]
    fn mutex_adds_sync_but_rwlock_needs_sync_inside() {
        agrees(mutex(cell(Ty::Plain)), real!(Mutex<Cell<u64>>));
        agrees(mutex(rc(Ty::Plain)), real!(Mutex<Rc<u64>>));
        agrees(rwlock(cell(Ty::Plain)), real!(RwLock<Cell<u64>>));
        agrees(rwlock(Ty::Plain), real!(RwLock<u64>));
        agrees(arc(rwlock(cell(Ty::Plain))), real!(Arc<RwLock<Cell<u64>>>));
    }

    #[test]
    fn cell_and_refcell_can_move_but_not_be_shared() {
        agrees(cell(Ty::Plain), real!(Cell<u64>));
        agrees(refcell(Ty::Owns(vec![Ty::Plain])), real!(RefCell<Vec<u64>>));
        agrees(cell(rc(Ty::Plain)), real!(Cell<Rc<u64>>));
    }

    #[test]
    fn guards_and_raw_pointers() {
        agrees(guard(Ty::Plain), real!(MutexGuard<'static, u64>));
        agrees(
            guard(cell(Ty::Plain)),
            real!(MutexGuard<'static, Cell<u64>>),
        );
        agrees(Ty::RawPtr, real!(*const u64));
        agrees(Ty::RawPtr, real!(*mut u64));
    }

    #[test]
    fn channel_ends() {
        agrees(sender(Ty::Plain), real!(mpsc::Sender<u64>));
        agrees(sender(cell(Ty::Plain)), real!(mpsc::Sender<Cell<u64>>));
        agrees(sender(rc(Ty::Plain)), real!(mpsc::Sender<Rc<u64>>));
        agrees(receiver(Ty::Plain), real!(mpsc::Receiver<u64>));
        agrees(receiver(rc(Ty::Plain)), real!(mpsc::Receiver<Rc<u64>>));
    }

    #[test]
    fn owned_containers_follow_their_parts() {
        agrees(Ty::Owns(vec![]), real!(()));
        agrees(Ty::Owns(vec![Ty::Plain, Ty::Plain]), real!((u64, String)));
        agrees(
            Ty::Owns(vec![Ty::Plain, cell(Ty::Plain)]),
            real!((u64, Cell<u64>)),
        );
        agrees(
            Ty::Owns(vec![Ty::Plain, rc(Ty::Plain)]),
            real!((u64, Rc<u64>)),
        );
        agrees(
            Ty::Owns(vec![arc(mutex(Ty::Plain))]),
            real!(Vec<Arc<Mutex<u64>>>),
        );
    }

    #[test]
    fn nested_shared_state_of_a_service() {
        let pending = Ty::Owns(vec![Ty::Owns(vec![Ty::Plain, cell(Ty::Plain)])]);
        agrees(
            arc(mutex(pending)),
            real!(Arc<Mutex<Vec<(u64, Cell<u64>)>>>),
        );
        let broken = arc(refcell(Ty::Owns(vec![Ty::Plain])));
        agrees(broken, real!(Arc<RefCell<Vec<u64>>>));
    }

    #[test]
    fn spawn_and_scope_answers_match_what_really_compiles() {
        // Arc<Mutex<Vec<u64>>> moves into a thread.
        let model = arc(mutex(Ty::Owns(vec![Ty::Plain])));
        assert!(can_move_into_spawn(&model));
        let shared = Arc::new(Mutex::new(Vec::<u64>::new()));
        let worker = Arc::clone(&shared);
        thread::spawn(move || worker.lock().unwrap().push(7))
            .join()
            .unwrap();
        assert_eq!(*shared.lock().unwrap(), vec![7]);

        // A Cell moves into a thread, but two threads cannot borrow it.
        assert!(can_move_into_spawn(&cell(Ty::Plain)));
        assert!(!can_borrow_in_scope(&cell(Ty::Plain)));
        let flag = Cell::new(5u64);
        assert_eq!(thread::spawn(move || flag.get()).join().unwrap(), 5);

        // A Mutex<Cell<u64>> can be borrowed by scoped threads.
        assert!(can_borrow_in_scope(&mutex(cell(Ty::Plain))));
        let guarded = Mutex::new(Cell::new(0u64));
        thread::scope(|scope| {
            scope.spawn(|| guarded.lock().unwrap().set(1));
        });
        assert_eq!(guarded.lock().unwrap().get(), 1);

        // Rc and guards cannot be moved into a thread.
        assert!(!can_move_into_spawn(&rc(Ty::Plain)));
        assert!(!can_move_into_spawn(&guard(Ty::Plain)));
        assert!(!can_borrow_in_scope(&rc(Ty::Plain)));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a recursive `match` over the type tree that applies the table above.

**Rust concepts:**
- [`Send` and `Sync`](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html)
  are marker auto traits: no methods, derived from a type's fields. `Rc` and raw pointers opt out
  explicitly, which is why one `Rc` field makes a whole struct `!Send`.
- `Arc<RefCell<T>>` is the wrong tool across threads: `Arc` demands `RefCell<T>: Sync`, which
  never holds. `Arc<Mutex<T>>` works because `Mutex` adds the synchronisation that `Cell` and
  `RefCell` lack.
- `Mutex<T>: Sync` needs only `T: Send`, while `RwLock<T>: Sync` needs `T: Send + Sync` because
  several readers see `&T` at once.
- `MutexGuard` is `!Send` (some OS locks must be released by the locking thread) but `Sync`
  when `T: Sync`.
- The compiler is the oracle: the tests use an inherent-method-vs-trait-method trick that only
  picks the "yes" answer when `T: Send` (or `T: Sync`) holds.

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Ty {
    /// Plain owned data such as `u64`, `String` or `[u8; 32]`.
    Plain,
    /// A tuple, a struct or a container owning these parts.
    Owns(Vec<Ty>),
    Rc(Box<Ty>),
    Arc(Box<Ty>),
    Cell(Box<Ty>),
    RefCell(Box<Ty>),
    Mutex(Box<Ty>),
    RwLock(Box<Ty>),
    MutexGuard(Box<Ty>),
    /// `*const T` or `*mut T`.
    RawPtr,
    Sender(Box<Ty>),
    Receiver(Box<Ty>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutoTraits {
    pub send: bool,
    pub sync: bool,
}

pub fn auto_traits(ty: &Ty) -> AutoTraits {
    let both = |ok: bool| AutoTraits { send: ok, sync: ok };
    match ty {
        Ty::Plain => both(true),
        Ty::Owns(parts) => {
            let parts: Vec<AutoTraits> = parts.iter().map(auto_traits).collect();
            AutoTraits {
                send: parts.iter().all(|part| part.send),
                sync: parts.iter().all(|part| part.sync),
            }
        }
        Ty::Rc(_) | Ty::RawPtr => both(false),
        Ty::Arc(inner) => {
            let inner = auto_traits(inner);
            both(inner.send && inner.sync)
        }
        Ty::Cell(inner) | Ty::RefCell(inner) => AutoTraits {
            send: auto_traits(inner).send,
            sync: false,
        },
        Ty::Mutex(inner) | Ty::Sender(inner) => both(auto_traits(inner).send),
        Ty::RwLock(inner) => {
            let inner = auto_traits(inner);
            AutoTraits {
                send: inner.send,
                sync: inner.send && inner.sync,
            }
        }
        Ty::MutexGuard(inner) => AutoTraits {
            send: false,
            sync: auto_traits(inner).sync,
        },
        Ty::Receiver(inner) => AutoTraits {
            send: auto_traits(inner).send,
            sync: false,
        },
    }
}

pub fn can_move_into_spawn(ty: &Ty) -> bool {
    auto_traits(ty).send
}

pub fn can_borrow_in_scope(ty: &Ty) -> bool {
    auto_traits(ty).sync
}
```

Full tested solution: [`src/solutions/p0404_send_sync_assertions.rs`](../src/solutions/p0404_send_sync_assertions.rs)

</details>
