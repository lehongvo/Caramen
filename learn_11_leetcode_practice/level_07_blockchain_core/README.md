# Level 7: Blockchain Core & Cryptography (problems 0601-0650)

> Focus: bytes and wire formats (hex, base58, endianness, varints, framing), SHA-256 and HMAC,
> Schnorr and threshold signatures, Shamir secret sharing, finite fields and Fiat-Shamir transcripts,
> hash-based one-time signatures, Merkle trees and proofs, account and UTXO state transitions, mempool and fee rules,
> fork choice and quorums, write-ahead logs and snapshots, property tests, a mini node.

A blockchain node is a Rust program that must compute the same bytes, hashes and state as every other
node, and must answer bad input with an `Err`. Core-protocol postings describe that work as
networking, consensus and storage where you "make invalid states unrepresentable" ([Matter Labs](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)),
and Solana program roles ask for "state compression, account metering, and program optimization" ([Solana Foundation](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).
This level builds a toy version of such state: a Merkle tree that keeps only its root. All 50
problems are original, use no external crates, and work on data
from real chains: Solana and Bitcoin addresses, transaction ids, Merkle roots, nonces and
blockhashes, EIP-1559 fees, validator stakes and write-ahead logs. Each problem's **Real-world context** section names the job requirement it
trains.

## Prerequisites

- Levels 2, 3 and 4 (ownership, traits and error enums, `Result`, collections and iterators), or
  chapters 1-13 of [The Rust Book](https://doc.rust-lang.org/book/). No threads or async are needed.
- Read [Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html) before
  problem 0601, [10.2](https://doc.rust-lang.org/book/ch10-02-traits.html) before 0630 and
  [chapter 11](https://doc.rust-lang.org/book/ch11-00-testing.html) before 0612.
- Skim [chapter 8](https://doc.rust-lang.org/book/ch08-00-common-collections.html) for `HashMap`
  and `Vec`, and [the integer types](https://doc.rust-lang.org/book/ch03-02-data-types.html), where
  overflow is explained.

## What you will practice

- Bytes and text encodings: hex and base58, `from_le_bytes` and `from_be_bytes`, bit
  shifts and masks: [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648),
  [`u32`](https://doc.rust-lang.org/std/primitive.u32.html),
  [`u64`](https://doc.rust-lang.org/std/primitive.u64.html).
- Parsing untrusted bytes without panics: cursors over `&[u8]`, length-prefixed frames, partial
  reads from a stream: [slice methods](https://doc.rust-lang.org/std/primitive.slice.html),
  [`std::io::Read`](https://doc.rust-lang.org/std/io/trait.Read.html).
- Hashing: SHA-256 written from the standard, hash chains, HMAC:
  [FIPS 180-4](https://csrc.nist.gov/pubs/fips/180-4/upd1/final),
  [RFC 2104](https://www.rfc-editor.org/rfc/rfc2104).
- Signatures and key management: Schnorr signing and why a reused nonce leaks the key, Shamir secret
  sharing, a FROST-style 2-of-3 threshold signature, Winternitz one-time signatures (post-quantum):
  [RFC 9591 (FROST)](https://www.rfc-editor.org/rfc/rfc9591),
  [RFC 8391 (XMSS/WOTS+)](https://www.rfc-editor.org/rfc/rfc8391).
- Zero-knowledge groundwork: arithmetic in the Goldilocks prime field with `u128`, and Fiat-Shamir
  transcripts with domain separation:
  [`u128`](https://doc.rust-lang.org/std/primitive.u128.html),
  [Trail of Bits: Frozen Heart](https://blog.trailofbits.com/2022/04/13/part-1-coordinated-disclosure-of-vulnerabilities-affecting-girault-bulletproofs-and-plonk/).
- Merkle trees: roots, inclusion proofs, domain separation against second-preimage attacks, sparse
  and append-only trees: [RFC 6962](https://www.rfc-editor.org/rfc/rfc6962),
  [Bitcoin paper](https://bitcoin.org/bitcoin.pdf).
- State transitions: account and UTXO models, nonces, checked arithmetic, atomic batches with
  rollback, `Result` with error priority:
  [`checked_add` and friends on `u64`](https://doc.rust-lang.org/std/primitive.u64.html),
  [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html).
- Mempool and fee rules: ordering with `Ord` and `Reverse`, `BinaryHeap`, replace-by-fee, the
  EIP-1559 base fee: [`Ord`](https://doc.rust-lang.org/std/cmp/trait.Ord.html),
  [`BinaryHeap`](https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html),
  [BIP 125](https://github.com/bitcoin/bips/blob/master/bip-0125.mediawiki),
  [EIP-1559](https://eips.ethereum.org/EIPS/eip-1559).
- Consensus and storage: fork choice, finality, stake-weighted quorums, Raft log replication,
  write-ahead logs, LSM trees: [fork choice](https://eth2book.info/latest/part3/forkchoice/),
  [Raft paper](https://raft.github.io/raft.pdf),
  [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html).
- Testing: round-trip and invariant tests with a seeded PRNG that you write yourself:
  [Book chapter 11](https://doc.rust-lang.org/book/ch11-00-testing.html),
  [`proptest`](https://docs.rs/proptest/latest/proptest/), the crate whose loop you rebuild by hand.

## Roadmap

| Problems | Theme |
| -------- | ----- |
| 0601-0609 | Bytes on the wire and first cryptography: hex, Schnorr signatures and nonce reuse, base58, endianness, LEB128, a bounds-checked reader, framing, stream decoding, Goldilocks field arithmetic |
| 0610-0616 | Canonical encoding, secret sharing and hashing: deterministic bytes, Shamir secret sharing, round-trip tests, SHA-256 from scratch, hash chains, HMAC |
| 0617-0624 | Merkle trees and threshold signing: root, proofs, second-preimage defense, 2-of-3 threshold signatures, append-only and sparse trees, Bloom filter |
| 0625-0631 | State and blocks: account and UTXO transfers, nonces, blockhash expiry, state transition function, atomic batches, block validation |
| 0632-0634 | Mempool and fees: fee-rate ordering, replace-by-fee and eviction, EIP-1559 base fee |
| 0635-0642 | Proof transcripts, consensus and networking: Fiat-Shamir transcripts, fork choice, finality and reorgs, leader schedule, 2/3 quorum, hash-based one-time signatures, peer scoring, Raft |
| 0643-0650 | Storage and protocols: write-ahead log, LSM tree, snapshots, multisig, payment channel, bridge, invariant tests, a mini node |

## How to work on a problem

`src/hash.rs` gives every problem except 0613 a ready `crate::hash::sha256`; problem 0613 implements
SHA-256 itself and does not call it.

```bash
cd learn_11_leetcode_practice/level_07_blockchain_core

cargo test practice::p0601      # run the tests for the problem you are solving
cargo test solutions::p0601     # run the tests against the reference solution
```

1. Read the statement in `exercises/` (click a problem in the table below).
2. Write your code in the file with the same name in `src/practice/`: replace each `todo!(...)`. **Do not edit the tests.**
3. Run `cargo test practice::pNNNN` until every test passes.
4. Open the **Answer** section at the bottom of the Markdown file to compare.

## Problems

<!-- PROBLEM_TABLE:START -->

| # | Problem | Difficulty | Topics | Source |
| --- | ------- | ---------- | ------ | ------ |
| 0601 | [Hex Encode and Decode](exercises/p0601_hex_encode_decode.md) | Easy | nibbles, bit shifts, `match` on byte ranges, `as_chunks`, `Result` collection, custom error enums | Original |
| 0602 | [Schnorr Signatures and Nonce Reuse](exercises/p0602_schnorr_sign_and_nonce_reuse.md) | Medium | modular arithmetic through `u128`, Schnorr signatures, nonce reuse, deterministic nonces, `Option` | Original |
| 0603 | [Base58 and Base58Check](exercises/p0603_base58_encode_decode.md) | Medium | big-number base conversion, carry arithmetic, leading-zero rule, checksums, `split_at`, custom error enums | Original |
| 0604 | [Read and Write Integers in Both Byte Orders](exercises/p0604_endian_integers.md) | Medium | endianness, `from_le_bytes` / `from_be_bytes`, `slice::get`, `first_chunk`, `Option`, shifts and folds, fixed binary layouts | Original |
| 0605 | [Variable-Length Integers (Unsigned LEB128)](exercises/p0605_varint_leb128.md) | Medium | 7-bit groups, continuation bit, shifts, `leading_zeros`, canonical encodings, `Result` | Original |
| 0606 | [A Bounds-Checked Byte Reader](exercises/p0606_bounds_checked_reader.md) | Medium | cursor over `&[u8]`, lifetimes in return types, `split_at_checked`, `split_first_chunk`, const generics, all-or-nothing reads, `Result` and `?` | Original |
| 0607 | [Length-Prefixed Frames](exercises/p0607_length_prefixed_framing.md) | Medium | message framing, big-endian length header, `split_first_chunk`, borrowed payloads, size limits, `Result` | Original |
| 0608 | [Decode Frames from a Byte Stream](exercises/p0608_partial_read_decoder.md) | Medium | stream reassembly, partial reads, `Vec::drain`, borrow scopes, `std::io::Read`, `ErrorKind::Interrupted`, error mapping | Original |
| 0609 | [Prime Field Arithmetic (Goldilocks)](exercises/p0609_prime_field_arithmetic.md) | Medium | finite fields, `u128` widening, carry and borrow, operator traits, square-and-multiply, batch inversion | Original |
| 0610 | [Canonical Serialization](exercises/p0610_canonical_serialization.md) | Medium | deterministic encoding, `HashMap` iteration order, length prefixes, little-endian integers, hashing a message | Original |
| 0611 | [Shamir Secret Sharing](exercises/p0611_shamir_secret_sharing.md) | Medium | polynomial evaluation (Horner), Lagrange interpolation, modular arithmetic, error enums, validation order | Original |
| 0612 | [Round-Trip Property Tests](exercises/p0612_roundtrip_property_tests.md) | Medium | property-based testing, seeded PRNG (SplitMix64), generics with closures, shrinking, `decode(encode(x)) == x` | Original |
| 0613 | [SHA-256 from Scratch](exercises/p0613_sha256_from_scratch.md) | Hard | FIPS 180-4, padding, message schedule, compression function, `rotate_right`, wrapping arithmetic, big-endian words | Original |
| 0614 | [Hash-Chained Blocks](exercises/p0614_hash_chained_blocks.md) | Medium | hash chain, struct API design, `&[u8]` encoding, ownership of appended data, `Default` | Original |
| 0615 | [Verify Chain Integrity](exercises/p0615_verify_chain_integrity.md) | Medium | hash-chain validation, error enums with context, `enumerate`, early return, tamper evidence and its limits | Original |
| 0616 | [HMAC-SHA256](exercises/p0616_hmac_sha256.md) | Medium | HMAC construction, block size and key padding, XOR of byte slices, constant-time comparison, building on a hash function | Original |
| 0617 | [Merkle Root](exercises/p0617_merkle_root.md) | Medium | Merkle tree, level-by-level reduction, `chunks`, odd-node duplication, hashing pairs | Original |
| 0618 | [Merkle Proof Generation](exercises/p0618_merkle_proof_generate.md) | Medium | Merkle trees, audit paths, `chunks`, index arithmetic, `Option` | Original |
| 0619 | [Merkle Proof Verification](exercises/p0619_merkle_proof_verify.md) | Medium | Merkle proofs, `Iterator::fold`, bit arithmetic, rejecting malformed input | Original |
| 0620 | [Second-Preimage Defense for Merkle Trees](exercises/p0620_merkle_second_preimage_defense.md) | Medium | domain separation, second-preimage attacks, `Iterator`, byte concatenation | Original |
| 0621 | [Threshold Signing, 2-of-3 (FROST-style)](exercises/p0621_threshold_signing_two_of_three.md) | Hard | threshold Schnorr signatures, Lagrange coefficients, binding factors, identifiable abort, `Option`/`Result`, domain separation | Original |
| 0622 | [Append-Only Merkle Tree with a Root Buffer](exercises/p0622_append_only_concurrent_merkle.md) | Hard | state compression, incremental Merkle tree, `VecDeque` ring buffer, `trailing_ones` | Original |
| 0623 | [Sparse Merkle Tree](exercises/p0623_sparse_merkle_tree.md) | Hard | sparse Merkle trees, const generics, default hashes, non-inclusion proofs, `HashMap` | Original |
| 0624 | [A Log Bloom Filter](exercises/p0624_log_bloom_filter.md) | Medium | Bloom filters, bit manipulation, `u16::from_be_bytes`, event filters, `Iterator::all` and `any` | Original |
| 0625 | [Account-Model Transfers](exercises/p0625_account_model_transfers.md) | Medium | state transitions, nonces, `HashMap`, checked arithmetic, atomic updates, error priority | Original |
| 0626 | [UTXO Coin Selection and Spending](exercises/p0626_utxo_select_and_spend.md) | Medium | UTXO model, coin selection, change outputs, `BTreeMap`, sorting with tie-breakers, validate then mutate | Original |
| 0627 | [Nonce Replay Protection](exercises/p0627_nonce_replay_protection.md) | Medium | replay protection, per-account nonces, chain id, bit sets packed in `u128`, `HashMap` | Original |
| 0628 | [Recent Blockhash Expiry](exercises/p0628_recent_blockhash_expiry.md) | Medium | transaction lifetime, `VecDeque` window, status cache, pruning, error priority | Original |
| 0629 | [The State Transition Function](exercises/p0629_state_transition_function.md) | Medium | pure functions, state transition, enums, `NonZeroU64`, error priority, supply invariant | Original |
| 0630 | [Atomic Batch with Rollback](exercises/p0630_atomic_batch_rollback.md) | Hard | atomic execution, undo log (journal), checkpoints, nested revert, traits, recursion | Original |
| 0631 | [Block Validation Rules](exercises/p0631_block_validation_rules.md) | Hard | block validation, median time past, rule priority, `sort_unstable`, `saturating_add`, `HashMap` | Original |
| 0632 | [Mempool Ordered by Fee Rate](exercises/p0632_mempool_by_fee_priority.md) | Medium | mempool, fee per byte, exact comparison with `u128`, custom `Ord`, `BTreeMap`, greedy block fill | Original |
| 0633 | [Replace-by-Fee and Capacity Eviction](exercises/p0633_replace_by_fee_and_eviction.md) | Hard | mempool policy, replace-by-fee, eviction, descendants, exact integer rate comparison, `partition` | Original |
| 0634 | [EIP-1559 Base Fee](exercises/p0634_eip1559_base_fee.md) | Medium | integer division order, widening to `u128`, saturating arithmetic, `Ordering`, `Option` and `?`, `scan` | Original |
| 0635 | [Fiat-Shamir Transcript](exercises/p0635_fiat_shamir_transcript.md) | Hard | Fiat-Shamir transform, hash transcripts, domain separation, length prefixes, soundness bugs, `Clone` | Original |
| 0636 | [Fork Choice, Longest Chain vs Heaviest Stake](exercises/p0636_fork_choice_rules.md) | Medium | block tree in a `Vec` arena, `HashMap` index, `max_by_key` with `Reverse`, subtree sums, `Result` | Original |
| 0637 | [Finality and Reorg Handling in an Indexer](exercises/p0637_finality_and_reorg.md) | Medium | canonical chain in a `Vec`, `drain`, enums with data, error priority, high-water mark | Original |
| 0638 | [Stake-Weighted Leader Schedule](exercises/p0638_stake_weighted_leader_schedule.md) | Medium | deterministic sampling, `sort_by` with `then_with`, `scan`, `partition_point`, borrowed results with lifetimes, `u128` range reduction | Original |
| 0639 | [Two-Thirds Stake Quorum](exercises/p0639_two_thirds_vote_quorum.md) | Medium | stake-weighted voting, `u128` threshold math, `HashMap` entry API, enum results, one vote per validator | Original |
| 0640 | [Winternitz One-Time Signatures](exercises/p0640_winternitz_one_time_signature.md) | Hard | hash chains, Winternitz parameter `w = 16`, checksum digits, stateful signers, `BTreeSet::insert`, error enums | Original |
| 0641 | [Gossip Seen-Cache and Peer Scoring](exercises/p0641_seen_cache_and_peer_scoring.md) | Hard | bounded cache with TTL, `HashMap` + `VecDeque`, `FnOnce` closures, state machine rules, deterministic time | Original |
| 0642 | [Raft Log Replication](exercises/p0642_raft_log_replication.md) | Hard | replicated log, `AppendEntries`, conflict truncation, majority commit, current-term rule, `Vec::truncate` | Original |
| 0643 | [A Key-Value Store with a Write-Ahead Log](exercises/p0643_kv_store_with_wal.md) | Medium | write-ahead log, crash recovery, torn writes, checksums, `BTreeMap`, `Result` | Original |
| 0644 | [Memtable, Flush and Compaction](exercises/p0644_memtable_flush_and_compaction.md) | Medium | LSM tree, sorted runs, tombstones, two-way merge, binary search, `BTreeMap` | Original |
| 0645 | [State Snapshot and Restore](exercises/p0645_state_snapshot_restore.md) | Medium | snapshots, log replay, canonical encoding, SHA-256 digests, untrusted input, `Result` | Original |
| 0646 | [M-of-N Multisig Approvals](exercises/p0646_m_of_n_multisig.md) | Medium | traits, generic bounds, `BTreeSet`, domain-separated hashing, replay protection, error priority | Original |
| 0647 | [Payment Channel, Latest State Wins](exercises/p0647_payment_channel_latest_state.md) | Medium | state channels, nonces, conservation of funds, dispute windows, `checked_add`, error priority | Original |
| 0648 | [Bridge Message Verification](exercises/p0648_bridge_message_verification.md) | Medium | Merkle inclusion proofs, domain separation, replay protection, `BTreeSet`, error priority | Original |
| 0649 | [Ledger Invariant Tests](exercises/p0649_ledger_invariant_tests.md) | Medium | property-based testing, invariants, shrinking, traits and generics, closures, `Result` | Original |
| 0650 | [A Mini Blockchain Node](exercises/p0650_mini_blockchain_node.md) | Hard | state transitions, mempool, fee ordering, block validation, fork choice, reorgs, `BTreeMap`, atomic updates | Original |

<!-- PROBLEM_TABLE:END -->
