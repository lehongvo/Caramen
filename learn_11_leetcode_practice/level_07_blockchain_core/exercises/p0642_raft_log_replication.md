# Problem 0642: Raft Log Replication

- **Difficulty:** Hard
- **Topics:** replicated log, `AppendEntries`, conflict truncation, majority commit, current-term rule, `Vec::truncate`
- **Source:** Original · [In Search of an Understandable Consensus Algorithm (Raft), Figure 2](https://raft.github.io/raft.pdf), [`Vec::truncate`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.truncate)

## Real-world context

**From job descriptions:** consensus, networking and storage on a core-protocol node team
([Matter Labs: Software Engineer, Node](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)).

Raft and its BFT relatives replicate an ordered log: the leader sends `AppendEntries`, followers
cut off conflicting entries, and an entry counts as committed only once a majority stores it.
Sequencers, databases and coordination services all rely on exactly these two rules.

## Problem

Implement the two halves of Raft log replication, without timers, elections or a network: the
tests pass messages between a `Leader` and its `Follower`s by hand. Log indexes start at **1**.
Index `0` means "before the first entry" and has term `0`. The types are given, and all their
fields are public (they are the state of Figure 2 in the Raft paper):

```text
pub struct LogEntry { pub term: u64, pub command: String }
pub struct AppendEntries { pub term: u64, pub prev_log_index: u64, pub prev_log_term: u64,
                           pub entries: Vec<LogEntry>, pub leader_commit: u64 }
pub struct AppendReply { pub term: u64, pub success: bool }

pub struct Follower { pub current_term: u64, pub log: Vec<LogEntry>, pub commit_index: u64 }
pub struct Leader { pub term: u64, pub log: Vec<LogEntry>, pub commit_index: u64,
                    pub next_index: Vec<u64>, pub match_index: Vec<u64> }
```

`Leader::new`, `Leader::propose` and `Leader::request_for` are given. `request_for(i)` builds the
request for follower `i` from `next_index[i]`: `prev_log_index = next_index[i] - 1`, its term,
every entry from `next_index[i]` to the end of the log, and `leader_commit = commit_index`.
The leader and its `followers` form a cluster of `followers + 1` nodes. Implement:

```text
impl Follower { pub fn handle_append_entries(&mut self, req: &AppendEntries) -> AppendReply }
impl Leader   { pub fn handle_reply(&mut self, follower: usize, req: &AppendEntries, reply: &AppendReply) }
```

**`Follower::handle_append_entries`**, in this order:

1. `req.term < current_term`: reply `{ term: current_term, success: false }` and change
   nothing.
2. Otherwise set `current_term = req.term`. Every reply below carries `term: current_term`.
3. **Consistency check:** if `prev_log_index > 0`, the log must have an entry at
   `prev_log_index` whose term equals `prev_log_term`. If it does not, reply
   `success: false` without touching the log.
4. **Append:** go through `req.entries`; entry number `j` (from 0) belongs at index
   `prev_log_index + 1 + j`. If the log already has an entry there with the **same term**, keep
   it. If it has an entry with a **different term**, delete that entry and everything after it,
   then append this entry and all the following ones. If the log has no entry there, append.
   **Never delete entries that match**: a delayed or repeated request must not cut off newer
   entries.
5. **Commit:** if `leader_commit > commit_index`, the new `commit_index` is
   `min(leader_commit, prev_log_index + entries.len())`, but it **never decreases**. The
   follower only trusts the entries this request proved to match the leader.
6. Reply `success: true`.

**`Leader::handle_reply`** processes the reply of follower `follower` to request `req`. Replies
carry the leader's own term (stepping down is out of scope).

- On `success`: the follower now matches the leader up to `req.prev_log_index +
  req.entries.len()`. Set `match_index[follower]` to the larger of its current value and that
  index (an old reply must not move it backwards), then `next_index[follower] =
  match_index[follower] + 1`.
- On failure: `next_index[follower] = min(next_index[follower], req.prev_log_index)`, but never
  below `1`. The next request starts one entry earlier.
- Then try to advance `commit_index`: it becomes the **largest** `N > commit_index` such that
  the leader and at least enough followers to make a **majority of the cluster** have
  `match_index >= N` **and `log[N].term == term`** (the entry is from the leader's own term).
  An entry from an older term is never committed by counting replicas. It becomes committed
  when a later entry of the current term does.

## Examples

```text
Follower log [t1 a, t1 b, t1 c], leader (term 2) sends prev=1/t1, entries [t2 x]:
  success, log is now [t1 a, t2 x]       (b and c conflict with the new leader's log)

Follower log [t1 a, t1 b, t1 c], request prev=0, entries [t1 a, t1 b]:
  success, log is still [a, b, c]        (the entries match: nothing is deleted)

Follower log of 5 entries, request prev=2/t1, entries [c], leader_commit=5:
  commit_index = min(5, 2 + 1) = 3

3-node cluster, leader term 3 with log [t1 a, t2 b], follower 0 stores both:
  match_index[0] = 2 but commit_index stays 0   (neither entry is from term 3)
  leader.propose("c") -> index 3 (term 3), follower 0 stores it: commit_index = 3
```

## Constraints

- The consistency check uses `prev_log_index` and `prev_log_term` only. Commands are opaque.
- Indexes fit in `usize`. A follower index passed to the leader is in `0..followers`.
- A request with entries from a stale leader term is rejected by rule 1; the tests do not
  send replies with a higher term to the leader.

## Hints

1. Index `i` of the Raft log is `log[i - 1]` in the `Vec`. Convert once, at the top of the
   function, and the off-by-one errors stay in one place.
2. For the append step, find the first entry that conflicts. Entries before it are kept,
   `log.truncate(position)` removes the conflicting tail and `extend` adds the rest.
3. For the leader, start from the largest candidate `N = log.len()` and go down to
   `commit_index + 1`. The first `N` that satisfies both the majority and the term rule wins.

## Starter code

Write your code in [`src/practice/p0642_raft_log_replication.rs`](../src/practice/p0642_raft_log_replication.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0642
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub term: u64,
    pub command: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppendEntries {
    pub term: u64,
    pub prev_log_index: u64,
    pub prev_log_term: u64,
    pub entries: Vec<LogEntry>,
    pub leader_commit: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppendReply {
    pub term: u64,
    pub success: bool,
}

#[derive(Debug, Default)]
pub struct Follower {
    pub current_term: u64,
    pub log: Vec<LogEntry>,
    pub commit_index: u64,
}

impl Follower {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn handle_append_entries(&mut self, req: &AppendEntries) -> AppendReply {
        todo!("Write your solution here")
    }
}

#[derive(Debug)]
pub struct Leader {
    pub term: u64,
    pub log: Vec<LogEntry>,
    pub commit_index: u64,
    pub next_index: Vec<u64>,
    pub match_index: Vec<u64>,
}

impl Leader {
    /// A new leader of `term` that starts from `log` and has `followers` followers.
    pub fn new(term: u64, log: Vec<LogEntry>, followers: usize) -> Self {
        Self {
            term,
            next_index: vec![log.len() as u64 + 1; followers],
            match_index: vec![0; followers],
            commit_index: 0,
            log,
        }
    }

    /// Appends a client command to the log and returns its index.
    pub fn propose(&mut self, command: &str) -> u64 {
        self.log.push(LogEntry {
            term: self.term,
            command: command.to_string(),
        });
        self.log.len() as u64
    }

    /// The next `AppendEntries` for follower `follower`, based on its `next_index`.
    pub fn request_for(&self, follower: usize) -> AppendEntries {
        let next = self.next_index[follower];
        let prev = next - 1;
        let prev_log_term = match prev {
            0 => 0,
            _ => self.log[prev as usize - 1].term,
        };
        AppendEntries {
            term: self.term,
            prev_log_index: prev,
            prev_log_term,
            entries: self.log[prev as usize..].to_vec(),
            leader_commit: self.commit_index,
        }
    }

    pub fn handle_reply(&mut self, follower: usize, req: &AppendEntries, reply: &AppendReply) {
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

    fn entry(term: u64, command: &str) -> LogEntry {
        LogEntry {
            term,
            command: command.to_string(),
        }
    }

    fn log(entries: &[(u64, &str)]) -> Vec<LogEntry> {
        entries.iter().map(|&(t, c)| entry(t, c)).collect()
    }

    fn request(term: u64, prev: (u64, u64), entries: &[(u64, &str)], commit: u64) -> AppendEntries {
        AppendEntries {
            term,
            prev_log_index: prev.0,
            prev_log_term: prev.1,
            entries: log(entries),
            leader_commit: commit,
        }
    }

    fn follower(current_term: u64, entries: &[(u64, &str)], commit_index: u64) -> Follower {
        Follower {
            current_term,
            log: log(entries),
            commit_index,
        }
    }

    /// Sends requests to `follower` until it accepts one. Returns how many were needed.
    fn replicate(leader: &mut Leader, index: usize, follower: &mut Follower) -> usize {
        for round in 1..=50 {
            let req = leader.request_for(index);
            let reply = follower.handle_append_entries(&req);
            leader.handle_reply(index, &req, &reply);
            if reply.success {
                return round;
            }
        }
        panic!("follower {index} never accepted a request");
    }

    #[test]
    fn follower_appends_the_first_entries() {
        let mut f = Follower::new();
        let reply = f.handle_append_entries(&request(1, (0, 0), &[(1, "a"), (1, "b")], 0));
        assert_eq!(
            reply,
            AppendReply {
                term: 1,
                success: true
            }
        );
        assert_eq!(f.log, log(&[(1, "a"), (1, "b")]));
        assert_eq!(f.current_term, 1);
        assert_eq!(f.commit_index, 0);
    }

    #[test]
    fn follower_rejects_a_stale_term_and_keeps_its_state() {
        let mut f = follower(3, &[(3, "a")], 0);
        let reply = f.handle_append_entries(&request(2, (0, 0), &[(2, "x")], 1));
        assert_eq!(
            reply,
            AppendReply {
                term: 3,
                success: false
            }
        );
        assert_eq!(f.log, log(&[(3, "a")]));
        assert_eq!(f.current_term, 3);
        assert_eq!(f.commit_index, 0);
    }

    #[test]
    fn follower_rejects_a_gap_but_adopts_the_newer_term() {
        let mut f = follower(1, &[(1, "a")], 0);
        let reply = f.handle_append_entries(&request(2, (3, 1), &[(2, "d")], 0));
        assert_eq!(
            reply,
            AppendReply {
                term: 2,
                success: false
            }
        );
        assert_eq!(f.log, log(&[(1, "a")]));
        assert_eq!(f.current_term, 2);
    }

    #[test]
    fn follower_rejects_a_previous_entry_with_another_term() {
        let mut f = follower(1, &[(1, "a"), (1, "b"), (1, "c")], 0);
        let reply = f.handle_append_entries(&request(2, (3, 2), &[(2, "d")], 3));
        assert!(!reply.success);
        assert_eq!(f.log.len(), 3);
        assert_eq!(f.commit_index, 0);
    }

    #[test]
    fn follower_deletes_a_conflicting_suffix() {
        let mut f = follower(1, &[(1, "a"), (1, "b"), (1, "c")], 0);
        let reply = f.handle_append_entries(&request(2, (1, 1), &[(2, "x")], 0));
        assert!(reply.success);
        assert_eq!(f.log, log(&[(1, "a"), (2, "x")]));
    }

    #[test]
    fn follower_does_not_delete_entries_that_already_match() {
        let mut f = follower(1, &[(1, "a"), (1, "b"), (1, "c")], 0);
        let reply = f.handle_append_entries(&request(1, (0, 0), &[(1, "a"), (1, "b")], 0));
        assert!(reply.success);
        assert_eq!(f.log, log(&[(1, "a"), (1, "b"), (1, "c")]));
    }

    #[test]
    fn follower_appends_only_the_new_part_of_an_overlapping_request() {
        let mut f = follower(1, &[(1, "a"), (1, "b")], 0);
        let reply =
            f.handle_append_entries(&request(1, (1, 1), &[(1, "b"), (1, "c"), (1, "d")], 0));
        assert!(reply.success);
        assert_eq!(f.log, log(&[(1, "a"), (1, "b"), (1, "c"), (1, "d")]));
    }

    #[test]
    fn follower_conflict_in_the_middle_of_a_request() {
        let mut f = follower(1, &[(1, "a"), (1, "b"), (1, "c"), (1, "d")], 0);
        let req = request(2, (0, 0), &[(1, "a"), (2, "x"), (2, "y")], 0);
        assert!(f.handle_append_entries(&req).success);
        assert_eq!(f.log, log(&[(1, "a"), (2, "x"), (2, "y")]));
    }

    #[test]
    fn commit_index_stops_at_the_last_entry_of_the_request() {
        let entries = [(1, "a"), (1, "b"), (1, "c"), (1, "d"), (1, "e")];
        let mut f = follower(1, &entries, 0);
        // Entries 4 and 5 were not checked against the leader, so they stay uncommitted.
        assert!(
            f.handle_append_entries(&request(1, (2, 1), &[(1, "c")], 5))
                .success
        );
        assert_eq!(f.commit_index, 3);
        assert!(
            f.handle_append_entries(&request(1, (4, 1), &[(1, "e")], 5))
                .success
        );
        assert_eq!(f.commit_index, 5);
    }

    #[test]
    fn commit_index_never_decreases() {
        let entries = [(1, "a"), (1, "b"), (1, "c"), (1, "d"), (1, "e")];
        let mut f = follower(1, &entries, 4);
        // A small batch from an early position, with a leader_commit above ours.
        assert!(
            f.handle_append_entries(&request(1, (1, 1), &[(1, "b")], 6))
                .success
        );
        assert_eq!(f.commit_index, 4);
    }

    #[test]
    fn heartbeat_advances_commit_up_to_the_verified_prefix() {
        let mut f = follower(1, &[(1, "a"), (1, "b"), (1, "c")], 0);
        assert!(f.handle_append_entries(&request(1, (2, 1), &[], 3)).success);
        assert_eq!(f.commit_index, 2);
        assert!(f.handle_append_entries(&request(1, (3, 1), &[], 3)).success);
        assert_eq!(f.commit_index, 3);
    }

    #[test]
    fn leader_commits_once_a_majority_of_three_stores_the_entry() {
        let mut leader = Leader::new(1, Vec::new(), 2);
        assert_eq!(leader.propose("a"), 1);
        assert_eq!(leader.propose("b"), 2);
        let mut f0 = Follower::new();
        assert_eq!(leader.commit_index, 0);
        assert_eq!(replicate(&mut leader, 0, &mut f0), 1);
        assert_eq!(leader.match_index, vec![2, 0]);
        assert_eq!(leader.next_index, vec![3, 1]);
        assert_eq!(leader.commit_index, 2);
        assert_eq!(f0.log, leader.log);
    }

    #[test]
    fn leader_of_five_nodes_needs_two_followers() {
        let mut leader = Leader::new(1, Vec::new(), 4);
        leader.propose("a");
        let mut followers: Vec<Follower> = (0..4).map(|_| Follower::new()).collect();
        replicate(&mut leader, 2, &mut followers[2]);
        assert_eq!(leader.commit_index, 0);
        replicate(&mut leader, 0, &mut followers[0]);
        assert_eq!(leader.commit_index, 1);
    }

    #[test]
    fn leader_backs_up_until_the_logs_agree() {
        let leader_log = log(&[(1, "a"), (2, "b"), (2, "c"), (3, "d")]);
        let mut leader = Leader::new(3, leader_log.clone(), 2);
        let mut f0 = follower(1, &[(1, "a"), (1, "x"), (1, "y")], 0);
        // prev = 4, 3, 2 are rejected; prev = 1 matches.
        assert_eq!(replicate(&mut leader, 0, &mut f0), 4);
        assert_eq!(f0.log, leader_log);
        assert_eq!(f0.current_term, 3);
        assert_eq!(leader.match_index[0], 4);
        assert_eq!(leader.next_index[0], 5);
        // The leader and follower 0 are a majority, and entry 4 is from term 3.
        assert_eq!(leader.commit_index, 4);
    }

    #[test]
    fn rejections_never_move_next_index_below_one() {
        let mut leader = Leader::new(1, log(&[(1, "a")]), 2);
        let req = request(1, (0, 0), &[(1, "a")], 0);
        let reject = AppendReply {
            term: 1,
            success: false,
        };
        leader.handle_reply(0, &req, &reject);
        assert_eq!(leader.next_index[0], 1);
        leader.handle_reply(0, &req, &reject);
        assert_eq!(leader.next_index[0], 1);
    }

    #[test]
    fn old_entries_are_committed_only_through_an_entry_of_the_current_term() {
        // A new leader of term 3 inherits [t1 a, t2 b] and replicates it to a majority.
        let mut leader = Leader::new(3, log(&[(1, "a"), (2, "b")]), 2);
        let mut f0 = Follower::new();
        replicate(&mut leader, 0, &mut f0);
        assert_eq!(leader.match_index[0], 2);
        assert_eq!(leader.commit_index, 0);

        // Once an entry of term 3 is on a majority, everything before it commits too.
        assert_eq!(leader.propose("c"), 3);
        replicate(&mut leader, 0, &mut f0);
        assert_eq!(leader.commit_index, 3);

        // The next request tells the follower.
        replicate(&mut leader, 0, &mut f0);
        assert_eq!(f0.commit_index, 3);
    }

    #[test]
    fn stale_replies_do_not_move_the_leader_backwards() {
        let mut leader = Leader::new(1, log(&[(1, "a"), (1, "b"), (1, "c")]), 2);
        let mut f0 = Follower::new();
        replicate(&mut leader, 0, &mut f0);
        assert_eq!(leader.match_index[0], 3);

        let old = request(1, (0, 0), &[(1, "a")], 0);
        let ack = AppendReply {
            term: 1,
            success: true,
        };
        leader.handle_reply(0, &old, &ack);
        assert_eq!(leader.match_index[0], 3);
        assert_eq!(leader.next_index[0], 4);

        // A rejection of a request that started later than `next_index` cannot push it forward.
        let old_nack = request(1, (5, 1), &[], 0);
        leader.handle_reply(
            0,
            &old_nack,
            &AppendReply {
                term: 1,
                success: false,
            },
        );
        assert_eq!(leader.next_index[0], 4);
    }

    #[test]
    fn a_three_node_cluster_converges() {
        let mut leader = Leader::new(1, Vec::new(), 2);
        let mut f0 = Follower::new();
        let mut f1 = Follower::new();
        for command in ["open", "deposit 5", "withdraw 2"] {
            leader.propose(command);
        }
        replicate(&mut leader, 0, &mut f0);
        replicate(&mut leader, 1, &mut f1);
        assert_eq!(leader.commit_index, 3);
        // One more round distributes the commit index.
        replicate(&mut leader, 0, &mut f0);
        replicate(&mut leader, 1, &mut f1);
        assert_eq!((f0.commit_index, f1.commit_index), (3, 3));
        assert_eq!(f0.log, leader.log);
        assert_eq!(f1.log, leader.log);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the follower accepts a request only if its log contains the leader's `prev` entry,
then merges the entries, deleting a suffix only at the first real conflict. The leader moves
`next_index` back by one on each rejection until the logs agree, and commits the highest index
that a majority stores, provided that entry belongs to the leader's own term.

**Rust concepts:**
- `Vec::truncate` drops a suffix in place, and `extend(slice.iter().cloned())` appends the
  rest ([`truncate`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.truncate)).
- `Option::is_none_or` expresses "missing or different" in one call
  ([`is_none_or`](https://doc.rust-lang.org/std/option/enum.Option.html#method.is_none_or)).
- Keeping 1-based protocol indexes in `u64` fields and converting with `as usize` at the edge
  avoids mixing two index conventions in the logic.
- `Iterator::rev` on a range finds the largest matching candidate first, so `find` can stop at
  the first success ([`rev`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.rev)).

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub term: u64,
    pub command: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppendEntries {
    pub term: u64,
    pub prev_log_index: u64,
    pub prev_log_term: u64,
    pub entries: Vec<LogEntry>,
    pub leader_commit: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppendReply {
    pub term: u64,
    pub success: bool,
}

#[derive(Debug, Default)]
pub struct Follower {
    pub current_term: u64,
    pub log: Vec<LogEntry>,
    pub commit_index: u64,
}

impl Follower {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn handle_append_entries(&mut self, req: &AppendEntries) -> AppendReply {
        if req.term < self.current_term {
            return AppendReply {
                term: self.current_term,
                success: false,
            };
        }
        self.current_term = req.term;
        let reply = |success| AppendReply {
            term: req.term,
            success,
        };

        let prev = req.prev_log_index as usize;
        if prev > 0
            && self
                .log
                .get(prev - 1)
                .is_none_or(|entry| entry.term != req.prev_log_term)
        {
            return reply(false);
        }

        // Entry `j` of the request belongs at `log[prev + j]` (0-based).
        let first_conflict_or_new = req.entries.iter().enumerate().find(|&(j, entry)| {
            self.log
                .get(prev + j)
                .is_none_or(|existing| existing.term != entry.term)
        });
        if let Some((j, _)) = first_conflict_or_new {
            self.log.truncate(prev + j);
            self.log.extend(req.entries[j..].iter().cloned());
        }

        if req.leader_commit > self.commit_index {
            let last_new = (prev + req.entries.len()) as u64;
            self.commit_index = self.commit_index.max(req.leader_commit.min(last_new));
        }
        reply(true)
    }
}

#[derive(Debug)]
pub struct Leader {
    pub term: u64,
    pub log: Vec<LogEntry>,
    pub commit_index: u64,
    pub next_index: Vec<u64>,
    pub match_index: Vec<u64>,
}

impl Leader {
    /// A new leader of `term` that starts from `log` and has `followers` followers.
    pub fn new(term: u64, log: Vec<LogEntry>, followers: usize) -> Self {
        Self {
            term,
            next_index: vec![log.len() as u64 + 1; followers],
            match_index: vec![0; followers],
            commit_index: 0,
            log,
        }
    }

    /// Appends a client command to the log and returns its index.
    pub fn propose(&mut self, command: &str) -> u64 {
        self.log.push(LogEntry {
            term: self.term,
            command: command.to_string(),
        });
        self.log.len() as u64
    }

    /// The next `AppendEntries` for follower `follower`, based on its `next_index`.
    pub fn request_for(&self, follower: usize) -> AppendEntries {
        let next = self.next_index[follower];
        let prev = next - 1;
        let prev_log_term = match prev {
            0 => 0,
            _ => self.log[prev as usize - 1].term,
        };
        AppendEntries {
            term: self.term,
            prev_log_index: prev,
            prev_log_term,
            entries: self.log[prev as usize..].to_vec(),
            leader_commit: self.commit_index,
        }
    }

    pub fn handle_reply(&mut self, follower: usize, req: &AppendEntries, reply: &AppendReply) {
        if reply.success {
            let matched = req.prev_log_index + req.entries.len() as u64;
            self.match_index[follower] = self.match_index[follower].max(matched);
            self.next_index[follower] = self.match_index[follower] + 1;
        } else {
            self.next_index[follower] = self.next_index[follower].min(req.prev_log_index).max(1);
        }

        let cluster_size = self.match_index.len() + 1;
        let majority = cluster_size / 2 + 1;
        let committable = (self.commit_index + 1..=self.log.len() as u64)
            .rev()
            .find(|&n| {
                let replicas = 1 + self.match_index.iter().filter(|&&m| m >= n).count();
                replicas >= majority && self.log[n as usize - 1].term == self.term
            });
        if let Some(n) = committable {
            self.commit_index = n;
        }
    }
}
```

Full tested solution: [`src/solutions/p0642_raft_log_replication.rs`](../src/solutions/p0642_raft_log_replication.rs)

</details>
