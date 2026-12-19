# Problem 1029: Block Cache Proxy Take-Home

- **Difficulty:** Hard
- **Topics:** LRU cache, cache invalidation, reorg window, async trait with `impl Future`, `Arc<Mutex<_>>` without holding a guard across `.await`, Axum `Path`, `tower` `oneshot` tests
- **Source:** Original · [`eth_getBlockByNumber` (JSON-RPC)](https://ethereum.org/en/developers/docs/apis/json-rpc/#eth-getblockbynumber), [`axum::extract::Path`](https://docs.rs/axum/latest/axum/extract/struct.Path.html), [Cloudflare Ethereum Gateway](https://developers.cloudflare.com/distributed-web/ethereum-gateway/interacting-with-the-eth-gateway/)

## Real-world context

**From interviews:** a take-home asks for a caching proxy in front of `eth_getBlockByNumber`, exposed as REST routes, with an LRU cache and a decision about what to do with the last ~20 blocks of the chain, which can change in a reorg ([ethereum-proxy take-home](https://github.com/miscoler/ethereum-proxy)).

Wallet backends and indexers sit behind a node provider with request quotas, so a cache in front of it saves money. A cache that remembers a block that was later reorged out serves wrong data without any error, which is why deciding what is safe to cache is the heart of this round.

**Time box:** 2 hours.

## Problem

Build the proxy core and its REST front. The upstream node is a trait so that tests can script
it; it has one method that mirrors `eth_getBlockByNumber`:

```text
pub enum BlockId { Latest, Number(u64) }
pub trait BlockSource: Send + Sync + 'static {
    fn get_block(&self, id: BlockId)
        -> impl Future<Output = Result<Option<Block>, UpstreamError>> + Send;
}
```

`Ok(None)` means the node does not know that block. `Block { number, hash, parent_hash,
transactions }` and `Transaction { hash, from, to, value }` are given (hashes are `0x` hex
strings).

You write three things:

```text
pub struct LruCache<K, V>   // new(capacity), get, peek, put, remove, retain, len, is_empty
pub struct CachingProxy<S>  // new(source: Arc<S>, capacity: usize), block(id), cached_blocks()
pub fn app<S: BlockSource>(proxy: Arc<CachingProxy<S>>) -> Router
```

**`LruCache<K, V>`** (`K: Hash + Eq + Clone`):

- `get(&mut self, &K) -> Option<&V>` marks the entry as most recently used; `peek(&self, &K)`
  does not.
- `put(&mut self, K, V)` inserts or replaces (and then the entry is the most recently used).
  When a **new** key would exceed the capacity, the least recently used entry is dropped first.
  Capacity `0` stores nothing.
- `remove(&mut self, &K) -> Option<V>`, `retain(&mut self, impl FnMut(&K, &V) -> bool)` (removes
  the entries for which the closure returns `false`), `len`, `is_empty`.
- All operations are `O(log n)` or better except `retain`, which is `O(n)`.

**`CachingProxy::block(id) -> Result<Option<Arc<Block>>, UpstreamError>`:**

1. `BlockId::Latest` always asks upstream and the answer is **never cached**.
2. `BlockId::Number(n)`: a cache hit is returned without calling upstream. On a miss it
   asks upstream for block `n`. If upstream says `Ok(None)` or an error, that is returned and
   nothing is cached. Otherwise it asks upstream for `Latest` to learn the head. Block `n` is
   **settled** when `n + 20 <= head.number` (`SETTLED_DEPTH = 20`); only settled blocks are
   cached. If the head lookup fails or returns `None`, block `n` is still returned but not
   cached.
3. **Reorg invalidation.** Every block `b` that comes back from upstream (a miss, or a head
   lookup, or a `Latest` request) is compared with the cache. Let `from` be the smallest of:
   `b.number` if a cached block with that number has a different hash; `b.number - 1` if a
   cached block with that number has a hash different from `b.parent_hash`; and, when `b`
   came from a `Latest` lookup, `b.number + 1` (nothing above the head can be valid). Every cached
   block with `number >= from` is dropped. Use `peek`, not `get`, for these comparisons.
   With no mismatch nothing is dropped.
4. `cached_blocks()` returns the number of cached blocks.

**The REST front.** `GET /block/{block}/txs/{tx}`:

- `{block}` is `latest` or a decimal number (digits only); anything else is **400**
  `{"error":"invalid block"}`.
- `{tx}` is a decimal index (digits only) or a hash that starts with `0x`; anything else is
  **400** `{"error":"invalid transaction"}`. The block is validated first. Hashes are compared
  ignoring ASCII case.
- Success is **200** with the transaction as JSON: `{"hash":..,"from":..,"to":..,"value":..}`
  (`to` is `null` for a contract creation).
- Upstream error: **502** `{"error":"upstream unavailable"}`. Unknown block: **404**
  `{"error":"block not found"}`. Index out of range or hash not in the block: **404**
  `{"error":"transaction not found"}`.

## Examples

```text
head = 100, SETTLED_DEPTH = 20
  block(Number(80))   -> upstream asked for 80 and for Latest; 80 + 20 <= 100, so cached
  block(Number(80))   -> served from the cache, upstream not called
  block(Number(81))   -> not cached (81 + 20 > 100): every request calls upstream

cache holds 50 and 51 (fork A); upstream reorgs after 50 and now serves 51', 52', ...
  block(Number(52))   -> 52' has parent_hash = hash(51'), the cache holds hash(51) -> drop 51+
                         block 50 stays cached

GET /block/latest/txs/0            -> 200 the first transaction of the head block
GET /block/0x10/txs/0              -> 400 {"error":"invalid block"}
GET /block/80/txs/0xABC..          -> 200 if some transaction hash equals 0xabc.. ignoring case
GET /block/80/txs/9                -> 404 {"error":"transaction not found"} (only 3 transactions)
```

## Constraints

- Never hold a `std::sync::Mutex` guard across an `.await`.
- Concurrent misses for the same block may both call upstream; deduplicating them is a
  follow-up, not a requirement.
- No network: tests use a scripted `BlockSource` and `tower::ServiceExt::oneshot`.
- `SETTLED_DEPTH` is 20; the capacity is a constructor argument.

## What reviewers look for

- **Tests:** the LRU alone (order, replace, capacity 0), the settled boundary (`n + 20 == head`
  cached, one block higher not), `latest` freshness, an upstream failure that is not cached,
  a reorg that drops stale entries, and the REST error codes.
- **Error handling:** upstream failures become 502 and are never cached; a failed head lookup
  degrades to "serve, do not cache"; no `unwrap` on request data.
- **README trade-offs:** why 20 blocks (the assumption behind it and what happens on a deeper
  reorg), the cost of the extra `Latest` call on each miss, why an LRU and what its capacity
  means in bytes, and what you would add for production (metrics, TTL on the head, request
  coalescing, graceful shutdown).

## Follow-ups

1. Ten clients ask for the same uncached block at once. How many upstream calls happen now,
   and how would you make it one (single-flight)?
2. The invalidation only compares a block with its direct parent. Which stale entries can
   survive a reorg, and how would you remove them (walk back until the hashes agree)?
3. Ethereum has finalized and safe block tags. How would using `finalized` instead of "head
   minus 20" change the cache rules?

## Hints

1. LRU: a `HashMap<K, (V, tick)>` plus a `BTreeMap<tick, K>`; the smallest tick is the
   least recently used key (`BTreeMap::pop_first`). Every use gives the entry a new tick.
2. Put the cache behind a `Mutex` and keep each lock inside a short synchronous block, so no
   guard is alive at an `.await`.
3. Write one private `observe(&self, block, from_latest)` that does the invalidation and call
   it for every block upstream returns.

## Starter code

Write your code in [`src/practice/p1029_block_cache_proxy_take_home.rs`](../src/practice/p1029_block_cache_proxy_take_home.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1029
```

```rust
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// A block is settled (safe to cache) when it is at least this many blocks below the head.
pub const SETTLED_DEPTH: u64 = 20;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transaction {
    pub hash: String,
    pub from: String,
    pub to: Option<String>,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub number: u64,
    pub hash: String,
    pub parent_hash: String,
    pub transactions: Vec<Transaction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockId {
    Latest,
    Number(u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpstreamError(pub String);

pub trait BlockSource: Send + Sync + 'static {
    fn get_block(
        &self,
        id: BlockId,
    ) -> impl Future<Output = Result<Option<Block>, UpstreamError>> + Send;
}

pub struct LruCache<K, V> {
    entries: HashMap<K, (V, u64)>,
}

impl<K: Hash + Eq + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> usize {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns the value and marks it as the most recently used.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        todo!("Write your solution here")
    }

    /// Returns the value without changing the recency order.
    pub fn peek(&self, key: &K) -> Option<&V> {
        todo!("Write your solution here")
    }

    pub fn put(&mut self, key: K, value: V) {
        todo!("Write your solution here")
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        todo!("Write your solution here")
    }

    /// Keeps only the entries for which `keep` returns true.
    pub fn retain(&mut self, mut keep: impl FnMut(&K, &V) -> bool) {
        todo!("Write your solution here")
    }
}

pub struct CachingProxy<S: BlockSource> {
    source: Arc<S>,
}

impl<S: BlockSource> CachingProxy<S> {
    pub fn new(source: Arc<S>, capacity: usize) -> Self {
        todo!("Write your solution here")
    }

    pub fn cached_blocks(&self) -> usize {
        todo!("Write your solution here")
    }

    pub async fn block(&self, id: BlockId) -> Result<Option<Arc<Block>>, UpstreamError> {
        todo!("Write your solution here")
    }
}

pub fn app<S: BlockSource>(proxy: Arc<CachingProxy<S>>) -> Router {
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
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use serde_json::Value;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use tower::ServiceExt;

    fn block_hash(number: u64, fork: u8) -> String {
        format!("0x{fork:02x}{number:062x}")
    }

    fn tx_hash(number: u64, index: usize) -> String {
        format!("0xaa{number:060x}{index:04x}")
    }

    /// Blocks `from..=to`. Blocks above `fork_at` belong to fork `fork`, the others to fork 0, and
    /// every block's `parent_hash` points at the previous block of the same chain.
    fn chain(from: u64, to: u64, fork_at: u64, fork: u8) -> Vec<Block> {
        let fork_of = |number: u64| if number > fork_at { fork } else { 0 };
        (from..=to)
            .map(|number| Block {
                number,
                hash: block_hash(number, fork_of(number)),
                parent_hash: block_hash(number.wrapping_sub(1), fork_of(number.wrapping_sub(1))),
                transactions: (0..3)
                    .map(|index| Transaction {
                        hash: tx_hash(number, index),
                        from: format!("0xfrom{index}"),
                        to: (index != 2).then(|| format!("0xto{index}")),
                        value: format!("0x{:x}", number * 10 + index as u64),
                    })
                    .collect(),
            })
            .collect()
    }

    #[derive(Default)]
    struct FakeNode {
        blocks: Mutex<Vec<Block>>,
        latest_calls: AtomicUsize,
        number_calls: AtomicUsize,
        fail_all: AtomicBool,
        fail_latest: AtomicBool,
    }

    impl FakeNode {
        fn with_chain(blocks: Vec<Block>) -> Arc<Self> {
            let node = Arc::new(FakeNode::default());
            node.set_chain(blocks);
            node
        }

        fn set_chain(&self, blocks: Vec<Block>) {
            *self.blocks.lock().unwrap() = blocks;
        }

        fn calls(&self) -> (usize, usize) {
            (
                self.latest_calls.load(Ordering::SeqCst),
                self.number_calls.load(Ordering::SeqCst),
            )
        }
    }

    impl BlockSource for FakeNode {
        async fn get_block(&self, id: BlockId) -> Result<Option<Block>, UpstreamError> {
            match id {
                BlockId::Latest => self.latest_calls.fetch_add(1, Ordering::SeqCst),
                BlockId::Number(_) => self.number_calls.fetch_add(1, Ordering::SeqCst),
            };
            if self.fail_all.load(Ordering::SeqCst)
                || (id == BlockId::Latest && self.fail_latest.load(Ordering::SeqCst))
            {
                return Err(UpstreamError("503 from the node".into()));
            }
            let blocks = self.blocks.lock().unwrap();
            Ok(match id {
                BlockId::Latest => blocks.last().cloned(),
                BlockId::Number(number) => {
                    blocks.iter().find(|block| block.number == number).cloned()
                }
            })
        }
    }

    fn proxy_over(node: &Arc<FakeNode>, capacity: usize) -> CachingProxy<FakeNode> {
        CachingProxy::new(Arc::clone(node), capacity)
    }

    async fn number(proxy: &CachingProxy<FakeNode>, n: u64) -> Arc<Block> {
        proxy.block(BlockId::Number(n)).await.unwrap().unwrap()
    }

    // ---- LruCache ----

    #[test]
    fn lru_drops_the_least_recently_used_entry() {
        let mut cache = LruCache::new(2);
        cache.put("a", 1);
        cache.put("b", 2);
        assert_eq!(cache.get(&"a"), Some(&1)); // a is now newer than b
        cache.put("c", 3);
        assert_eq!(cache.get(&"b"), None);
        assert_eq!(cache.get(&"a"), Some(&1));
        assert_eq!(cache.get(&"c"), Some(&3));
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn lru_put_on_an_existing_key_replaces_and_refreshes_it() {
        let mut cache = LruCache::new(2);
        cache.put(1, "one");
        cache.put(2, "two");
        cache.put(1, "uno"); // replaces, and 1 is newest; no eviction
        assert_eq!(cache.len(), 2);
        cache.put(3, "three"); // evicts 2, not 1
        assert_eq!(cache.peek(&1), Some(&"uno"));
        assert_eq!(cache.peek(&2), None);
        assert_eq!(cache.peek(&3), Some(&"three"));
    }

    #[test]
    fn lru_peek_does_not_refresh() {
        let mut cache = LruCache::new(2);
        cache.put(1, 'a');
        cache.put(2, 'b');
        assert_eq!(cache.peek(&1), Some(&'a'));
        cache.put(3, 'c'); // 1 is still the oldest
        assert_eq!(cache.peek(&1), None);
        assert_eq!(cache.peek(&2), Some(&'b'));
    }

    #[test]
    fn lru_with_capacity_zero_stores_nothing() {
        let mut cache = LruCache::new(0);
        cache.put(1, 1);
        assert!(cache.is_empty());
        assert_eq!(cache.get(&1), None);
    }

    #[test]
    fn lru_remove_and_retain() {
        let mut cache = LruCache::new(5);
        for n in 1..=5 {
            cache.put(n, n * 10);
        }
        assert_eq!(cache.remove(&2), Some(20));
        assert_eq!(cache.remove(&2), None);
        cache.retain(|key, value| key % 2 == 1 && *value > 10);
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.peek(&3), Some(&30));
        assert_eq!(cache.peek(&5), Some(&50));
        // Removed entries free their slots and their recency bookkeeping.
        for n in 6..=8 {
            cache.put(n, n);
        }
        assert_eq!(cache.len(), 5);
        cache.put(9, 9); // evicts 3, the oldest survivor
        assert_eq!(cache.peek(&3), None);
        assert_eq!(cache.peek(&5), Some(&50));
    }

    // ---- CachingProxy ----

    #[tokio::test]
    async fn a_settled_block_is_fetched_once_and_then_served_from_the_cache() {
        let node = FakeNode::with_chain(chain(0, 100, 0, 0));
        let proxy = proxy_over(&node, 10);
        let first = number(&proxy, 50).await;
        assert_eq!(first.number, 50);
        assert_eq!(node.calls(), (1, 1)); // the head lookup and the block
        let second = number(&proxy, 50).await;
        assert_eq!(second, first);
        assert_eq!(node.calls(), (1, 1));
        assert_eq!(proxy.cached_blocks(), 1);
    }

    #[tokio::test]
    async fn the_settled_boundary_is_head_minus_twenty() {
        let node = FakeNode::with_chain(chain(0, 100, 0, 0));
        let proxy = proxy_over(&node, 10);
        number(&proxy, 80).await; // 80 + 20 <= 100
        number(&proxy, 81).await; // 81 + 20 > 100
        number(&proxy, 100).await;
        assert_eq!(proxy.cached_blocks(), 1);
        let (_, before) = node.calls();
        number(&proxy, 80).await;
        assert_eq!(node.calls().1, before, "block 80 is a cache hit");
        number(&proxy, 81).await;
        assert_eq!(node.calls().1, before + 1, "block 81 goes upstream again");
    }

    #[tokio::test]
    async fn latest_is_never_cached_and_follows_the_head() {
        let node = FakeNode::with_chain(chain(0, 100, 0, 0));
        let proxy = proxy_over(&node, 10);
        let head = proxy.block(BlockId::Latest).await.unwrap().unwrap();
        assert_eq!(head.number, 100);
        assert_eq!(proxy.cached_blocks(), 0);
        node.set_chain(chain(0, 101, 0, 0));
        let head = proxy.block(BlockId::Latest).await.unwrap().unwrap();
        assert_eq!(head.number, 101);
        assert_eq!(node.calls(), (2, 0));
        assert_eq!(proxy.cached_blocks(), 0);
    }

    #[tokio::test]
    async fn unknown_blocks_and_upstream_errors_are_not_cached() {
        let node = FakeNode::with_chain(chain(0, 100, 0, 0));
        let proxy = proxy_over(&node, 10);
        assert_eq!(proxy.block(BlockId::Number(500)).await, Ok(None));
        assert_eq!(proxy.cached_blocks(), 0);

        node.fail_all.store(true, Ordering::SeqCst);
        assert_eq!(
            proxy.block(BlockId::Number(10)).await,
            Err(UpstreamError("503 from the node".into()))
        );
        assert!(proxy.block(BlockId::Latest).await.is_err());
        assert_eq!(proxy.cached_blocks(), 0);

        node.fail_all.store(false, Ordering::SeqCst);
        assert_eq!(number(&proxy, 10).await.number, 10);
        assert_eq!(proxy.cached_blocks(), 1);
    }

    #[tokio::test]
    async fn a_failed_head_lookup_still_serves_the_block_but_does_not_cache_it() {
        let node = FakeNode::with_chain(chain(0, 100, 0, 0));
        node.fail_latest.store(true, Ordering::SeqCst);
        let proxy = proxy_over(&node, 10);
        assert_eq!(number(&proxy, 10).await.number, 10);
        assert_eq!(proxy.cached_blocks(), 0);
        node.fail_latest.store(false, Ordering::SeqCst);
        number(&proxy, 10).await;
        assert_eq!(proxy.cached_blocks(), 1);
    }

    #[tokio::test]
    async fn the_lru_capacity_applies_to_cached_blocks() {
        let node = FakeNode::with_chain(chain(0, 100, 0, 0));
        let proxy = proxy_over(&node, 2);
        number(&proxy, 1).await;
        number(&proxy, 2).await;
        number(&proxy, 1).await; // hit: block 1 is newer than block 2
        number(&proxy, 3).await; // evicts block 2
        assert_eq!(proxy.cached_blocks(), 2);
        let (_, before) = node.calls();
        number(&proxy, 1).await;
        assert_eq!(node.calls().1, before, "block 1 survived");
        number(&proxy, 2).await;
        assert_eq!(node.calls().1, before + 1, "block 2 was evicted");
    }

    #[tokio::test]
    async fn a_parent_hash_mismatch_drops_the_stale_blocks_and_keeps_the_valid_ones() {
        let node = FakeNode::with_chain(chain(0, 120, 0, 0));
        let proxy = proxy_over(&node, 10);
        for n in [50, 51, 52] {
            number(&proxy, n).await;
        }
        assert_eq!(proxy.cached_blocks(), 3);

        // The chain is reorged after block 50: blocks 51.. now belong to fork 1.
        node.set_chain(chain(0, 121, 50, 1));
        let fresh = number(&proxy, 53).await;
        assert_eq!(fresh.hash, block_hash(53, 1));
        // Block 52 (fork 0) is not the parent of 53 (fork 1): 52 and everything above is gone.
        let (_, before) = node.calls();
        let again = number(&proxy, 52).await;
        assert_eq!(again.hash, block_hash(52, 1));
        assert_eq!(node.calls().1, before + 1, "block 52 was refetched");
        // Block 50 is below the fork and stays cached.
        number(&proxy, 50).await;
        assert_eq!(node.calls().1, before + 1);
    }

    #[tokio::test]
    async fn a_head_that_moves_backwards_drops_what_is_above_it() {
        let node = FakeNode::with_chain(chain(0, 120, 0, 0));
        let proxy = proxy_over(&node, 10);
        number(&proxy, 40).await;
        number(&proxy, 60).await;
        assert_eq!(proxy.cached_blocks(), 2);

        // A reorg to a shorter chain whose head is block 55 on a new fork.
        node.set_chain(chain(0, 55, 54, 1));
        let head = proxy.block(BlockId::Latest).await.unwrap().unwrap();
        assert_eq!(head.number, 55);
        let (_, before) = node.calls();
        number(&proxy, 40).await;
        assert_eq!(node.calls().1, before, "block 40 is still valid");
        assert_eq!(
            proxy.cached_blocks(),
            1,
            "block 60 cannot exist above head 55"
        );
    }

    #[tokio::test]
    async fn a_new_hash_at_a_cached_height_drops_that_block() {
        let node = FakeNode::with_chain(chain(0, 120, 0, 0));
        let proxy = proxy_over(&node, 10);
        number(&proxy, 70).await;
        // The head is now block 70 itself, on another fork.
        node.set_chain(chain(0, 70, 69, 1));
        let head = proxy.block(BlockId::Latest).await.unwrap().unwrap();
        assert_eq!(head.hash, block_hash(70, 1));
        assert_eq!(proxy.cached_blocks(), 0);
    }

    // ---- REST ----

    async fn send(router: &Router, uri: &str) -> (StatusCode, Value) {
        let request = Request::get(uri).body(Body::empty()).unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, value)
    }

    fn rest_over(node: &Arc<FakeNode>) -> Router {
        app(Arc::new(proxy_over(node, 10)))
    }

    #[tokio::test]
    async fn rest_returns_a_transaction_by_index_by_hash_and_from_latest() {
        let node = FakeNode::with_chain(chain(0, 100, 0, 0));
        let router = rest_over(&node);

        let (status, body) = send(&router, "/block/80/txs/1").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            body,
            json!({ "hash": tx_hash(80, 1), "from": "0xfrom1", "to": "0xto1", "value": "0x321" })
        );

        let upper = tx_hash(80, 2).to_ascii_uppercase().replace("0X", "0x");
        let (status, body) = send(&router, &format!("/block/80/txs/{upper}")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["hash"], json!(tx_hash(80, 2)));
        assert_eq!(body["to"], Value::Null);

        let (status, body) = send(&router, "/block/latest/txs/0").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["hash"], json!(tx_hash(100, 0)));
    }

    #[tokio::test]
    async fn rest_uses_the_cache_for_repeated_requests() {
        let node = FakeNode::with_chain(chain(0, 100, 0, 0));
        let router = rest_over(&node);
        for _ in 0..3 {
            let (status, _) = send(&router, "/block/30/txs/0").await;
            assert_eq!(status, StatusCode::OK);
        }
        assert_eq!(node.calls(), (1, 1));
    }

    #[tokio::test]
    async fn rest_errors_have_the_documented_codes() {
        let node = FakeNode::with_chain(chain(0, 100, 0, 0));
        let router = rest_over(&node);
        let cases = [
            (
                "/block/0x10/txs/0",
                StatusCode::BAD_REQUEST,
                "invalid block",
            ),
            ("/block/-1/txs/0", StatusCode::BAD_REQUEST, "invalid block"),
            ("/block/+5/txs/0", StatusCode::BAD_REQUEST, "invalid block"),
            (
                "/block/pending/txs/0",
                StatusCode::BAD_REQUEST,
                "invalid block",
            ),
            (
                "/block/80/txs/abc",
                StatusCode::BAD_REQUEST,
                "invalid transaction",
            ),
            (
                "/block/80/txs/-1",
                StatusCode::BAD_REQUEST,
                "invalid transaction",
            ),
            ("/block/x/txs/y", StatusCode::BAD_REQUEST, "invalid block"),
            ("/block/500/txs/0", StatusCode::NOT_FOUND, "block not found"),
            (
                "/block/80/txs/3",
                StatusCode::NOT_FOUND,
                "transaction not found",
            ),
            (
                "/block/80/txs/99999999999999999999999",
                StatusCode::NOT_FOUND,
                "transaction not found",
            ),
            (
                "/block/80/txs/0xdead",
                StatusCode::NOT_FOUND,
                "transaction not found",
            ),
        ];
        for (uri, status, message) in cases {
            let (got, body) = send(&router, uri).await;
            assert_eq!(got, status, "{uri}");
            assert_eq!(body, json!({ "error": message }), "{uri}");
        }

        node.fail_all.store(true, Ordering::SeqCst);
        let (status, body) = send(&router, "/block/81/txs/0").await;
        assert_eq!(status, StatusCode::BAD_GATEWAY);
        assert_eq!(body, json!({ "error": "upstream unavailable" }));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `LruCache` keeps a use counter ("tick") per entry and an ordered map from tick to
key; the first element of the map is the victim. `CachingProxy::block` is a short pipeline:
cache lookup, upstream fetch, `observe` (invalidate on mismatch), head lookup, settle check,
insert. The Axum handler parses the two path segments, calls the proxy and picks the
transaction.

**Complexity:** LRU `get`/`put`/`remove` are `O(log n)`; `retain` is `O(n)`.

**Rust concepts:**
- A trait method returning `impl Future<Output = ..> + Send` is usable with generics and can
  be implemented with a plain `async fn` ([async fn in traits](https://doc.rust-lang.org/reference/items/traits.html)).
- A `std::sync::Mutex` guard is not `Send`; scoping each lock in a helper keeps the proxy
  future `Send`, which Axum requires of handlers
  ([`Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html)).
- `BTreeMap::pop_first` removes the smallest key in `O(log n)`
  ([`pop_first`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.pop_first)).
- `Arc<Block>` lets the cache and the callers share one block without cloning its
  transactions.

```rust
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// A block is settled (safe to cache) when it is at least this many blocks below the head.
pub const SETTLED_DEPTH: u64 = 20;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transaction {
    pub hash: String,
    pub from: String,
    pub to: Option<String>,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub number: u64,
    pub hash: String,
    pub parent_hash: String,
    pub transactions: Vec<Transaction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockId {
    Latest,
    Number(u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpstreamError(pub String);

pub trait BlockSource: Send + Sync + 'static {
    fn get_block(
        &self,
        id: BlockId,
    ) -> impl Future<Output = Result<Option<Block>, UpstreamError>> + Send;
}

pub struct LruCache<K, V> {
    entries: HashMap<K, (V, u64)>,
    capacity: usize,
    /// Use tick -> key. The smallest tick is the least recently used entry.
    order: BTreeMap<u64, K>,
    next_tick: u64,
}

impl<K: Hash + Eq + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        LruCache {
            entries: HashMap::new(),
            capacity,
            order: BTreeMap::new(),
            next_tick: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns the value and marks it as the most recently used.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let (value, tick) = self.entries.get_mut(key)?;
        self.order.remove(tick);
        *tick = self.next_tick;
        self.order.insert(self.next_tick, key.clone());
        self.next_tick += 1;
        Some(&*value)
    }

    /// Returns the value without changing the recency order.
    pub fn peek(&self, key: &K) -> Option<&V> {
        self.entries.get(key).map(|(value, _)| value)
    }

    pub fn put(&mut self, key: K, value: V) {
        if self.capacity == 0 {
            return;
        }
        self.remove(&key);
        while self.entries.len() >= self.capacity {
            let Some((_, oldest)) = self.order.pop_first() else {
                break;
            };
            self.entries.remove(&oldest);
        }
        self.order.insert(self.next_tick, key.clone());
        self.entries.insert(key, (value, self.next_tick));
        self.next_tick += 1;
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let (value, tick) = self.entries.remove(key)?;
        self.order.remove(&tick);
        Some(value)
    }

    /// Keeps only the entries for which `keep` returns true.
    pub fn retain(&mut self, mut keep: impl FnMut(&K, &V) -> bool) {
        let doomed: Vec<K> = self
            .entries
            .iter()
            .filter(|(key, (value, _))| !keep(key, value))
            .map(|(key, _)| key.clone())
            .collect();
        for key in doomed {
            self.remove(&key);
        }
    }
}

pub struct CachingProxy<S: BlockSource> {
    source: Arc<S>,
    cache: Mutex<LruCache<u64, Arc<Block>>>,
}

impl<S: BlockSource> CachingProxy<S> {
    pub fn new(source: Arc<S>, capacity: usize) -> Self {
        CachingProxy {
            source,
            cache: Mutex::new(LruCache::new(capacity)),
        }
    }

    pub fn cached_blocks(&self) -> usize {
        self.lock().len()
    }

    pub async fn block(&self, id: BlockId) -> Result<Option<Arc<Block>>, UpstreamError> {
        let number = match id {
            BlockId::Latest => {
                let latest = self.source.get_block(BlockId::Latest).await?;
                return Ok(latest.map(|block| {
                    self.observe(&block, true);
                    Arc::new(block)
                }));
            }
            BlockId::Number(number) => number,
        };
        if let Some(hit) = self.lock().get(&number) {
            return Ok(Some(Arc::clone(hit)));
        }
        let Some(block) = self.source.get_block(id).await? else {
            return Ok(None);
        };
        self.observe(&block, false);
        let block = Arc::new(block);
        // The head decides whether the block is deep enough. If it cannot be read, serve the
        // block anyway but do not cache it.
        if let Ok(Some(head)) = self.source.get_block(BlockId::Latest).await {
            self.observe(&head, true);
            if number.saturating_add(SETTLED_DEPTH) <= head.number {
                self.lock().put(number, Arc::clone(&block));
            }
        }
        Ok(Some(block))
    }

    fn lock(&self) -> MutexGuard<'_, LruCache<u64, Arc<Block>>> {
        // A poisoned lock only means another request panicked; the cache is still usable.
        self.cache.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Drops the cached blocks that a block coming from upstream proves stale.
    fn observe(&self, block: &Block, from_latest: bool) {
        let mut cache = self.lock();
        // `u64::MAX` means "nothing to drop".
        let mut from = u64::MAX;
        if from_latest {
            from = block.number.saturating_add(1);
        }
        if cache
            .peek(&block.number)
            .is_some_and(|cached| cached.hash != block.hash)
        {
            from = from.min(block.number);
        }
        if let Some(parent) = block.number.checked_sub(1)
            && cache
                .peek(&parent)
                .is_some_and(|cached| cached.hash != block.parent_hash)
        {
            from = from.min(parent);
        }
        if from != u64::MAX {
            cache.retain(|number, _| *number < from);
        }
    }
}

struct ApiError(StatusCode, &'static str);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}

enum TxSelector {
    Index(usize),
    Hash(String),
}

fn all_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn parse_block(text: &str) -> Option<BlockId> {
    if text == "latest" {
        Some(BlockId::Latest)
    } else if all_digits(text) {
        text.parse().ok().map(BlockId::Number)
    } else {
        None
    }
}

fn parse_tx(text: &str) -> Option<TxSelector> {
    if text.starts_with("0x") {
        Some(TxSelector::Hash(text.to_ascii_lowercase()))
    } else if all_digits(text) {
        // An index too large for `usize` cannot exist in any block.
        Some(TxSelector::Index(text.parse().unwrap_or(usize::MAX)))
    } else {
        None
    }
}

async fn get_transaction<S: BlockSource>(
    State(proxy): State<Arc<CachingProxy<S>>>,
    Path((block, tx)): Path<(String, String)>,
) -> Result<Json<Transaction>, ApiError> {
    let id = parse_block(&block).ok_or(ApiError(StatusCode::BAD_REQUEST, "invalid block"))?;
    let selector = parse_tx(&tx).ok_or(ApiError(StatusCode::BAD_REQUEST, "invalid transaction"))?;
    let block = proxy
        .block(id)
        .await
        .map_err(|_| ApiError(StatusCode::BAD_GATEWAY, "upstream unavailable"))?
        .ok_or(ApiError(StatusCode::NOT_FOUND, "block not found"))?;
    let found = match selector {
        TxSelector::Index(index) => block.transactions.get(index),
        TxSelector::Hash(hash) => block
            .transactions
            .iter()
            .find(|candidate| candidate.hash.to_ascii_lowercase() == hash),
    };
    found
        .cloned()
        .map(Json)
        .ok_or(ApiError(StatusCode::NOT_FOUND, "transaction not found"))
}

pub fn app<S: BlockSource>(proxy: Arc<CachingProxy<S>>) -> Router {
    Router::new()
        .route("/block/{block}/txs/{tx}", get(get_transaction::<S>))
        .with_state(proxy)
}
```

Full tested solution: [`src/solutions/p1029_block_cache_proxy_take_home.rs`](../src/solutions/p1029_block_cache_proxy_take_home.rs)

</details>
