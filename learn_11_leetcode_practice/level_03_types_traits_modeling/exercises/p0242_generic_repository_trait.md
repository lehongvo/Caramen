# Problem 0242: A Generic `Repository<T>` with an In-Memory Implementation

- **Difficulty:** Hard
- **Topics:** generic traits, associated types, default trait methods, `BTreeMap`, trait bounds in `where` clauses, static dispatch over fakes
- **Source:** Original · [The Rust Book 10.2: Traits](https://doc.rust-lang.org/book/ch10-02-traits.html), [The Rust Book 20.2: Advanced Traits](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html), [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html)

## Real-world context

**From job descriptions:** a small Rust microservice that looks a link up in Redis and falls back to PostgreSQL ([Upwork: Small Rust microservice, link redirect with Redis lookup](https://www.upwork.com/freelance-jobs/apply/Small-Rust-microservice-fast-link-redirect-with-Redis-lookup_~022112237188107761528/)).

Handlers talk to a `Repository` trait instead of a database client. Production plugs in a
Postgres or Redis implementation, tests plug in an in-memory one, and a cache-then-database
lookup is a generic function over two repositories.

## Problem

The persistence layer is a trait. The pieces below are given, except for the bodies you write.

```text
pub trait Entity: Clone {
    type Id: Ord + Clone + Debug;
    fn id(&self) -> Self::Id;
}

pub enum RepoError<Id> { Duplicate(Id), NotFound(Id) }

pub trait Repository<T: Entity> {
    fn insert(&mut self, item: T) -> Result<(), RepoError<T::Id>>;
    fn get(&self, id: &T::Id) -> Option<T>;
    fn update(&mut self, item: T) -> Result<(), RepoError<T::Id>>;
    fn delete(&mut self, id: &T::Id) -> Result<T, RepoError<T::Id>>;
    fn list(&self) -> Vec<T>;
    fn upsert(&mut self, item: T) -> Result<bool, RepoError<T::Id>>;   // default method
}
```

`get` and `list` return **owned clones**, like rows read from a database. `Account`
(`id: u64`) and `Link` (`slug: String`) are two entity types, already implementing `Entity`.
`InMemoryRepository<T>` keeps its items in a `BTreeMap` keyed by id.

**1. `impl<T: Entity> Repository<T> for InMemoryRepository<T>`**

- `insert`: `Err(Duplicate(id))` if the id exists (like a primary key violation), else store the
  item.
- `get`: a clone of the stored item, or `None`.
- `update`: replace the stored item with the same id, or `Err(NotFound(id))`.
- `delete`: remove and return the item, or `Err(NotFound(id))`.
- `list`: clones of all items **ordered by id** (the `Ord` of `T::Id`).

**2. The default method `upsert`** (written once in the trait, using only the other
methods): `Ok(true)` if the item was inserted, `Ok(false)` if it replaced an existing one.

**3. `read_through(cache, store, id) -> Option<T>`**, a generic function over two repositories:

```text
pub fn read_through<T, C, S>(cache: &mut C, store: &S, id: &T::Id) -> Option<T>
where T: Entity, C: Repository<T>, S: Repository<T>
```

- If `cache` has the id, return that item and **do not touch `store`**.
- Otherwise, if `store` has it, put a copy in the cache with `upsert` and return the item.
  A failure to write the cache must not fail the read.
- Otherwise return `None` and leave the cache unchanged.

## Examples

```text
repo.insert(Account { id: 7, owner: "alice", balance: 10 })   -> Ok(())
repo.insert(Account { id: 7, owner: "bob",   balance: 0 })    -> Err(Duplicate(7))
repo.update(Account { id: 9, .. })                            -> Err(NotFound(9))
repo.delete(&7)                                               -> Ok(Account { id: 7, owner: "alice", balance: 10 })
insert ids 3, 1, 2 then repo.list()                           -> ids [1, 2, 3]
repo.upsert(new item)  -> Ok(true)      repo.upsert(same id again) -> Ok(false)

read_through: cache empty, store has "go" -> Some(link); the cache now has "go" too
read_through: cache has "go" (old target), store has "go" (new target) -> the OLD one
```

## Constraints

- Standard library only. No `unwrap` or `expect` in your implementation.
- `update` on a missing id and `delete` on a missing id leave the repository unchanged.
- `list` on an empty repository is an empty `Vec`.

## Hints

1. `BTreeMap::entry` or `contains_key` handles the duplicate check; iterating a `BTreeMap`
   yields values in key order for free.
2. A default method can call the required methods of the same trait: `self.get(&item.id())`
   tells you whether to `insert` or `update`.
3. In `read_through`, `cache.get(id)` returns an `Option<T>`. Use `?` on `store.get(id)` to
   return `None` early.

## Starter code

Write your code in [`src/practice/p0242_generic_repository_trait.rs`](../src/practice/p0242_generic_repository_trait.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0242
```

```rust
use std::collections::BTreeMap;
use std::fmt::Debug;

pub trait Entity: Clone {
    type Id: Ord + Clone + Debug;
    fn id(&self) -> Self::Id;
}

#[derive(Debug, PartialEq, Eq)]
pub enum RepoError<Id> {
    Duplicate(Id),
    NotFound(Id),
}

pub trait Repository<T: Entity> {
    fn insert(&mut self, item: T) -> Result<(), RepoError<T::Id>>;
    fn get(&self, id: &T::Id) -> Option<T>;
    fn update(&mut self, item: T) -> Result<(), RepoError<T::Id>>;
    fn delete(&mut self, id: &T::Id) -> Result<T, RepoError<T::Id>>;
    fn list(&self) -> Vec<T>;

    /// Inserts the item, or replaces the stored item with the same id.
    /// Returns `true` if it was inserted and `false` if it replaced one.
    fn upsert(&mut self, item: T) -> Result<bool, RepoError<T::Id>> {
        todo!("Write your solution here")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: u64,
    pub owner: String,
    pub balance: u64,
}

impl Entity for Account {
    type Id = u64;

    fn id(&self) -> u64 {
        self.id
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub slug: String,
    pub target: String,
}

impl Entity for Link {
    type Id = String;

    fn id(&self) -> String {
        self.slug.clone()
    }
}

pub struct InMemoryRepository<T: Entity> {
    items: BTreeMap<T::Id, T>,
}

impl<T: Entity> InMemoryRepository<T> {
    pub fn new() -> Self {
        InMemoryRepository {
            items: BTreeMap::new(),
        }
    }
}

impl<T: Entity> Default for InMemoryRepository<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Entity> Repository<T> for InMemoryRepository<T> {
    fn insert(&mut self, item: T) -> Result<(), RepoError<T::Id>> {
        todo!("Write your solution here")
    }

    fn get(&self, id: &T::Id) -> Option<T> {
        todo!("Write your solution here")
    }

    fn update(&mut self, item: T) -> Result<(), RepoError<T::Id>> {
        todo!("Write your solution here")
    }

    fn delete(&mut self, id: &T::Id) -> Result<T, RepoError<T::Id>> {
        todo!("Write your solution here")
    }

    fn list(&self) -> Vec<T> {
        todo!("Write your solution here")
    }
}

pub fn read_through<T, C, S>(cache: &mut C, store: &S, id: &T::Id) -> Option<T>
where
    T: Entity,
    C: Repository<T>,
    S: Repository<T>,
{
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
    use std::cell::Cell;

    fn account(id: u64, owner: &str, balance: u64) -> Account {
        Account {
            id,
            owner: owner.into(),
            balance,
        }
    }

    fn link(slug: &str, target: &str) -> Link {
        Link {
            slug: slug.into(),
            target: target.into(),
        }
    }

    /// A repository that counts how often it is read, to show that a cache hit skips the store.
    struct CountingRepo<R> {
        inner: R,
        reads: Cell<usize>,
    }

    impl<R> CountingRepo<R> {
        fn new(inner: R) -> Self {
            CountingRepo {
                inner,
                reads: Cell::new(0),
            }
        }
    }

    impl<T: Entity, R: Repository<T>> Repository<T> for CountingRepo<R> {
        fn insert(&mut self, item: T) -> Result<(), RepoError<T::Id>> {
            self.inner.insert(item)
        }
        fn get(&self, id: &T::Id) -> Option<T> {
            self.reads.set(self.reads.get() + 1);
            self.inner.get(id)
        }
        fn update(&mut self, item: T) -> Result<(), RepoError<T::Id>> {
            self.inner.update(item)
        }
        fn delete(&mut self, id: &T::Id) -> Result<T, RepoError<T::Id>> {
            self.inner.delete(id)
        }
        fn list(&self) -> Vec<T> {
            self.inner.list()
        }
    }

    #[test]
    fn insert_then_get() {
        let mut repo = InMemoryRepository::new();
        assert_eq!(repo.insert(account(7, "alice", 10)), Ok(()));
        assert_eq!(repo.get(&7), Some(account(7, "alice", 10)));
        assert_eq!(repo.get(&8), None);
    }

    #[test]
    fn inserting_an_existing_id_is_a_duplicate_and_keeps_the_old_item() {
        let mut repo = InMemoryRepository::new();
        repo.insert(account(7, "alice", 10)).unwrap();
        assert_eq!(
            repo.insert(account(7, "bob", 0)),
            Err(RepoError::Duplicate(7))
        );
        assert_eq!(repo.get(&7), Some(account(7, "alice", 10)));
        assert_eq!(repo.list().len(), 1);
    }

    #[test]
    fn update_replaces_only_existing_items() {
        let mut repo = InMemoryRepository::new();
        repo.insert(account(7, "alice", 10)).unwrap();
        assert_eq!(repo.update(account(7, "alice", 99)), Ok(()));
        assert_eq!(repo.get(&7).map(|a| a.balance), Some(99));
        assert_eq!(
            repo.update(account(9, "carol", 1)),
            Err(RepoError::NotFound(9))
        );
        assert_eq!(repo.get(&9), None);
        assert_eq!(repo.list().len(), 1);
    }

    #[test]
    fn delete_returns_the_removed_item() {
        let mut repo = InMemoryRepository::new();
        repo.insert(account(7, "alice", 10)).unwrap();
        assert_eq!(repo.delete(&7), Ok(account(7, "alice", 10)));
        assert_eq!(repo.get(&7), None);
        assert_eq!(repo.delete(&7), Err(RepoError::NotFound(7)));
    }

    #[test]
    fn list_is_ordered_by_id() {
        let mut repo = InMemoryRepository::new();
        assert!(repo.list().is_empty());
        for id in [3, 1, 2] {
            repo.insert(account(id, "x", id * 10)).unwrap();
        }
        let ids: Vec<u64> = repo.list().iter().map(|a| a.id).collect();
        assert_eq!(ids, [1, 2, 3]);
    }

    #[test]
    fn string_ids_work_with_the_same_code() {
        let mut repo: InMemoryRepository<Link> = InMemoryRepository::default();
        repo.insert(link("go", "https://example.com/go")).unwrap();
        repo.insert(link("a", "https://example.com/a")).unwrap();
        assert_eq!(
            repo.get(&"go".to_string()).map(|l| l.target),
            Some("https://example.com/go".to_string())
        );
        let slugs: Vec<String> = repo.list().into_iter().map(|l| l.slug).collect();
        assert_eq!(slugs, ["a", "go"]);
        assert_eq!(
            repo.delete(&"zz".to_string()),
            Err(RepoError::NotFound("zz".to_string()))
        );
    }

    #[test]
    fn upsert_inserts_then_replaces() {
        let mut repo = InMemoryRepository::new();
        assert_eq!(repo.upsert(account(1, "alice", 5)), Ok(true));
        assert_eq!(repo.upsert(account(1, "alice", 6)), Ok(false));
        assert_eq!(repo.upsert(account(2, "bob", 1)), Ok(true));
        assert_eq!(repo.get(&1).map(|a| a.balance), Some(6));
        assert_eq!(repo.list().len(), 2);
    }

    #[test]
    fn read_through_fills_the_cache_on_a_miss() {
        let mut cache = InMemoryRepository::new();
        let mut store = InMemoryRepository::new();
        store.insert(link("go", "https://example.com/go")).unwrap();
        let slug = "go".to_string();
        assert_eq!(
            read_through(&mut cache, &store, &slug),
            Some(link("go", "https://example.com/go"))
        );
        assert_eq!(cache.get(&slug), Some(link("go", "https://example.com/go")));
        assert_eq!(store.list().len(), 1);
    }

    #[test]
    fn a_cache_hit_does_not_touch_the_store() {
        let mut cache = InMemoryRepository::new();
        cache.insert(link("go", "https://old.example.com")).unwrap();
        let mut inner = InMemoryRepository::new();
        inner.insert(link("go", "https://new.example.com")).unwrap();
        let store = CountingRepo::new(inner);
        let slug = "go".to_string();
        let hit = read_through(&mut cache, &store, &slug);
        assert_eq!(hit, Some(link("go", "https://old.example.com")));
        assert_eq!(store.reads.get(), 0);
    }

    #[test]
    fn a_miss_reads_the_store_once() {
        let mut cache = InMemoryRepository::new();
        let mut inner = InMemoryRepository::new();
        inner.insert(account(5, "alice", 50)).unwrap();
        let store = CountingRepo::new(inner);
        assert_eq!(
            read_through(&mut cache, &store, &5),
            Some(account(5, "alice", 50))
        );
        assert_eq!(store.reads.get(), 1);
        // The second read is served by the cache.
        assert_eq!(
            read_through(&mut cache, &store, &5),
            Some(account(5, "alice", 50))
        );
        assert_eq!(store.reads.get(), 1);
    }

    #[test]
    fn a_miss_everywhere_returns_none_and_leaves_the_cache_empty() {
        let mut cache: InMemoryRepository<Account> = InMemoryRepository::new();
        let store: InMemoryRepository<Account> = InMemoryRepository::new();
        assert_eq!(read_through(&mut cache, &store, &42), None);
        assert!(cache.list().is_empty());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the trait describes storage in terms of ids and owned items. The in-memory version is
a `BTreeMap`. Everything built on top (`upsert`, `read_through`) uses only the trait.

**Rust concepts:**
- `Repository<T>` is generic over the entity, and `T::Id` is an associated type of `Entity`:
  each entity picks its own id type (`u64`, `String`) and the trait signature follows.
- A default method (`upsert`) has a body inside the trait. Every implementor gets it for free,
  and it can only use the trait's own methods, so it works for a Postgres repository as well.
- `read_through<T, C, S>` takes the two repositories as separate type parameters, so the
  compiler generates code for the exact pair (static dispatch). A cache and a store can be
  different types, such as Redis and Postgres.
- Returning owned clones from `get` and `list` models a real database, where you never hold a
  reference into the table.
- `BTreeMap` keeps keys sorted, which makes `list` deterministic.

```rust
use std::collections::BTreeMap;
use std::fmt::Debug;

pub trait Entity: Clone {
    type Id: Ord + Clone + Debug;
    fn id(&self) -> Self::Id;
}

#[derive(Debug, PartialEq, Eq)]
pub enum RepoError<Id> {
    Duplicate(Id),
    NotFound(Id),
}

pub trait Repository<T: Entity> {
    fn insert(&mut self, item: T) -> Result<(), RepoError<T::Id>>;
    fn get(&self, id: &T::Id) -> Option<T>;
    fn update(&mut self, item: T) -> Result<(), RepoError<T::Id>>;
    fn delete(&mut self, id: &T::Id) -> Result<T, RepoError<T::Id>>;
    fn list(&self) -> Vec<T>;

    /// Inserts the item, or replaces the stored item with the same id.
    /// Returns `true` if it was inserted and `false` if it replaced one.
    fn upsert(&mut self, item: T) -> Result<bool, RepoError<T::Id>> {
        if self.get(&item.id()).is_some() {
            self.update(item).map(|()| false)
        } else {
            self.insert(item).map(|()| true)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: u64,
    pub owner: String,
    pub balance: u64,
}

impl Entity for Account {
    type Id = u64;

    fn id(&self) -> u64 {
        self.id
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub slug: String,
    pub target: String,
}

impl Entity for Link {
    type Id = String;

    fn id(&self) -> String {
        self.slug.clone()
    }
}

pub struct InMemoryRepository<T: Entity> {
    items: BTreeMap<T::Id, T>,
}

impl<T: Entity> InMemoryRepository<T> {
    pub fn new() -> Self {
        InMemoryRepository {
            items: BTreeMap::new(),
        }
    }
}

impl<T: Entity> Default for InMemoryRepository<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Entity> Repository<T> for InMemoryRepository<T> {
    fn insert(&mut self, item: T) -> Result<(), RepoError<T::Id>> {
        let id = item.id();
        if self.items.contains_key(&id) {
            return Err(RepoError::Duplicate(id));
        }
        self.items.insert(id, item);
        Ok(())
    }

    fn get(&self, id: &T::Id) -> Option<T> {
        self.items.get(id).cloned()
    }

    fn update(&mut self, item: T) -> Result<(), RepoError<T::Id>> {
        let id = item.id();
        match self.items.get_mut(&id) {
            Some(slot) => {
                *slot = item;
                Ok(())
            }
            None => Err(RepoError::NotFound(id)),
        }
    }

    fn delete(&mut self, id: &T::Id) -> Result<T, RepoError<T::Id>> {
        self.items
            .remove(id)
            .ok_or_else(|| RepoError::NotFound(id.clone()))
    }

    fn list(&self) -> Vec<T> {
        self.items.values().cloned().collect()
    }
}

pub fn read_through<T, C, S>(cache: &mut C, store: &S, id: &T::Id) -> Option<T>
where
    T: Entity,
    C: Repository<T>,
    S: Repository<T>,
{
    if let Some(hit) = cache.get(id) {
        return Some(hit);
    }
    let found = store.get(id)?;
    // A cache that cannot be written must not fail the read.
    let _ = cache.upsert(found.clone());
    Some(found)
}
```

Full tested solution: [`src/solutions/p0242_generic_repository_trait.rs`](../src/solutions/p0242_generic_repository_trait.rs)

</details>
