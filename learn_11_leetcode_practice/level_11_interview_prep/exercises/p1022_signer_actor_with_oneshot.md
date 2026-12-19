# Problem 1022: Signer Actor with Oneshot Replies

- **Difficulty:** Medium
- **Topics:** actor pattern, `mpsc` plus `oneshot` request/response, `timeout`, cancellation of queued work, no lock across `.await`, `JoinHandle`
- **Source:** Original · [`tokio::sync::oneshot`](https://docs.rs/tokio/latest/tokio/sync/oneshot/index.html), [`tokio::sync::mpsc`](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html), [`tokio::time::timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html)

## Real-world context

**From interviews:** a write-up on how Rust interviews really go lists holding a `Mutex` across
`.await` and blocking inside async code among the questions candidates get
([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

A withdrawal service keeps its signing key in one place. Requests from many API tasks go to a
single signer task through a channel, and each caller gets its answer on its own reply channel.
Callers need time limits, because a hardware signing module can stall, and a queued request whose
caller has already left should not be signed at all.

## Problem

**Time box:** 45 minutes.

These types are given:

```text
type Signature = [u8; 32];
trait Backend: Send + 'static {
    // The only code that touches the key. `&mut self`: it is used by one task only.
    async fn sign(&mut self, message: &[u8]) -> Signature;     // written with `impl Future + Send`
}
enum SignError { Timeout, Stopped }
```

Implement:

```text
pub fn spawn_signer<B: Backend>(backend: B, queue_capacity: usize) -> (SignerHandle, JoinHandle<B>)
impl SignerHandle {                                      // Clone: one handle per caller task
    pub async fn sign(&self, message: Vec<u8>, time_limit: Duration) -> Result<Signature, SignError>
}
```

1. `spawn_signer` moves `backend` into a new task (the **actor**) with `tokio::spawn`. The actor
   takes requests from a bounded `mpsc` channel of `queue_capacity` slots (`0` behaves like `1`)
   and handles them **one at a time, in the order they were queued**. Nothing else ever holds the
   backend: no `Arc`, no `Mutex`, no `RwLock`.
2. `SignerHandle::sign` creates a `oneshot` channel, sends the message together with the oneshot
   sender to the actor, and waits for the signature on the oneshot receiver.
3. `time_limit` covers the whole call: waiting for room in the queue, waiting in the queue and the
   signing itself. When it runs out, `sign` returns `Err(SignError::Timeout)`.
4. If the actor is gone (it was aborted, or it dropped the reply sender without answering),
   `sign` returns `Err(SignError::Stopped)`.
5. When the actor takes a request from the queue and the caller has already given up (the oneshot
   receiver is gone), it **skips** the request: `backend.sign` is not called. A request that is
   already being signed is finished, because the signing call cannot be cancelled half way. The
   actor never panics because a reply could not be delivered.
6. The actor ends when every `SignerHandle` has been dropped and the queue is empty. The
   `JoinHandle<B>` then yields the backend, so that its owner can read or zeroize its state.

## Examples

```text
backend takes 100 ms per message; three callers sign m1, m2, m3 at the same moment (limit 1 s)
  the answers arrive after 100 ms, 200 ms and 300 ms; the backend signed m1, m2, m3 in this order

backend: "slow-1" takes 400 ms, any other message 10 ms
  A: sign("slow-1", 1 s)   B: sign("b", 100 ms)   C: sign("c", 1 s), all at t = 0
  A -> Ok at 400 ms     B -> Err(Timeout) at 100 ms (still queued)     C -> Ok at 410 ms
  the backend signed "slow-1" and "c" only: "b" was skipped

drop every handle: the actor stops and the JoinHandle returns the backend
abort the actor, then sign("x", 1 s) -> Err(Stopped)
```

## Constraints

- Tests use a paused Tokio clock: the 100 ms, 400 ms and 1 s above are exact.
- `SignerHandle` must be `Clone + Send + Sync`: the tests call `sign` from spawned tasks.
- The backend is a toy: its "signature" is `sha256(secret || message)`. It stands in for an
  HSM, MPC or ECDSA signer; do not use this construction as a real signature.

## Follow-ups

1. Why is `Arc<Mutex<Backend>>` a worse answer? Compare `std::sync::Mutex` (what does the
   compiler say about a guard held across `.await`?) and `tokio::sync::Mutex` (what can it not do
   that the actor does?).
2. How should the actor shut down while requests are queued: drain them or drop them? What does
   a caller see in each case, and which one do you want for a signer?
3. A caller times out and retries, so the same message may be signed twice. Signing the same
   message twice is harmless only if the scheme derives its per-signature nonce
   deterministically (RFC 6979 style) or the signer remembers results. What does your signer do?
4. For threshold or MPC signing, the signer talks to other parties over the network. What
   changes about time limits and about doing several signing sessions at once?

## Hints

1. The request is a small struct: the message and a `oneshot::Sender<Signature>`.
2. `timeout(limit, async { send; receive })` puts one clock around the whole exchange.
   If the timeout wins while `mpsc::Sender::send` is waiting for room, the message was not sent
   (the docs add that it is then dropped), which is what you want here.
3. `oneshot::Sender::is_closed()` tells the actor that the receiver was dropped.

## Starter code

Write your code in [`src/practice/p1022_signer_actor_with_oneshot.rs`](../src/practice/p1022_signer_actor_with_oneshot.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1022
```

```rust
use std::future::Future;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;
use tokio::time::timeout;

pub type Signature = [u8; 32];

pub trait Backend: Send + 'static {
    fn sign(&mut self, message: &[u8]) -> impl Future<Output = Signature> + Send;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignError {
    Timeout,
    Stopped,
}

#[derive(Clone)]
pub struct SignerHandle {}

pub fn spawn_signer<B: Backend>(
    backend: B,
    queue_capacity: usize,
) -> (SignerHandle, JoinHandle<B>) {
    todo!("Write your solution here")
}

impl SignerHandle {
    pub async fn sign(
        &self,
        message: Vec<u8>,
        time_limit: Duration,
    ) -> Result<Signature, SignError> {
        todo!("Write your solution here")
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash::sha256;
    use tokio::time::{Instant, sleep};

    const SECRET: [u8; 32] = [7; 32];

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// The toy "signature": sha256(secret || message).
    fn expected(message: &[u8]) -> Signature {
        sha256(&[SECRET.as_slice(), message].concat())
    }

    struct ToyBackend {
        secret: [u8; 32],
        latency: fn(&[u8]) -> Duration,
        signed: Vec<Vec<u8>>,
    }

    impl ToyBackend {
        fn new(latency: fn(&[u8]) -> Duration) -> Self {
            ToyBackend {
                secret: SECRET,
                latency,
                signed: Vec::new(),
            }
        }
    }

    impl Backend for ToyBackend {
        async fn sign(&mut self, message: &[u8]) -> Signature {
            sleep((self.latency)(message)).await;
            self.signed.push(message.to_vec());
            sha256(&[self.secret.as_slice(), message].concat())
        }
    }

    fn flat_100ms(_: &[u8]) -> Duration {
        ms(100)
    }

    fn slow_prefix(message: &[u8]) -> Duration {
        if message.starts_with(b"slow") {
            ms(400)
        } else {
            ms(10)
        }
    }

    /// Waits for the actor to stop. The timeout turns "never stops" into a failure.
    async fn finish(actor: JoinHandle<ToyBackend>) -> ToyBackend {
        timeout(Duration::from_secs(60), actor)
            .await
            .expect("the actor did not stop after the last handle was dropped")
            .unwrap()
    }

    async fn timed<F: Future>(start: Instant, call: F) -> (F::Output, Duration) {
        let output = call.await;
        (output, start.elapsed())
    }

    #[tokio::test(start_paused = true)]
    async fn the_actor_signs_with_the_key_it_owns() {
        let (handle, _actor) = spawn_signer(ToyBackend::new(flat_100ms), 4);
        let signature = handle.sign(b"transfer 5 SOL".to_vec(), ms(1000)).await;
        assert_eq!(signature, Ok(expected(b"transfer 5 SOL")));
    }

    #[tokio::test(start_paused = true)]
    async fn callers_are_served_one_at_a_time_in_arrival_order() {
        let (handle, actor) = spawn_signer(ToyBackend::new(flat_100ms), 4);
        let start = Instant::now();
        let (a, b, c) = tokio::join!(
            timed(start, handle.sign(b"m1".to_vec(), ms(1000))),
            timed(start, handle.sign(b"m2".to_vec(), ms(1000))),
            timed(start, handle.sign(b"m3".to_vec(), ms(1000))),
        );
        assert_eq!(a, (Ok(expected(b"m1")), ms(100)));
        assert_eq!(b, (Ok(expected(b"m2")), ms(200)));
        assert_eq!(c, (Ok(expected(b"m3")), ms(300)));
        // Dropping the last handle ends the actor, which hands the backend back.
        drop(handle);
        let backend = finish(actor).await;
        assert_eq!(
            backend.signed,
            [b"m1".to_vec(), b"m2".to_vec(), b"m3".to_vec()]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn cloned_handles_work_from_spawned_tasks() {
        let (handle, actor) = spawn_signer(ToyBackend::new(flat_100ms), 2);
        let mut tasks = tokio::task::JoinSet::new();
        for i in 0..8u8 {
            let handle = handle.clone();
            tasks.spawn(async move {
                let message = vec![i; 4];
                let signature = handle.sign(message.clone(), ms(5000)).await;
                (message, signature)
            });
        }
        drop(handle);
        while let Some(joined) = tasks.join_next().await {
            let (message, signature) = joined.unwrap();
            assert_eq!(signature, Ok(expected(&message)));
        }
        assert_eq!(finish(actor).await.signed.len(), 8);
    }

    #[tokio::test(start_paused = true)]
    async fn a_caller_that_times_out_in_the_queue_is_never_signed() {
        let (handle, actor) = spawn_signer(ToyBackend::new(slow_prefix), 4);
        let start = Instant::now();
        let (a, b, c) = tokio::join!(
            timed(start, handle.sign(b"slow-1".to_vec(), ms(1000))),
            timed(start, handle.sign(b"b".to_vec(), ms(100))),
            timed(start, handle.sign(b"c".to_vec(), ms(1000))),
        );
        assert_eq!(a, (Ok(expected(b"slow-1")), ms(400)));
        assert_eq!(b, (Err(SignError::Timeout), ms(100)));
        assert_eq!(c, (Ok(expected(b"c")), ms(410)));
        drop(handle);
        let backend = finish(actor).await;
        assert_eq!(backend.signed, [b"slow-1".to_vec(), b"c".to_vec()]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_request_in_service_finishes_and_the_actor_survives_the_lost_reply() {
        let (handle, actor) = spawn_signer(ToyBackend::new(slow_prefix), 4);
        let start = Instant::now();
        let gave_up = timed(start, handle.sign(b"slow-a".to_vec(), ms(100))).await;
        assert_eq!(gave_up, (Err(SignError::Timeout), ms(100)));
        // The slow signature is still being computed; the next caller queues behind it.
        let next = timed(start, handle.sign(b"b".to_vec(), ms(1000))).await;
        assert_eq!(next, (Ok(expected(b"b")), ms(410)));
        drop(handle);
        let backend = finish(actor).await;
        assert_eq!(backend.signed, [b"slow-a".to_vec(), b"b".to_vec()]);
    }

    #[tokio::test(start_paused = true)]
    async fn time_spent_waiting_for_queue_room_counts_against_the_limit() {
        let (handle, actor) = spawn_signer(ToyBackend::new(slow_prefix), 1);
        let start = Instant::now();
        // A is signed, B fills the one queue slot, C cannot even enter the queue.
        let (a, b, c) = tokio::join!(
            timed(start, handle.sign(b"slow-1".to_vec(), ms(1000))),
            timed(start, handle.sign(b"b".to_vec(), ms(1000))),
            timed(start, handle.sign(b"c".to_vec(), ms(50))),
        );
        assert_eq!(a, (Ok(expected(b"slow-1")), ms(400)));
        assert_eq!(b, (Ok(expected(b"b")), ms(410)));
        assert_eq!(c, (Err(SignError::Timeout), ms(50)));
        drop(handle);
        let backend = finish(actor).await;
        assert_eq!(backend.signed, [b"slow-1".to_vec(), b"b".to_vec()]);
    }

    #[tokio::test(start_paused = true)]
    async fn signing_after_the_actor_is_gone_reports_stopped() {
        let (handle, actor) = spawn_signer(ToyBackend::new(flat_100ms), 4);
        actor.abort();
        assert!(actor.await.is_err());
        let result = handle.sign(b"x".to_vec(), ms(1000)).await;
        assert_eq!(result, Err(SignError::Stopped));
    }

    #[tokio::test(start_paused = true)]
    async fn zero_capacity_is_treated_as_one() {
        let (handle, _actor) = spawn_signer(ToyBackend::new(flat_100ms), 0);
        let result = handle.sign(b"x".to_vec(), ms(1000)).await;
        assert_eq!(result, Ok(expected(b"x")));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** make the key's owner a task and everything else a message. The handle turns a function
call into "send a request, wait for the reply" and puts one timeout around both steps. The actor
is a plain `while let Some(request) = rx.recv().await` loop; holding `&mut backend` across
the `.await` of the signing call is fine because only this task owns it. A dropped oneshot
receiver is the cancellation signal, so abandoned work is skipped without any extra bookkeeping.

**Rust concepts:**
- A `Mutex` guard across `.await` is the bug this pattern avoids: the `std` guard is not `Send`,
  so `tokio::spawn` rejects it, and a `tokio` guard would block every other caller for the whole
  signing time ([`tokio::sync::Mutex`](https://docs.rs/tokio/latest/tokio/sync/struct.Mutex.html)).
- `oneshot` is the reply channel; its sender can detect that the receiver is gone
  ([`oneshot`](https://docs.rs/tokio/latest/tokio/sync/oneshot/index.html)).
- `timeout` drops the inner future when time is up, and dropping is how cancellation works in
  async Rust. A dropped `mpsc::Sender::send` has not sent its message, and a dropped oneshot
  receiver is how the actor learns that nobody is waiting.
- `JoinHandle<B>` returns a value from a task, here the backend itself.

```rust
use std::future::Future;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;
use tokio::time::timeout;

pub type Signature = [u8; 32];

pub trait Backend: Send + 'static {
    fn sign(&mut self, message: &[u8]) -> impl Future<Output = Signature> + Send;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignError {
    Timeout,
    Stopped,
}

struct Request {
    message: Vec<u8>,
    reply: oneshot::Sender<Signature>,
}

#[derive(Clone)]
pub struct SignerHandle {
    requests: mpsc::Sender<Request>,
}

pub fn spawn_signer<B: Backend>(
    backend: B,
    queue_capacity: usize,
) -> (SignerHandle, JoinHandle<B>) {
    let (requests, mut queue) = mpsc::channel::<Request>(queue_capacity.max(1));
    let actor = tokio::spawn(async move {
        let mut backend = backend;
        while let Some(Request { message, reply }) = queue.recv().await {
            if reply.is_closed() {
                continue;
            }
            let signature = backend.sign(&message).await;
            // The caller may have given up while we were signing: that is not an error.
            let _ = reply.send(signature);
        }
        backend
    });
    (SignerHandle { requests }, actor)
}

impl SignerHandle {
    pub async fn sign(
        &self,
        message: Vec<u8>,
        time_limit: Duration,
    ) -> Result<Signature, SignError> {
        let (reply, answer) = oneshot::channel();
        let exchange = async {
            self.requests
                .send(Request { message, reply })
                .await
                .map_err(|_| SignError::Stopped)?;
            answer.await.map_err(|_| SignError::Stopped)
        };
        timeout(time_limit, exchange)
            .await
            .unwrap_or(Err(SignError::Timeout))
    }
}
```

Full tested solution: [`src/solutions/p1022_signer_actor_with_oneshot.rs`](../src/solutions/p1022_signer_actor_with_oneshot.rs)

</details>
