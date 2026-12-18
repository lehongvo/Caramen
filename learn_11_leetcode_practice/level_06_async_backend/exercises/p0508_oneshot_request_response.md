# Problem 0508: Request and Reply over `oneshot`

- **Difficulty:** Medium
- **Topics:** `tokio::sync::oneshot`, request/response over `mpsc`, actor client, dropped replies, `tokio::join!`
- **Source:** Original · [`tokio::sync::oneshot`](https://docs.rs/tokio/latest/tokio/sync/oneshot/index.html), [`tokio::sync::mpsc`](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html)

## Real-world context

**From job descriptions:** a small Rust microservice built on Tokio and Axum that looks keys up
in Redis, falls back to PostgreSQL and exposes a health check
([Upwork: Small Rust microservice, link redirect with Redis lookup](https://www.upwork.com/freelance-jobs/apply/Small-Rust-microservice-fast-link-redirect-with-Redis-lookup_~022112237188107761528/)).

Whenever a handler asks a background task for an answer, such as a cache lookup or a health
probe, the request carries a `oneshot::Sender` and the handler awaits the matching receiver.
Getting the corner cases right (the worker is gone, the caller gave up) is what separates a
service that degrades from one that panics.

## Problem

Build a key-value store that lives in one worker task. Clients talk to it with
request/response: every request carries its own `oneshot::Sender` for the answer. Implement:

```text
pub fn spawn_store(initial: Vec<(String, u64)>) -> (StoreClient, JoinHandle<()>)
impl StoreClient {
    pub async fn get(&self, key: &str) -> Result<Option<u64>, StoreError>
    pub async fn put(&self, key: &str, value: u64) -> Result<Option<u64>, StoreError>
    pub async fn shutdown(&self) -> Result<usize, StoreError>
}
```

`StoreClient` is `Clone` (derived). `StoreError` has the single variant `Closed`.

- `spawn_store` starts the worker with the `initial` entries (a later duplicate key wins) behind
  a bounded `mpsc` channel of capacity 16. It returns the client and the worker's `JoinHandle`.
- `get` returns the value of `key`, or `None` if it is absent. `put` stores `value` and returns
  the **previous** value, if any. `shutdown` returns the number of keys, then stops the worker.
- The worker handles requests one at a time, in order, and answers each over its own
  `oneshot` channel.
- If the worker is gone, a call returns `Err(StoreError::Closed)`. That includes a request that
  was queued behind `shutdown`: the worker drops it without an answer, and the caller must get
  `Closed`, not hang and not panic.
- If a caller gives up while its request is queued (its future is dropped), the worker must not
  fail when it later tries to answer. It just carries on with the next request.
- When every client is dropped, the worker stops and its `JoinHandle` completes.

## Examples

```text
spawn_store([("a", 1)])
put("a", 5)  -> Ok(Some(1))      get("a") -> Ok(Some(5))
put("b", 7)  -> Ok(None)         get("zzz") -> Ok(None)

shutdown()   -> Ok(2)            (keys "a" and "b")
get("a")     -> Err(Closed)      (the worker is gone)

tokio::join!(client.shutdown(), client.get("a"))
  -> (Ok(1), Err(Closed))        the get was queued behind the shutdown
```

## Constraints

- No `Mutex`, `RwLock` or atomics: the worker task owns the map.
- Up to 100,000 requests per test.

## Hints

1. Put the `oneshot::Sender` inside each request variant, for example
   `Get { key: String, reply: oneshot::Sender<Option<u64>> }`.
2. All three client methods share the same steps (create the oneshot pair, send the request,
   await the reply). Write one private generic helper and call it three times.
3. `oneshot::Sender::send` returns `Err(value)` when the receiver was dropped. That is not a
   bug in the worker, so ignore it (`let _ = reply.send(...)`).

## Starter code

Write your code in [`src/practice/p0508_oneshot_request_response.rs`](../src/practice/p0508_oneshot_request_response.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0508
```

```rust
use std::collections::HashMap;
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

#[derive(Debug, PartialEq, Eq)]
pub enum StoreError {
    Closed,
}

#[derive(Clone)]
pub struct StoreClient {}

impl StoreClient {
    pub async fn get(&self, key: &str) -> Result<Option<u64>, StoreError> {
        todo!("Write your solution here")
    }

    pub async fn put(&self, key: &str, value: u64) -> Result<Option<u64>, StoreError> {
        todo!("Write your solution here")
    }

    pub async fn shutdown(&self) -> Result<usize, StoreError> {
        todo!("Write your solution here")
    }
}

pub fn spawn_store(initial: Vec<(String, u64)>) -> (StoreClient, JoinHandle<()>) {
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
    use std::task::{Context, Waker};

    fn store(pairs: &[(&str, u64)]) -> (StoreClient, JoinHandle<()>) {
        spawn_store(pairs.iter().map(|&(k, v)| (k.to_string(), v)).collect())
    }

    #[tokio::test]
    async fn example_put_returns_the_previous_value() {
        let (client, _worker) = store(&[("a", 1)]);
        assert_eq!(client.put("a", 5).await, Ok(Some(1)));
        assert_eq!(client.get("a").await, Ok(Some(5)));
        assert_eq!(client.put("b", 7).await, Ok(None));
        assert_eq!(client.get("zzz").await, Ok(None));
    }

    #[tokio::test]
    async fn a_later_duplicate_in_the_initial_data_wins() {
        let (client, _worker) = store(&[("a", 1), ("a", 2)]);
        assert_eq!(client.get("a").await, Ok(Some(2)));
        assert_eq!(client.shutdown().await, Ok(1));
    }

    #[tokio::test]
    async fn shutdown_reports_the_key_count_then_everything_is_closed() {
        let (client, worker) = store(&[("a", 1)]);
        client.put("b", 7).await.unwrap();
        assert_eq!(client.shutdown().await, Ok(2));
        worker.await.unwrap();
        assert_eq!(client.get("a").await, Err(StoreError::Closed));
        assert_eq!(client.put("a", 1).await, Err(StoreError::Closed));
        assert_eq!(client.shutdown().await, Err(StoreError::Closed));
    }

    #[tokio::test]
    async fn a_request_queued_behind_shutdown_gets_closed() {
        let (client, _worker) = store(&[("a", 1)]);
        let (stopped, late) = tokio::join!(client.shutdown(), client.get("a"));
        assert_eq!(stopped, Ok(1));
        assert_eq!(late, Err(StoreError::Closed));
    }

    #[tokio::test]
    async fn a_caller_that_gives_up_does_not_break_the_worker() {
        let (client, worker) = store(&[("a", 1)]);
        // Poll the call once: the request is sent and the reply is not there yet. Then drop the
        // future, and its oneshot receiver goes with it, before the worker ever runs.
        let mut call = Box::pin(client.get("a"));
        let mut cx = Context::from_waker(Waker::noop());
        assert!(call.as_mut().poll(&mut cx).is_pending());
        drop(call);

        assert_eq!(client.get("a").await, Ok(Some(1)));
        assert!(!worker.is_finished());
    }

    #[tokio::test]
    async fn every_caller_gets_its_own_answer() {
        let (client, _worker) = store(&[]);
        let callers: Vec<_> = (0..50u64)
            .map(|i| {
                let client = client.clone();
                tokio::spawn(async move {
                    let key = format!("key{i}");
                    assert_eq!(client.put(&key, i).await, Ok(None));
                    client.get(&key).await
                })
            })
            .collect();
        for (i, caller) in callers.into_iter().enumerate() {
            assert_eq!(caller.await.unwrap(), Ok(Some(i as u64)));
        }
        assert_eq!(client.shutdown().await, Ok(50));
    }

    #[tokio::test]
    async fn dropping_every_client_stops_the_worker() {
        let (client, worker) = store(&[("a", 1)]);
        let second = client.clone();
        drop(client);
        tokio::task::yield_now().await;
        assert!(!worker.is_finished());
        drop(second);
        worker.await.unwrap();
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each request owns the channel on which the answer travels. The client sends the
request, awaits the receiver, and maps both failure points (send failed, reply never came) to
`Closed`.

**Rust concepts:**
- [`oneshot::channel`](https://docs.rs/tokio/latest/tokio/sync/oneshot/index.html) carries
  exactly one value. Awaiting the receiver returns `Err(RecvError)` if the sender was dropped
  without sending, which is how a worker that exits (dropping its queued requests) wakes every
  waiting caller.
- `Sender::send` fails when the receiver is gone. A caller that gave up is a normal event, so
  the worker ignores the error.
- The private helper takes a closure `FnOnce(oneshot::Sender<T>) -> Request`. It is generic
  over the reply type `T`, so `get`, `put` and `shutdown` share it although they reply with
  different types.
- [`tokio::join!`](https://docs.rs/tokio/latest/tokio/macro.join.html) polls its futures in
  order on one task, which makes the "queued behind shutdown" test deterministic.

```rust
use std::collections::HashMap;
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

#[derive(Debug, PartialEq, Eq)]
pub enum StoreError {
    Closed,
}

enum Request {
    Get {
        key: String,
        reply: oneshot::Sender<Option<u64>>,
    },
    Put {
        key: String,
        value: u64,
        reply: oneshot::Sender<Option<u64>>,
    },
    Shutdown {
        reply: oneshot::Sender<usize>,
    },
}

#[derive(Clone)]
pub struct StoreClient {
    tx: mpsc::Sender<Request>,
}

impl StoreClient {
    /// Sends the request built by `build` and waits for its reply.
    async fn call<T>(
        &self,
        build: impl FnOnce(oneshot::Sender<T>) -> Request,
    ) -> Result<T, StoreError> {
        let (reply, response) = oneshot::channel();
        self.tx
            .send(build(reply))
            .await
            .map_err(|_| StoreError::Closed)?;
        response.await.map_err(|_| StoreError::Closed)
    }

    pub async fn get(&self, key: &str) -> Result<Option<u64>, StoreError> {
        self.call(|reply| Request::Get {
            key: key.to_string(),
            reply,
        })
        .await
    }

    pub async fn put(&self, key: &str, value: u64) -> Result<Option<u64>, StoreError> {
        self.call(|reply| Request::Put {
            key: key.to_string(),
            value,
            reply,
        })
        .await
    }

    pub async fn shutdown(&self) -> Result<usize, StoreError> {
        self.call(|reply| Request::Shutdown { reply }).await
    }
}

pub fn spawn_store(initial: Vec<(String, u64)>) -> (StoreClient, JoinHandle<()>) {
    let (tx, mut rx) = mpsc::channel(16);
    let mut data: HashMap<String, u64> = initial.into_iter().collect();
    let worker = tokio::spawn(async move {
        while let Some(request) = rx.recv().await {
            match request {
                Request::Get { key, reply } => {
                    let _ = reply.send(data.get(&key).copied());
                }
                Request::Put { key, value, reply } => {
                    let _ = reply.send(data.insert(key, value));
                }
                Request::Shutdown { reply } => {
                    let _ = reply.send(data.len());
                    // Leaving the loop drops `rx` and every request still queued behind this one.
                    break;
                }
            }
        }
    });
    (StoreClient { tx }, worker)
}
```

Full tested solution: [`src/solutions/p0508_oneshot_request_response.rs`](../src/solutions/p0508_oneshot_request_response.rs)

</details>
