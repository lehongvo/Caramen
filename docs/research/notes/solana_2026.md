# Solana Rust job research 2026-12-19 (agent report, condensed)
Postings:
- Zama | Web3 Solana Program Engineer | ~2026-12-08 | https://web3.career/solana-program-engineer-zama/156736 | "Rust, Anchor, SPL Token, Mollusk"; "You know SPL Token and Token-2022."; "tests, invariants and fuzzing"
- DTCC | SE Smart Contracts (Soroban and Solana) | ~2026-12-08 | https://web3.career/software-engineer-smart-contracts-digital-assets-thedepositorytrust-amp-clearingcorporation-dtcc/156726 | "Experience developing Rust smart contracts in a production environment"
- Helius | Senior Rust Engineer Privacy | ~2026-11-26 | https://web3.career/senior-rust-engineer-privacy-helius/156534
- Helius | Backend Data Platform | 2026-08-19 | https://jobs.ashbyhq.com/helius/2548cac4-348b-4103-8f8c-79c510fbd009 | "Experience with distributed systems, storage engines, or streaming infrastructure"
- Anza | SE Storage | 2026-11-05 | https://apply.workable.com/j/F834647187 | "modern async interfaces like io_uring."
- Anza | Senior SWE Generalist/Consensus | 2026 | https://apply.workable.com/j/C3154D9B03 | "Experience with performance profiling and optimization techniques."
- Syndica | Senior SE (Zig/Rust) | ~2026-11 | https://web3.career/senior-software-engineer-zig-rust-syndica/156031
- Squads | Senior Security Engineer | ~2026-10 | https://web3.career/senior-security-engineer-product-infrastructure-squads/155069 | "Experience reviewing Solana programs (Rust/Anchor)"
- Jito | Senior SWE JTX | 2026-03-22 | https://jobs.lever.co/jito.wtf/86939232-2bd9-41c4-b7a4-5ed629758f22
- M0 | Senior Solana Engineer | ~2026-05, closed | https://venturecareers.galaxy.com/companies/m0/jobs/80052100-senior-solana-engineer | "with a focus on Token-2022 extensions"; "writing comprehensive tests, invariants, and fuzz harnesses"; "Optimize programs for compute unit usage, account size, and transaction packing."
- Solana Foundation | Solana Program Engineer | https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer | "Understanding of state compression, account metering, and program optimization"
- lightcone.trade | Staff Engineer | closed | https://jobs.solana.com/companies/lightcone-trade/jobs/75574340-staff-engineer-solana | "Anchor is a must; Pinocchio a plus"
- R3 | Corda Solana On-Chain Rust Engineer | closed | https://jobs.solana.com/companies/r3/jobs/52582636-corda-solana-on-chain-rust-engineer | "Experience with Pinocchio and zero copy"
- Reflect | Protocol Engineer | closed | https://jobs.solana.com/companies/reflect-3-85cbf5dd-d74e-4be7-8b71-6f87ff6d1325/jobs/63480913-protocol-engineer | "Familiarity with the Pinocchio framework or native Solana programs."
- Triton One | Senior Rust SWE low-latency networking | closed | https://jobs.solana.com/companies/triton-one-2/jobs/68747767-senior-rust-software-engineer-low-latency-networking
Skill freq (17): Rust 17; systems/perf 8; Anchor 8; security 5; distributed/storage/streaming 4; Go/TS 4; Pinocchio 3 (plus); SPL/Token-2022 3; CU optimization 3; account model/PDA/CPI 3; tests/invariants/fuzz 2; privacy 2; Mollusk 1.
Changes:
- Anchor 1.0 (2026-04): LiteSVM test template, Surfpool, dup mutable accounts fail by default https://www.anchor-lang.com/docs/updates/release-notes/1-0-0
- Anchor v2 rc https://v2.anchor-lang.com/docs/updates/release-notes/1-0-3/
- p-token SIMD-0266, 4645 -> 76 CU transfer, no_std core programs https://anza.xyz/blog/febo-on-pinocchio-p-token-and-pushing-solanas-limits
- Pinocchio vs Quasar https://docs.chainstack.com/docs/solana-pinocchio-vs-quasar
- Alpenglow (vendor doc, verify) https://docs.chainstack.com/docs/solana-alpenglow-consensus
- 100M CU blocks SIMD-0286 https://solana.com/upgrades/100m-cu-blocks ; CPI depth 4->8 SIMD-0268 https://solana.com/upgrades/cpi-nesting-depth (snippets)
- Helius acquires Light Protocol https://theblock.co/news/deals/2026-06-10-solana-infrastructure-firm-helius-acquires-light-protocol-expand-onchain-privacy-403982
- Testing stack LiteSVM/Mollusk/Surfpool https://devrels.xyz/articles/rust-anchor-quasar-solana-program-stack
Ideas: Anchor vs raw no_std escrow CU diff; zero-copy Pod accounts; account-confusion lab; lamport conservation fuzzer; batch-instruction decoder no alloc; Token-2022 TLV parser; tx-size packer with ALTs under 1232 bytes; stream consumer with slot gaps/rollback; AccountsDB-lite mmap; SPSC + UDP; concurrent Merkle tree.
