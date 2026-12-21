// ==================================================================
// PRACTICE 0521: replace every `todo!(...)` with your code; keep the tests unchanged.
// Full problem statement: exercises/p0521_reconnect_with_heartbeat.md
// Run the tests:          cargo test practice::p0521
// ==================================================================

//! # Problem 0521: Reconnect with Heartbeat
//!
//! - **Difficulty:** Hard
//! - **Topics:** WebSocket-style session, heartbeat (ping / pong timeout), reconnect with backoff, sequence gaps, `tokio::select!`, `tokio::sync::mpsc`, paused Tokio clock
//! - **Source:** Original · [`tokio::select!`](https://docs.rs/tokio/latest/tokio/macro.select.html), [`tokio::sync::mpsc`](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html), [`tokio::time::sleep_until`](https://docs.rs/tokio/latest/tokio/time/fn.sleep_until.html)
//!
//! ## Real-world context
//!
//! **From job descriptions:** a quant trading-systems role lists reconnect and heartbeat handling next to rate limit pacing and order reconciliation ([Blockhouse: Quant Developer, Trading Systems (Rust/C++)](https://freehire.me/jobs/quant-developer-trading-systems-rust-and-c-blockhouse-ojvehhlf)).
//!
//! A market-data or order-entry WebSocket silently dies in practice: the TCP connection stays open
//! while no frames arrive. A client must notice with a ping, reconnect with backoff, resubscribe from
//! the right sequence number and report gaps. Here the socket is simulated with two channels, so the
//! whole session can be tested without a network.
//!
//! ## Problem
//!
//! A `Connection` is a pair of unbounded Tokio channels: `tx` carries `ClientFrame`s to the server and
//! `rx` carries `ServerFrame`s back. `rx.recv()` returns `None` and `tx.send` returns an error once the
//! other side is gone. All types below are given:
//!
//! ```text
//! enum ClientFrame { Subscribe { from_seq: u64 }, Ping }
//! enum ServerFrame { Data { seq: u64, body: String }, Pong, Close }
//! struct SessionConfig { ping_after, pong_timeout, reconnect_delay: Duration, max_connect_failures: u32 }
//! enum Event { Connected, Data { seq: u64, body: String }, Gap { expected: u64, got: u64 }, Disconnected }
//! enum SessionError { GaveUp { failed_connects: u32 } }
//! enum SeqCheck { InOrder, Gap { expected: u64, got: u64 }, Replay }
//! ```
//!
//! Implement:
//!
//! ```text
//! pub fn check_sequence(expected: u64, seq: u64) -> SeqCheck
//! pub fn reconnect_wait(cfg: &SessionConfig, failed_connects: u32) -> Duration
//! pub async fn run_session<C, Fut>(cfg: &SessionConfig, connect: C, events: &UnboundedSender<Event>)
//!     -> Result<(), SessionError>
//!     where C: FnMut() -> Fut, Fut: Future<Output = Option<Connection>>
//! ```
//!
//! 1. `check_sequence(expected, seq)`: `seq == expected` is `InOrder`; `seq > expected` is
//!    `Gap { expected, got: seq }`; `seq < expected` is a `Replay` (a frame already seen).
//! 2. `reconnect_wait(cfg, failed_connects)` is `cfg.reconnect_delay * 2^failed_connects`, without
//!    overflow or panic for any count. A dropped connection (0 failed connects) waits exactly
//!    `reconnect_delay`; every further failed connect in a row doubles the wait.
//! 3. `run_session` keeps a session alive until the server closes it or connecting keeps failing.
//!    - Before every connect attempt except the very first, `sleep(reconnect_wait(cfg, failures))`,
//!      where `failures` counts failed connects since the last successful one.
//!    - `connect().await` returning `None` is a failed connect. When `failures` reaches
//!      `cfg.max_connect_failures` (at least 1), return `Err(GaveUp { failed_connects: failures })`.
//!    - On `Some(conn)`: reset `failures` to 0, emit `Event::Connected`, then send
//!      `ClientFrame::Subscribe { from_seq }` where `from_seq` is the highest sequence number
//!      delivered so far plus 1 (it is 1 before any data). This number survives reconnects.
//!    - **Heartbeat:** when nothing at all has arrived for `ping_after` (counted from the connect,
//!      or from the last frame), send one `ClientFrame::Ping`. If still nothing arrives within
//!      `pong_timeout` after that ping, the connection is dead. Any frame that arrives (`Data` or
//!      `Pong`) restarts the silence clock, so the next ping comes `ping_after` later.
//!    - `ServerFrame::Data { seq, body }` goes through `check_sequence` against the next expected
//!      number: `InOrder` emits `Event::Data`; `Gap` emits `Event::Gap { expected, got }` and then
//!      `Event::Data`; `Replay` is skipped without any event. After an emitted `Data` the next
//!      expected number is `seq + 1`.
//!    - `ServerFrame::Close` ends the session: return `Ok(())` and emit no `Disconnected`.
//!    - The connection is lost when `rx` yields `None`, when a send on `tx` fails, or when the
//!      heartbeat times out. Emit `Event::Disconnected` and go back to connecting.
//!    - If nobody listens to `events` any more, ignore the send errors.
//!
//! ## Examples
//!
//! ```text
//! cfg: ping_after 10s, pong_timeout 5s, reconnect_delay 1s, max_connect_failures 4
//!
//! check_sequence(3, 3) -> InOrder     check_sequence(3, 6) -> Gap { expected: 3, got: 6 }
//! check_sequence(3, 2) -> Replay
//! reconnect_wait for 0, 1, 2, 3 failed connects -> 1s, 2s, 4s, 8s
//!
//! The server never answers:
//!   t=0s   Connected, Subscribe { from_seq: 1 }
//!   t=10s  Ping
//!   t=15s  still silent: Disconnected
//!   t=16s  (waited 1s) Connected, Subscribe { from_seq: 1 }
//!
//! Connection 1 sends Data 1, Data 2 and drops; connection 2 sends Data 3, 5, 4, 6, then Close
//!   events: Connected, Data 1, Data 2, Disconnected, Connected, Data 3,
//!           Gap { expected: 4, got: 5 }, Data 5, Data 6          -> Ok(())
//!   second Subscribe: from_seq 3. Data 4 arrives after Data 5: a replay, no event.
//!
//! connect() fails 4 times in a row: waits 2s, 4s, 8s, then Err(GaveUp { failed_connects: 4 }) at t=14s
//! ```
//!
//! ## Constraints
//!
//! - Use `tokio::time` (paused in the tests): `sleep`, `sleep_until`, `Instant`.
//! - Never panic: no `unwrap` on channel results.
//! - The tests deliver frames at distinct instants, so `select!` never has to break a tie.
//!
//! ## Hints
//!
//! 1. Write `check_sequence` and `reconnect_wait` first: they are pure and small.
//! 2. Per connection, keep a `deadline` and a `ping_sent` flag. One `tokio::select!` waits for
//!    either `conn.rx.recv()` or `sleep_until(deadline)`. After a frame: `ping_sent = false` and
//!    `deadline = now + ping_after`. After a timeout: send the ping and `deadline = now + pong_timeout`,
//!    or declare the connection dead if the ping was already sent.
//! 3. Move the per-connection loop into a helper that returns "closed by the server" or "lost", and
//!    keep `next_seq` and `failures` in `run_session`.
use std::future::Future;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep, sleep_until};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientFrame {
    Subscribe { from_seq: u64 },
    Ping,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerFrame {
    Data { seq: u64, body: String },
    Pong,
    Close,
}

/// One live (simulated) WebSocket connection.
pub struct Connection {
    pub tx: mpsc::UnboundedSender<ClientFrame>,
    pub rx: mpsc::UnboundedReceiver<ServerFrame>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionConfig {
    /// Silence after which a `Ping` is sent.
    pub ping_after: Duration,
    /// Silence after the `Ping` after which the connection is declared dead.
    pub pong_timeout: Duration,
    pub reconnect_delay: Duration,
    pub max_connect_failures: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Connected,
    Data { seq: u64, body: String },
    Gap { expected: u64, got: u64 },
    Disconnected,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SessionError {
    GaveUp { failed_connects: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeqCheck {
    InOrder,
    Gap { expected: u64, got: u64 },
    Replay,
}

pub fn check_sequence(expected: u64, seq: u64) -> SeqCheck {
    todo!("Write your solution here")
}

pub fn reconnect_wait(cfg: &SessionConfig, failed_connects: u32) -> Duration {
    todo!("Write your solution here")
}

pub async fn run_session<C, Fut>(
    cfg: &SessionConfig,
    mut connect: C,
    events: &mpsc::UnboundedSender<Event>,
) -> Result<(), SessionError>
where
    C: FnMut() -> Fut,
    Fut: Future<Output = Option<Connection>>,
{
    todo!("Write your solution here")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    type Log = Arc<Mutex<Vec<(Duration, ClientFrame)>>>;

    /// What the scripted server does after it received the `Subscribe`.
    enum Act {
        Send(ServerFrame),
        /// Do nothing for this long (client frames are still recorded).
        Wait(Duration),
        /// Answer every `Ping` with a `Pong` for this long.
        PongFor(Duration),
        /// Never send anything again; keep the connection open.
        Hang,
    }

    /// One planned connect attempt. A finished script drops the connection.
    enum Plan {
        Refuse,
        Serve(Vec<Act>),
    }

    struct Run {
        result: Result<(), SessionError>,
        events: Vec<Event>,
        log: Vec<(Duration, ClientFrame)>,
        elapsed: Duration,
    }

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    fn cfg() -> SessionConfig {
        SessionConfig {
            ping_after: secs(10),
            pong_timeout: secs(5),
            reconnect_delay: secs(1),
            max_connect_failures: 4,
        }
    }

    fn body(seq: u64) -> String {
        format!("tick {seq}")
    }

    fn data(seq: u64) -> ServerFrame {
        ServerFrame::Data {
            seq,
            body: body(seq),
        }
    }

    fn got(seq: u64) -> Event {
        Event::Data {
            seq,
            body: body(seq),
        }
    }

    async fn serve(
        script: Vec<Act>,
        mut from_client: mpsc::UnboundedReceiver<ClientFrame>,
        to_client: mpsc::UnboundedSender<ServerFrame>,
        log: Log,
        start: Instant,
    ) {
        let record = |frame: &ClientFrame| {
            log.lock()
                .expect("log poisoned")
                .push((start.elapsed(), frame.clone()));
        };
        match from_client.recv().await {
            Some(first) => record(&first),
            None => return,
        }
        for act in script {
            let (until, pong) = match act {
                Act::Send(frame) => {
                    let _ = to_client.send(frame);
                    continue;
                }
                Act::Wait(length) => (Instant::now() + length, false),
                Act::PongFor(length) => (Instant::now() + length, true),
                Act::Hang => {
                    while let Some(frame) = from_client.recv().await {
                        record(&frame);
                    }
                    return;
                }
            };
            loop {
                tokio::select! {
                    frame = from_client.recv() => {
                        let Some(frame) = frame else { return };
                        record(&frame);
                        if pong && frame == ClientFrame::Ping {
                            let _ = to_client.send(ServerFrame::Pong);
                        }
                    }
                    _ = sleep_until(until) => break,
                }
            }
        }
    }

    fn connector(
        start: Instant,
        log: &Log,
        plan: Vec<Plan>,
    ) -> impl FnMut() -> std::future::Ready<Option<Connection>> {
        let log = Arc::clone(log);
        let mut plan: VecDeque<Plan> = plan.into();
        move || match plan.pop_front().expect("unexpected extra connect attempt") {
            Plan::Refuse => std::future::ready(None),
            Plan::Serve(script) => {
                let (client_tx, server_rx) = mpsc::unbounded_channel();
                let (server_tx, client_rx) = mpsc::unbounded_channel();
                tokio::spawn(serve(script, server_rx, server_tx, Arc::clone(&log), start));
                std::future::ready(Some(Connection {
                    tx: client_tx,
                    rx: client_rx,
                }))
            }
        }
    }

    async fn run(config: &SessionConfig, plan: Vec<Plan>) -> Run {
        let start = Instant::now();
        let log = Log::default();
        let (tx, mut rx) = mpsc::unbounded_channel();
        // The clock is paused, so this limit costs no real time. It turns a session that waits
        // forever (for example one that never sends a ping) into a failure instead of a hang.
        let result = tokio::time::timeout(
            Duration::from_secs(86_400),
            run_session(config, connector(start, &log, plan), &tx),
        )
        .await
        .expect("run_session did not return: is it waiting for a frame that never comes?");
        let elapsed = start.elapsed();
        drop(tx);
        let mut events = Vec::new();
        while let Ok(event) = rx.try_recv() {
            events.push(event);
        }
        let log = log.lock().expect("log poisoned").clone();
        Run {
            result,
            events,
            log,
            elapsed,
        }
    }

    #[test]
    fn next_expected_sequence_is_in_order() {
        assert_eq!(check_sequence(1, 1), SeqCheck::InOrder);
        assert_eq!(check_sequence(u64::MAX, u64::MAX), SeqCheck::InOrder);
    }

    #[test]
    fn skipped_sequence_numbers_are_a_gap() {
        assert_eq!(
            check_sequence(3, 6),
            SeqCheck::Gap {
                expected: 3,
                got: 6
            }
        );
        assert_eq!(
            check_sequence(1, 2),
            SeqCheck::Gap {
                expected: 1,
                got: 2
            }
        );
    }

    #[test]
    fn old_sequence_numbers_are_replays() {
        assert_eq!(check_sequence(3, 2), SeqCheck::Replay);
        assert_eq!(check_sequence(10, 0), SeqCheck::Replay);
    }

    #[test]
    fn reconnect_wait_doubles_with_every_failed_connect() {
        let config = cfg();
        let waits: Vec<Duration> = (0..4).map(|f| reconnect_wait(&config, f)).collect();
        assert_eq!(waits, [secs(1), secs(2), secs(4), secs(8)]);
        assert!(reconnect_wait(&config, u32::MAX) >= secs(8));
    }

    #[tokio::test(start_paused = true)]
    async fn pings_after_silence_and_stays_connected_while_pongs_arrive() {
        let plan = vec![Plan::Serve(vec![
            Act::PongFor(secs(35)),
            Act::Send(ServerFrame::Close),
        ])];
        let run = run(&cfg(), plan).await;
        assert_eq!(run.result, Ok(()));
        assert_eq!(run.events, [Event::Connected]);
        assert_eq!(
            run.log,
            [
                (secs(0), ClientFrame::Subscribe { from_seq: 1 }),
                (secs(10), ClientFrame::Ping),
                (secs(20), ClientFrame::Ping),
                (secs(30), ClientFrame::Ping),
            ]
        );
        assert_eq!(run.elapsed, secs(35));
    }

    #[tokio::test(start_paused = true)]
    async fn silence_after_the_ping_kills_the_connection_and_reconnects() {
        let plan = vec![
            Plan::Serve(vec![Act::Hang]),
            Plan::Serve(vec![Act::Send(ServerFrame::Close)]),
        ];
        let run = run(&cfg(), plan).await;
        assert_eq!(run.result, Ok(()));
        assert_eq!(
            run.events,
            [Event::Connected, Event::Disconnected, Event::Connected]
        );
        assert_eq!(
            run.log,
            [
                (secs(0), ClientFrame::Subscribe { from_seq: 1 }),
                (secs(10), ClientFrame::Ping),
                (secs(16), ClientFrame::Subscribe { from_seq: 1 }),
            ]
        );
        assert_eq!(run.elapsed, secs(16));
    }

    #[tokio::test(start_paused = true)]
    async fn data_frames_keep_the_connection_alive_without_pings() {
        let plan = vec![Plan::Serve(vec![
            Act::Wait(secs(6)),
            Act::Send(data(1)),
            Act::Wait(secs(6)),
            Act::Send(data(2)),
            Act::Wait(secs(6)),
            Act::Send(ServerFrame::Close),
        ])];
        let run = run(&cfg(), plan).await;
        assert_eq!(run.result, Ok(()));
        assert_eq!(run.events, [Event::Connected, got(1), got(2)]);
        assert_eq!(run.log, [(secs(0), ClientFrame::Subscribe { from_seq: 1 })]);
        assert_eq!(run.elapsed, secs(18));
    }

    #[tokio::test(start_paused = true)]
    async fn a_late_frame_after_the_ping_revives_the_connection() {
        let plan = vec![
            Plan::Serve(vec![Act::Wait(secs(12)), Act::Send(data(1)), Act::Hang]),
            Plan::Serve(vec![Act::Send(ServerFrame::Close)]),
        ];
        let run = run(&cfg(), plan).await;
        assert_eq!(run.result, Ok(()));
        assert_eq!(
            run.events,
            [
                Event::Connected,
                got(1),
                Event::Disconnected,
                Event::Connected
            ]
        );
        assert_eq!(
            run.log,
            [
                (secs(0), ClientFrame::Subscribe { from_seq: 1 }),
                (secs(10), ClientFrame::Ping),
                (secs(22), ClientFrame::Ping),
                (secs(28), ClientFrame::Subscribe { from_seq: 2 }),
            ]
        );
        assert_eq!(run.elapsed, secs(28));
    }

    #[tokio::test(start_paused = true)]
    async fn reports_gaps_skips_replays_and_resubscribes_after_the_last_delivered_sequence() {
        let plan = vec![
            Plan::Serve(vec![Act::Send(data(1)), Act::Send(data(2))]),
            Plan::Serve(vec![
                Act::Send(data(3)),
                Act::Send(data(5)),
                Act::Send(data(4)),
                Act::Send(data(6)),
                Act::Send(ServerFrame::Close),
            ]),
        ];
        let run = run(&cfg(), plan).await;
        assert_eq!(run.result, Ok(()));
        assert_eq!(
            run.events,
            [
                Event::Connected,
                got(1),
                got(2),
                Event::Disconnected,
                Event::Connected,
                got(3),
                Event::Gap {
                    expected: 4,
                    got: 5
                },
                got(5),
                got(6),
            ]
        );
        assert_eq!(
            run.log,
            [
                (secs(0), ClientFrame::Subscribe { from_seq: 1 }),
                (secs(1), ClientFrame::Subscribe { from_seq: 3 }),
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn failed_connects_back_off_exponentially_then_give_up() {
        let plan = vec![Plan::Refuse, Plan::Refuse, Plan::Refuse, Plan::Refuse];
        let run = run(&cfg(), plan).await;
        assert_eq!(run.result, Err(SessionError::GaveUp { failed_connects: 4 }));
        assert!(run.events.is_empty());
        assert_eq!(run.elapsed, secs(14));
    }

    #[tokio::test(start_paused = true)]
    async fn a_successful_connect_resets_the_failure_count() {
        let config = SessionConfig {
            max_connect_failures: 2,
            ..cfg()
        };
        let plan = vec![
            Plan::Refuse,
            Plan::Serve(vec![]),
            Plan::Refuse,
            Plan::Serve(vec![Act::Send(ServerFrame::Close)]),
        ];
        let run = run(&config, plan).await;
        assert_eq!(run.result, Ok(()));
        assert_eq!(
            run.events,
            [Event::Connected, Event::Disconnected, Event::Connected]
        );
        assert_eq!(run.elapsed, secs(5));
    }

    #[tokio::test(start_paused = true)]
    async fn close_frame_ends_the_session_without_a_reconnect() {
        let plan = vec![Plan::Serve(vec![
            Act::Send(data(1)),
            Act::Send(ServerFrame::Close),
        ])];
        let run = run(&cfg(), plan).await;
        assert_eq!(run.result, Ok(()));
        assert_eq!(run.events, [Event::Connected, got(1)]);
        assert_eq!(run.elapsed, Duration::ZERO);
    }
}
