# Problem 0414: Parse, Validate, Apply Pipeline

- **Difficulty:** Medium
- **Topics:** pipeline stages, `sync_channel`, channel closing, error passthrough, `thread::scope`
- **Source:** Original · [The Rust Book 16.2](https://doc.rust-lang.org/book/ch16-02-message-passing.html), [`mpsc::sync_channel`](https://doc.rust-lang.org/std/sync/mpsc/fn.sync_channel.html)

## Real-world context

**From job descriptions:** a data engineering role that must "Parse and transform Solana transaction and account data from Geyser gRPC feeds"
([Keel: DeFi Data Engineer](https://jobs.solana.com/companies/keel-2-223619e8-bc7d-4566-961e-25fbf15295e3/jobs/60575554-defi-data-engineer)).

An indexer reads a stream of events, parses and validates them, and applies them to a dataset.
Each stage runs on its own thread so that a slow dataset update does not stall parsing, and
bounded channels between the stages keep memory flat.

## Problem

Raw input lines look like `slot,from,to,lamports`, for example `100,alice,bob,500`. Build a
three-stage pipeline: **parse** (stage 1), **validate** (stage 2), **apply** (stage 3). Every
stage runs on its own thread; the calling thread feeds the raw lines to stage 1. The types
`Event`, `Rejection`, `Dataset` (with `Dataset::apply`) and `PipelineOutput` are given. Implement:

```text
pub fn parse_line(line_no: usize, text: &str) -> Result<Event, Rejection>
pub fn run_pipeline(lines: Vec<String>, capacity: usize) -> PipelineOutput
```

`parse_line` (`line_no` is 1-based): split `text` on `,`, trim every field.
- Not exactly 4 fields, or an empty `from` or `to`: `Rejection::Malformed { line }`. Check this
  first: `"x,,bob,5"` is `Malformed`, not `BadNumber`.
- Otherwise, `slot` or `lamports` is not a valid `u64`: `Rejection::BadNumber { line }`.
- Otherwise `Event { line, slot, from, to, lamports }`.

Stage 2 checks the events that stage 1 parsed, in this order, and keeps one piece of state:
`latest`, the slot of the last **accepted** event (it starts at 0).
1. `lamports == 0`: `Rejection::ZeroAmount { line }`.
2. `from == to`: `Rejection::SelfTransfer { line }`.
3. `slot < latest`: `Rejection::SlotWentBackwards { line, slot, latest }`.

An accepted event sets `latest` to its slot. A rejected event does not touch `latest`.

Stage 3 applies every accepted event to a `Dataset` with `Dataset::apply` and collects every
rejection, from stage 1 or stage 2, in **input order**. `run_pipeline` returns the finished
`PipelineOutput` after all three stages have ended.

- The channels between the caller and stage 1, between stage 1 and 2, and between stage 2
  and 3 are bounded: `mpsc::sync_channel(capacity)`. A capacity of 0 is allowed.
- Errors travel through the stages as values (`Result<Event, Rejection>`); a later stage passes
  an error on unchanged. That keeps the order of the rejections.

## Examples

```text
lines = ["100,alice,bob,500", "100,bob,carol,200", "101,carol,alice,50"]
dataset.net_lamports      = { alice: -450, bob: 300, carol: 150 }
dataset.events_per_slot   = { 100: 2, 101: 1 }
rejections                = []

lines = ["100,alice,bob,5", "100,alice", "99,alice,bob,1", "101,bob,bob,7"]
rejections = [Malformed { line: 2 },
              SlotWentBackwards { line: 3, slot: 99, latest: 100 },
              SelfTransfer { line: 4 }]
```

## Constraints

- Up to 1_000_000 lines. Account names never contain a comma.
- Lines are numbered from 1 in the order they appear in `lines`.

## Hints

1. Create the three channels first, then spawn the stages from the last to the first, giving
   every stage its own `Receiver` and the next stage's `Sender`.
2. A stage ends when `for item in rx` ends. That drops its `Sender`, which ends the next stage.
   The caller must drop its own sender after the last line, or nothing ever ends.
3. `Option`/`Result` combinators such as `and_then` pass an `Err` through untouched.

## Starter code

Write your code in [`src/practice/p0414_parse_validate_apply_pipeline.rs`](../src/practice/p0414_parse_validate_apply_pipeline.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0414
```

```rust
use std::collections::BTreeMap;
use std::sync::mpsc;
use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub line: usize,
    pub slot: u64,
    pub from: String,
    pub to: String,
    pub lamports: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejection {
    Malformed { line: usize },
    BadNumber { line: usize },
    ZeroAmount { line: usize },
    SelfTransfer { line: usize },
    SlotWentBackwards { line: usize, slot: u64, latest: u64 },
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Dataset {
    /// Lamports received minus lamports sent, per account.
    pub net_lamports: BTreeMap<String, i128>,
    /// Number of accepted events per slot.
    pub events_per_slot: BTreeMap<u64, usize>,
}

impl Dataset {
    pub fn apply(&mut self, event: &Event) {
        let lamports = i128::from(event.lamports);
        *self.net_lamports.entry(event.from.clone()).or_default() -= lamports;
        *self.net_lamports.entry(event.to.clone()).or_default() += lamports;
        *self.events_per_slot.entry(event.slot).or_default() += 1;
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PipelineOutput {
    pub dataset: Dataset,
    pub rejections: Vec<Rejection>,
}

pub fn parse_line(line_no: usize, text: &str) -> Result<Event, Rejection> {
    todo!("Write your solution here")
}

pub fn run_pipeline(lines: Vec<String>, capacity: usize) -> PipelineOutput {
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
                panic!("no result after 20 seconds: a stage never ended (is a sender still alive?)")
            }
            Err(RecvTimeoutError::Disconnected) => panic!("the code under test panicked"),
        }
    }

    fn run(lines: &[&str], capacity: usize) -> PipelineOutput {
        let lines: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
        finishes(move || run_pipeline(lines, capacity))
    }

    fn net(dataset: &Dataset) -> Vec<(&str, i128)> {
        dataset
            .net_lamports
            .iter()
            .map(|(name, net)| (name.as_str(), *net))
            .collect()
    }

    #[test]
    fn parse_line_reads_a_clean_line() {
        assert_eq!(
            parse_line(7, "42,alice,bob,1000"),
            Ok(Event {
                line: 7,
                slot: 42,
                from: "alice".into(),
                to: "bob".into(),
                lamports: 1000,
            })
        );
    }

    #[test]
    fn parse_line_trims_fields() {
        let event = parse_line(1, "  42 ,  alice , bob ,\t1000  ").unwrap();
        assert_eq!(
            (event.slot, event.from.as_str(), event.to.as_str()),
            (42, "alice", "bob")
        );
        assert_eq!(event.lamports, 1000);
    }

    #[test]
    fn parse_line_rejects_bad_shapes_and_numbers() {
        let malformed = Err(Rejection::Malformed { line: 3 });
        let bad_number = Err(Rejection::BadNumber { line: 3 });
        assert_eq!(parse_line(3, ""), malformed);
        assert_eq!(parse_line(3, "1,alice,bob"), malformed);
        assert_eq!(parse_line(3, "1,alice,bob,5,6"), malformed);
        assert_eq!(parse_line(3, "1,,bob,5"), malformed);
        assert_eq!(parse_line(3, "1,alice,  ,5"), malformed);
        // Shape errors win over number errors.
        assert_eq!(parse_line(3, "x,,bob,5"), malformed);
        assert_eq!(parse_line(3, "x,alice,bob,5"), bad_number);
        assert_eq!(parse_line(3, "1,alice,bob,-5"), bad_number);
        assert_eq!(parse_line(3, "1,alice,bob,"), bad_number);
        assert_eq!(
            parse_line(3, "1,alice,bob,18446744073709551616"),
            bad_number
        );
        assert_eq!(
            parse_line(3, "18446744073709551615,a,b,18446744073709551615")
                .map(|e| (e.slot, e.lamports)),
            Ok((u64::MAX, u64::MAX))
        );
    }

    #[test]
    fn example_clean_stream_builds_the_dataset() {
        let output = run(
            &[
                "100,alice,bob,500",
                "100,bob,carol,200",
                "101,carol,alice,50",
            ],
            2,
        );
        assert_eq!(
            net(&output.dataset),
            [("alice", -450), ("bob", 300), ("carol", 150)]
        );
        let slots: Vec<_> = output
            .dataset
            .events_per_slot
            .iter()
            .map(|(s, n)| (*s, *n))
            .collect();
        assert_eq!(slots, [(100, 2), (101, 1)]);
        assert!(output.rejections.is_empty());
    }

    #[test]
    fn example_rejections_come_out_in_input_order() {
        let output = run(
            &[
                "100,alice,bob,5",
                "100,alice",
                "99,alice,bob,1",
                "101,bob,bob,7",
            ],
            1,
        );
        assert_eq!(
            output.rejections,
            [
                Rejection::Malformed { line: 2 },
                Rejection::SlotWentBackwards {
                    line: 3,
                    slot: 99,
                    latest: 100
                },
                Rejection::SelfTransfer { line: 4 },
            ]
        );
        assert_eq!(net(&output.dataset), [("alice", -5), ("bob", 5)]);
    }

    #[test]
    fn every_kind_of_rejection_mixed_with_good_events() {
        let output = run(
            &[
                "100,alice,bob,500",
                "100,alice",
                "abc,alice,bob,5",
                "101,alice,bob,0",
                "101,bob,bob,7",
                "99,alice,bob,1",
                "105,bob,alice,100",
                "104,bob,alice,1",
                "105,bob,alice,1",
            ],
            3,
        );
        assert_eq!(
            output.rejections,
            [
                Rejection::Malformed { line: 2 },
                Rejection::BadNumber { line: 3 },
                Rejection::ZeroAmount { line: 4 },
                Rejection::SelfTransfer { line: 5 },
                Rejection::SlotWentBackwards {
                    line: 6,
                    slot: 99,
                    latest: 100
                },
                Rejection::SlotWentBackwards {
                    line: 8,
                    slot: 104,
                    latest: 105
                },
            ]
        );
        assert_eq!(net(&output.dataset), [("alice", -399), ("bob", 399)]);
        assert_eq!(output.dataset.events_per_slot.get(&100), Some(&1));
        assert_eq!(output.dataset.events_per_slot.get(&105), Some(&2));
        assert_eq!(output.dataset.events_per_slot.len(), 2);
    }

    #[test]
    fn a_rejected_event_does_not_move_the_slot_watermark() {
        // Line 2 is rejected (self transfer), so `latest` stays 200 and line 3 is fine.
        let output = run(&["200,a,b,1", "300,x,x,1", "250,a,b,1"], 1);
        assert_eq!(output.rejections, [Rejection::SelfTransfer { line: 2 }]);
        assert_eq!(output.dataset.events_per_slot.len(), 2);
    }

    #[test]
    fn empty_input_ends_every_stage() {
        for capacity in [0, 4] {
            assert_eq!(run(&[], capacity), PipelineOutput::default());
        }
    }

    #[test]
    fn a_long_stream_through_tiny_channels_matches_a_plain_loop() {
        let total = 5_000u64;
        let lines: Vec<String> = (0..total)
            .map(|i| {
                format!(
                    "{},acct{},acct{},{}",
                    1_000 + i / 50,
                    i % 7,
                    (i + 1) % 7,
                    1 + i % 9
                )
            })
            .collect();
        let mut expected = Dataset::default();
        for i in 0..total {
            expected.apply(&Event {
                line: 0,
                slot: 1_000 + i / 50,
                from: format!("acct{}", i % 7),
                to: format!("acct{}", (i + 1) % 7),
                lamports: 1 + i % 9,
            });
        }
        for capacity in [0, 1, 16] {
            let lines = lines.clone();
            let output = finishes(move || run_pipeline(lines, capacity));
            assert!(output.rejections.is_empty(), "capacity = {capacity}");
            assert_eq!(output.dataset, expected, "capacity = {capacity}");
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** three `sync_channel`s and three scoped threads. Stage 1 parses `(line_no, text)` into
`Result<Event, Rejection>`; stage 2 validates the `Ok` items against `latest` and forwards the
`Err` items; stage 3 applies or collects. The caller feeds stage 1, drops its sender, and joins
stage 3 for the result.

**Rust concepts:**
- Channel closing cascades. When the caller drops the first `Sender`, stage 1's loop ends and
  its `Sender` drops, then stage 2's, then stage 3's: shutdown needs no extra signal.
- A bounded channel is backpressure between stages: a slow stage 3 blocks stage 2, which blocks
  stage 1, which blocks the caller, so no queue grows without limit. With `capacity == 0` every
  hand-off is a rendezvous.
- Errors as data: `Result` items flow through the pipeline in order, and `Result::and_then`
  applies the check only to `Ok` values.
- Each stage owns its state (`latest`, the `PipelineOutput`) on its own thread; there is no
  shared memory and no lock.
- A failed `send` means the next stage is gone; the stage stops instead of panicking, and
  `thread::scope` re-raises the real panic when it joins.

```rust
use std::collections::BTreeMap;
use std::sync::mpsc;
use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub line: usize,
    pub slot: u64,
    pub from: String,
    pub to: String,
    pub lamports: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejection {
    Malformed { line: usize },
    BadNumber { line: usize },
    ZeroAmount { line: usize },
    SelfTransfer { line: usize },
    SlotWentBackwards { line: usize, slot: u64, latest: u64 },
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Dataset {
    /// Lamports received minus lamports sent, per account.
    pub net_lamports: BTreeMap<String, i128>,
    /// Number of accepted events per slot.
    pub events_per_slot: BTreeMap<u64, usize>,
}

impl Dataset {
    pub fn apply(&mut self, event: &Event) {
        let lamports = i128::from(event.lamports);
        *self.net_lamports.entry(event.from.clone()).or_default() -= lamports;
        *self.net_lamports.entry(event.to.clone()).or_default() += lamports;
        *self.events_per_slot.entry(event.slot).or_default() += 1;
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PipelineOutput {
    pub dataset: Dataset,
    pub rejections: Vec<Rejection>,
}

pub fn parse_line(line_no: usize, text: &str) -> Result<Event, Rejection> {
    let fields: Vec<&str> = text.split(',').map(str::trim).collect();
    let [slot, from, to, lamports] = fields[..] else {
        return Err(Rejection::Malformed { line: line_no });
    };
    if from.is_empty() || to.is_empty() {
        return Err(Rejection::Malformed { line: line_no });
    }
    match (slot.parse(), lamports.parse()) {
        (Ok(slot), Ok(lamports)) => Ok(Event {
            line: line_no,
            slot,
            from: from.to_string(),
            to: to.to_string(),
            lamports,
        }),
        _ => Err(Rejection::BadNumber { line: line_no }),
    }
}

/// Stage 2 check for one parsed event; `latest` is the slot of the last accepted event.
fn validate(event: Event, latest: u64) -> Result<Event, Rejection> {
    let line = event.line;
    if event.lamports == 0 {
        Err(Rejection::ZeroAmount { line })
    } else if event.from == event.to {
        Err(Rejection::SelfTransfer { line })
    } else if event.slot < latest {
        Err(Rejection::SlotWentBackwards {
            line,
            slot: event.slot,
            latest,
        })
    } else {
        Ok(event)
    }
}

pub fn run_pipeline(lines: Vec<String>, capacity: usize) -> PipelineOutput {
    let (raw_tx, raw_rx) = mpsc::sync_channel::<(usize, String)>(capacity);
    let (parsed_tx, parsed_rx) = mpsc::sync_channel::<Result<Event, Rejection>>(capacity);
    let (checked_tx, checked_rx) = mpsc::sync_channel::<Result<Event, Rejection>>(capacity);

    thread::scope(|scope| {
        scope.spawn(move || {
            for (line_no, text) in raw_rx {
                if parsed_tx.send(parse_line(line_no, &text)).is_err() {
                    break;
                }
            }
        });
        scope.spawn(move || {
            let mut latest = 0;
            for parsed in parsed_rx {
                let checked = parsed.and_then(|event| validate(event, latest));
                if let Ok(event) = &checked {
                    latest = event.slot;
                }
                if checked_tx.send(checked).is_err() {
                    break;
                }
            }
        });
        let apply = scope.spawn(move || {
            let mut output = PipelineOutput::default();
            for checked in checked_rx {
                match checked {
                    Ok(event) => output.dataset.apply(&event),
                    Err(rejection) => output.rejections.push(rejection),
                }
            }
            output
        });

        for (index, text) in lines.into_iter().enumerate() {
            if raw_tx.send((index + 1, text)).is_err() {
                break;
            }
        }
        // Closing the first channel starts the shutdown of all three stages.
        drop(raw_tx);
        apply
            .join()
            .unwrap_or_else(|payload| std::panic::resume_unwind(payload))
    })
}
```

Full tested solution: [`src/solutions/p0414_parse_validate_apply_pipeline.rs`](../src/solutions/p0414_parse_validate_apply_pipeline.rs)

</details>
