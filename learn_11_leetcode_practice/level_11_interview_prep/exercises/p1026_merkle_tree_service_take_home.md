# Problem 1026: Merkle Tree Service Take-Home

- **Difficulty:** Hard
- **Topics:** append-only Merkle tree, zero hashes, const generics, `Axum` routes and extractors, `Arc<RwLock<_>>`, `tower` `oneshot` tests, all-or-nothing batch writes
- **Source:** Original · [`axum::Router`](https://docs.rs/axum/latest/axum/struct.Router.html), [`tower::util::ServiceExt::oneshot`](https://docs.rs/tower/latest/tower/util/trait.ServiceExt.html), [Rust Reference: const generics](https://doc.rust-lang.org/reference/items/generics.html#const-generics)

## Real-world context

**From interviews:** a take-home for a Rust engineer role asks for a `merkle-tree-service`: an append-only Merkle tree of fixed depth 32 behind five HTTP endpoints, a three-hour limit, AI tools allowed, and the prompts handed in with the code ([Bilinear Labs: take-home merkle-tree-service](https://hackmd.io/@alrevuelta/S1kErkwUex)).

Fixed-depth incremental Merkle trees back the Ethereum deposit contract (depth 32) and Solana state compression. A service that appends leaves and answers proof requests is a typical backend task, and the follow-up call after the take-home is where you explain every choice you made.

**Time box:** 90 minutes (the real take-home allowed three hours and asked for a time breakdown).

## Problem

Build a small `merkle-tree-service`: a Merkle tree type and an Axum router in front of it.
The original task leaves some parts open on purpose; this version fixes them so that the tests
can check you.

**The tree.** Leaves and nodes are 32-byte hashes (`Hash = [u8; 32]`). The tree has a fixed
`D` levels above the leaves (the service uses `D = 32`, so it holds `2^32` leaves), and leaves
can only be appended. An empty leaf is 32 zero bytes. Inner nodes are
`hash_pair(left, right) = sha256(left || right)`; `hash_pair` is given. The *zero hash* of
level `0` is the empty leaf, and the zero hash of level `l + 1` is
`hash_pair(zero[l], zero[l])`. The root of an empty tree is `zero[D]`.

```text
pub struct MerkleTree<const D: usize> { /* your fields */ }
impl<const D: usize> MerkleTree<D> {
    pub const CAPACITY: u64 = 1 << D;
    pub fn new() -> Self                                  // empty tree
    pub fn len(&self) -> u64                              // number of leaves
    pub fn is_empty(&self) -> bool
    pub fn append(&mut self, leaf: Hash) -> Result<u64, TreeError>   // the new leaf's index
    pub fn root(&self) -> Hash
    pub fn leaf(&self, index: u64) -> Option<Hash>
    pub fn proof(&self, index: u64) -> Result<Vec<Hash>, TreeError>
}
pub fn verify(root: &Hash, leaf: &Hash, index: u64, proof: &[Hash]) -> bool
```

- `append` returns `Err(TreeError::Full)` when `len() == CAPACITY` and changes nothing.
- `proof(index)` returns the `D` sibling hashes from the leaf level up to the level just below
  the root. A missing sibling is the zero hash of its level. An `index >= len()` is
  `Err(TreeError::IndexOutOfRange { index, len })`.
- `verify` folds the proof over `leaf`: at each level the node is the left child when the
  current index is even, the right child when it is odd. It is `true` only if the result equals
  `root` **and** `index` fits in `proof.len()` levels (`index < 2^proof.len()`).

`append`, `root` and `proof` must not rebuild the whole tree: after `n` appends the work for
each call is `O(D)` hashes, not `O(n)`.

**The service.** `pub fn app_with_depth<const D: usize>() -> Router` builds a router around one
fresh, empty `MerkleTree<D>` shared by all requests (`pub fn app() -> Router` is the `D = 32`
version, already given). Leaves travel as lowercase or uppercase hex, exactly 64 hex digits,
no `0x` prefix. Every hash in a response is lowercase hex. Errors are JSON
`{"error": "<message>"}`.

| Request | Success response |
| --- | --- |
| `POST /add-leaf` body `{"leaf":"<hex>"}` | 200 `{"index":<u64>,"root":"<hex>"}` |
| `POST /add-leaves` body `{"leaves":["<hex>", ...]}` | 200 `{"first_index":<u64>,"count":<n>,"root":"<hex>"}` |
| `GET /get-num-leaves` | 200 `{"num_leaves":<u64>}` |
| `GET /get-root` | 200 `{"root":"<hex>"}` |
| `GET /get-proof?index=<u64>` | 200 `{"index":<u64>,"leaf":"<hex>","root":"<hex>","proof":["<hex>", ... D entries]}` |

Error rules:

- `add-leaf` with a leaf that is not 64 hex digits: **400** `"invalid leaf"`.
- `add-leaves` is **all or nothing** and checks in this order: an empty list is **400**
  `"no leaves"`; the first bad leaf at zero-based position `i` is **400**
  `"invalid leaf at position <i>"`; a batch that does not fit in the remaining capacity is
  **409** `"tree is full"`. After any error the tree is exactly as before.
- `add-leaf` on a full tree is **409** `"tree is full"`.
- `get-proof` with `index >= num_leaves` is **404** `"no leaf at index <index>"`. A missing or
  non-numeric `index` is rejected by Axum's `Query` extractor with 400; you do not write that
  code. A JSON body that does not match is rejected by Axum's `Json` extractor (400 or 422);
  you do not write that either.
- Concurrent requests must be safe: two simultaneous `add-leaf` calls get two different
  indices and no leaf is lost.

## Examples

```text
GET  /get-root            -> 200 {"root":"c6f67e02e6e4e1bdefb994c6098953f34636ba2b6ca20a4721d2b26a886722ff"}
                             (the empty depth-32 tree: zero[32])
POST /add-leaf {"leaf":"6e340b9cffb37a989ca544e6bb780a2c78901d3fb33738768511a30617afa01d"}
                          -> 200 {"index":0,"root":"550a4e3671d978c2cf825b0af8f249055508313ea93f581a9a369fb4cbeb792a"}
GET  /get-proof?index=0   -> 200 {"index":0,"leaf":"6e34...a01d","root":"550a...792a","proof":[<32 hashes>]}
GET  /get-proof?index=1   -> 404 {"error":"no leaf at index 1"}
POST /add-leaf {"leaf":"xyz"} -> 400 {"error":"invalid leaf"}

MerkleTree::<1>::new().root() == hash_pair(&[0; 32], &[0; 32])
    == f5a5fd42d16a20302798ef6ed309979b43003d2320d9f0e8ea9831a92759fb4b
```

The leaf above is `sha256` of the single byte `0x00`; the roots were computed with Python's
`hashlib`.

## Constraints

- Depth `D` is at most 63 in the tree type; the service uses 32.
- Hash with `crate::hash::sha256` (already used by `hash_pair`); no extra crates.
- No locks held across `.await` (the handlers have none), and no `unwrap` on request data.
- Tests do not open a port: they call the router with `tower::ServiceExt::oneshot`.

## What reviewers look for

- **Tests:** the tree is tested alone (against a naive rebuild on a small depth) and through
  HTTP. The error paths, the all-or-nothing batch and the full tree each have a test.
- **Error handling:** every bad input becomes a 4xx JSON error; nothing panics on request
  data; a poisoned lock does not take the service down.
- **README trade-offs:** say why you chose this storage (per-level node vectors, `O(D)` per
  append) over rebuilding or storing only the frontier, what the memory cost is
  (`~2 * n * 32` bytes), what the API leaves undefined (hash function, leaf encoding,
  methods) and how you decided. If you used an AI assistant, list the prompts.

## Follow-ups

1. A tree that stores only the right-most node of every level can compute the root in `O(D)`
   memory (the Ethereum deposit contract does this). What can it no longer answer, and how would
   you serve proofs for old leaves?
2. Leaves and inner nodes are hashed the same way here. Name an attack this allows (a
   64-byte leaf that looks like an inner node) and one fix (domain-separation prefixes).
3. How would you persist the tree so that a restart does not replay every leaf?

## Hints

1. Keep `levels: Vec<Vec<Hash>>`. `levels[0]` holds the leaves; `levels[l]` holds only the
   nodes that have at least one real leaf below them. A node that is not stored is the zero
   hash of its level.
2. `append` pushes the leaf, then walks up `D` levels: at level `l` the parent index is
   `index >> (l + 1)`; recompute it from its two children (a missing right child is
   `zero[l]`) and either push it or overwrite it.
3. The sibling of the node at index `i` is `i ^ 1`. In the router, decode and check the
   whole batch first, then take the write lock once and append everything.

## Starter code

Write your code in [`src/practice/p1026_merkle_tree_service_take_home.rs`](../src/practice/p1026_merkle_tree_service_take_home.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1026
```

```rust
use crate::hash::sha256;
use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{Arc, PoisonError, RwLock};

pub type Hash = [u8; 32];

/// The depth used by the service: `2^32` leaves.
pub const DEPTH: usize = 32;

/// `sha256(left || right)`.
pub fn hash_pair(left: &Hash, right: &Hash) -> Hash {
    let mut data = [0u8; 64];
    data[..32].copy_from_slice(left);
    data[32..].copy_from_slice(right);
    sha256(&data)
}

#[derive(Debug, PartialEq, Eq)]
pub enum TreeError {
    Full,
    IndexOutOfRange { index: u64, len: u64 },
}

pub struct MerkleTree<const D: usize> {}

impl<const D: usize> Default for MerkleTree<D> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const D: usize> MerkleTree<D> {
    pub const CAPACITY: u64 = 1 << D;

    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn len(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn append(&mut self, leaf: Hash) -> Result<u64, TreeError> {
        todo!("Write your solution here")
    }

    pub fn root(&self) -> Hash {
        todo!("Write your solution here")
    }

    pub fn leaf(&self, index: u64) -> Option<Hash> {
        todo!("Write your solution here")
    }

    pub fn proof(&self, index: u64) -> Result<Vec<Hash>, TreeError> {
        todo!("Write your solution here")
    }
}

pub fn verify(root: &Hash, leaf: &Hash, index: u64, proof: &[Hash]) -> bool {
    todo!("Write your solution here")
}

pub fn app_with_depth<const D: usize>() -> Router {
    todo!("Write your solution here")
}

/// The service as specified: depth 32.
pub fn app() -> Router {
    app_with_depth::<DEPTH>()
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
    use axum::http::{Request, header};
    use http_body_util::BodyExt;
    use tokio::task::JoinSet;
    use tower::ServiceExt;

    const EMPTY_ROOT_32: &str = "c6f67e02e6e4e1bdefb994c6098953f34636ba2b6ca20a4721d2b26a886722ff";
    const ROOT_DEPTH_1_EMPTY: &str =
        "f5a5fd42d16a20302798ef6ed309979b43003d2320d9f0e8ea9831a92759fb4b";
    const ROOT_32_ONE_LEAF: &str =
        "550a4e3671d978c2cf825b0af8f249055508313ea93f581a9a369fb4cbeb792a";
    const ROOT_32_THREE_LEAVES: &str =
        "9b93ef0827e379106384162b685d736149e7bd2412046f4f9d8d4c994434989d";

    /// `sha256` of the single byte `n`.
    fn leaf(n: u8) -> Hash {
        sha256(&[n])
    }

    fn hex(hash: &Hash) -> String {
        hash.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    fn unhex(text: &str) -> Hash {
        let mut out = [0u8; 32];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap();
        }
        out
    }

    /// Rebuilds the whole tree: pads with empty leaves up to `2^D` and hashes bottom-up.
    fn naive_root<const D: usize>(leaves: &[Hash]) -> Hash {
        let mut level: Vec<Hash> = (0..1usize << D)
            .map(|i| leaves.get(i).copied().unwrap_or([0; 32]))
            .collect();
        while level.len() > 1 {
            level = level
                .as_chunks::<2>()
                .0
                .iter()
                .map(|[left, right]| hash_pair(left, right))
                .collect();
        }
        level[0]
    }

    fn zero_hashes(depth: usize) -> Vec<Hash> {
        let mut zeros = vec![[0u8; 32]];
        for level in 0..depth {
            zeros.push(hash_pair(&zeros[level], &zeros[level]));
        }
        zeros
    }

    fn hex_leaves(ns: &[u8]) -> Vec<String> {
        ns.iter().map(|n| hex(&leaf(*n))).collect()
    }

    async fn send(router: &Router, request: Request<Body>) -> (StatusCode, Value) {
        let response = router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        // Axum's own rejections are plain text, not JSON.
        let value = serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()));
        (status, value)
    }

    async fn get_json(router: &Router, uri: &str) -> (StatusCode, Value) {
        send(router, Request::get(uri).body(Body::empty()).unwrap()).await
    }

    async fn post_json(router: &Router, uri: &str, body: Value) -> (StatusCode, Value) {
        let request = Request::post(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        send(router, request).await
    }

    async fn add(router: &Router, n: u8) -> (StatusCode, Value) {
        post_json(router, "/add-leaf", json!({ "leaf": hex(&leaf(n)) })).await
    }

    #[test]
    fn empty_trees_have_the_zero_hash_of_the_top_level_as_root() {
        let tree = MerkleTree::<32>::new();
        assert!(tree.is_empty());
        assert_eq!(hex(&tree.root()), EMPTY_ROOT_32);
        assert_eq!(hex(&MerkleTree::<1>::new().root()), ROOT_DEPTH_1_EMPTY);
        assert_eq!(MerkleTree::<0>::new().root(), [0u8; 32]);
    }

    #[test]
    fn roots_of_a_depth_32_tree_match_independent_values() {
        let mut tree = MerkleTree::<32>::new();
        assert_eq!(tree.append(leaf(0)), Ok(0));
        assert_eq!(hex(&tree.root()), ROOT_32_ONE_LEAF);
        assert_eq!(tree.append(leaf(1)), Ok(1));
        assert_eq!(tree.append(leaf(2)), Ok(2));
        assert_eq!(tree.len(), 3);
        assert_eq!(hex(&tree.root()), ROOT_32_THREE_LEAVES);
    }

    #[test]
    fn small_trees_match_a_naive_rebuild_after_every_append() {
        let mut tree = MerkleTree::<4>::new();
        let mut leaves = Vec::new();
        for n in 0..16u8 {
            assert_eq!(tree.append(leaf(n)), Ok(u64::from(n)));
            leaves.push(leaf(n));
            assert_eq!(
                tree.root(),
                naive_root::<4>(&leaves),
                "after {} leaves",
                n + 1
            );
        }
        assert_eq!(tree.leaf(5), Some(leaf(5)));
        assert_eq!(tree.leaf(16), None);
    }

    #[test]
    fn every_proof_verifies_and_tampering_is_caught() {
        let mut tree = MerkleTree::<4>::new();
        for n in 0..11u8 {
            tree.append(leaf(n)).unwrap();
        }
        let root = tree.root();
        for index in 0..11u64 {
            let proof = tree.proof(index).unwrap();
            assert_eq!(proof.len(), 4);
            assert!(
                verify(&root, &leaf(index as u8), index, &proof),
                "leaf {index}"
            );
        }
        let proof = tree.proof(3).unwrap();
        assert!(!verify(&root, &leaf(4), 3, &proof), "wrong leaf");
        assert!(!verify(&root, &leaf(3), 2, &proof), "wrong index");
        assert!(
            !verify(&root, &leaf(3), 3 + 16, &proof),
            "index outside the depth"
        );
        assert!(!verify(&root, &leaf(3), 3, &proof[..3]), "short proof");
        let mut forged = proof.clone();
        forged[2][0] ^= 1;
        assert!(!verify(&root, &leaf(3), 3, &forged), "forged sibling");
    }

    #[test]
    fn proofs_of_a_depth_32_tree_pad_with_zero_hashes() {
        let mut tree = MerkleTree::<32>::new();
        for n in 0..3u8 {
            tree.append(leaf(n)).unwrap();
        }
        let zeros = zero_hashes(32);
        let proof = tree.proof(1).unwrap();
        assert_eq!(proof.len(), 32);
        assert_eq!(proof[0], leaf(0));
        assert_eq!(proof[1], hash_pair(&leaf(2), &zeros[0]));
        assert_eq!(&proof[2..], &zeros[2..32]);
        assert!(verify(&tree.root(), &leaf(1), 1, &proof));
        // A proof is short-lived: after another append the old proof no longer matches the new root.
        let old_root = tree.root();
        tree.append(leaf(3)).unwrap();
        assert!(!verify(&tree.root(), &leaf(1), 1, &proof));
        assert!(verify(&old_root, &leaf(1), 1, &proof));
    }

    #[test]
    fn a_full_tree_rejects_leaves_and_keeps_its_root() {
        let mut tree = MerkleTree::<2>::new();
        for n in 0..4u8 {
            tree.append(leaf(n)).unwrap();
        }
        let root = tree.root();
        assert_eq!(MerkleTree::<2>::CAPACITY, 4);
        assert_eq!(tree.append(leaf(9)), Err(TreeError::Full));
        assert_eq!(tree.len(), 4);
        assert_eq!(tree.root(), root);
        assert_eq!(
            tree.root(),
            naive_root::<2>(&[leaf(0), leaf(1), leaf(2), leaf(3)])
        );
        assert_eq!(
            tree.proof(4),
            Err(TreeError::IndexOutOfRange { index: 4, len: 4 })
        );
    }

    #[tokio::test]
    async fn http_add_leaf_updates_the_count_and_the_root() {
        let router = app();
        let (status, body) = get_json(&router, "/get-root").await;
        assert_eq!(
            (status, body),
            (StatusCode::OK, json!({ "root": EMPTY_ROOT_32 }))
        );
        let (_, body) = get_json(&router, "/get-num-leaves").await;
        assert_eq!(body, json!({ "num_leaves": 0 }));

        let (status, body) = add(&router, 0).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, json!({ "index": 0, "root": ROOT_32_ONE_LEAF }));
        let (status, body) = post_json(
            &router,
            "/add-leaf",
            json!({ "leaf": hex(&leaf(1)).to_uppercase() }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["index"], json!(1));
        let (_, body) = get_json(&router, "/get-num-leaves").await;
        assert_eq!(body, json!({ "num_leaves": 2 }));
    }

    #[tokio::test]
    async fn http_add_leaves_appends_in_order_and_reports_the_first_index() {
        let router = app();
        add(&router, 0).await;
        let batch = json!({ "leaves": [hex(&leaf(1)), hex(&leaf(2))] });
        let (status, body) = post_json(&router, "/add-leaves", batch).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            body,
            json!({ "first_index": 1, "count": 2, "root": ROOT_32_THREE_LEAVES })
        );
        let (_, root) = get_json(&router, "/get-root").await;
        assert_eq!(root, json!({ "root": ROOT_32_THREE_LEAVES }));
    }

    #[tokio::test]
    async fn http_add_leaves_is_all_or_nothing() {
        let router = app_with_depth::<2>();
        add(&router, 0).await;
        let (_, before) = get_json(&router, "/get-root").await;

        let bad = json!({ "leaves": [hex(&leaf(1)), "not hex", hex(&leaf(2))] });
        let (status, body) = post_json(&router, "/add-leaves", bad).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body, json!({ "error": "invalid leaf at position 1" }));

        let (status, body) = post_json(&router, "/add-leaves", json!({ "leaves": [] })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body, json!({ "error": "no leaves" }));

        // Capacity is 4 and one slot is used: a batch of four does not fit, so none is stored.
        let too_many = json!({ "leaves": hex_leaves(&[1, 2, 3, 4]) });
        let (status, body) = post_json(&router, "/add-leaves", too_many).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body, json!({ "error": "tree is full" }));

        let (_, count) = get_json(&router, "/get-num-leaves").await;
        assert_eq!(count, json!({ "num_leaves": 1 }));
        let (_, after) = get_json(&router, "/get-root").await;
        assert_eq!(before, after);

        // The three remaining slots are still usable, and then the tree is full.
        let fits = json!({ "leaves": hex_leaves(&[1, 2, 3]) });
        let (status, body) = post_json(&router, "/add-leaves", fits).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["first_index"], json!(1));
        let (status, body) = add(&router, 7).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body, json!({ "error": "tree is full" }));
    }

    #[tokio::test]
    async fn http_invalid_leaves_are_bad_requests() {
        let router = app();
        for bad in [
            "",
            "xyz",
            &hex(&leaf(0))[..62],
            &format!("{}00", hex(&leaf(0))),
        ] {
            let (status, body) = post_json(&router, "/add-leaf", json!({ "leaf": bad })).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "leaf {bad:?}");
            assert_eq!(body, json!({ "error": "invalid leaf" }));
        }
        let with_prefix = format!("0x{}", &hex(&leaf(0))[2..]);
        let (status, _) = post_json(&router, "/add-leaf", json!({ "leaf": with_prefix })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let non_ascii = "\u{e9}".repeat(32);
        let (status, _) = post_json(&router, "/add-leaf", json!({ "leaf": non_ascii })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let (_, count) = get_json(&router, "/get-num-leaves").await;
        assert_eq!(count, json!({ "num_leaves": 0 }));
    }

    #[tokio::test]
    async fn http_get_proof_verifies_against_get_root() {
        let router = app();
        for n in 0..5u8 {
            add(&router, n).await;
        }
        let (_, root_body) = get_json(&router, "/get-root").await;
        let root = unhex(root_body["root"].as_str().unwrap());
        for index in 0..5u64 {
            let (status, body) = get_json(&router, &format!("/get-proof?index={index}")).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(body["index"], json!(index));
            assert_eq!(body["root"], root_body["root"]);
            let proof: Vec<Hash> = body["proof"]
                .as_array()
                .unwrap()
                .iter()
                .map(|item| unhex(item.as_str().unwrap()))
                .collect();
            assert_eq!(proof.len(), 32);
            let proven_leaf = unhex(body["leaf"].as_str().unwrap());
            assert_eq!(proven_leaf, leaf(index as u8));
            assert!(verify(&root, &proven_leaf, index, &proof));
        }
    }

    #[tokio::test]
    async fn http_proof_errors() {
        let router = app();
        add(&router, 0).await;
        let (status, body) = get_json(&router, "/get-proof?index=1").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body, json!({ "error": "no leaf at index 1" }));
        let (status, _) = get_json(&router, "/get-proof?index=18446744073709551615").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        for uri in ["/get-proof", "/get-proof?index=abc", "/get-proof?index=-1"] {
            let (status, _) = get_json(&router, uri).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn http_concurrent_adds_get_distinct_indices() {
        let router = app_with_depth::<4>();
        let mut tasks = JoinSet::new();
        for n in 0..16u8 {
            let router = router.clone();
            tasks.spawn(async move {
                let (status, body) = add(&router, n).await;
                assert_eq!(status, StatusCode::OK);
                (body["index"].as_u64().unwrap(), leaf(n))
            });
        }
        let mut placed = Vec::new();
        while let Some(result) = tasks.join_next().await {
            placed.push(result.unwrap());
        }
        placed.sort_by_key(|(index, _)| *index);
        let indices: Vec<u64> = placed.iter().map(|(index, _)| *index).collect();
        assert_eq!(indices, (0..16).collect::<Vec<u64>>());
        let ordered: Vec<Hash> = placed.iter().map(|(_, leaf)| *leaf).collect();
        let (_, root) = get_json(&router, "/get-root").await;
        assert_eq!(root["root"], json!(hex(&naive_root::<4>(&ordered))));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** store the tree level by level, only the nodes that exist. An append touches one
node per level (`D` hashes); the root is the single node at level `D` (or `zero[D]` for an
empty tree); a proof reads one sibling per level and falls back to the zero hash. The
router keeps one `Arc<RwLock<MerkleTree<D>>>`, validates a whole batch before locking for
writing, and so an `add-leaves` request either appends all of its leaves or none.

**Complexity:** `append` and `proof` are `O(D)` hashes and `O(1)` extra memory; the tree holds
`O(n)` nodes.

**Rust concepts:**
- A const generic `const D: usize` makes the depth part of the type, so tests can use
  `MerkleTree<2>` to reach "full" without `2^32` inserts
  ([const generics](https://doc.rust-lang.org/reference/items/generics.html#const-generics)).
- `Arc<RwLock<_>>` gives many concurrent readers and one writer; the guard is taken and
  dropped inside synchronous code, never across an `.await`
  ([`RwLock`](https://doc.rust-lang.org/std/sync/struct.RwLock.html)).
- `PoisonError::into_inner` keeps the service up after a panic elsewhere: an append only
  writes after all hashes are computed per level, and the tree is still a valid tree.
- A small `ApiError` type with `IntoResponse` keeps the status code and message of each
  failure in one place, so handlers can use `?`.

```rust
use crate::hash::sha256;
use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{Arc, PoisonError, RwLock};

pub type Hash = [u8; 32];

/// The depth used by the service: `2^32` leaves.
pub const DEPTH: usize = 32;

/// `sha256(left || right)`.
pub fn hash_pair(left: &Hash, right: &Hash) -> Hash {
    let mut data = [0u8; 64];
    data[..32].copy_from_slice(left);
    data[32..].copy_from_slice(right);
    sha256(&data)
}

#[derive(Debug, PartialEq, Eq)]
pub enum TreeError {
    Full,
    IndexOutOfRange { index: u64, len: u64 },
}

pub struct MerkleTree<const D: usize> {
    /// `zeros[l]` is the root of an all-empty subtree with `2^l` leaves.
    zeros: Vec<Hash>,
    /// `levels[0]` holds the leaves, `levels[l]` the existing nodes of level `l`.
    levels: Vec<Vec<Hash>>,
}

impl<const D: usize> Default for MerkleTree<D> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const D: usize> MerkleTree<D> {
    pub const CAPACITY: u64 = 1 << D;

    pub fn new() -> Self {
        let mut zeros = vec![[0u8; 32]];
        for level in 0..D {
            zeros.push(hash_pair(&zeros[level], &zeros[level]));
        }
        MerkleTree {
            zeros,
            levels: vec![Vec::new(); D + 1],
        }
    }

    pub fn len(&self) -> u64 {
        self.levels[0].len() as u64
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn append(&mut self, leaf: Hash) -> Result<u64, TreeError> {
        let index = self.len();
        if index >= Self::CAPACITY {
            return Err(TreeError::Full);
        }
        self.levels[0].push(leaf);
        let mut position = index as usize;
        for level in 0..D {
            let left = self.levels[level][position & !1];
            let right = self.levels[level]
                .get(position | 1)
                .copied()
                .unwrap_or(self.zeros[level]);
            let parent = hash_pair(&left, &right);
            position >>= 1;
            let nodes = &mut self.levels[level + 1];
            if position == nodes.len() {
                nodes.push(parent);
            } else {
                nodes[position] = parent;
            }
        }
        Ok(index)
    }

    pub fn root(&self) -> Hash {
        self.levels[D].first().copied().unwrap_or(self.zeros[D])
    }

    pub fn leaf(&self, index: u64) -> Option<Hash> {
        self.levels[0].get(usize::try_from(index).ok()?).copied()
    }

    pub fn proof(&self, index: u64) -> Result<Vec<Hash>, TreeError> {
        let len = self.len();
        if index >= len {
            return Err(TreeError::IndexOutOfRange { index, len });
        }
        let mut position = index as usize;
        let mut siblings = Vec::with_capacity(D);
        for level in 0..D {
            let sibling = self.levels[level]
                .get(position ^ 1)
                .copied()
                .unwrap_or(self.zeros[level]);
            siblings.push(sibling);
            position >>= 1;
        }
        Ok(siblings)
    }
}

pub fn verify(root: &Hash, leaf: &Hash, index: u64, proof: &[Hash]) -> bool {
    // `checked_shr` is `None` for a shift of 64 or more: every index fits then.
    let shifted = index.checked_shr(proof.len() as u32).unwrap_or(0);
    if shifted != 0 {
        return false;
    }
    let mut node = *leaf;
    let mut position = index;
    for sibling in proof {
        node = if position & 1 == 0 {
            hash_pair(&node, sibling)
        } else {
            hash_pair(sibling, &node)
        };
        position >>= 1;
    }
    node == *root
}

type Shared<const D: usize> = Arc<RwLock<MerkleTree<D>>>;

struct ApiError(StatusCode, String);

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        ApiError(status, message.into())
    }

    fn full() -> Self {
        ApiError::new(StatusCode::CONFLICT, "tree is full")
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}

#[derive(Deserialize)]
struct AddLeafRequest {
    leaf: String,
}

#[derive(Deserialize)]
struct AddLeavesRequest {
    leaves: Vec<String>,
}

#[derive(Deserialize)]
struct ProofQuery {
    index: u64,
}

fn to_hex(hash: &Hash) -> String {
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn from_hex(text: &str) -> Option<Hash> {
    if text.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (slot, pair) in out.iter_mut().zip(text.as_bytes().as_chunks::<2>().0) {
        let high = char::from(pair[0]).to_digit(16)?;
        let low = char::from(pair[1]).to_digit(16)?;
        *slot = u8::try_from(high * 16 + low).ok()?;
    }
    Some(out)
}

fn read<const D: usize>(tree: &Shared<D>) -> std::sync::RwLockReadGuard<'_, MerkleTree<D>> {
    // A poisoned lock only means another request panicked; the tree itself is still valid.
    tree.read().unwrap_or_else(PoisonError::into_inner)
}

fn write<const D: usize>(tree: &Shared<D>) -> std::sync::RwLockWriteGuard<'_, MerkleTree<D>> {
    tree.write().unwrap_or_else(PoisonError::into_inner)
}

async fn add_leaf<const D: usize>(
    State(tree): State<Shared<D>>,
    Json(request): Json<AddLeafRequest>,
) -> Result<Json<Value>, ApiError> {
    let leaf = from_hex(&request.leaf)
        .ok_or_else(|| ApiError::new(StatusCode::BAD_REQUEST, "invalid leaf"))?;
    let mut tree = write(&tree);
    let index = tree.append(leaf).map_err(|_| ApiError::full())?;
    Ok(Json(
        json!({ "index": index, "root": to_hex(&tree.root()) }),
    ))
}

async fn add_leaves<const D: usize>(
    State(tree): State<Shared<D>>,
    Json(request): Json<AddLeavesRequest>,
) -> Result<Json<Value>, ApiError> {
    if request.leaves.is_empty() {
        return Err(ApiError::new(StatusCode::BAD_REQUEST, "no leaves"));
    }
    let mut leaves = Vec::with_capacity(request.leaves.len());
    for (position, text) in request.leaves.iter().enumerate() {
        let leaf = from_hex(text).ok_or_else(|| {
            ApiError::new(
                StatusCode::BAD_REQUEST,
                format!("invalid leaf at position {position}"),
            )
        })?;
        leaves.push(leaf);
    }
    let mut tree = write(&tree);
    let first_index = tree.len();
    if leaves.len() as u64 > MerkleTree::<D>::CAPACITY - first_index {
        return Err(ApiError::full());
    }
    for leaf in &leaves {
        tree.append(*leaf).map_err(|_| ApiError::full())?;
    }
    Ok(Json(json!({
        "first_index": first_index,
        "count": leaves.len(),
        "root": to_hex(&tree.root()),
    })))
}

async fn get_num_leaves<const D: usize>(State(tree): State<Shared<D>>) -> Json<Value> {
    Json(json!({ "num_leaves": read(&tree).len() }))
}

async fn get_root<const D: usize>(State(tree): State<Shared<D>>) -> Json<Value> {
    Json(json!({ "root": to_hex(&read(&tree).root()) }))
}

async fn get_proof<const D: usize>(
    State(tree): State<Shared<D>>,
    Query(query): Query<ProofQuery>,
) -> Result<Json<Value>, ApiError> {
    let tree = read(&tree);
    let not_found = || {
        ApiError::new(
            StatusCode::NOT_FOUND,
            format!("no leaf at index {}", query.index),
        )
    };
    let proof = tree.proof(query.index).map_err(|_| not_found())?;
    let leaf = tree.leaf(query.index).ok_or_else(not_found)?;
    Ok(Json(json!({
        "index": query.index,
        "leaf": to_hex(&leaf),
        "root": to_hex(&tree.root()),
        "proof": proof.iter().map(to_hex).collect::<Vec<_>>(),
    })))
}

pub fn app_with_depth<const D: usize>() -> Router {
    let tree: Shared<D> = Arc::new(RwLock::new(MerkleTree::new()));
    Router::new()
        .route("/add-leaf", post(add_leaf::<D>))
        .route("/add-leaves", post(add_leaves::<D>))
        .route("/get-num-leaves", get(get_num_leaves::<D>))
        .route("/get-root", get(get_root::<D>))
        .route("/get-proof", get(get_proof::<D>))
        .with_state(tree)
}

/// The service as specified: depth 32.
pub fn app() -> Router {
    app_with_depth::<DEPTH>()
}
```

Full tested solution: [`src/solutions/p1026_merkle_tree_service_take_home.rs`](../src/solutions/p1026_merkle_tree_service_take_home.rs)

</details>
