# Problem 0411: MPSC Producer-Consumer

- **Difficulty:** Easy
- **Topics:** `std::sync::mpsc`, `Sender::clone`, closing a channel, `thread::scope`, `try_iter`
- **Source:** Original · [The Rust Book 16.2](https://doc.rust-lang.org/book/ch16-02-message-passing.html), [`std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/index.html)

## Real-world context

**From interviews:** a take-home stream processor among the Rust interview tasks
([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).

Many threads write log lines while one consumer collects them. The first thing to get right in
such a take-home is the channel itself: one `Sender` clone per producer, the original sender
dropped, and a consumer loop that ends when the channel closes.

## Problem

A `LogLine` records which service wrote it (`source`, the index of the service) and its `text`.
Implement two functions.

```text
pub fn collect_logs(sources: Vec<Vec<String>>) -> Vec<LogLine>
pub fn drain_ready(rx: &Receiver<LogLine>, max: usize) -> Vec<LogLine>
```

`collect_logs`: `sources[i]` holds the lines service `i` writes, in order. Start one producer
thread per source. Each producer sends `LogLine { source: i, text }` for its lines, in order,
through an `mpsc` channel. The calling thread is the consumer: it receives until the channel is
closed and returns every line in **arrival order**.

- Lines of different sources may arrive in any interleaving. Lines of the same source arrive in
  the order they were sent.
- The function returns only after every producer has finished and every line was received.
- No sources, or sources without lines, give an empty `Vec`.

`drain_ready`: take the lines that are **already waiting** in `rx`, oldest first, at most `max`
of them. It never blocks: it stops as soon as the channel is empty (or closed), even when
senders are still alive. `max == 0` takes nothing.

## Examples

```text
sources = [["boot", "ready"], ["connect"]]
collect_logs(sources) -> one of
    [(0,"boot"), (0,"ready"), (1,"connect")]
    [(0,"boot"), (1,"connect"), (0,"ready")]
    [(1,"connect"), (0,"boot"), (0,"ready")]
  ("boot" always comes before "ready"; the position of "connect" is not fixed)

rx holds [a, b, c, d, e], senders alive
drain_ready(&rx, 3) -> [a, b, c]
drain_ready(&rx, 10) -> [d, e]
drain_ready(&rx, 10) -> []        (empty channel: returns at once, does not wait)
```

## Constraints

- Up to 64 sources with up to 10_000 lines each.
- Lines may be empty strings.

## Hints

1. `mpsc::channel()` returns `(Sender, Receiver)`. A `Receiver` cannot be cloned; a `Sender`
   can. Give each producer thread its own clone, moved into the thread with `move`.
2. `rx.iter()` (or `for line in rx`) ends only when **every** `Sender` is dropped. That includes
   the one you created first. If `collect_logs` never returns, some sender is still alive.
3. `Receiver::try_iter` yields what is ready right now and never blocks.

## Starter code

Write your code in [`src/practice/p0411_mpsc_producer_consumer.rs`](../src/practice/p0411_mpsc_producer_consumer.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0411
```

```rust
use std::sync::mpsc::{self, Receiver};
use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogLine {
    pub source: usize,
    pub text: String,
}

pub fn collect_logs(sources: Vec<Vec<String>>) -> Vec<LogLine> {
    todo!("Write your solution here")
}

pub fn drain_ready(rx: &Receiver<LogLine>, max: usize) -> Vec<LogLine> {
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
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Duration;

    /// Runs `f` on its own thread and fails the test instead of hanging when it never returns.
    fn finishes<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(f());
        });
        match rx.recv_timeout(Duration::from_secs(20)) {
            Ok(value) => value,
            Err(RecvTimeoutError::Timeout) => {
                panic!("no result after 20 seconds: a thread is blocked forever")
            }
            Err(RecvTimeoutError::Disconnected) => panic!("the code under test panicked"),
        }
    }

    fn line(source: usize, text: &str) -> LogLine {
        LogLine {
            source,
            text: text.to_string(),
        }
    }

    fn texts(lines: &[LogLine]) -> Vec<&str> {
        lines.iter().map(|l| l.text.as_str()).collect()
    }

    fn from_source(lines: &[LogLine], source: usize) -> Vec<String> {
        lines
            .iter()
            .filter(|l| l.source == source)
            .map(|l| l.text.clone())
            .collect()
    }

    #[test]
    fn example_two_services_keep_their_own_order() {
        let sources = vec![
            vec!["boot".to_string(), "ready".to_string()],
            vec!["connect".to_string()],
        ];
        let lines = finishes(move || collect_logs(sources));
        assert_eq!(lines.len(), 3);
        assert_eq!(from_source(&lines, 0), ["boot", "ready"]);
        assert_eq!(from_source(&lines, 1), ["connect"]);
    }

    #[test]
    fn no_sources_returns_at_once() {
        // Hangs if the consumer keeps the original Sender alive.
        assert!(finishes(|| collect_logs(Vec::new())).is_empty());
    }

    #[test]
    fn sources_without_lines_contribute_nothing() {
        let lines = finishes(|| collect_logs(vec![vec![], vec!["only".to_string()], vec![]]));
        assert_eq!(lines, [line(1, "only")]);
    }

    #[test]
    fn single_source_arrives_exactly_in_order() {
        let sent: Vec<String> = (0..200).map(|i| format!("slot {i} processed")).collect();
        let expected = sent.clone();
        let lines = finishes(move || collect_logs(vec![sent]));
        assert_eq!(texts(&lines), expected);
    }

    #[test]
    fn many_producers_lose_and_duplicate_nothing() {
        let sources: Vec<Vec<String>> = (0..8)
            .map(|s| (0..500).map(|i| format!("svc{s}-{i}")).collect())
            .collect();
        let expected = sources.clone();
        let lines = finishes(move || collect_logs(sources));
        assert_eq!(lines.len(), 4000);
        for (source, sent) in expected.iter().enumerate() {
            assert_eq!(&from_source(&lines, source), sent);
        }
    }

    #[test]
    fn drain_ready_takes_at_most_max_and_never_waits() {
        finishes(|| {
            let (tx, rx) = mpsc::channel();
            for text in ["a", "b", "c", "d", "e"] {
                tx.send(line(0, text)).unwrap();
            }
            assert_eq!(texts(&drain_ready(&rx, 3)), ["a", "b", "c"]);
            assert_eq!(texts(&drain_ready(&rx, 10)), ["d", "e"]);
            // The sender is still alive: an empty channel must return immediately.
            assert!(drain_ready(&rx, 10).is_empty());
            drop(tx);
        });
    }

    #[test]
    fn drain_ready_returns_leftovers_after_the_senders_are_gone() {
        finishes(|| {
            let (tx, rx) = mpsc::channel();
            tx.send(line(2, "last words")).unwrap();
            tx.send(line(2, "bye")).unwrap();
            drop(tx);
            assert_eq!(texts(&drain_ready(&rx, 5)), ["last words", "bye"]);
            assert!(drain_ready(&rx, 5).is_empty());
        });
    }

    #[test]
    fn drain_ready_with_max_zero_takes_nothing() {
        finishes(|| {
            let (tx, rx) = mpsc::channel();
            tx.send(line(0, "kept")).unwrap();
            assert!(drain_ready(&rx, 0).is_empty());
            assert_eq!(texts(&drain_ready(&rx, 1)), ["kept"]);
        });
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** create the channel, give every producer a clone of the sender, drop the original
sender so that only the producers keep the channel open, then read until it closes.

**Rust concepts:**
- `mpsc` means multiple producers, single consumer. `Sender::clone` makes another producer;
  messages of one sender keep their order, messages of different senders interleave.
- The receiver sees the end of the stream only when the last `Sender` is gone. Keeping the
  original `tx` alive in the consumer thread is the classic "my program hangs" bug, so
  `drop(tx)` comes before the receive loop.
- `thread::scope` joins the producers for us. The `move` closures take their own `Sender` and
  their own lines, so nothing is borrowed and the senders drop when the producers finish.
- `Receiver::try_iter` is non-blocking: `try_recv` returns `Empty` or `Disconnected` and the
  iterator stops on both. [`std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/index.html),
  [`thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html).

```rust
use std::sync::mpsc::{self, Receiver};
use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogLine {
    pub source: usize,
    pub text: String,
}

pub fn collect_logs(sources: Vec<Vec<String>>) -> Vec<LogLine> {
    thread::scope(|scope| {
        let (tx, rx) = mpsc::channel();
        for (source, lines) in sources.into_iter().enumerate() {
            let tx = tx.clone();
            scope.spawn(move || {
                for text in lines {
                    if tx.send(LogLine { source, text }).is_err() {
                        break; // the consumer is gone: nobody wants the rest
                    }
                }
            });
        }
        // Only the producers may keep the channel open.
        drop(tx);
        rx.iter().collect()
    })
}

pub fn drain_ready(rx: &Receiver<LogLine>, max: usize) -> Vec<LogLine> {
    rx.try_iter().take(max).collect()
}
```

Full tested solution: [`src/solutions/p0411_mpsc_producer_consumer.rs`](../src/solutions/p0411_mpsc_producer_consumer.rs)

</details>
