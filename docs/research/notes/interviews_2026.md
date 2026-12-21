# Interview research 2026-12-19 (agent report, condensed)

Pipelines:
- Exchange (Coinbase): OA with AI -> onsite: block-mining algorithm (fee/size + dependency chains), AI-assisted repo round (find bug, add feature, review PR, debug prod), crypto order-placement system design, behavioral incl. AI use. AI-use evaluation in all rounds since Mar 2026. S1 S2 S3
- Protocol/infra startup: HM chat -> take-home (3h limit, AI allowed, submit prompts: Bilinear S5; Scroll 2 Rust exercises S6; Cow Protocol PR take-home G1; Input Output async parser G2; Kraken Feb 2026 Rust take-home G4; Chainlink 6-8h G6) -> live follow-up walkthrough.
- Rust systems loop: recruiter -> phone screen or 3-5h take-home -> 3-4 x 60 min onsite; mid-level algorithm then ownership + concurrency follow-ups (S10, Aug 2026).
- Freelance: Lemon.io: profile review of mainnet programs, 15-min task, live interview (account model, PDAs, CPIs, CU, priority fees, attacks; live coding; security review of interviewer's program; CU optimization) S19. Triton One 15+60 min S20. Upwork: GitHub/portfolio, practical assessment, paid architecture-review milestone U1 U3; Rust/MEV sprint paid per tested commit U2.
- 2025-26 changes: take-homes mostly AI-permitted with live follow-up as the real evaluation; quant firms ban AI (S4, S22); repo-debugging / code-review rounds replace puzzles (S1, S3).

Ranked question types: 1 take-home + live walkthrough; 2 Rust fundamentals / compile errors; 3 concurrency+async; 4 domain-flavored algorithms (LRU, rate limiter, matching engine, block packing); 5 security/code review (Solana owner/signer/overflow/arbitrary CPI/account confusion/PDA collisions/stale after CPI; EVM reentrancy/replay/approve race/proxy layout); 6 crypto system design (exchange, wallet tiers, deposits, withdrawals); 7 behavioral / explain project / AI use.

Real tasks: merkle-tree-service depth 32, 5 endpoints, 3h (Bilinear S5); scroll-revm custom precompile counting zero bytes of account code (S6); reth ExEx indexing CommitBatch/RevertBatch (S6); eth_getBlockByNumber caching proxy with LRU + reorg near tip (S7); order matching engine buy/sell/modify/cancel/print (Akuna S8); payment engine CSV disputes/chargebacks (S9); Coinbase block mining fee/size with dependencies (S2); Coinbase AI repo round (S2); telemetry anomaly stream under latency budget (S10); weekend take-homes LRU, thread-safe queue, async client with retry, CSV, CLI (S12); audit a Solana token ledger + report + fix (S18); interviewing.io Rust mocks: rate limiter, leaderboard, meeting rooms, k nearest (S14); IO async protocol parser (G2); Rust/MEV Flashbots bundles + KMS sprint (U2).

Sources:
S1 https://algo.monster/ai-coding-interview/coinbase
S2 https://prachub.com/interview-experiences/coinbase-software-engineer-interview-experience-three-oas-a-block-mining-coding-round-and-two-ai-assisted-rounds
S3 https://scrapbox.io/ohbarye/Interviewing_Engineers_in_the_AI_Era:_Lessons_from_a_Year_of_Rebuilding
S4 https://www.techinterview.org/post/3233474911/ai-tool-policy-tracker-tech-companies-2026/
S5 https://hackmd.io/@alrevuelta/S1kErkwUex
S6 https://github.com/scroll-tech/rust-interview
S7 https://github.com/miscoler/ethereum-proxy
S8 https://prachub.com/interview-questions/implement-an-order-matching-engine-supporting-buy-sell-modify-cancel-and-print
S9 https://github.com/junjunjd/PaymentEngine/blob/main/README.md
S10 https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/
S11 https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/
S12 https://dev.to/oxidementor/stuck-on-a-rust-take-home-challenge-heres-how-to-pass-it-cga
S13 https://corrode.dev/blog/hiring-rust-engineers/
S14 https://interviewing.io/rust-interview-questions
S15 https://neodyme.io/en/blog/solana_common_pitfalls
S16 https://www.zellic.io/blog/the-vulnerabilities-youll-write-with-anchor
S17 https://rareskills.io/post/solidity-interview-questions
S18 https://ubc-blockchain.gitbook.io/solana/deeper-dive-into-smart-contracts/security/assignment-audit-a-smart-contract
S19 https://lemon.io/for-developers/solana-developer-jobs/
S20 https://jobs.solana.com/companies/triton-one-2/jobs/68747767-senior-rust-software-engineer-low-latency-networking
S21 https://www.techinterview.org/post/3233474481/system-design-design-coinbase-crypto-exchange-wallet-custody-trading-engine-blockchain-integration-compliance-security/
S22 https://news.ycombinator.com/item?id=49162299
S24 https://users.rust-lang.org/t/interview-preparation-blockchain-rust/128548
Snippet-only: G1 Cow Protocol glassdoor; G2 Input Output glassdoor (https://www.glassdoor.co.uk/Interview/Input-Output-Interview-E2303842-RVW80809607.htm); G4 Kraken glassdoor; G6 Chainlink glassdoor; U1 https://www.upwork.com/freelance-jobs/apply/Senior-Solana-Rust-Blockchain-Engineer-Core-Protocol-Backend_~022095922941515783295/ ; U2 https://www.upwork.com/freelance-jobs/apply/Rust-MEV-Closer-Wire-Existing-Monorepo-Private-Flashbots-Bundles-GCP-KMS-Day-Sprint_~022099528604989597277/
