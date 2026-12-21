# Rust, Solana & Solidity Practice: 750 Problems for Blockchain, Security & Rust Backend Jobs

> Lesson 11 of this repository. Level 1 (100 problems) covers the language basics. Levels 2-10
> (50 problems each) are built from real job descriptions and interview questions for Rust
> blockchain (Solana, EVM) and Rust backend roles. Level 11 (50 problems) is interview practice:
> real take-homes, live-coding rounds and code reviews. Levels 12-14 (50 problems each) go deeper
> into the two job tracks with the most openings for 2027: Solana program development (Anchor,
> Pinocchio, TypeScript clients), Solidity development (Foundry, Hardhat 3, TypeScript with viem),
> and smart-contract security and auditing on both chains. Every problem in levels 2-14 starts with a
> **Real-world context** section that quotes the job requirement it trains and links the posting.
> Every problem has a statement, starter code, tests and a full, tested answer.

## Levels

| Level | Problems | Focus |
| ----- | -------- | ----- |
| [1. Basics](level_01_basics/README.md) | 0001-0100 | variables, scalar types, operators, control flow, loops, functions |
| [2. Ownership & Memory Management](level_02_ownership_memory/README.md) | 0101-0150 | moves, borrowing, slices, lifetimes, `Drop`/RAII, `Box`, `Rc`, `RefCell`, `Weak`, `Cow` |
| [3. Types, Traits & Domain Modeling](level_03_types_traits_modeling/README.md) | 0201-0250 | newtypes, enums as state machines, traits, generics, invalid states made unrepresentable |
| [4. Errors, Collections & Iterators](level_04_errors_collections_iterators/README.md) | 0301-0350 | custom errors, `?`, collections, iterator pipelines, the payment-engine take-home, interview DSA |
| [5. Concurrency & Thread Safety](level_05_concurrency/README.md) | 0401-0450 | threads, `Arc`, `Mutex`, `RwLock`, channels, atomics, `Send`/`Sync`, worker pools |
| [6. Async Rust & Backend Services](level_06_async_backend/README.md) | 0501-0550 | futures, Tokio, Axum, rate limiting, caching, retries, indexers |
| [7. Blockchain Core & Cryptography](level_07_blockchain_core/README.md) | 0601-0650 | encodings, SHA-256, Merkle trees, Schnorr and threshold signatures, finite fields, hash-based signatures, mempool, consensus, write-ahead logs |
| [8. EVM & Solidity](level_08_evm_solidity/README.md) | 0701-0750 | ABI, storage slots, keccak, typed transactions and EIP-7702, an EVM stack machine in Rust; Solidity contracts with Foundry (tokens, RWA, intents, proxies, DeFi) |
| [9. Solana Program Development](level_09_solana_programs/README.md) | 0801-0850 | accounts, raw entrypoint input, v0 transactions, PDAs, CPI, security checks, SPL tokens and Token-2022, Anchor + LiteSVM |
| [10. Performance, Systems & Trading Engines](level_10_performance_trading/README.md) | 0901-0950 | benchmarks, memory layout, `unsafe`, lock-free queues, FIX, order books, matching engines, perpetual funding and ADL |
| [11. Interview Practice](level_11_interview_prep/README.md) | 1001-1050 | live coding, DSA at crypto firms, async rounds, take-homes, code review, Solana/EVM rounds, system design |
| [12. Solana Advanced](level_12_solana_advanced/README.md) | 1101-1150 | Anchor 1.x account design, Token-2022 extensions and transfer hooks, Pinocchio and compute units, program testing, DeFi and payment programs, TypeScript clients with `@solana/kit` |
| [13. Solidity Advanced](level_13_solidity_advanced/README.md) | 1201-1250 | Foundry testing in depth, DeFi (lending, AMM, vaults), stablecoins and RWA, cross-chain messaging, upgrades and governance, Hardhat 3 + viem in TypeScript |
| [14. Security & Audit](level_14_security_audit/README.md) | 1301-1350 | exploit-and-fix on EVM and Solana, incident replays, fuzz and invariant tests that find bugs, audit reports, audit capstones |

## Learning path

```
1 -> 2 -> 3 -> 4 -> 7 -> Solana track: 9 -> 12 --\
                    \-> EVM track:    8 -> 13 ---+-> 14 (security & audit) -> 11 (interview practice)
```

Do levels 1-4 and 7 first. Then follow the Solana track (9, 12) and the EVM track (8, 13), in parallel or one
after the other, and finish with security (14) and interview practice (11). Levels 5, 6 and 10 (concurrency,
async backends, performance and trading engines) are optional for Solana and Solidity roles and core for Rust
backend and trading-infrastructure roles.

## How to practise

Each level is an independent project: a Cargo package, plus `solidity/` (Foundry), `anchor/` (Solana programs)
or `ts/` (TypeScript) where the level needs them. The Rust layout:

```
level_01_basics/
├── README.md              # what this level covers + the list of problems
├── exercises/             # one Markdown file per problem: READ THE PROBLEM HERE
│   └── p0001_fizz_buzz.md
└── src/
    ├── practice/          # starter code with todo!(): WRITE YOUR SOLUTION HERE
    └── solutions/         # complete reference solutions (all tested)
```

1. Open a problem in `exercises/` (for example `level_01_basics/exercises/p0001_fizz_buzz.md`) and read
   the statement, examples, constraints and hints.
2. Write your code in the file with the same name in `src/practice/`, replacing every `todo!(...)`.
   Do not edit the tests at the bottom of the file.
3. Run the tests for that problem:
   ```bash
   cd learn_11_leetcode_practice/level_01_basics
   cargo test practice::p0001
   ```
4. When all tests pass (or you are stuck), open the **Answer** section at the end of the Markdown file.
   It explains the idea, the complexity and the Rust concepts, and shows the full solution.
5. Record your progress in the repository README (solved / started problems per level):
   ```bash
   python3 -I learn_11_leetcode_practice/tools/progress.py   # run from the repository root
   ```

Your code is safe when problems are updated: `src/practice/.generated` remembers which starter files are
untouched, and `tools/generate.py` only rewrites those. Files you edited are never overwritten (unless you run
`tools/generate.py <level> --reset-practice` on purpose).

Problems marked **LC** in a level's table use LeetCode's exact Rust signature, so you can submit them on
LeetCode: paste the `impl Solution { ... }` block (for design problems, the struct and its `impl` blocks) with the
`use std::...` lines and any constants or helpers of your own that it needs, but not `use crate::...` lines,
`pub struct Solution;` or LeetCode's own types (`ListNode`, `TreeNode`, `NestedInteger`). Problems marked **Adapted from LC** keep the idea
but use a different API (for example because LeetCode has no Rust template for them).

Requirements: Rust 1.99 or newer (edition 2024). Most levels use only the standard library. The exceptions
(each level's README has the details):

- Levels 6 and 11 use Tokio, Axum, Tower and Serde: the first `cargo test` downloads them.
- Level 8, problems 0726-0750, are Solidity contracts tested with [Foundry](https://getfoundry.sh/introduction/installation)
  (`forge`); `forge-std` is included in `level_08_evm_solidity/solidity/lib/`.
- Levels 9, 12 and 14 have Solana programs (Anchor 1.2 and Pinocchio) in `<level>/anchor/`, built with
  `cargo build-sbf` from the [Solana (Agave) tools](https://docs.anza.xyz/cli/install) 4.1 or newer and tested with
  LiteSVM.
- Levels 13 and 14 have Solidity problems tested with Foundry; `forge-std` and OpenZeppelin Contracts are included
  in `<level>/solidity/lib/`.
- Levels 12 and 13 have TypeScript problems in `<level>/ts/` that need [Node.js](https://nodejs.org/) 22 or newer:
  run `npm ci` once inside `ts/` (level 12: `@solana/kit` and LiteSVM; level 13: Hardhat 3 and viem).

Build outputs take disk space: `target/` (Rust and Solana), `out/` and `cache/` (Foundry), `node_modules/`,
`artifacts/` and `cache/` (Node and Hardhat) are ignored by git and safe to delete whenever you need the space;
the next build recreates them.

## For authors

Problems are written once, in `src/solutions/`; the Markdown exercises, the starter code and the tables are
generated from them. See [tools/CONVENTIONS.md](tools/CONVENTIONS.md), then:

```bash
python3 -I tools/generate.py level_01_basics --force   # regenerate exercises/, src/practice/, README table
python3 -I tools/check.py level_01_basics              # compile, test, lint and validate one level
python3 -I tools/check.py --all                        # validate everything
```

The LeetCode problem index used to validate numbers, titles and slugs comes from the public dataset
[kaysss/leetcode-problem-set](https://huggingface.co/datasets/kaysss/leetcode-problem-set).
