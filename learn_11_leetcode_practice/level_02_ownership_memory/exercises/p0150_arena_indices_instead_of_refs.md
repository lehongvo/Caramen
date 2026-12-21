# Problem 0150: Indices Instead of References

- **Difficulty:** Hard
- **Topics:** arena layout, `Copy` index handles, graph reachability, cycle detection, `Vec` of `Vec`s
- **Source:** Original · [The Rust Book 15.6](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html)

## Real-world context

**From job descriptions:** "lock-free queues, memory layout, zero-copy message handling"
([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).

Graphs with cycles (delegations between accounts, order dependencies, entity systems) are stored
as `Vec`s plus `Copy` indices instead of references or `Rc<RefCell<..>>`. The layout is compact
and cache-friendly.

## Problem

Build a graph of accounts where one account can delegate to another. Nodes live in `Vec`s inside
an `AccountGraph`, and they are named by a `NodeId(usize)` index (given). There are no
references between nodes, so cycles are harmless. The starter `AccountGraph` has no fields yet:
add the private `Vec`s yourself.

- `AccountGraph::new() -> AccountGraph` creates an empty graph.
- `add_account(&mut self, name: &str) -> NodeId` adds an account. Ids are `NodeId(0)`,
  `NodeId(1)`, `NodeId(2)`, ... in the order of insertion.
- `add_delegation(&mut self, from: NodeId, to: NodeId)` adds a directed edge from `from` to `to`.
- `name(&self, id: NodeId) -> &str` returns the name of the account.
- `reachable(&self, from: NodeId) -> Vec<NodeId>` returns every account that can be reached by
  following one or more delegations from `from`. The result is sorted ascending and never
  contains `from` itself, even when a cycle leads back to it.
- `has_cycle(&self) -> bool` is `true` when the graph contains a directed cycle. A delegation
  from an account to itself counts as a cycle.

## Examples

```text
alice = 0, bob = 1, carol = 2
alice -> bob, bob -> carol
reachable(alice) -> [bob, carol],  reachable(carol) -> [],  has_cycle() -> false

add carol -> alice
has_cycle() -> true,  reachable(bob) -> [alice, carol]

x -> x
has_cycle() -> true,  reachable(x) -> []

an empty graph has no cycle
```

## Constraints

- Every `NodeId` passed in comes from `add_account` of the same graph, so it is always valid.
- The same delegation may be added twice. It must not change any answer.

## Hints

1. Keep `names: Vec<String>` and `edges: Vec<Vec<NodeId>>`, where `edges[i]` lists the targets of
   node `i`. The next id is just the current length.
2. For `reachable`, a depth-first search with a `seen: Vec<bool>` indexed by node avoids
   visiting a node twice, so cycles cannot loop forever.
3. For `has_cycle`, count each node's incoming edges and repeatedly remove nodes with none.
   If some nodes can never be removed, they sit on or behind a cycle.

## Starter code

Write your code in [`src/practice/p0150_arena_indices_instead_of_refs.rs`](../src/practice/p0150_arena_indices_instead_of_refs.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0150
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(pub usize);

#[derive(Default)]
pub struct AccountGraph {}

impl AccountGraph {
    pub fn new() -> Self {
        todo!("Write your solution here")
    }

    pub fn add_account(&mut self, name: &str) -> NodeId {
        todo!("Write your solution here")
    }

    pub fn add_delegation(&mut self, from: NodeId, to: NodeId) {
        todo!("Write your solution here")
    }

    pub fn name(&self, id: NodeId) -> &str {
        todo!("Write your solution here")
    }

    pub fn reachable(&self, from: NodeId) -> Vec<NodeId> {
        todo!("Write your solution here")
    }

    pub fn has_cycle(&self) -> bool {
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

    #[test]
    fn ids_are_sequential_and_names_are_kept() {
        let mut g = AccountGraph::new();
        let (a, b, c) = (
            g.add_account("alice"),
            g.add_account("bob"),
            g.add_account("carol"),
        );
        assert_eq!((a, b, c), (NodeId(0), NodeId(1), NodeId(2)));
        assert_eq!(g.name(b), "bob");
    }

    #[test]
    fn chain_then_cycle() {
        let mut g = AccountGraph::new();
        let (a, b, c) = (
            g.add_account("alice"),
            g.add_account("bob"),
            g.add_account("carol"),
        );
        g.add_delegation(a, b);
        g.add_delegation(b, c);
        assert_eq!(g.reachable(a), [b, c]);
        assert!(g.reachable(c).is_empty());
        assert!(!g.has_cycle());
        g.add_delegation(c, a);
        assert!(g.has_cycle());
        assert_eq!(g.reachable(b), [a, c]);
    }

    #[test]
    fn self_delegation_is_a_cycle() {
        let mut g = AccountGraph::new();
        let x = g.add_account("x");
        g.add_delegation(x, x);
        assert!(g.has_cycle());
        assert!(g.reachable(x).is_empty());
    }

    #[test]
    fn empty_graph_has_no_cycle() {
        assert!(!AccountGraph::new().has_cycle());
    }

    #[test]
    fn diamond_is_not_a_cycle() {
        let mut g = AccountGraph::new();
        let (a, b, c, d) = (
            g.add_account("a"),
            g.add_account("b"),
            g.add_account("c"),
            g.add_account("d"),
        );
        g.add_delegation(a, b);
        g.add_delegation(a, c);
        g.add_delegation(b, d);
        g.add_delegation(c, d);
        assert!(!g.has_cycle());
        assert_eq!(g.reachable(a), [b, c, d]);
        assert_eq!(g.reachable(c), [d]);
    }

    #[test]
    fn duplicate_delegations_change_nothing() {
        let mut g = AccountGraph::new();
        let (a, b) = (g.add_account("a"), g.add_account("b"));
        g.add_delegation(a, b);
        g.add_delegation(a, b);
        assert_eq!(g.reachable(a), [b]);
        assert!(!g.has_cycle());
    }

    #[test]
    fn cycle_away_from_the_start_is_found() {
        let mut g = AccountGraph::new();
        let (a, b, c) = (g.add_account("a"), g.add_account("b"), g.add_account("c"));
        g.add_delegation(a, b);
        g.add_delegation(b, c);
        g.add_delegation(c, b);
        assert!(g.has_cycle());
        assert_eq!(g.reachable(a), [b, c]);
        assert_eq!(g.reachable(b), [c]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** two parallel `Vec`s. `reachable` is an iterative DFS with a `seen` table, and
`has_cycle` is Kahn's topological sort: the graph is acyclic exactly when every node can be
removed.

**Complexity:** `O(V + E)` time and `O(V)` extra space for `reachable` and for `has_cycle`.

**Rust concepts:**
- A `Copy` index (`NodeId`) replaces `&Node` or `Rc<RefCell<Node>>`. There are no lifetimes to
  thread through, no reference-count cycles to leak, and the borrow checker only sees one
  `&mut AccountGraph`.
- Parallel `Vec`s are contiguous in memory, which is friendlier to the CPU cache than a web of
  heap boxes.
- A self-loop needs no special case: the node's own edge keeps its incoming count above zero, so
  it is never removed.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(pub usize);

#[derive(Default)]
pub struct AccountGraph {
    names: Vec<String>,
    edges: Vec<Vec<NodeId>>,
}

impl AccountGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_account(&mut self, name: &str) -> NodeId {
        self.names.push(name.to_string());
        self.edges.push(Vec::new());
        NodeId(self.names.len() - 1)
    }

    pub fn add_delegation(&mut self, from: NodeId, to: NodeId) {
        self.edges[from.0].push(to);
    }

    pub fn name(&self, id: NodeId) -> &str {
        &self.names[id.0]
    }

    pub fn reachable(&self, from: NodeId) -> Vec<NodeId> {
        let mut seen = vec![false; self.names.len()];
        seen[from.0] = true;
        let mut stack = vec![from];
        while let Some(node) = stack.pop() {
            for &next in &self.edges[node.0] {
                if !seen[next.0] {
                    seen[next.0] = true;
                    stack.push(next);
                }
            }
        }
        seen.iter()
            .enumerate()
            .filter(|&(index, &visited)| visited && index != from.0)
            .map(|(index, _)| NodeId(index))
            .collect()
    }

    pub fn has_cycle(&self) -> bool {
        let mut in_degree = vec![0usize; self.names.len()];
        for targets in &self.edges {
            for target in targets {
                in_degree[target.0] += 1;
            }
        }
        let mut ready: Vec<usize> = in_degree
            .iter()
            .enumerate()
            .filter(|&(_, &degree)| degree == 0)
            .map(|(index, _)| index)
            .collect();
        let mut removed = 0;
        while let Some(node) = ready.pop() {
            removed += 1;
            for target in &self.edges[node] {
                in_degree[target.0] -= 1;
                if in_degree[target.0] == 0 {
                    ready.push(target.0);
                }
            }
        }
        removed < self.names.len()
    }
}
```

Full tested solution: [`src/solutions/p0150_arena_indices_instead_of_refs.rs`](../src/solutions/p0150_arena_indices_instead_of_refs.rs)

</details>
