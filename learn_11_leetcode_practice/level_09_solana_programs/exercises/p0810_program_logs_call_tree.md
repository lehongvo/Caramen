# Problem 0810: Rebuild the CPI Call Tree from Program Logs

- **Difficulty:** Hard
- **Topics:** stack-based parsing, trees, slice patterns on `split(' ')`, `Vec::pop_if`, recursion, log formats
- **Source:** Original · [Solana docs: Cross program invocation](https://solana.com/docs/core/cpi), [`solana_program::log`](https://docs.rs/solana-program/latest/solana_program/log/index.html)

## Real-world context

**From interviews:** the Solana Rust interview notes list CPI routing, the way an aggregator such as
Jupiter calls many programs, among the topics
([Bobby Interview Notes: Solana Rust interview](https://interview-tpq.pages.dev/solana-rust-interview)).

A swap through an aggregator appears in the transaction logs as a router program that calls
several AMM programs, which call the token program. Auditors and indexers rebuild this call tree
from the `logMessages` of a transaction to see which programs a CPI reached and where it failed.

## Problem

The Solana runtime writes these log lines for every program call (`<id>` is a base58 program
address, without spaces):

```text
Program <id> invoke [<depth>]                       a call starts; depth 1 is a top-level instruction
Program log: <text>                                 a message printed by the program
Program <id> consumed <used> of <limit> compute units
Program <id> success                                the call ends
Program <id> failed: <reason>                       the call ends with an error
```

Other lines exist too (`Program data: ...`, `Program return: ...`, `Log truncated`). Build the call
tree. The types are already written:

```text
pub enum Outcome { Success, Failed(String) }
pub struct CallNode {
    pub program_id: String,
    pub depth: u32,                 // the number in "invoke [n]"
    pub messages: Vec<String>,      // this call's own "Program log: " texts, in order
    pub compute_units: Option<u64>, // the <used> of its "consumed" line, if any
    pub outcome: Outcome,
    pub children: Vec<CallNode>,    // calls it made, in order
}
pub enum LogError { BadDepth { line: usize }, UnmatchedExit { line: usize }, Unclosed { open: usize } }

pub fn parse_call_tree(logs: &[&str]) -> Result<Vec<CallNode>, LogError>
pub fn unexpected_callees(tree: &[CallNode], caller: &str, allowed: &[&str]) -> Vec<String>
```

**`parse_call_tree`** returns the top-level calls (depth 1) in log order. Lines are numbered from 0
in the `logs` slice, and `line` in an error is that number. Process the lines in order, using a
stack of calls that are still open:

- A line starting with `Program log: ` adds the rest of the line (it may be empty) to `messages`
  of the call on top of the stack. With an empty stack it is dropped. Check this **first**: a
  program can print text that looks like a control line, such as `Program log: Program X success`.
- `Program <id> invoke [<n>]` (exactly four space-separated parts, `<n>` a decimal `u32` in
  square brackets): `n` must be the stack size plus 1, otherwise return `Err(BadDepth { line })`.
  Otherwise push a new call with that id and depth, an empty message list, no compute units, no
  children and the outcome `Success` as a placeholder.
- `Program <id> consumed <used> of <limit> compute units` (exactly 8 parts, `<used>` a `u64`;
  `<limit>` is not checked): the call on top of the stack must have this id, otherwise
  `Err(UnmatchedExit { line })`. Store `compute_units = Some(used)`.
- `Program <id> success` and `Program <id> failed: <reason>`: the call on top of the stack must
  have this id, otherwise `Err(UnmatchedExit { line })` (this includes an empty stack). Pop it and
  set its outcome (`Failed(reason)` keeps the reason text exactly as written, after
  `failed: `). Add the finished call to the `children` of the new top of the stack, or to the
  result when the stack is empty.
- Every other line is ignored, and so is a line that looks like one of the forms above but does
  not match it exactly (for example a non-numeric `<used>`).
- When all lines are processed and calls are still open (typically because the node cut the logs
  with `Log truncated`), return `Err(Unclosed { open })` with the number of open calls.

**`unexpected_callees`** is the audit question "which programs did `caller` call that I did not
expect?". Visit the tree in pre-order (a node before its children, siblings in order). At every
node whose `program_id` equals `caller`, look at its **direct** children in order. Collect the
child program ids that are not in `allowed`, each once, in the order first seen.

## Examples

```text
0  Program Router invoke [1]
1  Program log: Instruction: Route
2  Program Amm invoke [2]
3  Program Token invoke [3]
4  Program Token consumed 4645 of 150000 compute units
5  Program Token success
6  Program Amm failed: custom program error: 0x1771
7  Program Router failed: custom program error: 0x1771

-> [ Router (depth 1, messages ["Instruction: Route"], Failed("custom program error: 0x1771"),
      children: [ Amm (depth 2, Failed(same),
        children: [ Token (depth 3, compute_units Some(4645), Success) ]) ]) ]

["Program Amm invoke [2]"]                       -> Err(BadDepth { line: 0 })
["Program Router invoke [1]", "Program Amm success"] -> Err(UnmatchedExit { line: 1 })
["Program Router invoke [1]", "Log truncated"]   -> Err(Unclosed { open: 1 })

Router calls Amm, Rogue, Amm; Amm calls Token; allowed = ["Amm"]
  unexpected_callees(tree, "Router", &["Amm"]) -> ["Rogue"]
  unexpected_callees(tree, "Amm", &[])         -> ["Token"]
```

Real logs use full 32-44 character addresses instead of `Router`, `Amm` and `Token`.

## Constraints

- `logs` can be empty (the result is an empty tree) and can be thousands of lines long.
- Ids are opaque text: do not validate that they are base58.
- The nesting depth is small (a few levels) but `unexpected_callees` may recurse.

## Hints

1. Keep a `Vec<CallNode>` as the stack of open calls. `last_mut()` is the call that receives
   messages and compute units. `pop_if(|top| top.program_id == id)` pops only when the ids match.
2. `text.split(' ').collect::<Vec<_>>()` and a `match` on `parts[..]` with slice patterns such as
   `["Program", id, "success"]` and `["Program", id, "failed:", reason @ ..]` read each line shape
   in one arm.
3. A finished call goes into `stack.last_mut()`'s `children` if there is one, otherwise into the
   result vector.

## Starter code

Write your code in [`src/practice/p0810_program_logs_call_tree.rs`](../src/practice/p0810_program_logs_call_tree.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0810
```

```rust
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Outcome {
    Success,
    Failed(String),
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct CallNode {
    pub program_id: String,
    pub depth: u32,
    pub messages: Vec<String>,
    pub compute_units: Option<u64>,
    pub outcome: Outcome,
    pub children: Vec<CallNode>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LogError {
    BadDepth { line: usize },
    UnmatchedExit { line: usize },
    Unclosed { open: usize },
}

pub fn parse_call_tree(logs: &[&str]) -> Result<Vec<CallNode>, LogError> {
    todo!("Write your solution here")
}

pub fn unexpected_callees(tree: &[CallNode], caller: &str, allowed: &[&str]) -> Vec<String> {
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

    const SYSTEM: &str = "11111111111111111111111111111111";
    const COMPUTE_BUDGET: &str = "ComputeBudget111111111111111111111111111111";
    const TOKEN: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
    const ASSOCIATED_TOKEN: &str = "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL";
    // Synthetic program ids (a router, an AMM and an unknown program), 32 bytes of 0x11, 0x22 and 0x33.
    const ROUTER: &str = "29d2S7vB453rNYFdR5Ycwt7y9haRT5fwVwL9zTmBhfV2";
    const AMM: &str = "3JF3sEqM796hk5WFqA6EtmEwJQ9quALszsfJyvXNQKy3";
    const ROGUE: &str = "4Ss5JMkXAD9Z7cktFEdrqeMuT6jGMF1pVozTyPHZ6zT4";

    fn invoke(id: &str, depth: u32) -> String {
        format!("Program {id} invoke [{depth}]")
    }

    fn success(id: &str) -> String {
        format!("Program {id} success")
    }

    fn failed(id: &str, reason: &str) -> String {
        format!("Program {id} failed: {reason}")
    }

    fn consumed(id: &str, used: u64, limit: u64) -> String {
        format!("Program {id} consumed {used} of {limit} compute units")
    }

    fn log(text: &str) -> String {
        format!("Program log: {text}")
    }

    fn parse(lines: &[String]) -> Result<Vec<CallNode>, LogError> {
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        parse_call_tree(&lines)
    }

    fn call(id: &str, depth: u32, children: Vec<CallNode>) -> CallNode {
        CallNode {
            program_id: id.to_string(),
            depth,
            messages: vec![],
            compute_units: None,
            outcome: Outcome::Success,
            children,
        }
    }

    #[test]
    fn creating_an_associated_token_account() {
        // Shaped like the logs of a create-associated-token-account transaction (numbers are illustrative).
        let logs = [
            "Program ComputeBudget111111111111111111111111111111 invoke [1]",
            "Program ComputeBudget111111111111111111111111111111 success",
            "Program ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL invoke [1]",
            "Program log: Create",
            "Program TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA invoke [2]",
            "Program log: Instruction: GetAccountDataSize",
            "Program TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA consumed 1569 of 393583 compute units",
            "Program return: TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA pQAAAAAAAAA=",
            "Program TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA success",
            "Program 11111111111111111111111111111111 invoke [2]",
            "Program 11111111111111111111111111111111 success",
            "Program log: Initialize the associated token account",
            "Program TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA invoke [2]",
            "Program log: Instruction: InitializeAccount3",
            "Program TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA consumed 4188 of 382518 compute units",
            "Program TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA success",
            "Program ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL consumed 21772 of 400000 compute units",
            "Program ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL success",
        ];
        let tree = parse_call_tree(&logs).unwrap();

        assert_eq!(tree.len(), 2);
        assert_eq!(tree[0], call(COMPUTE_BUDGET, 1, vec![]));

        let ata = &tree[1];
        assert_eq!(ata.program_id, ASSOCIATED_TOKEN);
        assert_eq!(
            ata.messages,
            vec!["Create", "Initialize the associated token account"]
        );
        assert_eq!(ata.compute_units, Some(21772));
        assert_eq!(ata.children.len(), 3);

        let (size, system, init) = (&ata.children[0], &ata.children[1], &ata.children[2]);
        assert_eq!(size.program_id, TOKEN);
        assert_eq!(size.depth, 2);
        assert_eq!(size.messages, vec!["Instruction: GetAccountDataSize"]);
        assert_eq!(size.compute_units, Some(1569));
        assert_eq!(*system, call(SYSTEM, 2, vec![]));
        assert_eq!(init.messages, vec!["Instruction: InitializeAccount3"]);
        assert_eq!(init.compute_units, Some(4188));
    }

    #[test]
    fn the_examples_from_the_statement() {
        let logs = [
            "Program Router invoke [1]",
            "Program log: Instruction: Route",
            "Program Amm invoke [2]",
            "Program Token invoke [3]",
            "Program Token consumed 4645 of 150000 compute units",
            "Program Token success",
            "Program Amm failed: custom program error: 0x1771",
            "Program Router failed: custom program error: 0x1771",
        ];
        let reason = Outcome::Failed("custom program error: 0x1771".to_string());
        let mut token = call("Token", 3, vec![]);
        token.compute_units = Some(4645);
        let mut amm = call("Amm", 2, vec![token]);
        amm.outcome = reason.clone();
        let mut router = call("Router", 1, vec![amm]);
        router.messages = vec!["Instruction: Route".to_string()];
        router.outcome = reason;
        assert_eq!(parse_call_tree(&logs), Ok(vec![router]));

        assert_eq!(
            parse_call_tree(&["Program Amm invoke [2]"]),
            Err(LogError::BadDepth { line: 0 })
        );
        assert_eq!(
            parse_call_tree(&["Program Router invoke [1]", "Program Amm success"]),
            Err(LogError::UnmatchedExit { line: 1 })
        );
        assert_eq!(
            parse_call_tree(&["Program Router invoke [1]", "Log truncated"]),
            Err(LogError::Unclosed { open: 1 })
        );

        let amm = call("Amm", 2, vec![call("Token", 3, vec![])]);
        let tree = vec![call(
            "Router",
            1,
            vec![amm.clone(), call("Rogue", 2, vec![]), amm],
        )];
        assert_eq!(unexpected_callees(&tree, "Router", &["Amm"]), vec!["Rogue"]);
        assert_eq!(unexpected_callees(&tree, "Amm", &[]), vec!["Token"]);
    }

    #[test]
    fn nested_calls_build_a_tree() {
        let logs = [
            invoke(ROUTER, 1),
            log("Instruction: Route"),
            invoke(AMM, 2),
            invoke(TOKEN, 3),
            consumed(TOKEN, 4645, 150000),
            success(TOKEN),
            invoke(TOKEN, 3),
            success(TOKEN),
            success(AMM),
            invoke(ROGUE, 2),
            success(ROGUE),
            success(ROUTER),
        ];
        let tree = parse(&logs).unwrap();
        let mut token = call(TOKEN, 3, vec![]);
        token.compute_units = Some(4645);
        let amm = call(AMM, 2, vec![token, call(TOKEN, 3, vec![])]);
        let mut router = call(ROUTER, 1, vec![amm, call(ROGUE, 2, vec![])]);
        router.messages = vec!["Instruction: Route".to_string()];
        assert_eq!(tree, vec![router]);
    }

    #[test]
    fn several_top_level_calls_stay_separate() {
        let logs = [
            invoke(AMM, 1),
            success(AMM),
            invoke(ROUTER, 1),
            invoke(AMM, 2),
            success(AMM),
            success(ROUTER),
            invoke(AMM, 1),
            success(AMM),
        ];
        let tree = parse(&logs).unwrap();
        let ids: Vec<&str> = tree.iter().map(|n| n.program_id.as_str()).collect();
        assert_eq!(ids, vec![AMM, ROUTER, AMM]);
        assert_eq!(tree[1].children, vec![call(AMM, 2, vec![])]);
    }

    #[test]
    fn a_program_may_call_itself() {
        let logs = [invoke(AMM, 1), invoke(AMM, 2), success(AMM), success(AMM)];
        assert_eq!(
            parse(&logs),
            Ok(vec![call(AMM, 1, vec![call(AMM, 2, vec![])])])
        );
    }

    #[test]
    fn failures_keep_their_reason_text() {
        let reason = "custom program error: 0x1771";
        let logs = [
            invoke(ROUTER, 1),
            invoke(AMM, 2),
            log("AnchorError thrown in programs/amm/src/lib.rs:42. Error Number: 6001."),
            consumed(AMM, 12000, 180000),
            failed(AMM, reason),
            consumed(ROUTER, 50000, 200000),
            failed(ROUTER, reason),
        ];
        let tree = parse(&logs).unwrap();
        assert_eq!(tree[0].outcome, Outcome::Failed(reason.to_string()));
        assert_eq!(tree[0].compute_units, Some(50000));
        assert_eq!(
            tree[0].children[0].outcome,
            Outcome::Failed(reason.to_string())
        );
        assert_eq!(tree[0].children[0].compute_units, Some(12000));

        let spaced = [
            invoke(AMM, 1),
            failed(AMM, "invalid  account data for instruction"),
        ];
        assert_eq!(
            parse(&spaced).unwrap()[0].outcome,
            Outcome::Failed("invalid  account data for instruction".to_string())
        );
    }

    #[test]
    fn noise_is_ignored_and_messages_are_taken_verbatim() {
        let logs = [
            invoke(ROUTER, 1),
            log("Program Amm success"),
            "Program data: AAECAw==".to_string(),
            format!("Program return: {ROUTER} AQ=="),
            "Program consumption: 12345 units remaining".to_string(),
            format!("Program {ROUTER} consumed lots of 200000 compute units"),
            log(""),
            "something else entirely".to_string(),
            "".to_string(),
            success(ROUTER),
        ];
        let tree = parse(&logs).unwrap();
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].messages, vec!["Program Amm success", ""]);
        assert_eq!(tree[0].compute_units, None);
        assert_eq!(tree[0].outcome, Outcome::Success);
    }

    #[test]
    fn empty_logs_give_an_empty_tree() {
        assert_eq!(parse_call_tree(&[]), Ok(vec![]));
        assert_eq!(parse_call_tree(&["Program log: hello"]), Ok(vec![]));
    }

    #[test]
    fn invoke_depth_must_match_the_stack() {
        assert_eq!(
            parse(&[invoke(AMM, 2)]),
            Err(LogError::BadDepth { line: 0 })
        );
        assert_eq!(
            parse(&[invoke(ROUTER, 1), invoke(AMM, 3)]),
            Err(LogError::BadDepth { line: 1 })
        );
        assert_eq!(
            parse(&[invoke(ROUTER, 1), invoke(AMM, 1)]),
            Err(LogError::BadDepth { line: 1 })
        );
        assert_eq!(
            parse(&[invoke(ROUTER, 1), success(ROUTER), invoke(AMM, 2)]),
            Err(LogError::BadDepth { line: 2 })
        );
    }

    #[test]
    fn exits_must_match_the_call_on_top() {
        assert_eq!(
            parse(&[success(AMM)]),
            Err(LogError::UnmatchedExit { line: 0 })
        );
        assert_eq!(
            parse(&[failed(AMM, "boom")]),
            Err(LogError::UnmatchedExit { line: 0 })
        );
        assert_eq!(
            parse(&[invoke(ROUTER, 1), success(AMM)]),
            Err(LogError::UnmatchedExit { line: 1 })
        );
        assert_eq!(
            parse(&[invoke(ROUTER, 1), invoke(AMM, 2), success(ROUTER)]),
            Err(LogError::UnmatchedExit { line: 2 })
        );
        assert_eq!(
            parse(&[invoke(ROUTER, 1), consumed(AMM, 5, 10)]),
            Err(LogError::UnmatchedExit { line: 1 })
        );
    }

    #[test]
    fn truncated_logs_leave_calls_open() {
        let logs = [
            invoke(ROUTER, 1),
            invoke(AMM, 2),
            log("swapping"),
            "Log truncated".to_string(),
        ];
        assert_eq!(parse(&logs), Err(LogError::Unclosed { open: 2 }));
        assert_eq!(
            parse(&[invoke(ROUTER, 1), success(ROUTER), invoke(AMM, 1)]),
            Err(LogError::Unclosed { open: 1 })
        );
    }

    #[test]
    fn finds_callees_that_are_not_allowed() {
        let amm = call(AMM, 2, vec![call(TOKEN, 3, vec![])]);
        let first_route = call(
            ROUTER,
            1,
            vec![amm.clone(), call(ROGUE, 2, vec![]), amm.clone()],
        );
        let second_route = call(
            ROUTER,
            1,
            vec![call(ROGUE, 2, vec![]), call(TOKEN, 2, vec![])],
        );
        let tree = vec![first_route, second_route];

        assert_eq!(
            unexpected_callees(&tree, ROUTER, &[AMM]),
            vec![ROGUE, TOKEN]
        );
        assert_eq!(
            unexpected_callees(&tree, ROUTER, &[AMM, ROGUE, TOKEN]),
            Vec::<String>::new()
        );
        assert_eq!(
            unexpected_callees(&tree, ROUTER, &[]),
            vec![AMM, ROGUE, TOKEN]
        );
    }

    #[test]
    fn callers_are_found_at_any_depth() {
        let amm = call(
            AMM,
            2,
            vec![call(TOKEN, 3, vec![]), call(SYSTEM, 3, vec![])],
        );
        let tree = vec![call(ROUTER, 1, vec![amm])];
        assert_eq!(unexpected_callees(&tree, AMM, &[TOKEN]), vec![SYSTEM]);
        assert_eq!(unexpected_callees(&tree, AMM, &[]), vec![TOKEN, SYSTEM]);
        // Only direct children count: the router never calls Token itself.
        assert_eq!(
            unexpected_callees(&tree, ROUTER, &[AMM]),
            Vec::<String>::new()
        );
        assert_eq!(unexpected_callees(&tree, TOKEN, &[]), Vec::<String>::new());
        assert_eq!(unexpected_callees(&tree, ROGUE, &[]), Vec::<String>::new());
        assert_eq!(unexpected_callees(&[], AMM, &[]), Vec::<String>::new());
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** one pass over the lines with a stack of open calls. An `invoke` line pushes a call, and
a `success` or `failed:` line pops it and attaches it to its parent, so the call tree appears in
post-order. The audit function is a recursive walk that compares each node's id with `caller`.

**Rust concepts:**
- Slice patterns on a `Vec<&str>` (`match parts[..]`) with string-literal elements and a rest
  pattern `reason @ ..` replace chains of `starts_with` and `split` calls.
- [`Vec::pop_if`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.pop_if) pops the last
  element only when a condition holds, which is exactly "the closing line must match the
  call on top".
- `let ... else { return Err(...) }` keeps the error paths flat.
- A tree is built bottom-up by moving finished nodes into their parent's `children`: no
  `Rc` or `RefCell` is needed because each node has exactly one owner.
- Recursion over `&[CallNode]` with an `&mut Vec<String>` accumulator walks the tree in
  pre-order without cloning the tree.

```rust
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Outcome {
    Success,
    Failed(String),
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct CallNode {
    pub program_id: String,
    pub depth: u32,
    pub messages: Vec<String>,
    pub compute_units: Option<u64>,
    pub outcome: Outcome,
    pub children: Vec<CallNode>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LogError {
    BadDepth { line: usize },
    UnmatchedExit { line: usize },
    Unclosed { open: usize },
}

fn close_call(
    stack: &mut Vec<CallNode>,
    roots: &mut Vec<CallNode>,
    program_id: &str,
    outcome: Outcome,
    line: usize,
) -> Result<(), LogError> {
    let Some(mut call) = stack.pop_if(|top| top.program_id == program_id) else {
        return Err(LogError::UnmatchedExit { line });
    };
    call.outcome = outcome;
    match stack.last_mut() {
        Some(parent) => parent.children.push(call),
        None => roots.push(call),
    }
    Ok(())
}

pub fn parse_call_tree(logs: &[&str]) -> Result<Vec<CallNode>, LogError> {
    let mut roots = Vec::new();
    let mut stack: Vec<CallNode> = Vec::new();
    for (line, text) in logs.iter().enumerate() {
        if let Some(message) = text.strip_prefix("Program log: ") {
            if let Some(top) = stack.last_mut() {
                top.messages.push(message.to_string());
            }
            continue;
        }
        let parts: Vec<&str> = text.split(' ').collect();
        match parts[..] {
            ["Program", id, "invoke", depth] => {
                let depth = depth
                    .strip_prefix('[')
                    .and_then(|d| d.strip_suffix(']'))
                    .and_then(|d| d.parse::<u32>().ok());
                let Some(depth) = depth else { continue };
                if depth as usize != stack.len() + 1 {
                    return Err(LogError::BadDepth { line });
                }
                stack.push(CallNode {
                    program_id: id.to_string(),
                    depth,
                    messages: Vec::new(),
                    compute_units: None,
                    outcome: Outcome::Success,
                    children: Vec::new(),
                });
            }
            ["Program", id, "consumed", used, "of", _, "compute", "units"] => {
                if let Ok(used) = used.parse::<u64>() {
                    let Some(top) = stack.last_mut().filter(|top| top.program_id == id) else {
                        return Err(LogError::UnmatchedExit { line });
                    };
                    top.compute_units = Some(used);
                }
            }
            ["Program", id, "success"] => {
                close_call(&mut stack, &mut roots, id, Outcome::Success, line)?;
            }
            ["Program", id, "failed:", ref reason @ ..] => {
                let outcome = Outcome::Failed(reason.join(" "));
                close_call(&mut stack, &mut roots, id, outcome, line)?;
            }
            _ => {}
        }
    }
    if stack.is_empty() {
        Ok(roots)
    } else {
        Err(LogError::Unclosed { open: stack.len() })
    }
}

pub fn unexpected_callees(tree: &[CallNode], caller: &str, allowed: &[&str]) -> Vec<String> {
    fn walk(nodes: &[CallNode], caller: &str, allowed: &[&str], found: &mut Vec<String>) {
        for node in nodes {
            if node.program_id == caller {
                for child in &node.children {
                    if !allowed.contains(&child.program_id.as_str())
                        && !found.contains(&child.program_id)
                    {
                        found.push(child.program_id.clone());
                    }
                }
            }
            walk(&node.children, caller, allowed, found);
        }
    }
    let mut found = Vec::new();
    walk(tree, caller, allowed, &mut found);
    found
}
```

Full tested solution: [`src/solutions/p0810_program_logs_call_tree.rs`](../src/solutions/p0810_program_logs_call_tree.rs)

</details>
