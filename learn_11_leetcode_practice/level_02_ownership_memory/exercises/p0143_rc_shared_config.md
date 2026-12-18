# Problem 0143: Share One Config

- **Difficulty:** Easy
- **Topics:** `Rc`, shared ownership, `Rc::clone`, `Rc::strong_count`, `Rc::ptr_eq`
- **Source:** Original · [The Rust Book 15.4](https://doc.rust-lang.org/book/ch15-04-rc.html)

## Real-world context

**From interviews:** ownership rules, move vs `Copy` vs `Clone`, lifetime elision and smart
pointers ([techinterview.org: Rust interview questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).

Many components (indexer, API, cron) share one read-only RPC config through `Rc` (or `Arc`
across threads, in Level 5) instead of copying it.

## Problem

A service starts several clients that all talk to the same RPC endpoint. They must share one
`RpcConfig` instead of owning a copy each. The two structs are given:

```text
pub struct RpcConfig { pub url: String, pub commitment: String }
pub struct Client { pub name: String, pub config: Rc<RpcConfig> }
```

Implement:

```text
pub fn make_clients(config: RpcConfig, names: &[&str]) -> Vec<Client>
pub fn share_count(clients: &[Client]) -> usize
```

- `make_clients` consumes the config, moves it into **one** `Rc` and returns one `Client` per
  name, in the order of `names`. All clients point to that same allocation, so
  `Rc::ptr_eq(&a.config, &b.config)` is `true` for any two of them.
- `share_count` returns `Rc::strong_count` of the shared config, which is the number of
  `Rc` handles to it. For an empty slice it returns `0`.
- After `make_clients` returns, the count equals the number of clients: do not keep an extra
  `Rc` alive inside the function. Dropping a client lowers the count by one.

## Examples

```text
Input:  make_clients(config, &["indexer", "api", "cron"])
Output: 3 clients named "indexer", "api", "cron"; share_count(&clients) == 3

Input:  make_clients(config, &["a", "b"]), then clients.pop()
Output: share_count(&clients) == 1

Input:  make_clients(config, &[])
Output: an empty Vec; share_count(&[]) == 0
```

## Constraints

- `names` may be empty.
- The config is never mutated, so `Rc` is enough. No `RefCell`.

## Hints

1. `Rc::new(config)` moves the config to the heap and starts the count at 1.
2. `Rc::clone(&shared)` copies only the pointer and adds 1 to the count. The `shared` handle
   you created yourself is dropped when the function ends.
3. All `Client`s hold the same pointer, so one of them is enough to read the count.

## Starter code

Write your code in [`src/practice/p0143_rc_shared_config.rs`](../src/practice/p0143_rc_shared_config.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0143
```

```rust
use std::rc::Rc;

#[derive(Debug, PartialEq)]
pub struct RpcConfig {
    pub url: String,
    pub commitment: String,
}

pub struct Client {
    pub name: String,
    pub config: Rc<RpcConfig>,
}

pub fn make_clients(config: RpcConfig, names: &[&str]) -> Vec<Client> {
    todo!("Write your solution here")
}

pub fn share_count(clients: &[Client]) -> usize {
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

    fn cfg() -> RpcConfig {
        RpcConfig {
            url: "https://api.devnet.solana.com".into(),
            commitment: "confirmed".into(),
        }
    }

    #[test]
    fn clients_share_one_allocation() {
        let clients = make_clients(cfg(), &["indexer", "api", "cron"]);
        assert_eq!((clients.len(), clients[2].name.as_str()), (3, "cron"));
        assert!(Rc::ptr_eq(&clients[0].config, &clients[2].config));
    }

    #[test]
    fn clients_read_the_same_config() {
        let clients = make_clients(cfg(), &["indexer", "api"]);
        assert_eq!(*clients[0].config, cfg());
        assert_eq!(clients[1].config.commitment, "confirmed");
    }

    #[test]
    fn share_count_equals_the_number_of_clients() {
        let clients = make_clients(cfg(), &["indexer", "api", "cron"]);
        assert_eq!(share_count(&clients), 3);
    }

    #[test]
    fn dropping_a_client_lowers_the_count() {
        let mut clients = make_clients(cfg(), &["a", "b"]);
        clients.pop();
        assert_eq!(share_count(&clients), 1);
    }

    #[test]
    fn an_outside_handle_is_counted_too() {
        let clients = make_clients(cfg(), &["a", "b", "c"]);
        let extra = Rc::clone(&clients[0].config);
        assert_eq!(share_count(&clients), 4);
        drop(extra);
        assert_eq!(share_count(&clients), 3);
    }

    #[test]
    fn no_names_means_no_clients() {
        assert!(make_clients(cfg(), &[]).is_empty());
        assert_eq!(share_count(&[]), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** wrap the config in one `Rc` and give each client a clone of the pointer.

**Rust concepts:**
- `Rc<T>` is reference-counted shared ownership. `Rc::clone` is cheap: it increments a counter
  and copies a pointer, it does not clone the `RpcConfig`.
- The value is freed when the last `Rc` is dropped. The local `shared` is dropped at the end of
  `make_clients`, so the count equals the number of clients.
- `Rc::strong_count` and `Rc::ptr_eq` are associated functions, called as `Rc::strong_count(&rc)`
  so they never shadow methods of the inner value.

```rust
use std::rc::Rc;

#[derive(Debug, PartialEq)]
pub struct RpcConfig {
    pub url: String,
    pub commitment: String,
}

pub struct Client {
    pub name: String,
    pub config: Rc<RpcConfig>,
}

pub fn make_clients(config: RpcConfig, names: &[&str]) -> Vec<Client> {
    let shared = Rc::new(config);
    names
        .iter()
        .map(|&name| Client {
            name: name.to_owned(),
            config: Rc::clone(&shared),
        })
        .collect()
}

pub fn share_count(clients: &[Client]) -> usize {
    clients
        .first()
        .map_or(0, |client| Rc::strong_count(&client.config))
}
```

Full tested solution: [`src/solutions/p0143_rc_shared_config.rs`](../src/solutions/p0143_rc_shared_config.rs)

</details>
