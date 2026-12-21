# Infra / ZK / exchange Rust job research 2026-12-19 (agent report, condensed)

Method: ATS APIs of ~45 crypto companies: 1,589 postings with dates; 97 mention Rust (6%); 19 Rust-heavy 2026 postings; 12/19 are exchange/trading/security.

Postings:
- Polygon Labs | Senior Rust Engineer (Agglayer, paychannels) | 2026-11-27 | https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9 | "Strong command of Rust's ownership model, asynchronous programming, concurrency, and error handling." / "reason about protocol state transitions, signatures, and data integrity"
- Matter Labs | SWE Node (ZKsync OS) | 2026-11-26 | https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92 | "depth in consensus or peer-to-peer networking" / "used property-based testing or fuzzing on real code"
- Helius | Senior Rust Engineer, Privacy | ~2026-11-26 | https://web3.career/senior-rust-engineer-privacy-helius/156534 | "get zero-knowledge proofs running in production" / "Trusted execution environment experience (Nitro Enclaves, Intel SGX/TDX"
- Anza | SWE Storage (Agave) | ~2026-11 | https://web3.career/software-engineer-storage-anza/156022 | "memory-mapped files, page caching, index structures"
- QuickNode | Sr SWE Go & Rust | 2026-09-21 | https://jobs.ashbyhq.com/quicknode/b81545ab-8cb3-44d2-b98b-b29a8d4c15ea | "node or RPC infrastructure, data-streaming pipelines"
- Mysten Labs | Security Engineer | 2026-10-20 | https://jobs.ashbyhq.com/mystenlabs/eb26b54f-bd8c-4bcb-ab5a-a9aafad09960 | "CodeQL, Semgrep, taint analysis, fuzzing"
- Kraken | Sr SWE Rust Backend Pro | 2026-11-02 | https://jobs.ashbyhq.com/kraken.com/c0d90cde-96ab-455a-b613-16b2f395e683 | "Proficient in writing network services or asynchronous code in Rust" / "RPC protocols, Kafka, and Event-Driven Systems"
- OKX | Rust Developer, Exchange OS Trading Engine | 2026-10-06 | https://job-boards.greenhouse.io/okx/jobs/8014194003 | "order book design, margin systems, liquidation and ADL, settlement, and risk engines"
- Blockchain.com | Rust & DeFi Back-End | 2026-12-11 | https://job-boards.greenhouse.io/blockchain/jobs/8476428 | "Experience with cross-chain bridges, stablecoin or tokenised-asset flows"
- FalconX | Sr Trading Systems Developer | 2026-09-16 | https://job-boards.greenhouse.io/falconx/jobs/4734064005 | "low-latency Rust and/or Java" / "lock-free programming"
- Coinbase | Staff Blockchain Security Engineer | 2026-12-10 | https://www.coinbase.com/careers/positions/8448640?gh_jid=8448640 | "MPC/threshold cryptography"
- Paxos | Staff SWE Blockchain | 2026-12-11 | https://jobs.ashbyhq.com/paxos/1e3d91f2-ac26-4377-a2ab-f69acb8fb4a4 | "account-based and UTXO models, and cryptographic signing"
- Ripple | Staff SWE Trust Platform | 2026-12-16 | https://ripple.com/careers/all-jobs/job/8495698?gh_jid=8495698 | "regulator-grade audit trails"
- Aptos Labs | Sr SWE Trading Infrastructure | 2026-08-03 | https://job-boards.greenhouse.io/aptoslabs/jobs/4720881005
Public ZK/DA/cross-chain core roles mostly absent (Succinct, Aztec, Eigen, Celestia, StarkWare, LayerZero, Wormhole, Parity, Nethermind, Fireblocks, Anchorage: no 2026 Rust postings).

Skill frequency (19): trading/exchange 17; applied crypto signing/keys 12; async/concurrency/lock-free 12; low-latency 11; distributed 10; Kafka/event-driven/RPC 10; payments/stablecoin 9; C++/Java 9; EVM/Solana/Move 8; fuzz/property 4; storage engines 4; Go 3 (+4 hand-read); ZK 2-3; consensus/P2P 2; MPC/TEE (Coinbase, Helius). "Use AI tools" explicit (Coinbase, Matter Labs, Aptos).

Trends:
- Real-time proving done; focus on soundness 100->128-bit: https://blog.ethereum.org/2025/12/18/zkevm-security-foundations ; https://blog.succinct.xyz/real-time-proving-16-gpus/
- x402 Foundation 2026-07-14: https://www.linuxfoundation.org/press/linux-foundation-announces-operational-launch-of-x402-foundation-to-standardize-internet-native-payments-for-ai-agents-and-applications
- Tempo stablecoin payouts/machine payments: https://docs.stripe.com/stablecoins/ecosystem/tempo
- GENIUS Act OCC rule effective 2027-01-18 (snippet): https://www.theblock.co/news/regulation/2026-10-21-aba-occ-genius-rewards-rule-421470
- Post-quantum Ethereum target H1 2027: https://pq.ethereum.org/
- MPC/TEE in Coinbase/Helius postings; NIST MPTS 2026.

Exercise ideas: order book replay determinism; perp margin/liquidation/ADL i128; payment channel ledger with dispute window; 402-style paywall verifier (signed auth, expiry, nonce, idempotent settlement); stablecoin issuer ledger (1:1 reserve, redemption queue, double entry); XMSS-lite (Winternitz OTS + Merkle, state reuse guard); FROST-lite 2-of-3 threshold Schnorr toy group; mini FRI over Goldilocks with Fiat-Shamir + soundness from query count; RV32I subset trace + constraint checker; crash-safe WAL truncate-at-every-offset; HotStuff-style BFT simulator with seeded drops; reorg-safe indexer; loom SPSC; differential fuzz u256/RLP.
