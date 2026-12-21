# Thiết kế lại learn_11 (level 02–11) theo thị trường Rust blockchain/backend 2027–2028

- Ngày: 2026-12-18
- Trạng thái: **xong toàn bộ level 02–10 (2026-12-19)**: 450 bài, mỗi level 50 bài, `check.py` 0 lỗi. Level 06 dùng Tokio + Axum; level 08 gồm 25 bài Rust + 25 bài Solidity/Foundry (`solidity/`); level 09 gồm 17 bài Rust thuần (mini-runtime std: 0801–0810, 0823–0825, 0834, 0836, 0837, 0848) + 33 chương trình Anchor 0.32 test bằng LiteSVM (`anchor/`). Giai đoạn 1 (level 02): `docs/superpowers/plans/2026-12-18-learn11-phase1-foundation-level02.md`.
- Cập nhật 2026-12-19 (**đã xong 2026-12-20**): nghiên cứu lại thị trường 2026 (báo cáo: `docs/research/2026-12-19-blockchain-rust-job-market.md`), thay 24 bài ở level 03–10 để bám yêu cầu 2027–2028 (mục 4.5) và thêm **level 11 – Interview Practice** (1001–1050, `level_11_interview_prep/`). Tổng cộng 500 bài ở level 02–11; `check.py --all` 0 lỗi. Các bài review (1023, 1034–1040, 1042, 1050) dùng dòng `**Review task:**` thay cho `todo!()`.
- Cập nhật 2026-12-21 (**đã xong 2026-12-21**): nghiên cứu thị trường Solidity, Solana và audit (báo cáo `docs/research/2026-12-21-solidity-solana-audit-market.md`, ghi chú `docs/research/notes/`), thêm **level 12 – Solana Advanced** (1101–1150: Anchor 1.2.2, Token-2022, Pinocchio, client TypeScript `@solana/kit`), **level 13 – Solidity Advanced** (1201–1250: Foundry 1.11, Hardhat 3 + TypeScript/viem) và **level 14 – Security & Audit** (1301–1350: EVM + Solana, dựng lại vụ hack thật, fuzz, báo cáo audit). Level 09 nâng lên Anchor 1.2.2 / Agave 4.1.2 / LiteSVM 0.18.4; level 08 thêm Hardhat 3. Thiết kế: `docs/superpowers/specs/2026-12-21-solana-solidity-audit-levels-design.md`. Tổng 650 bài ở level 02–14 (750 bài kể cả level 01).
- Phạm vi: thay 900 bài của level 02–10 bằng 9 topic × 50 bài = 450 bài. Level 01 (100 bài) giữ nguyên.
- Mục tiêu nghề nghiệp: blockchain **Rust + Solidity** (Solana, EVM), Rust backend, phỏng vấn, nhìn tới thị trường **2027**.

## 1. Tóm tắt

| Level | Số bài | Topic | Job/nguồn chính mà level này phục vụ |
|---|---|---|---|
| 02 | 0101–0150 | Ownership & Memory Management | mọi job + mọi vòng phỏng vấn Rust (J05, J16, J19, I01, I02, I06) |
| 03 | 0201–0250 | Types, Traits & Domain Modeling | J14 "make invalid states unrepresentable", I01, I06 |
| 04 | 0301–0350 | Errors, Collections & Iterators (data processing + DSA phỏng vấn) | I05 payment engine take-home, I06, I07, J10 |
| 05 | 0401–0450 | Concurrency & Thread Safety | I02, I03, J05, J16, J19, J20 |
| 06 | 0501–0550 | Async Rust & Backend Services | J13 (Tokio/Axum/Tonic), J10, J07, J12, X01, X02, I03 |
| 07 | 0601–0650 | Blockchain Core & Cryptography | J14, J16, J18, J20, X07, X08 |
| 08 | 0701–0750 | **EVM & Solidity** (Rust EVM internals + Solidity/Foundry) | R1 (155 câu phỏng vấn Solidity), R2, X07, X10, J06 |
| 09 | 0801–0850 | Solana Program Development | J01–J05, R3, SEC1–SEC3, I04, X03 |
| 10 | 0901–0950 | Performance, Systems & Trading Engines | J19–J25, J18, J04 (CLOB), M2, M3, J37 (perp, ADL) |
| 11 | 1001–1050 | **Interview Practice** (luyện phỏng vấn theo từng vòng) | I08–I19, SEC2, SEC5, I01, I02, I05, I06 |

Cách đọc tài liệu: mục 2 liệt kê nguồn (job thật, đề phỏng vấn, tài liệu bảo mật, số liệu thị trường). Mục 3 là danh mục yêu cầu, mỗi yêu cầu có mã (C1, S4, E3…) và các nguồn chứng minh nó. Mục 5 liệt kê 450 bài, cột cuối là mã yêu cầu mà bài đó luyện. Mục 6 do script tự sinh: đếm mỗi yêu cầu được bao nhiêu bài luyện.

## 2. Nguồn đã đọc (tra cứu ngày 2026-12-18)

Ghi chú trung thực: nhiều tin tuyển dụng đã đóng, chặn bot (403) hoặc bị gỡ (404/410). Tin đã đóng vẫn được dùng vì nó cho thấy nhà tuyển dụng **đã yêu cầu** gì. Tin chỉ đọc được qua đoạn trích kết quả tìm kiếm được tách riêng thành nhóm X (bằng chứng phụ).

### 2.1 Tin tuyển dụng đọc được đầy đủ (J)

| ID | Vị trí – công ty | Mảng | Trạng thái khi đọc | Yêu cầu nổi bật |
|---|---|---|---|---|
| J01 | [Rust Security Tooling/Automation Engineer – Asymmetric Research](https://jobs.solana.com/companies/asymmetric-research-2/jobs/55491829-rust-security-tooling-automation-engineer) | Solana on-chain | đã đóng | Anchor, "PDAs, CPI, account constraints", unit + integration tests, attack vectors, CU optimization, Pinocchio |
| J02 | [Solana Rust Engineer – Solana Foundation](https://jobs.solana.com/companies/solana-foundation-2/jobs/49622807-solana-rust-engineer) | Solana | đã đóng | Anchor/vanilla, SPL, SVM, "RPCs, Parsing, Indexing and code generation", smart wallets, session keys, recurring subscriptions |
| J03 | [Solana Developer – Solstice Labs](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer) | Solana | đã đóng | Anchor, spl-token, borsh, PDAs, account model, "secure, upgradeable smart contracts", minting/transfers/staking, tests |
| J04 | [Solana Program Engineer – Solana Foundation](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer) | Solana | **đang mở** | SVM, SPL, PDAs, Anchor, "state compression, account metering, and program optimization", CLOB, AMM, lending/perps, oracles/liquidation, session keys, indexers |
| J05 | [Solana Smart Contract Developer – G-Group (TopDev VN)](https://topdev.vn/viec-lam/solana-smart-contract-developer-cong-ty-co-phan-tap-doan-g-2040143) | Solana (VN) | hết hạn | "ownership model and concurrency features", Anchor, Solana CLI, PoH, parallel runtime, security standards |
| J06 | [Blockchain Developer – Treehouse Finance (TopDev VN)](https://topdev.vn/detail-jobs/blockchain-developer-treehouse-finance-2025558) | EVM + multi-chain (VN) | hết hạn | Geth, Solidity, full nodes, testnets, multi-chain modules, Rust là điểm cộng |
| J07 | [DeFi Data Engineer – Keel](https://jobs.solana.com/companies/keel-2-223619e8-bc7d-4566-961e-25fbf15295e3/jobs/60575554-defi-data-engineer) | Solana data | đã đóng | "Parse and transform Solana transaction and account data from Geyser gRPC feeds", indexing, PostgreSQL, REST/GraphQL |
| J08 | [Senior Backend Engineer – Helius](https://jobs.solana.com/companies/helius/jobs/32180256-senior-backend-engineer) | Solana infra | có vẻ còn mở | distributed systems, Kafka/RabbitMQ, SQL/NoSQL, monitoring, performance |
| J09 | [Rust Developer for Geyser Plugins – Triton One](https://jobs.solana.com/companies/triton/jobs/18380157-rust-developer-for-geyser-plugins) | Solana infra | đã đóng | "custom AccountsDB plugins", Solana programs/accounts |
| J10 | [Senior Backend Engineer, Rust, Stablecoin – The Crypto Recruiters](https://arc.dev/remote-jobs/j/the-crypto-recruiters-senior-backend-engineer-rust-stablecoin-platform-mwyx6bpvrx) | stablecoin backend | có vẻ còn mở | gRPC & HTTP, PostgreSQL, Redis, testing & benchmarking, "real-time settlement engine reconciling on-chain and off-chain" |
| J11 | [Backend Infrastructure Engineer (Rust) – Exo Tech](https://jobs.solana.com/companies/exo-tech/jobs/45632832-backend-infrastructure-engineer-rust) | Solana infra | đã đóng | Rust backend, Postgres, Geyser, MEV |
| J12 | [Software Engineer, Onchain Data – Anza](https://jobs.solana.com/companies/anza-2/jobs/62469938-software-engineer-onchain-data) | Solana data | đã đóng | Geyser ingestion, slot/transaction datasets, indexers, observability |
| J13 | [Senior Software Engineer (Rust) – Tubi](https://job-boards.greenhouse.io/tubitv/jobs/7476853) | Rust backend | có vẻ còn mở | "Tokio, Axum, Tonic, Hyper, Bytes, Serde, Tracing", gRPC, PostgreSQL, Redis, event-driven |
| J14 | [Software Engineer, Node – Matter Labs](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92) | core protocol | **mở** (2026-11-26) | networking, consensus, storage, RPC, "make invalid states unrepresentable", property-based testing, fuzzing; "used property-based testing or fuzzing on real code", "depth in consensus or peer-to-peer networking" |
| J15 | [Senior SE, Production – Matter Labs](https://jobs.ashbyhq.com/matter-labs/3f9c88b4-ae4e-4075-bec8-4f7d3cf8bcff) | core protocol | **mở** (2026-11-12) | root-cause debugging, sequencer, provers |
| J16 | [Senior Rust Engineer – Polygon Labs](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9) | core protocol + payments | **mở** (2026-11-27) | "ownership model", async, concurrency, error handling, state transitions, signatures, payment channels, settlement, benchmarks; "Strong command of Rust's ownership model, asynchronous programming, concurrency, and error handling.", "reason about protocol state transitions, signatures, and data integrity" |
| J17 | [Senior SE (Zig/Rust) – Syndica](https://jobs.ashbyhq.com/Syndica/15ab4e32-0f32-41a0-b8b0-16b6518158e9) | Solana validator | tin từ 2023 | đọc codebase Agave, benchmarking, SIMD |
| J18 | [Senior Rust Blockchain Engineer – Startale](https://startale.com/en/career/4922565008?gh_jid=4922565008) | on-chain exchange | có vẻ còn mở | "on-chain order book and matching engine in Rust", risk checks, state transitions, consensus, P2P, oracle/bridge |
| J19 | [Low-latency Back-End Engineer, Trading Execution – Blockchain.com](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com) | trading | không có thông báo đóng | "ownership, borrowing, concurrency and unsafe code", "lock-free queues, memory layout, zero-copy message handling", FIX, sequence gap, latency histograms |
| J20 | [Rust Developer, Exchange OS Trading Engine – OKX](https://freehire.me/jobs/rust-developer-exchange-os-trading-engine-okx-a6tbmrqi) | exchange | **mở** | "order book, margin, liquidation", consensus, P2P, cryptography, parallel execution |
| J21 | [Senior Rust Engineer, Low-Latency Trading – Keyrock](https://freehire.me/jobs/senior-rust-engineer-low-latency-trading-remote-keyrock-lssx5ukd) | trading | **mở** | concurrent systems, FIX/WebSocket, market data, observability |
| J22 | [Quant Developer, Trading Systems (Rust/C++) – Blockhouse](https://freehire.me/jobs/quant-developer-trading-systems-rust-and-c-blockhouse-ojvehhlf) | trading | **mở** | concurrency, async, order books, rate limit pacing, order reconciliation, reconnect/heartbeat |
| J23 | [Software Engineer (Rust), CLOB startup – Radley James](https://freehire.me/jobs/software-engineer-rust-radley-james-lgx5yvj5) | prediction market | đóng 2026-12-10 | CLOB matching engine, WebSocket services, blockchain indexing, PostgreSQL/Redis/Kafka |
| J24 | [Staff Low-Latency Trading Systems Engineer – OneBalance](https://freehire.me/jobs/staff-low-latency-trading-systems-engineer-hft-onebalance-nk6ai4at) | HFT | đóng 2026-11-07 | order books, matching engines, cache/memory models, deterministic replay, kill switches, risk checks |
| J25 | [Low-Latency Backend Engineer – EX.IO](https://freehire.me/jobs/low-latency-backend-engineer-c-rust-ex-io-rkbfg556) | exchange | đóng 2026-10-19 | order processing, market data distribution |
| J26 | [Senior Rust Blockchain Engineer – raretalent.xyz](https://raretalent.xyz/) | Cosmos/Substrate DeFi | mở | Rust, DeFi, Cosmos SDK, Substrate |

### 2.2 Bằng chứng phụ: chỉ đọc được đoạn trích tìm kiếm (X)

| ID | Nguồn | Nội dung trích |
|---|---|---|
| X01 | [Dice – Rust Engineer](https://www.dice.com/job-detail/872df21c-38d1-42b2-ac84-38ed4db4cf3b) | Tokio: tasks, channels, streams, cancellation |
| X02 | [Upwork – Senior Solana Rust Engineer, Core Protocol & Backend](https://www.upwork.com/freelance-jobs/apply/Senior-Solana-Rust-Blockchain-Engineer-Core-Protocol-Backend_~022095922941515783295/) | Tokio, Axum, PostgreSQL, Redis, REST/RPC, Geyser/Yellowstone, profiling |
| X03 | [Djinni – Blockchain Developer Solana/Rust (FuturiX)](https://djinni.co/jobs/829985-blockchain-developer-solana-rust/) | PDAs, CPI, authority/signer patterns, account validation, ownership checks |
| X04 | [Djinni – Solana Backend Engineer](https://djinni.co/jobs/861349-solana-backend-engineer-rust/) | Solana RPC, WebSockets, data indexing |
| X05 | [Orion Innovation – Rust Systems Engineer](https://jobgether.com/offer/6a75fa11490731f1e18a8f0c-rust-systems-engineer) | custom Drop, macro systems, ranh giới unsafe/safe |
| X06 | [Parry Labs – Senior Rust Systems Engineer](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073) | no-panic rule "non-negotiable" |
| X07 | [Ritual – Core Protocol Engineer](https://weworkremotely.com/listings/ritual-core-protocol-engineer) | EVM internals, Geth/Reth, precompiles, consensus |
| X08 | [OP Labs – Senior SE, Protocol (Rust)](https://jobs.ashbyhq.com/oplabs/46fea241-959b-470c-9676-5573c059fc56) | kona-node: Rust consensus client |
| X09 | [Intetics – Lead Rust Engineer](https://apply.workable.com/intetics-2/jobs/view/9F6CFC8368.md) | ownership rules, lifetimes, concurrency |
| X10 | [Upwork – Smart Contract Developer (Solidity & Rust)](https://www.upwork.com/freelance-jobs/apply/Smart-Contract-Developer-Solidity-Rust_~022074129969047197981/) | Rust, Solidity, Smart Contract |

### 2.3 Đề phỏng vấn và take-home (I, R)

| ID | Nguồn | Nội dung dùng cho thiết kế |
|---|---|---|
| I01 | [techinterview.org – Rust Interview Questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/) (cập nhật 2026-04) | ownership rules, move/Copy/Clone, lifetime elision, impl vs dyn Trait, Result/?, Send/Sync, data races |
| I02 | [techinterview.org – How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/) (cập nhật 2026-08) | sửa lỗi borrow checker (push khi đang iterate, trả `&str` tới biến local), lifetimes 2 input, Send/Sync, giữ `Mutex` qua `.await`, blocking trong async, atomics, SPSC ring buffer, take-home stream processor, "run this across eight worker threads" |
| I03 | [Bobby Interview Notes – Scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems) | rate limiter, worker pool, TTL cache, pub/sub, retry queue, rolling metrics, connection pool, LRU, token bucket, log batcher |
| I04 | [Bobby Interview Notes – Solana Rust interview](https://interview-tpq.pages.dev/solana-rust-interview) | owner check, PDA vault, missing signer, compute budget, CPI routing (Jupiter) |
| I05 | [Payment engine take-home](https://github.com/junjunjd/PaymentEngine) | deposit/withdrawal/dispute/resolve/chargeback, 4 chữ số thập phân, khoá tài khoản, đọc CSV dạng stream |
| I06 | [interviewing.io – Rust interview questions](https://interviewing.io/rust-interview-questions) | các idiom hay bị hỏi; mock: Meeting Rooms, K nearest, Leaderboard, Rate Limiter |
| I07 | [LRU → LRU thread-safe (LinkedIn)](https://www.1point3acres.com/interview/problems/company/linkedin/coding-lru-cache-multithread), [order book take-home bằng 2 BTreeMap](https://awesome.ecosyste.ms/projects/github.com%2Fsbmueller%2Forderbook) | LRU cache, order book |
| R1 | [RareSkills – 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions) (cập nhật 2026-11-12) | 155 câu chia theo Easy/Medium/Hard/Advanced, xem mục 7.2 |
| R2 | [RareSkills – Learn Solidity (13 module)](https://rareskills.io/learn-solidity) | lộ trình: storage, ABI, ERC-20/721/1155/4626, proxies, DeFi, gas, invariant testing |
| R3 | [RareSkills – 60 Days of Solana](https://rareskills.io/solana-tutorial) | khoá Solana cho người biết Solidity: PDA, CPI, Token-2022, LiteSVM, native Borsh, security checks |

### 2.4 Tài liệu bảo mật Solana (SEC)

| ID | Nguồn | Nội dung |
|---|---|---|
| SEC1 | [Helius – A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security) | các lớp lỗ hổng: signer, owner, data matching, type cosplay, init, arbitrary CPI, bump, seed collision, closing, duplicate mut, reload, realloc, authority transfer, frontrunning, overflow, precision, sysvar, remaining_accounts, unsafe, panics |
| SEC2 | [Neodyme – Solana common pitfalls](https://neodyme.io/en/blog/solana_common_pitfalls) | owner, signer, overflow/casts, arbitrary invoke, account confusion |
| SEC3 | [crytic/solana-lints (Sealevel Attacks)](https://github.com/crytic/solana-lints) | lint cho arbitrary_cpi, bump, close, owner, signer, sysvar, type_cosplay |

### 2.5 Số liệu thị trường và xu hướng 2027 (M)

| ID | Nguồn | Số liệu |
|---|---|---|
| M1 | [Serokell – 100+ Rust statistics for 2027](https://serokell.io/blog/100-rust-statistics-for-2027-adoption-jobs-and-trends) (2026-12-07) | 34.827 tin tuyển dụng nhắc Rust (10/2025–8/2026); tỉ lệ tổ chức định tuyển Rust 19,6% → 22,0% → 25,0% (2023→2025) |
| M2 | [Plexus – Crypto hiring 2026](https://plexusrs.com/state-of-crypto-hiring-2026-salaries-rust-vs-solidity-and-what-200-candidates-want/) | Rust chiếm 25,7% → 48,5% → 58,5% số tin smart contract (2023→2025); senior Rust $215k, senior Solidity $198k; top role: Quant, Rust/Protocol, Backend, …, Solidity, Security Auditor |
| M3 | [Talent@Web3 – Perp DEX engineering](https://talentweb3.substack.com/p/the-talent-stack-behind-a-successful) | perp DEX (Hyperliquid, Drift, Jupiter, dYdX…) ưu tiên backend, low-latency, trading engine, security |
| M4 | [Solana 2026 roadmap](https://stakepoint.app/blog/solana-2026-roadmap-breakdown), [cryptorank](https://cryptorank.io/news/feed/2bf8e-solana-roadmap-upgrades-adoption) | Alpenglow (consensus mới), Firedancer, tăng block space và compute units, SIMD-0266 P-token |
| M5 | [Sequen AI – Staff Rust Engineer](https://www.builtinaustin.com/job/staff-rust-engineer-core-infrastructure/10093044) | Rust cho AI infra: model serving, độ trễ thấp, tải đồng thời cao |
| M6 | [RISC Zero – Senior Systems Engineer (Rust)](https://jobs.blockchaincapital.com/companies/risc-zero-2/jobs/56566919-senior-systems-engineer-rust) | ZK/zkVM bằng Rust |

### 2.6 Upwork (U)

Trang job của Upwork chặn đọc trực tiếp (403). Nội dung dưới đây lấy từ đoạn trích kết quả tìm kiếm giới hạn trong domain upwork.com, tra ngày 2026-12-18. Không có thống kê công khai nào về tin Upwork theo kỹ năng: dataset của uphunt.io phải trả phí và trang báo cáo của họ chưa có số liệu. Vì vậy U1–U5 là từng tin cụ thể, còn U6–U7 là số liệu giá và nguồn cung.

| ID | Nguồn | Nội dung trích |
|---|---|---|
| U1 | [Rust & Anchor smart contract engineer](https://www.upwork.com/freelance-jobs/apply/Rust-anchor-smart-contract-engineer_~022113192534295788200/) | build Solana programs, thiết kế account và on-chain state, review code có sẵn; $70–90/giờ, contract-to-hire; kinh nghiệm chỉ ở mức tutorial thì không đạt |
| U2 | [Rust Blockchain Engineer – Verification/Escrow Marketplace](https://www.upwork.com/freelance-jobs/apply/Rust-Blockchain-Engineer-Verification-Escrow-Marketplace_~022113633810982208774/) | "Strong Rust programming skills, including ownership, borrowing, and lifetimes"; Solidity/EVM là điểm cộng; Solana/Anchor là bonus; tích hợp backend Node.js; có "short practical technical assessment based on our existing codebase" |
| U3 | [Rust Developer – Solana Network (NFT Contract)](https://www.upwork.com/freelance-jobs/apply/Rust-Developer-Solana-Network-NFT-Contract_~019f6de68d28be6071/) | 3+ năm Rust; cơ chế phí token (reflection, phần trăm cho ví dev); $50–150/giờ |
| U4 | [Small Rust microservice: link redirect with Redis lookup](https://www.upwork.com/freelance-jobs/apply/Small-Rust-microservice-fast-link-redirect-with-Redis-lookup_~022112237188107761528/) (2026-10-19) | tokio/axum, tra Redis, fallback PostgreSQL, health check; $250 fixed, 3–4 ngày |
| U5 | [Rust + React Developer](https://www.upwork.com/freelance-jobs/apply/Rust-React-Developer_~022110269052807918062/) (2026-10-14) | Axum, Tokio, 2+ năm Rust production; $1.473 fixed |
| U6 | [Upwork – Smart contract developer rates](https://www.upwork.com/hire/smart-contracts-freelancers/cost/) | $60–120/giờ; audit $1.500–5.000/dự án; khuyên kiểm tra "security testing, gas optimization, and successful deployment on mainnet" |
| U7 | [uphunt.io – bảng xếp hạng freelancer Upwork](https://uphunt.io/rank/skills/Rust?n=100) (dữ liệu 2026-12-03) | nguồn cung: Rust 1.702 freelancer (81 người kiếm $1k+/tháng), Solidity 1.546 (36), Solana 531 (16). Đây là số người bán dịch vụ, không phải số tin tuyển |

### 2.7 Nguồn bổ sung (tra cứu ngày 2026-12-19)

Lần tra cứu thứ hai, cho mục tiêu 2027–2028. Bốn agent đọc trực tiếp trang tuyển dụng hoặc API công khai của
Ashby/Greenhouse/Lever/Workable (khoảng 45 công ty, 1.589 tin có ngày đăng). Các câu trong ngoặc kép là nguyên văn; 6 câu
(J31, J37, J38, J39, J43) đã được đọc lại lần nữa để đối chiếu.

| ID | Vị trí – công ty | Mảng | Trạng thái khi đọc | Yêu cầu nổi bật |
|---|---|---|---|---|
| J27 | [Rust Engineer – Tempo](https://jobgether.com/offer/6a3aa69163c956434a83840f-rust-engineer) | chain thanh toán stablecoin (Stripe) | đăng 2026-06-23 | "Significant experience building scalable, distributed systems in Rust", "as well as reth and consensus mechanisms" |
| J29 | [Senior Software Engineer, Arc – Circle](https://www.workingnomads.com/jobs/senior-software-engineer-arc-circle) | L1 stablecoin (EVM) | mở, ~2026-11 | "Production experience with Rust-based blockchain clients or execution engines", "Deep knowledge of low-level EVM mechanics and Solidity" |
| J30 | [Core Protocol Engineer – Ritual](https://job-boards.greenhouse.io/ritual/jobs/4614221007) | EVM + AI | mở, không rõ ngày | "Strong experience implementing and optimizing precompiles" |
| J31 | [Senior Solidity Developer, Tokenisation – Gazelle Global](https://web3.career/senior-solidity-developer-blockchain-tokenisation-gazelleglobal/156906) | RWA | mở, ~2026-12-17 | "Experience with tokenised securities, real-world assets (RWA) or permissioned token standards.", "Implement permissioned token standards, including ERC-3643 and ERC-1400.", "Experience with security testing tools such as Slither, Echidna or Mythril." |
| J32 | [Senior SWE, Onchain Architect – Alpaca](https://web3.career/senior-software-engineer-onchain-architect-multimodal-clearing-alpaca/156652) | clearing on-chain | mở, ~2026-12-15 | "Authored services next to contracts (indexers, signers, solvers)" |
| J33 | [Rust Engineer – Sigma Prime](https://builtin.com/job/rust-engineer/9244223) | Ethereum client, MEV | gỡ 2026-06-29 | "Have worked on MEV searching or MEV-adjacent systems" |
| J35 | [Senior Rust Engineer, Privacy – Helius](https://web3.career/senior-rust-engineer-privacy-helius/156534) | Solana, ZK/TEE | mở, ~2026-11-26 | "get zero-knowledge proofs running in production" |
| J36 | [Senior SWE, Rust Backend (Pro) – Kraken](https://jobs.ashbyhq.com/kraken.com/c0d90cde-96ab-455a-b613-16b2f395e683) | sàn | đăng 2026-11-02 | "Proficient in writing network services or asynchronous code in Rust", "RPC protocols, Kafka, and Event-Driven Systems" |
| J37 | [Rust Developer, Exchange OS Trading Engine – OKX](https://job-boards.greenhouse.io/okx/jobs/8014194003) | sàn, perp | đăng 2026-10-06 | "order book design, margin systems, liquidation and ADL", "ADL waterfall, ecosystem insurance fund mechanics", "experience with parallel/concurrent execution engines is a strong plus." |
| J38 | [Rust & DeFi Back-End Engineer, Trading Execution – Blockchain.com](https://job-boards.greenhouse.io/blockchain/jobs/8476428) | DeFi, stablecoin | đăng 2026-12-11 | "Strong production experience in a systems language, with Rust preferred", "Experience with cross-chain bridges, stablecoin or tokenised-asset flows" |
| J39 | [Staff Blockchain Security Engineer – Coinbase](https://www.coinbase.com/careers/positions/8448640?gh_jid=8448640) | quản lý khoá | đăng 2026-12-10 (trang chặn bot, đọc qua API Greenhouse) | "MPC/threshold cryptography" |
| J40 | [Staff SWE, Blockchain – Paxos](https://jobs.ashbyhq.com/paxos/1e3d91f2-ac26-4377-a2ab-f69acb8fb4a4) | phát hành stablecoin | đăng 2026-12-11 | "account-based and UTXO models, and cryptographic signing" |
| J41 | [Staff SWE, Trust Platform – Ripple](https://ripple.com/careers/all-jobs/job/8495698?gh_jid=8495698) | payments, compliance | đăng 2026-12-16 | "regulator-grade audit trails" |
| J42 | [Sr SWE Go & Rust, Blockchain Infrastructure – QuickNode](https://jobs.ashbyhq.com/quicknode/b81545ab-8cb3-44d2-b98b-b29a8d4c15ea) | RPC | đăng 2026-09-21 | "node or RPC infrastructure, data-streaming pipelines" |
| J43 | [Web3 Solana Program Engineer – Zama](https://web3.career/solana-program-engineer-zama/156736) | Solana on-chain | mở, ~2026-12-08 | "You know SPL Token and Token-2022, associated token accounts, and mint and freeze authorities.", "tests, invariants and fuzzing" |
| J44 | [Senior Solana Engineer – M0](https://venturecareers.galaxy.com/companies/m0/jobs/80052100-senior-solana-engineer) | hạ tầng stablecoin | đã đóng | "with a focus on Token-2022 extensions", "writing comprehensive tests, invariants, and fuzz harnesses", "Optimize programs for compute unit usage, account size, and transaction packing." |
| J45 | [Corda Solana On-Chain Rust Engineer – R3](https://jobs.solana.com/companies/r3/jobs/52582636-corda-solana-on-chain-rust-engineer) | Solana on-chain | đã đóng | "Experience with Pinocchio and zero copy" |
| J46 | [Staff Engineer (Solana) – lightcone.trade](https://jobs.solana.com/companies/lightcone-trade/jobs/75574340-staff-engineer-solana) | Solana on-chain | đã đóng | "Anchor is a must; Pinocchio a plus" |
| J47 | [Software Engineer, Storage – Anza](https://web3.career/software-engineer-storage-anza/156022) | Agave validator | mở, ~2026-11 | "memory-mapped files, page caching, index structures" |
| J48 | [DeFi Core Developer (Rust) – Wintermute](https://openquant.co/job/defi-core-developer-rust-wintermute/4074) | market maker | mở, ~2026-12-02 | "Strong production experience in Rust, C++ or C" |
| J49 | [Sr Trading Systems Developer – FalconX](https://job-boards.greenhouse.io/falconx/jobs/4734064005) | trading | đăng 2026-09-16 | "low-latency Rust and/or Java", "lock-free programming" |
| J50 | [Software Engineer, Smart Contracts – DTCC](https://web3.career/software-engineer-smart-contracts-digital-assets-thedepositorytrust-amp-clearingcorporation-dtcc/156726) | token hoá tài sản | mở, ~2026-12-08 | "Experience developing Rust smart contracts in a production environment" |

| ID | Nguồn | Nội dung dùng cho thiết kế |
|---|---|---|
| I08 | [PracHub – Coinbase SWE interview experience](https://prachub.com/interview-experiences/coinbase-software-engineer-interview-experience-three-oas-a-block-mining-coding-round-and-two-ai-assisted-rounds) | vòng block mining (chọn transaction theo fee/size, cha trước con), 2 vòng có AI (sửa bug, thêm feature, review PR, debug production), system design đặt lệnh crypto |
| I09 | [Bilinear Labs – take-home merkle-tree-service](https://hackmd.io/@alrevuelta/S1kErkwUex) | cây Merkle append-only độ sâu 32, 5 endpoint, giới hạn 3 giờ, cho dùng AI và nộp kèm prompt |
| I10 | [scroll-tech/rust-interview](https://github.com/scroll-tech/rust-interview) | 2 bài Rust: precompile trong revm đếm số byte 0 trong code của account; ExEx của reth index CommitBatch/RevertBatch |
| I11 | [ethereum-proxy take-home](https://github.com/miscoler/ethereum-proxy) | proxy cache cho `eth_getBlockByNumber`: LRU, REST, xử lý reorg gần đỉnh chuỗi |
| I12 | [PracHub – order matching engine (Akuna)](https://prachub.com/interview-questions/implement-an-order-matching-engine-supporting-buy-sell-modify-cancel-and-print) | lệnh BUY/SELL/MODIFY/CANCEL/PRINT, price-time priority, khớp một phần, có giới hạn thời gian |
| I13 | [techinterview.org – System design: crypto exchange, wallet, custody](https://www.techinterview.org/post/3233474481/system-design-design-coinbase-crypto-exchange-wallet-custody-trading-engine-blockchain-integration-compliance-security/) | ví nóng/ấm/lạnh, phát hiện nạp tiền, rút tiền, sổ cái kép, compliance |
| I14 | [Lemon.io – Solana developer vetting](https://lemon.io/for-developers/solana-developer-jobs/) | quy trình cho freelancer: review profile, bài 15 phút, phỏng vấn kỹ thuật (account model, PDA, CPI, compute unit, priority fee, tấn công), review bảo mật program, tối ưu CU |
| I15 | [corrode.dev – Hiring Rust engineers](https://corrode.dev/blog/hiring-rust-engineers/) | ứng viên giải thích một đoạn code ngắn khi được mở docs, vòng review code |
| I16 | [dev.to – Rust take-home challenge](https://dev.to/oxidementor/stuck-on-a-rust-take-home-challenge-heres-how-to-pass-it-cga) | take-home cuối tuần: LRU, queue thread-safe, async client có retry, parse CSV, CLI; tránh clone khắp nơi |
| I17 | [techinterview.org – AI tool policy tracker 2026](https://www.techinterview.org/post/3233474911/ai-tool-policy-tracker-tech-companies-2026/) | take-home thường cho dùng AI, vòng live sau đó mới là đánh giá thật; quỹ quant cấm AI |
| I18 | [UBC Blockchain – assignment: audit a smart contract](https://ubc-blockchain.gitbook.io/solana/deeper-dive-into-smart-contracts/security/assignment-audit-a-smart-contract) | audit một token ledger Solana: tìm bug, viết report, sửa code |
| I19 | [algo.monster – Coinbase AI coding interview](https://algo.monster/ai-coding-interview/coinbase) | vòng code cho dùng AI; từ 3/2026 mọi vòng đều chấm cách dùng AI |

| ID | Nguồn | Nội dung chính |
|---|---|---|
| SEC5 | [Zellic – The vulnerabilities you'll write with Anchor](https://www.zellic.io/blog/the-vulnerabilities-youll-write-with-anchor) | PDA seed collision, dữ liệu cũ sau CPI, các lỗi Anchor hay gặp |

| ID | Nguồn | Số liệu / thay đổi |
|---|---|---|
| M7 | [ethereum.org – Glamsterdam](https://ethereum.org/roadmap/glamsterdam/) | ePBS (EIP-7732), block-level access list (EIP-7928), định giá lại gas cho state; mainnet dự kiến 2027-01-26 |
| M8 | [The Block – smart wallet sau Pectra](https://www.theblock.co/post/354414/smart-wallet-adoption-surges-after-pectra-upgrade) | Pectra (2025-05-07): EIP-7702 cho EOA uỷ quyền chạy code contract |
| M9 | [Paradigm – alloy v1.0](https://www.paradigm.xyz/2025/05/introducing-alloy-v1-0) | alloy thay ethers-rs (ngừng bảo trì từ 2024) |
| M10 | [Reth SDK](https://reth.rs/sdk/) | NodeBuilder, ExEx: Base, Tempo, Bera xây node riêng trên reth |
| M11 | [The Block – Tempo mainnet](https://www.theblock.co/news/ecosystems/2026-03-18-tempo-mainnet-goes-live-with-machine-payments-protocol-for-agents-394131) | 2026-03-18: chain thanh toán không có gas token riêng, Machine Payments Protocol cho agent |
| M12 | [The Block – Circle Arc mainnet](https://www.theblock.co/news/ecosystems/2026-09-16-circle-launches-arc-mainnet-with-blackrock-and-visa-among-validators-mints-10-billion-arc-tokens-415250) | 2026-09-16: gas trả bằng USDC, validator được cấp phép |
| M13 | [ERC-7683 Cross Chain Intents](https://eips.ethereum.org/EIPS/eip-7683) | chuẩn intent/solver, vẫn ở trạng thái Draft |
| M14 | [Ethereum Foundation – zkEVM security foundations](https://blog.ethereum.org/2025/12/18/zkevm-security-foundations) | real-time proving đã đạt; trọng tâm chuyển sang soundness 100 → 128 bit |
| M15 | [Linux Foundation – x402 Foundation](https://www.linuxfoundation.org/press/linux-foundation-announces-operational-launch-of-x402-foundation-to-standardize-internet-native-payments-for-ai-agents-and-applications) | 2026-07-14: chuẩn thanh toán HTTP 402 cho AI agent (Coinbase, Stripe, Circle, Cloudflare, Visa, Mastercard, Google) |
| M16 | [The Block – OCC rule theo GENIUS Act](https://www.theblock.co/news/regulation/2026-10-21-aba-occ-genius-rewards-rule-421470) (chỉ đọc đoạn trích) | quy tắc stablecoin có hiệu lực 2027-01-18 |
| M17 | [pq.ethereum.org](https://pq.ethereum.org/) | lộ trình chữ ký hậu lượng tử cho Ethereum, mục tiêu nửa đầu 2027 |
| M18 | [Anchor 1.0 release notes](https://www.anchor-lang.com/docs/updates/release-notes/1-0-0) | Anchor 1.0 (2026-04): template test LiteSVM, chặn duplicate mutable account mặc định |
| M19 | [Anza – Pinocchio và p-token](https://anza.xyz/blog/febo-on-pinocchio-p-token-and-pushing-solanas-limits) | p-token (SIMD-0266): transfer từ 4.645 xuống 76 CU; viết lại các program lõi theo no_std |
| M20 | [Chainstack – Pinocchio vs Quasar](https://docs.chainstack.com/docs/solana-pinocchio-vs-quasar) | Pinocchio: no_std, zero-copy |
| M21 | [Chainstack – Alpenglow](https://docs.chainstack.com/docs/solana-alpenglow-consensus) (tài liệu của nhà cung cấp, chưa đối chiếu với solana.com) | Alpenglow lên mainnet 2026-10; `confirmed` = `finalized` |
| M22 | [The Block – Helius mua Light Protocol](https://theblock.co/news/deals/2026-06-10-solana-infrastructure-firm-helius-acquires-light-protocol-expand-onchain-privacy-403982) | 2026-06-10: hướng tới lớp privacy ZK trên Solana |
| M23 | [Ethereum Foundation – Fusaka](https://blog.ethereum.org/2025/11/06/fusaka-mainnet-announcement) | 2025-12-03: PeerDAS, sau đó các fork tăng blob |

### 2.8 Nguồn bổ sung cho level 12–14 (tra cứu ngày 2026-12-21)

Lần tra cứu thứ ba, cho ba hướng bạn chọn: Solana program developer, Solidity developer và auditor. Bốn agent
đọc trang tuyển dụng, API công khai của Ashby/Greenhouse/Lever/Workable, khảo sát Solidity 2025 và các take-home
công khai; báo cáo: `docs/research/2026-12-21-solidity-solana-audit-market.md`. Mọi câu trong ngoặc kép ở bảng
dưới đã được tải lại trang gốc ngày 2026-12-21 và so khớp nguyên văn bằng script; nguồn không tải được (403 hoặc
cần JavaScript) được xếp vào nhóm X/U và chỉ được diễn giải.

| ID | Vị trí – công ty | Mảng | Trạng thái khi đọc | Yêu cầu nổi bật |
|---|---|---|---|---|
| J51 | [Solana Program Engineer – Zama](https://web3.career/solana-program-engineer-zama/156736) | Solana on-chain | mở, ~2026-12-08 | ship mainnet + audit, Anchor, PDA/CPI/signer, CU, Token-2022; "You have shipped a Solana program to mainnet that holds real value, and maintained it through upgrades and at least one external audit.", "You are proficient with Anchor.", "PDAs and seeds, account validation, CPIs and signer privileges, rent, and upgrade authority", "compute units, account size, transaction size, versioned transactions", "SPL Token and Token-2022, associated token accounts, and mint and freeze authorities" |
| J52 | [Senior Engineer, Solana – R3](https://careers.r3.com/jobs/8433229-senior-engineer-solana) | Solana DeFi/RWA | mở, 2026-09-22 | vault, lending, PDA, CPI, giới hạn compute; "Design and build Solana programs (Rust/Anchor) for vaults, lending markets, or related liquidity infrastructure.", "Solid understanding of Solana's account model, PDAs, CPI, transaction/compute limits" |
| J53 | [Staff Solana Program Engineer – Baton (pump.fun)](https://jobs.ashbyhq.com/batoncorporation/1b2ef7c1-b5a4-40e0-8bad-40f3ca790ed6) | Solana on-chain | mở, 2026-01-20 | tối ưu CU, layout account; "Design and implement high-performance Solana programs in Rust that handle significant transaction volume", "Optimise compute usage, account layouts, and transaction flows for latency and throughput" |
| J54 | [Senior Smart Contract Engineer (SVM) – Ellipsis Labs](https://jobs.ashbyhq.com/ellipsislabs/35aad59f-fa9d-4624-9efd-71c6a4f3fd15) | Solana perps | mở | có và không có Anchor, làm việc với auditor; "Experience building, deploying, and maintaining SVM smart contracts in production, with and without Anchor", "Experience working with auditors", "Deep understanding of Solana and low-level SVM concepts" |
| J56 | [Senior Blockchain Security Engineer – Rain](https://jobs.ashbyhq.com/rain/aa39ee38-a16f-4538-9137-fa517c66fd6b) | bảo mật EVM + Solana | mở, 2026-11-17 | review upgrade, triage finding từ AI red team, fuzz/invariant; "Review smart contract changes and upgrades before they ship, across Solidity (EVM), Rust (Solana), and Soroban (Stellar).", "triage findings from audits, our AI red team, and our bug bounty", "fuzzing and invariant tests" |
| J57 | [Senior Solana Engineer – M0](https://venturecareers.galaxy.com/companies/m0/jobs/80052100-senior-solana-engineer) | Solana stablecoin | đã đóng 2026-07 | stablecoin, Token-2022 extensions, CU, chuẩn bị audit; "Architect and develop Solana programs in Rust, using Anchor and/or native frameworks", "Maintain and extend M0's existing issuance infrastructure, with a focus on Token-2022 extensions", "Optimize programs for compute unit usage, account size, and transaction packing", "Prepare codebases for third-party audits, including writing comprehensive tests, invariants, and fuzz harnesses" |
| J58 | [Systems Engineer, Transaction Landing – Temporal](https://go.temporal.xyz/hiring/systems-tl) | Solana hạ tầng | mở, 2026-09-03 | gửi giao dịch vào block nhanh và chắc; "A customer hands us a transaction. We get it into a block as fast and as reliably as physically possible." |
| J60 | [Senior Security Engineer, Product – Jito Labs](https://jobs.ashbyhq.com/jito-labs/4422a816-97a3-444c-96ef-b37a6c5e59df) | bảo mật Solana | mở, 2026-10-02 | bảo mật SVM, fuzz, property-based test; "Smart contract or onchain security experience, particularly on Solana or another SVM chain", "Experience with fuzzing, formal verification, or property-based testing of financial logic" |
| J61 | [Solutions Engineer – Helius](https://jobs.ashbyhq.com/helius/e98b2c54-2baa-4bc5-8bd8-eb5b1b35b910) | Solana (cửa junior) | mở, 2026-06-10 | 1–2 năm, TypeScript + Rust; "1-2 years of experience in a technical role (support, engineering, solutions or devrel)", "Comfort reading and writing code (TypeScript & Rust preferred)" |
| J62 | [Software Engineer – 2027 New Grads – Ellipsis Labs](https://jobs.ashbyhq.com/ellipsislabs/256c2ec2-01c8-4ff6-9ad0-b926fe40472d) | Solana (new grad) | mở, 2026-03-26 | new grad 2027, Rust hoặc TypeScript; "Familiarity with blockchain technology (Solana a plus)", "Rust or TypeScript proficiency" |
| J63 | [Software Engineer (Early Career) – Gauntlet](https://jobs.lever.co/gauntlet/2e8b0930-3890-444d-8bce-ff30228f9565) | DeFi (cửa junior) | mở, 2026-12-17 | 0–2 năm, Solidity/EVM/Solana; "Typically 0-2 years of professional experience", "Hands-on experience with blockchain infrastructure, smart contracts, Solidity, the EVM, or non-EVM ecosystems such as Solana." |
| J64 | [Senior Smart Contract Engineer – CoinList](https://web3.career/senior-smart-contract-engineer-coinlist/155815) | EVM | mở, 2026-10-27 | Foundry/Hardhat, fork test, fuzz/invariant, storage/gas/ABI; "Foundry (preferred) or Hardhat, fork tests, fuzzing and invariants", "Storage layout and packing, gas mechanics, memory versus calldata versus storage, ABI encoding" |
| J65 | [Blockchain Security Engineer (Smart Contract) – BNY](https://web3.career/blockchain-security-engineer-smart-contract-bny/156461) | bảo mật EVM (ngân hàng) | mở, 2026-11-24 | storage, delegatecall, proxy, chữ ký, gas; "Strong proficiency in Solidity and the EVM, including storage, delegatecall, proxies, signatures, gas behavior, and transaction lifecycle." |
| J66 | [Senior Smart Contract Engineer – Uniswap Labs](https://jobs.ashbyhq.com/uniswap/9a047e27-54dd-44df-9c0c-4ca6bc2d57bf) | DeFi EVM | mở, 2026-03-18 | Solidity production, EVM sâu; "4+ years of experience building and releasing production grade Solidity contracts", "A deep understanding of the Ethereum Virtual Machine" |
| J67 | [Senior Protocol Engineer – Morpho](https://jobs.ashbyhq.com/morpho/4d0d5b42-caca-47cc-8131-12cccd5691a5) | lending EVM | mở, 2026-11-27 | lending, contract giữ TVL lớn; "2+ years of smart contract development on contracts securing significant TVL" |
| J68 | [Senior Smart Contract Engineer – KOR Protocol](https://web3.career/senior-smart-contract-engineer-kor-protocol/156733) | EVM stablecoin/payments | mở, ~2026-12 | Hardhat/Foundry, nối contract với backend bằng ethers; "You will work in Solidity with Hardhat or Foundry, connect contracts to backend services through Ethers or Web3" |
| J69 | [Senior Engineer, Custody Engineering (Tokenization) – Bullish](https://web3.career/senior-engineer-custody-engineering-tokenization-bullish/150575) | token hoá | mở, 2026-06-16 | Foundry/Hardhat + viem/ethers; "Foundry or Hardhat, and integration libraries such as Viem or Ethers.js" |
| J70 | [Senior Smart Contract Engineer – Galaxy](https://web3.career/senior-smart-contract-engineer-galaxy/150338) | EVM | mở, 2026-06-10 | invariant + fuzz mặc định; "Strong testing discipline that includes invariant and fuzz testing as a default" |
| J71 | [Software Engineer II, Blockchain – Circle](https://web3.career/software-engineer-ii-blockchain-circle/156450) | stablecoin (cửa junior) | mở, 2026-11-23 | 0–4 năm backend, Solidity/Rust là điểm cộng, dùng AI; "0-4+ years of backend software development experience, ideally using Golang", "Experience with Solidity, Rust, or Move for smart contract or blockchain development. Experience using AI tools for coding, testing, and troubleshooting." |
| J72 | [Senior Offensive Security Pentester (Crypto) – Citi](https://web3.career/senior-offensive-security-pentester-crypto-and-digital-assets-senior-vice-president-citi/156402) | bảo mật (ngân hàng) | mở, 2026-11-20 | review code contract thủ công + tự động; "Perform manual and automated source code reviews of smart contracts written in Solidity, Rust, Go, or Vyper" |
| J74 | [Web3 Security Engineer – Sky Mavis (TP.HCM)](https://jobs.ashbyhq.com/skymavis/4b58a7cf-538a-44c7-908b-da8918348efb) | bảo mật (VN) | mở, 2026-03-06 | 2+ năm, đã audit contract, Solidity; "Strong knowledge of Solidity." |
| J75 | [Blockchain Security Expert – Security Audit Track – CertiK](https://jobs.lever.co/certik/d3b215da-1367-4a98-9fcf-4a63249125da) | audit | 2025-11-17 | lớp lỗi kinh điển: reentrancy, sandwich, overflow; "Can write and deploy smart contracts/blockchain infrastructure and write tests with frameworks.", "Familiar with classic attack vectors and vulnerabilities such as reentrancy, sandwich attacks, overflow/underflow" |
| J76 | [Blockchain Engineer – Ondo Finance](https://job-boards.greenhouse.io/ondofinance/jobs/4521614009) | RWA | mở, 2026-11-25 | token hoá RWA; "5+ years of software engineering experience. 3+ years in blockchain engineering" |
| J77 | [Staff Protocol Engineer, Smart Contracts – PriorMarket](https://web3.career/staff-protocol-engineer-smart-contracts-priormarket/156416) | EVM escrow | mở, 2026-11-21 | escrow, invariant |
| J78 | [Senior Software Engineer, Onchain Architect – Alpaca](https://web3.career/senior-software-engineer-onchain-architect-multimodal-clearing-alpaca/156652) | thanh toán/clearing | mở, ~2026-12 | EIP-712, dịch vụ cạnh contract; "Implement an EIP-712 voucher schema counterparties can sign" |
| J79 | [Staff Protocol Engineer – Fomo](https://web3.career/staff-protocol-engineer-fomo/156222) | intent/solver | mở, ~2026-11 | bot, relayer, solver, keeper, indexer; "execution bots, relayers, solvers, keepers, or indexers" |
| J80 | [Senior Smart Contract Engineer (Blockchain Protocol) – Varmeta (Hà Nội)](https://vn.joboko.com/viec-lam-remote-vietnam-senior-smart-contract-engineer-blockchain-protocol-xvi6873177) | EVM (VN) | mở, hạn 2027-01-05 | Hardhat, Foundry; "Familiarity with Web3 tooling and frameworks, such as Hardhat, Foundry, Truffle" |
| X11 | [Full-Stack Solana Developer – FBYT](https://fbyt.io/careers) | Solana full-stack | mở, 2026-11-04; trang chặn bot hoặc cần JavaScript, chỉ diễn giải | Rust + Anchor + TypeScript, ký giao dịch |
| X12 | [Custody Software Engineer (Rust) – Backpack](https://sugared-duckling-ec8.notion.site/Custody-Software-Engineer-Rust-379bc95efcca808a813dc649c9fab945) | custody | mở, 2026-11-03; trang chặn bot hoặc cần JavaScript, chỉ diễn giải | custody, ký giao dịch, nạp/rút |
| X13 | [Web3 Security Triager (AuditAgent & AgentArena) – Nethermind](https://cryptojobslist.com/jobs/web3-security-triager-auditagent-at-nethermind) | bảo mật + AI | đã tuyển xong, 2026-02-03; trang chặn bot hoặc cần JavaScript, chỉ diễn giải | triage finding của AI, viết PoC |
| U8 | [Upwork – Senior Solana Rust / Anchor Engineer](https://www.upwork.com/jobs/Senior-Solana-Rust-Anchor-Engineer_~022132941143915406483) | freelance Solana | 2026-12, $7.500 trọn gói; trang chặn bot, chỉ diễn giải | vesting SPL, staking, OTC |

| ID | Đề phỏng vấn / take-home | Nội dung |
|---|---|---|
| I20 | [OtterSec – Security Researcher application challenge](https://osec.io/careers/security-researcher) | tìm tx.value + tx.data không revert trên contract đã deploy; "Please use Foundry or similar tools to run local tests." |
| I21 | [OpenZeppelin – Blockchain Security Researcher (quy trình tuyển)](https://boards-api.greenhouse.io/v1/boards/openzeppelin/jobs?content=true) | vòng thử việc có trả lương: review code; "Paid work trial (paid code review assessment)" |
| I22 | [Olympix take-home (exploit + PoC)](https://github.com/HenryLodge/Olympix-Take-Home) | chọn một vụ hack, dựng PoC và công cụ ngăn nó; "Look through DeFi exploits within the last 18 months" |
| I23 | [Helius take-home (index token transfer)](https://github.com/SeanC66/helius-take-home) | LaserStream + getBlock backfill + Postgres, dead-letter |
| I24 | [Take-home Solidity: ERC-20 kiểu WETH chia cổ tức ETH (Hardhat)](https://github.com/pnyishar/Assessment_solidity) | mint/burn có ETH bảo chứng, chia cổ tức theo tỉ lệ, gas |

| ID | Nguồn bảo mật | Nội dung |
|---|---|---|
| SEC6 | [Immunefi – 2026 Solana hacks](https://immunefi.com/blog/research/2026-solana-hacks/) | 13 protocol chỉ trên Solana bị hack năm 2026, 347,4 triệu USD; "6 in 10 critical vulnerabilities on Solana projects came after the first year" |
| SEC7 | [Paradigm – EVMbench](https://www.paradigm.xyz/2026/02/evmbench) | AI khai thác được phần lớn lỗi critical của Code4rena; "Today, GPT-5.3-Codex exploits over 70%." |
| SEC8 | [Trail of Bits – Becoming a smart contract auditor](https://blog.trailofbits.com/2025/07/23/inside-ethcc8-becoming-a-smart-contract-auditor/) | luyện audit qua contest công khai; "Your performance on these public leaderboards becomes your resume in this highly meritocratic field." |

| ID | Nguồn | Số liệu / thay đổi |
|---|---|---|
| M24 | [Solidity Developer Survey 2025](https://www.soliditylang.org/blog/2026/04/15/solidity-developer-survey-2025-results/) | Foundry là framework chính của 57%, Hardhat 33% (v3 18%, v2 15%) |
| M25 | [Hardhat – Migrate from Foundry](https://hardhat.org/docs/migrate-from-foundry) | Hardhat 3 chạy test Solidity kiểu forge-std và test TypeScript (node:test + viem) trong cùng project Foundry |
| M26 | [Anchor 1.2.0 release notes](https://www.anchor-lang.com/docs/updates/release-notes/1-2-0) | Solana khuyến nghị 4.1.2, platform-tools v1.57, SBPF v3 |
| M27 | [Pinocchio](https://github.com/anza-xyz/pinocchio) | thư viện program không phụ thuộc, zero-copy, tiết kiệm CU |
| M28 | [@solana/kit](https://github.com/anza-xyz/kit) | SDK TypeScript hiện hành cho client Solana (thay web3.js 1.x) |


## 3. Danh mục yêu cầu (requirement catalog)

Mỗi yêu cầu được rút ra từ ít nhất một nguồn ở mục 2. Cột "Nguồn" là bằng chứng.

### 3.1 C – Ngôn ngữ cốt lõi

| ID | Yêu cầu | Nguồn |
|---|---|---|
| C1 | Ownership, move/Copy/Clone, quy tắc borrow | J05, J16, J19, I01, I02, I06, X09, U2 |
| C2 | Lifetimes và view mượn (`&str`, slice, struct giữ tham chiếu) | I01, I02, I06, X09, U2 |
| C3 | Sửa lỗi borrow checker | I02, I06 |
| C4 | Drop / RAII / giải phóng tài nguyên | X05, I03 |
| C5 | Box, Rc, RefCell, Weak, interior mutability | I01, I06 |
| C6 | Traits, generics, static vs dynamic dispatch | I01, I06 |
| C7 | Thiết kế dựa trên kiểu: trạng thái sai không biểu diễn được | J14 |
| C8 | Xử lý lỗi không panic (Result, `?`, custom error) | J16, I01, I06, SEC1, X06 |
| C9 | Số học checked, ép kiểu an toàn, làm tròn, fixed-point cho tiền | SEC1, SEC2, I05, J10, J16 |
| C10 | Collections và iterators | I06, I03 |
| C11 | Macros | X05, J02 |
| C12 | unsafe, FFI, abstraction an toàn | J19, SEC1, I06, X05, J17 |

### 3.2 K – Concurrency

| ID | Yêu cầu | Nguồn |
|---|---|---|
| K1 | Send/Sync, Arc, Mutex, RwLock, không có data race | I01, I02, J05, J16, J19 |
| K2 | Channels, worker pool, backpressure, shutdown | I02, I03 |
| K3 | Atomics và memory ordering | I02, J24 |
| K4 | Lock-free queue / ring buffer | J19, I02 |
| K5 | Thực thi song song, xử lý giao dịch song song | J04, J05, J20 |
| K6 | Thực thi song song lạc quan (Block-STM): chạy trước, kiểm tra read set, chạy lại | J37, J27 |

### 3.3 A – Async & backend

| ID | Yêu cầu | Nguồn |
|---|---|---|
| A1 | Tokio: task, channel, select, timeout, cancellation | X01, J13, J22, J19, X02, U4, U5 |
| A2 | Bẫy async: giữ lock qua `.await`, blocking trong async | I02 |
| A3 | Thiết kế API HTTP/gRPC, service contract | J10, J13, J07, J23, X02, U4, U5 |
| A4 | Rate limiting (fixed, sliding, token bucket, pacing) | I03, I06, J22 |
| A5 | Retry, backoff, reconnect/heartbeat, phục hồi lỗi | I03, J16, J22, J19 |
| A6 | Caching (TTL, LRU) | I03, I07, J10, J13, J23, U4 |
| A7 | Event-driven, queue, pub/sub | J08, J13, J23, I03 |
| A8 | Observability, metrics, latency histogram | J10, J12, J13, J19, I03, U4 |
| A9 | Connection/resource pool | I03 |
| A10 | Batching, buffered writer | I03 |
| A11 | Persistence và data modeling (kiểu PostgreSQL) | J07, J10, J11, J13, J19, J23, U4 |
| A12 | Thanh toán máy-với-máy qua HTTP 402 (x402), xác minh payment có chữ ký | M15, M11, J32 |
| A13 | JSON-RPC 2.0 cho node và RPC provider | J42, J36 |

### 3.4 D – Dữ liệu & giao thức

| ID | Yêu cầu | Nguồn |
|---|---|---|
| D1 | Serialization nhị phân (Borsh, RLP, ABI) | J03, X07, R3 |
| D2 | Decode dữ liệu transaction/account (RPC, Geyser) | J02, J07, J09, J12, X04 |
| D3 | Parse zero-copy, bytes, memory layout | J19, J13 |
| D4 | Wire protocol: framing, FIX, WebSocket, sequence gap | J19, J21, J22, J24 |
| D5 | JSON | J13 |
| D6 | Indexing: event, slot, dataset | J02, J04, J07, J12, J23, X04 |
| D7 | Encoding: hex, base58, base64 | J03, R3 |

### 3.5 B – Blockchain core

| ID | Yêu cầu | Nguồn |
|---|---|---|
| B1 | Hashing, chữ ký, toàn vẹn dữ liệu | J16, J20, J05 |
| B2 | Merkle tree / proof / state compression | J04, J16, X07 |
| B3 | State transition, quản lý account/state | J14, J16, J18 |
| B4 | Consensus, fork choice, mạng P2P | J14, J18, J20, X07, X08 |
| B5 | Mempool, sequencing, MEV | J11, J14, J15 |
| B6 | Settlement, reconciliation, payment channel | J10, J16, J23 |
| B7 | Storage, persistence, WAL/snapshot | J14, J16 |
| B8 | Property-based testing / fuzzing | J14, J16 |
| B9 | Versioning, thay đổi an toàn khi nâng cấp | J03, J14, SEC2 |
| B10 | Chữ ký số và quản lý khoá: Schnorr, lộ khoá khi dùng lại nonce, threshold/MPC | J39, J40, J16 |
| B11 | Nền tảng ZK phía verifier: trường hữu hạn, Fiat-Shamir, soundness | J35, J14, M14 |
| B12 | Chữ ký hậu lượng tử dạng hash-based (Lamport/Winternitz) | M17 |
| B13 | Stablecoin, tài sản token hoá, sổ cái đạt chuẩn compliance và audit | J38, J41, J31, J40, M16 |

### 3.6 S – Solana

| ID | Yêu cầu | Nguồn |
|---|---|---|
| S1 | Account model, lamports, rent, sysvars | J03, J04, J09, I04, R3, U1 |
| S2 | PDA: seeds, bump, canonicalization | J01, J03, J04, I04, SEC1, SEC3, X03, R3 |
| S3 | CPI, `invoke_signed`, arbitrary CPI | J01, I04, SEC1, SEC2, SEC3, X03, R3 |
| S4 | Kiểm tra signer/owner/data matching | J01, I04, SEC1, SEC2, SEC3, X03, R3 |
| S5 | Instruction dispatch, discriminator, type cosplay | J03, SEC1, SEC2, SEC3 |
| S6 | SPL Token / Token-2022 | J02, J03, J04, R3, U3 |
| S7 | Init / reinit / close / revival | SEC1, SEC3, R3 |
| S8 | Duplicate account, remaining_accounts, reload sau CPI | SEC1 |
| S9 | Compute units và tối ưu (Pinocchio, zero-copy) | J01, J04, I04, M4 |
| S10 | DeFi primitives: escrow, staking, vesting, AMM, lending, liquidation, oracle, CLOB | J03, J04, J05, J18, U1, U2 |
| S11 | Smart wallet, session keys, subscription, multisig | J02, J04 |
| S12 | Upgradeability, chuyển authority 2 bước | J03, SEC1 |
| S13 | Frontrunning / slippage protection | SEC1 |
| S14 | Pinocchio/no_std: đọc input của entrypoint, view zero-copy | J45, J46, M19, M20 |
| S15 | Versioned transaction, address lookup table, đóng gói transaction | J44 |
| S16 | Token-2022 extensions (default account state, freeze/thaw theo KYC) | J43, J44, J50 |
| S17 | Anchor 1.x chuyên sâu: `dup`, `InterfaceAccount`, `AccountLoader` zero-copy, `realloc`, `emit_cpi!`, `init_if_needed`, upgrade authority | J51, J54, M18, M26 |
| S18 | Token-2022 extensions trong chương trình: non-transferable, permanent delegate, transfer fee, metadata, interest-bearing, transfer hook, memo, close authority | J51, J57 |
| S19 | Program không dùng Anchor (Pinocchio) và tối ưu compute unit | J53, J54, J57, M19, M27 |
| S20 | Kiểm thử program: LiteSVM, tua thời gian, fixture, property/invariant, đường lỗi | J57, J60, J54 |
| S21 | Program stablecoin, thanh toán, RWA, oracle, lending, multisig, timelock | J52, J57, J51 |
| S22 | Client TypeScript với `@solana/kit` | X11, J61, J62, M28 |
| S23 | Hạ tầng off-chain bằng Rust: stream account, transaction landing, indexer, custody | J58, X12, I23 |

### 3.7 E – EVM & Solidity

| ID | Yêu cầu | Nguồn |
|---|---|---|
| E1 | Ngôn ngữ Solidity: visibility, modifier, error, event, payable/receive/fallback | R1, R2, X10, J06 |
| E2 | Storage layout, slot, packing, mapping | R1, R2 |
| E3 | ABI encoding, selector, calldata | R1, R2 |
| E4 | call/delegatecall/context, proxy và upgradeability | R1, R2, J03, X07 |
| E5 | Gas, opcode, memory, số học U256 | R1, R2, X07, U6 |
| E6 | Token standards ERC-20/721/1155/4626 | R1, R2, J06 |
| E7 | Bảo mật smart contract (reentrancy, access control, tx.origin, replay, malleability) | R1, R2, J01, J05, M2, U6 |
| E8 | Hashing & chữ ký: keccak, ecrecover, EIP-712, địa chỉ | R1, R2, J16 |
| E9 | Toán DeFi: fixed-point, AMM, lending, staking, vault, TWAP, flash loan | R1, R2, J04, J18, M3 |
| E10 | Testing: Foundry unit, fuzz, invariant | R2, J01, J03, J14, J16, U6 |
| E11 | Tooling EVM phía Rust (RLP, địa chỉ, execution client) | X07, J06, J14, J16 |
| E12 | Typed transaction (EIP-2718) và uỷ quyền EIP-7702 | M8, J29 |
| E13 | Thực thi song song kiểu Glamsterdam: block-level access list | M7, J27, J29, J37 |
| E14 | Intent/solver (ERC-7683) và token có kiểm soát (ERC-3643) | J32, J31, M13 |
| E15 | Foundry nâng cao: invariant theo handler, differential fuzz, fork offline, gas, `forge script`, mutation | J64, J70, J56 |
| E16 | Hardhat 3 + TypeScript (viem, node:test): test tích hợp, Ignition, script deploy, network helpers | J68, J69, J64, J80, M24, M25 |
| E17 | Ký off-chain bằng TypeScript: EIP-2612 permit, Permit2, EIP-7702 | J78, J69, J65 |
| E18 | Toán và giao thức DeFi nâng cao: mulDiv 512-bit, lãi suất, thanh lý, tick math, StableSwap, vault, oracle | J66, J67, J52 |
| E19 | Stablecoin, RWA, thanh toán trên EVM: minter, compliance, ERC-7540, Permit2, stream, escrow | J76, J68, J71, M16 |
| E20 | Cross-chain messaging và bridge: nonce, replay, rate limit, burn-mint, challenge period | J31, J79 |
| E21 | Nâng cấp, governance và vận hành an toàn: beacon, layout, governor/timelock, guard, CREATE3, pause | J65, J56 |
| E22 | Dịch vụ cạnh contract: indexer, keeper, relayer, address book | J79, J78 |

### 3.8 T – Trading

| ID | Yêu cầu | Nguồn |
|---|---|---|
| T1 | Order book & matching engine (CLOB, price-time priority) | J04, J18, J19, J20, J23, J24, I07 |
| T2 | Risk checks, margin, liquidation, kill switch | J18, J20, J24 |
| T3 | Market data, kết nối sàn, reconciliation | J19, J21, J22, J25 |
| T4 | Deterministic replay, journaling | J24 |
| T5 | Memory layout, kiểm soát allocation, cache locality | J19, J20, J22, J24 |
| T6 | Đo latency, benchmarking | J16, J17, J18, J19 |
| T7 | Perp: funding rate, mark price, ADL, insurance fund | J37 |

### 3.9 N – Bài phỏng vấn cụ thể

| ID | Bài | Nguồn |
|---|---|---|
| N1 | Rate limiter | I03, I06 |
| N2 | Worker pool | I02, I03 |
| N3 | TTL cache | I03 |
| N4 | Pub/sub bus | I03 |
| N5 | Retry scheduler | I03 |
| N6 | Rolling metrics | I03 |
| N7 | Connection pool | I03 |
| N8 | LRU (+ thread-safe) | I03, I07 |
| N9 | Token bucket | I03 |
| N10 | Log batcher | I03 |
| N11 | Payment engine take-home | I05 |
| N12 | Stream processor take-home | I02 |
| N13 | DSA kinh điển (meeting rooms, k nearest, leaderboard) | I06 |
| N14 | Câu hỏi sửa lỗi borrow checker | I02 |
| N15 | Chọn transaction vào block theo fee rate có phụ thuộc (vòng onsite Coinbase) | I08 |
| N16 | Vòng làm việc trên repo có AI: sửa bug, thêm feature, trả lời review | I08, I19, I17 |
| N17 | Take-home rồi giải thích lại khi phỏng vấn live | I09, I10, I11, I12, I16, I17 |
| N18 | Vòng code review / tìm bug | I08, I15, I18, SEC2, SEC5 |
| N19 | System design cho crypto: ví nhiều tầng, nạp/rút tiền, sổ cái kép | I13 |
| N20 | Vòng kỹ thuật Solana cho freelancer: account model, PDA, CPI, compute unit, priority fee | I14 |
| N21 | Toán DeFi/MEV khi phỏng vấn: arbitrage, sandwich, liquidation | J33, J48 |
| N22 | DSA đồ thị, heap, cây Fenwick ở công ty crypto | I06, I08 |

### 3.10 Z – Bảo mật & audit

| ID | Yêu cầu | Nguồn |
|---|---|---|
| Z1 | Lớp lỗi EVM: reentrancy, initializer, replay chữ ký, làm tròn, oracle, delegatecall, slippage, DoS, call không kiểm tra | J65, J75, J72, R1 |
| Z2 | Lớp lỗi Solana: CPI tuỳ ý, PDA dùng chung, has_one, revival, type cosplay, sysvar giả, bẫy Token-2022, oracle cũ | J51, J60, SEC1, SEC2, SEC3, SEC6 |
| Z3 | Viết PoC exploit và bản vá có test chứng minh | X13, I20, I22, J75 |
| Z4 | Dùng fuzz, invariant, differential để tìm lỗi | J56, J60, J70 |
| Z5 | Quy trình audit: mức độ nghiêm trọng, viết finding, lọc báo cáo do AI tạo, review bản vá | J56, X13, SEC7, I21, SEC8 |
| Z6 | Kiểm tra giao dịch multisig, upgrade và governance trước khi ký | J56, J65 |
| Z7 | Dựng lại vụ hack có thật từ post-mortem | I22, SEC6, SEC8 |

## 4. Quyết định thiết kế

### 4.1 Vì sao 9 topic này

- **Ownership (L02)** là yêu cầu bắt buộc của bạn và xuất hiện trong mọi nguồn phỏng vấn (I01, I02, I06) cùng các job J05, J16, J19.
- **Blockchain chiếm 6/9 level** (L03 dùng domain tài chính, L07, L08, L09, L10 và phần indexer của L06), vì mục tiêu là blockchain Rust + Solidity. Theo M2, Rust tăng từ 25,7% lên 58,5% số tin smart contract trong 2023–2025.
- **EVM & Solidity (L08)** được thêm theo yêu cầu của bạn, với nội dung bám vào R1/R2. Không bỏ topic nào khác: phần serialization được chia vào đúng domain của nó (Borsh → L09, RLP/ABI → L08, FIX/market data → L10, JSON/HTTP → L06, hex/base58/varint → L07).
- **Trading (L10)**: M2 xếp quant/trading infra và Rust/Protocol ở đầu danh sách tuyển dụng. M3 cho thấy perp DEX tuyển backend low-latency. J18, J20, J23 và J04 đều đòi viết CLOB/matching engine.
- **Không còn level thuật toán riêng**: các bài DSA hay gặp khi phỏng vấn nằm ở L04 (0337–0348). Bài LeetCode chỉ chọn khi nó gắn với tình huống thực tế (ví dụ LC 721 Accounts Merge dùng để gom ví, LC 743 dùng cho gossip, LC 1801 cho order backlog).

### 4.2 Xu hướng 2027 và chỗ nó xuất hiện trong khoá học

| Xu hướng | Bằng chứng | Bài phản ánh |
|---|---|---|
| Rust tăng mạnh trong smart contract, Solana dẫn đầu | M2 (58,5%), J01–J05 | toàn bộ L09; 0848 CU budget; 0836 zero-copy kiểu Pinocchio |
| Solana đổi consensus (Alpenglow), Firedancer, CU lớn hơn, P-token | M4, J01, J02 | 0638–0639 (leader schedule, quorum 2/3), 0836, 0848 |
| Hạ tầng stablecoin & payments | M2, J10, J16 | 0332–0335, 0522, 0550, 0647 |
| Perp DEX, CLOB, prediction market | M3, J04, J18, J20, J23 | 0936–0950, 0850, 0745–0748 |
| Nhu cầu security/audit | M2, R1, SEC1 | 0725, 0735–0738, 0750, 0811–0830, 0849 |
| Rust cho AI infra / agent tooling | M5, M15 | các kỹ năng chung ở L05–L06; 0531 thanh toán HTTP 402 (x402) cho agent |
| ZK / zkVM | M6, M14, J35, J14 | nền tảng phía verifier: 0609 trường Goldilocks, 0611 Shamir, 0635 Fiat-Shamir (2026-12-19). Vị trí ZK tuyển công khai rất ít, nên không mở level riêng |
| Stablecoin, payments, RWA, compliance (GENIUS Act 2027) | J38, J40, J41, J31, M11, M12, M16 | 0233, 0339, 0231, 0732, 0842, 1049 |
| Ký số, MPC/threshold, hậu lượng tử | J39, J40, J16, M17 | 0602, 0611, 0621, 0640, 1022 |
| EVM 2027: EIP-7702, Glamsterdam (thực thi song song), intent | M7, M8, M13, J27, J29, J32 | 0708, 0711, 0737, 0742, 0439 |
| Solana 2027: Pinocchio/no_std, v0 transaction, Token-2022 extensions | J43–J46, M18–M20 | 0836, 0804, 0810, 0842, 0848 |
| Perp DEX: funding, mark price, ADL | J37 | 0922, 0924, 0925, 0945 |
| Phỏng vấn kiểu mới (take-home + AI, review code, repo round) | I08–I19 | toàn bộ level 11 |

### 4.3 Cấu trúc kỹ thuật

- Đánh số: level k dùng `(k-1)*100+1` … `(k-1)*100+50`, ví dụ L02 là 0101–0150. Cách này giữ quy ước hiện tại nên chỉ cần đổi "100 bài/level" thành "50 bài/level" trong `tools/check.py` và `tools/generate.py`.
- Tên thư mục mới: `level_02_ownership_memory`, `level_03_types_traits_modeling`, `level_04_errors_collections_iterators`, `level_05_concurrency`, `level_06_async_backend`, `level_07_blockchain_core`, `level_08_evm_solidity`, `level_09_solana_programs`, `level_10_performance_trading`.
- Toolchain: máy đang dùng Rust 1.99.1 nhưng `tools/CONVENTIONS.md` ghi 1.87, cần cập nhật quy ước theo máy.
- **Bám sát thực tế (yêu cầu của bạn, 2026-12-18)**: mỗi bài từ level 02 trở đi có mục `## Real-world context` đặt ngay trước `## Problem`. Mục này dài 1–3 câu, nói kỹ năng đó dùng ở đâu khi đi làm: hệ thống thật (Solana runtime, sàn giao dịch, payment service…), task trong tin tuyển dụng, hoặc dạng câu phỏng vấn. Đề bài dùng dữ liệu và tình huống của domain thật (account, lamports, order, transaction log), không dùng ví dụ kiểu sách giáo khoa. `tools/check.py` sẽ báo lỗi nếu thiếu mục này.
- L08 phần B: viết Solidity trong một project Foundry tại `level_08_evm_solidity/solidity/` (`src/`, `test/`). Comment Solidity cũng dùng `//`, nên các marker `// @solution-start` / `// @solution-end` dùng lại được nguyên trạng. `generate.py` và `check.py` cần thêm phần xử lý `.sol`, sau đó chạy `forge test` (đã có forge 1.5.1).

### 4.4 Các quyết định đã chốt (2026-12-18)

| # | Câu hỏi | Quyết định |
|---|---|---|
| Q1 | L06 dùng crate thật hay chỉ std | **Tokio + Axum thật**. Kèm các crate mà Axum cần cho test và JSON: `tower` (gọi router trong test bằng `oneshot`, không mở cổng mạng), `serde`, `serde_json`, `http-body-util`. Bài 0501–0505 vẫn viết bằng std để hiểu `Future`/`Waker` từ bên trong. Các bài HTTP 0535–0538 chuyển sang Axum (`Router`, extractor, `State`, middleware). Phiên bản crate phải tra tài liệu mới nhất trước khi viết |
| Q2 | L09 chạy trên môi trường nào | **Kết hợp cả hai** (bạn chọn cả hai phương án, cách chia dưới đây là cách mình hiểu, cần bạn xác nhận trước khi làm L09). Các bài hiểu runtime từ bên trong chạy trên mini-runtime std (`common.rs`): 0801–0810, 0823–0825, 0834, 0836, 0837, 0848 (17 bài). Các bài viết program chạy bằng **Anchor 0.32 + LiteSVM thật**: 0811–0822, 0826–0833, 0835, 0838–0847, 0849–0850 (33 bài). Test gửi transaction hợp lệ và transaction tấn công, rồi kiểm tra kết quả |
| Q3 | L08 phần B | **Solidity + Foundry thật** cho 0726–0750, bám sát job thực tế (X10, J06, U2, U6). Mở rộng tooling như mục 4.3 |
| Q4 | 900 bài cũ của level 02–10 | **Xoá hẳn** khỏi working tree, chỉ còn trong lịch sử git (commit `90dd8af` trở về trước). Không tạo tag |

### 4.5 Cập nhật 2026-12-19: thay 24 bài và thêm level 11

Bạn yêu cầu (2026-12-19) nghiên cứu lại thị trường 2026, rà lại 10 topic theo yêu cầu tuyển dụng 2027–2028 và thêm
một topic luyện phỏng vấn. Báo cáo đầy đủ: `docs/research/2026-12-19-blockchain-rust-job-market.md`.

Tiêu chí thay bài:
- Chỉ thay bài không có bài nào khác import.
- Kỹ năng của bài cũ phải đã được luyện ở bài khác, hoặc không có bằng chứng tuyển dụng năm 2026.
- Bài mới phải có nguồn 2026 trong mục 2.7.

| Level | Bài cũ → bài mới | Lý do |
|---|---|---|
| 01, 02 | giữ nguyên | L01 là bài bạn đã làm. L02 đã khớp mọi vòng phỏng vấn Rust và Pinocchio zero-copy (0135, 0136) |
| 03 | 0230 deref_signer_list → intent_order_model; 0231 asref_generic_api → permissioned_transfer_rules; 0233 case_insensitive_symbol_hash → stablecoin_issuer_roles | domain 2027: intent (J32), RWA (J31), stablecoin (J38, J40) |
| 04 | 0339 simple_bank_system (LC 2043) → stablecoin_reserve_ledger | sổ cái stablecoin có audit (J41, M16); bài bank đã trùng với 0332–0333 |
| 05 | 0439 parallel_log_word_count → optimistic_parallel_execution | J37 "parallel/concurrent execution engines"; map-reduce đã có ở 0413 |
| 06 | 0531 cache_aside_redirect_service → http_402_payment_gate; 0534 json_path_get → json_rpc_batch_dispatcher | x402 (M15), JSON-RPC cho RPC/node (J42); cache đã có ở 0527, 0528 |
| 07 | 0602 base64 → schnorr_sign_and_nonce_reuse; 0609 crc32 → prime_field_arithmetic; 0611 versioned_records → shamir_secret_sharing; 0621 merkle_airdrop_claims → threshold_signing_two_of_three; 0635 proof_of_work → fiat_shamir_transcript; 0640 network_delay_time (LC 743) → winternitz_one_time_signature | ký số và khoá (12/19 tin hạ tầng), MPC (J39), ZK (J35), hậu lượng tử (M17); airdrop đã có ở 0739, PoW không còn trong tin tuyển |
| 08 | 0708 int256_twos_complement → block_access_list_conflicts; 0711 string_storage_encoding → typed_tx_envelope_eip7702; 0732 erc1155 → permissioned_rwa_token; 0737 commit_reveal_game → intent_settlement_erc7683; 0742 transparent_proxy_admin → eip7702_batch_executor | Glamsterdam (M7), EIP-7702 (M8), RWA (J31), intent (J32); proxy vẫn còn 0712, 0741, 0743 |
| 09 | 0804 borsh_struct_vec_option_enum → token2022_extension_tlv; 0810 program_logs_call_tree → v0_message_lookup_tables; 0842 lp_token_liquidity → kyc_gated_token2022_mint | Token-2022 extensions (J43, J44), đóng gói transaction (J44); Pinocchio zero-copy đã có ở 0836; Borsh đã có ở 0803, AMM ở 0841 |
| 10 | 0922 design_circular_queue (LC 622) → perp_funding_rate; 0924 macro_repetition → mark_price_from_index; 0925 macro_newtype_generator → auto_deleveraging_queue | J37 "liquidation and ADL"; ring buffer đã có ở 0919–0920, macro còn 0923, 0926, 0927 |
| 11 | mới: 1001–1050 | 7 vòng phỏng vấn theo I08–I19 |

### 4.6 Cập nhật 2026-12-21: level 12–14 (Solana, Solidity, audit)

Bạn yêu cầu (2026-12-21) tập trung hơn vào Rust Solana và Solidity, thêm Hardhat bên cạnh Foundry, học TypeScript và
nghiên cứu lại thị trường. Mục tiêu: Solana program developer (ưu tiên hơn một chút) và Solidity developer ngang nhau,
cộng hướng auditor/bảo mật. Báo cáo: `docs/research/2026-12-21-solidity-solana-audit-market.md`. Thiết kế chi tiết:
`docs/superpowers/specs/2026-12-21-solana-solidity-audit-levels-design.md`.

- Thêm **level 12 Solana Advanced** (1101–1150), **level 13 Solidity Advanced** (1201–1250, Foundry + Hardhat 3 +
  TypeScript) và **level 14 Security & Audit** (1301–1350, EVM + Solana). Tổng 750 bài.
- Level 09 chuyển từ Anchor 0.32.1 sang **Anchor 1.2.2** (Agave 4.1.2, LiteSVM 0.18.4).
- Bài TypeScript nằm ở level 12 (client `@solana/kit`) và 13 (Hardhat 3 + viem); level 08 chỉ thêm cấu hình Hardhat.
- Lộ trình đề xuất: 01 → 02 → 03 → 04 → 07, rồi hai nhánh song song Solana (09 → 12) và EVM (08 → 13), rồi 14 → 11.
  Level 05, 06, 10 là tuỳ chọn, dành cho vị trí backend, hạ tầng, trading.

## 5. Danh sách 500 bài và yêu cầu mà mỗi bài luyện

Quy ước: độ khó tăng dần trong mỗi level. "LC n" là bài LeetCode (giữ đúng signature LeetCode); "Adapted LC n" là đổi API. Tên LeetCode sẽ được `tools/check.py` đối chiếu lại khi viết bài.

### Level 02 – Ownership & Memory Management (0101–0150)

| # | Problem | What you build | Traces |
|---|---|---|---|
| 0101 | move_a_transaction | consume a Transaction by value, return a Receipt | C1 |
| 0102 | copy_vs_clone_amounts | choose Copy for Lamports, Clone for Memo | C1 |
| 0103 | give_ownership_back | process a buffer and hand it back to the caller | C1 |
| 0104 | borrow_to_sum_balances | sum `&[u64]` balances without taking ownership | C1 |
| 0105 | mutate_through_mut_ref | charge a fee through `&mut Account` | C1 |
| 0106 | unique_signers_as_refs | dedupe signers returning `Vec<&str>` into the input | C1, C2 |
| 0107 | option_take_pending_authority | `Option::take` to accept a pending authority | C1, S12 |
| 0108 | swap_two_balances | `std::mem::swap` two account fields | C1 |
| 0109 | str_vs_string_api | `fn normalize_ticker(&str) -> String` | C1 |
| 0110 | first_field_of_log_line | return a `&str` slice of the first field | C2 |
| 0111 | split_key_value_pairs | zero-copy parse `k=v;k2=v2` into `Vec<(&str, &str)>` | C2, D3 |
| 0112 | trim_and_validate_address | trim and check the base58 alphabet, return a borrowed `&str` | C2, D7 |
| 0113 | read_u32_at_offset | read a little-endian u32 from `&[u8]` safely | D3, C8 |
| 0114 | split_at_mut_transfer | move funds between two slots of `&mut [Account]` | C1, C3 |
| 0115 | chunk_transactions_into_batches | batch a slice of transactions with `chunks` | C2, A10 |
| 0116 | longest_common_path_prefix | longest common prefix of borrowed paths | C2 |
| 0117 | dedup_sorted_slots_in_place | `Vec::dedup` on slot numbers | C3 |
| 0118 | retain_valid_orders | `Vec::retain` with a predicate | C3 |
| 0119 | drain_processed_queue | `Vec::drain(..n)` returns processed items | C1 |
| 0120 | reuse_frame_buffer | append frames into a reused buffer, no new allocation | C1, D3 |
| 0121 | build_csv_line_with_capacity | `String::with_capacity` + `write!` | C1 |
| 0122 | truncate_memo_on_char_boundary | cut UTF-8 to N bytes without splitting a char | C2 |
| 0123 | fix_push_while_iterating | interview fix: push to a Vec while iterating it | C3, N14 |
| 0124 | fix_return_ref_to_local | interview fix: return an owned String instead | C3, N14 |
| 0125 | fix_two_mut_borrows_in_map | update two HashMap entries without double `&mut` | C3, N14 |
| 0126 | fix_borrow_across_method_call | split borrows of `self` fields | C3, N14 |
| 0127 | fix_moved_value_in_loop | stop moving a String into a loop body | C3, N14 |
| 0128 | fix_closure_capture_conflict | closures that borrow mutably vs immutably | C3, N14 |
| 0129 | longest_with_lifetimes | two inputs, one output: name the lifetime | C2 |
| 0130 | tokenizer_struct_with_lifetime | `Tokenizer<'a>` over `&'a str` | C2, D3 |
| 0131 | lifetime_elision_methods | methods that compile thanks to elision rules | C2 |
| 0132 | borrowed_record_iterator | `impl Iterator<Item = &'a str>` over records | C2, C10 |
| 0133 | two_distinct_lifetimes | `fn pick<'a, 'b>(key: &'a str, cfg: &'b Config) -> &'b str` | C2 |
| 0134 | static_error_messages | map error codes to `&'static str` | C2 |
| 0135 | borrowed_account_view | `AccountView<'a>` over key and data bytes | C2, S1 |
| 0136 | zero_copy_csv_row | parse `type,client,tx,amount` into a struct of `&str` | C2, D3, N11 |
| 0137 | box_a_large_buffer | move a large array to the heap with `Box` | C5 |
| 0138 | recursive_instruction_tree | recursive enum with `Box` | C5 |
| 0139 | drop_order_audit | record the order in which values drop | C4 |
| 0140 | raii_lock_guard | guard that releases a flag in `Drop` | C4 |
| 0141 | rollback_guard | transaction guard that rolls back unless `commit()` | C4, B3 |
| 0142 | buffer_pool_return_on_drop | pooled buffers that return themselves on drop | C4, A9, T5 |
| 0143 | rc_shared_config | share a config with `Rc`, inspect strong counts | C5 |
| 0144 | refcell_logger | log through `&self` with `RefCell<Vec<_>>` | C5 |
| 0145 | try_borrow_without_panic | `try_borrow_mut` returns an error, not a panic | C5, C8 |
| 0146 | weak_subscriber_list | subscribers held by `Weak`, dead ones pruned | C5, N4 |
| 0147 | cow_normalize_only_when_needed | `Cow<str>` allocates only when it must | C1, D3 |
| 0148 | mem_take_pending_queue | `std::mem::take` the pending transactions | C1 |
| 0149 | shared_account_data_refcell | `Rc<RefCell<Vec<u8>>>` account data and borrow conflicts | C5, S8 |
| 0150 | arena_indices_instead_of_refs | account graph stored as `Vec` + indices | C5, T5 |

### Level 03 – Types, Traits & Domain Modeling (0201–0250)

| # | Problem | What you build | Traces |
|---|---|---|---|
| 0201 | lamports_newtype | `Lamports(u64)` with checked add/sub | C7, C9 |
| 0202 | token_amount_with_decimals | raw amount ↔ UI amount with decimals | C9, S6 |
| 0203 | pubkey_newtype_display | `[u8; 32]` newtype with `Display` and `FromStr` | C6, D7 |
| 0204 | derive_the_right_traits | Debug, Clone, Eq, Hash, Ord on `OrderId` | C6 |
| 0205 | order_side_enum | `Side { Buy, Sell }` with `opposite()` | C7, T1 |
| 0206 | transaction_status_enum | Pending / Confirmed { slot } / Failed { reason } | C7 |
| 0207 | order_state_machine | legal transitions return `Result` | C7, T1 |
| 0208 | typestate_transaction_builder | `TxBuilder<NoPayer>` → `TxBuilder<WithPayer>` → `build()` | C7 |
| 0209 | request_builder_with_defaults | builder pattern with optional fields | C6 |
| 0210 | instruction_enum_execute | `Instruction::{Transfer, Mint, Burn}` applied to a ledger | C7, S5 |
| 0211 | option_combinators_config | `map`, `and_then`, `unwrap_or` over settings | C8 |
| 0212 | display_for_receipt | `impl Display` | C6 |
| 0213 | fromstr_for_side | `impl FromStr` with an error type | C6, C8 |
| 0214 | from_and_tryfrom_conversions | `From<u64>`, `TryFrom<i64>` for Lamports | C6, C9 |
| 0215 | ord_for_price_levels | bids sorted high→low, asks low→high | C6, T1 |
| 0216 | total_order_with_price_ticks | avoid `f64` ordering with integer ticks | C6, T1, C9 |
| 0217 | fee_policy_trait | Flat, Percentage, Tiered implementations | C6 |
| 0218 | trait_default_methods | `Validator` with a default `validate_all` | C6 |
| 0219 | generic_max_by_key | generic function with trait bounds | C6 |
| 0220 | generic_page_type | `Page<T>` with `map` | C6 |
| 0221 | risk_rules_as_trait_objects | `Vec<Box<dyn Rule>>` | C6, T2 |
| 0222 | impl_trait_returns | return `impl Fn` and `impl Iterator` | C6 |
| 0223 | associated_types_store | `trait Store { type Key; type Value; }` | C6 |
| 0224 | associated_const_account_size | `const LEN: usize` per account type | C6, S1 |
| 0225 | money_operator_overloading | `Add`/`Sub` that refuse mixed currencies | C6, C9 |
| 0226 | phantom_currency_types | `Money<Usd>` cannot be added to `Money<Eur>` | C7 |
| 0227 | domain_error_enum | error enum with `Display` + `Error` | C6, C8 |
| 0228 | ledger_iterator | `impl Iterator` for a ledger cursor | C6, C10 |
| 0229 | into_iterator_for_book_side | `impl IntoIterator for &BookSide` | C6, T1 |
| 0230 | intent_order_model | ERC-7683-style cross-chain order: typed origin and destination legs, open and fill deadlines, `TryFrom` validation, open → filled → settled | C7, E14 |
| 0231 | permissioned_transfer_rules | ERC-3643-style transfer check: identity registry trait plus compliance rules as `Box<dyn Rule>`; the first failing rule explains the rejection | C6, E14, B13 |
| 0232 | default_and_struct_update | `Default` + `..Default::default()` | C6 |
| 0233 | stablecoin_issuer_roles | stablecoin issuer roles: minter allowances, pauser, blocklister; minting never exceeds attested reserves | C7, B13 |
| 0234 | match_guards_classify_tx | classify transactions with guards | C7 |
| 0235 | nested_destructuring | destructure nested instruction data | C7 |
| 0236 | let_else_validation | early returns with `let … else` | C8 |
| 0237 | versioned_account_state | migrate V1 → V2 with an exhaustive match | B9, S12 |
| 0238 | tagged_account_types | reject data whose tag is the wrong type | S5 |
| 0239 | role_bitflags | permission flags as a newtype over u8 | C7 |
| 0240 | ttl_value_type | a type that knows when it expires | C7 |
| 0241 | unit_conversion_trait | `ToLamports` for SOL amounts | C6, C9 |
| 0242 | generic_repository_trait | `Repository<T>` + in-memory implementation | C6, A11 |
| 0243 | clock_trait_injection | inject a `Clock` so time-based logic is testable | C6, B8 |
| 0244 | slippage_strategies | strategy pattern for slippage checks | C6, S13 |
| 0245 | visitor_over_instructions | visitor over an instruction tree | C6 |
| 0246 | escrow_state_machine | Initialized → Funded → Released / Refunded | C7, S10 |
| 0247 | vesting_schedule | linear vesting with a cliff | C9, S10 |
| 0248 | two_step_authority_transfer | nominate, then accept | C7, S12 |
| 0249 | composable_risk_rules | max size, price band, position limit | C6, T2 |
| 0250 | errors_to_status_codes | map domain errors to API status codes | A3, C8 |

### Level 04 – Errors, Collections & Iterators (0301–0350)

| # | Problem | What you build | Traces |
|---|---|---|---|
| 0301 | parse_decimal_amount | "12.3456" → fixed-point u64 with errors | C8, C9, N11 |
| 0302 | config_lines_with_question_mark | parse config lines using `?` | C8 |
| 0303 | custom_parse_error | error enum with `Display` + `Error` | C8 |
| 0304 | from_impls_for_error_conversion | `?` converts library errors into `AppError` | C8 |
| 0305 | error_source_chain | walk `source()` | C8 |
| 0306 | option_or_result | choose the right return type | C8 |
| 0307 | collect_and_partition_results | `Result<Vec<_>, _>` and partitioning | C8, C10 |
| 0308 | no_panic_indexing | `get()` on untrusted input | C8 |
| 0309 | checked_fee_math | `checked_mul`/`checked_div` → `MathError` | C9 |
| 0310 | multiply_before_divide | pro-rata share in `u128` | C9 |
| 0311 | rounding_direction | round payouts down, fees up | C9 |
| 0312 | narrowing_casts_with_try_from | u64 → u32 safely | C9 |
| 0313 | volume_by_token_pipeline | filter/map/sum adapters | C10 |
| 0314 | group_trades_by_user | HashMap grouping | C10 |
| 0315 | entry_api_counters | `entry().or_insert` | C10 |
| 0316 | ordered_balances_btreemap | sorted output by key | C10 |
| 0317 | unique_signers_hashset | HashSet membership | C10 |
| 0318 | moving_average_vecdeque | last-N price window | C10, A8 |
| 0319 | top_k_tokens_binary_heap | top K by volume | C10 |
| 0320 | running_balance_scan | `fold` and `scan` | C10 |
| 0321 | price_changes_with_windows | `windows` and `zip` | C10 |
| 0322 | flatten_block_instructions | `flat_map` over blocks | C10, D6 |
| 0323 | dedup_events_by_key | keep first event per signature | C10, D6 |
| 0324 | sort_by_fee_then_time | multi-key sort | C10, B5 |
| 0325 | first_tx_at_or_after_slot | `partition_point` / binary search | C10 |
| 0326 | paginating_iterator | custom iterator with page size | C10 |
| 0327 | peekable_tokenizer | `Peekable` lexer | C10 |
| 0328 | batch_iterator | yield fixed-size batches | C10, A10 |
| 0329 | lazy_large_input | process items lazily, no collect | C10 |
| 0330 | closure_capture_modes | `Fn`, `FnMut`, `FnOnce` handlers | C6, C10 |
| 0331 | sort_by_cached_key | expensive keys computed once | C10 |
| 0332 | payment_engine_deposits_withdrawals | take-home part 1 | N11, C9 |
| 0333 | payment_engine_disputes | dispute, resolve, chargeback, lock | N11, C8 |
| 0334 | csv_rows_with_line_errors | robust row parsing, error has line number | C8, N11 |
| 0335 | reconcile_two_ledgers | on-chain vs off-chain mismatches | B6 |
| 0336 | match_fills_to_orders | order reconciliation by client id | T3 |
| 0337 | time_based_key_value_store | LC 981 | A6, B3 |
| 0338 | snapshot_array | LC 1146 | B3 |
| 0339 | stablecoin_reserve_ledger | mint and redeem against a reserve with a 1:1 invariant, FIFO redemption queue, a `Result` for every rejection, attestation report | C8, C10, B13 |
| 0340 | accounts_merge | LC 721, used to cluster wallets | C10, D6 |
| 0341 | k_closest_points_to_origin | LC 973 | N13 |
| 0342 | meeting_rooms_iii | LC 2402 | N13 |
| 0343 | design_authentication_manager | LC 1797, TTL tokens | A6, N3 |
| 0344 | lru_cache | LC 146 | N8, A6 |
| 0345 | lfu_cache | LC 460 | N8, A6 |
| 0346 | stock_price_fluctuation | LC 2034, corrected market data | T3 |
| 0347 | number_of_orders_in_the_backlog | LC 1801 | T1 |
| 0348 | leaderboard_top_n | original, Google mock style | N13 |
| 0349 | index_signatures_by_account | account → signatures, range queries | D6 |
| 0350 | ohlcv_candles_from_trades | build candles from a trade stream | T3, D6 |

### Level 05 – Concurrency & Thread Safety (0401–0450)

| # | Problem | What you build | Traces |
|---|---|---|---|
| 0401 | spawn_and_join_sum | parallel sum with `join` | K1 |
| 0402 | move_closures_into_threads | `move` captures | K1 |
| 0403 | scoped_threads_over_slices | `thread::scope` borrows local data | K1 |
| 0404 | send_sync_assertions | which types cross threads (Rc vs Arc) | K1 |
| 0405 | arc_mutex_counter | shared counter | K1 |
| 0406 | rwlock_hot_config | many readers, one writer | K1 |
| 0407 | recover_poisoned_mutex | handle `PoisonError` | K1, C8 |
| 0408 | deadlock_free_transfers | lock two accounts in id order | K1, B3 |
| 0409 | shared_ledger_invariants | concurrent transfers keep total supply | K1, B3 |
| 0410 | sharded_account_locks | parallel transfers with per-shard locks | K1, K5 |
| 0411 | mpsc_producer_consumer | `std::sync::mpsc` | K2 |
| 0412 | bounded_channel_backpressure | `sync_channel` | K2 |
| 0413 | fan_out_fan_in | split work, merge results | K2 |
| 0414 | parse_validate_apply_pipeline | three stages joined by channels | K2, D6 |
| 0415 | graceful_shutdown_by_drop | dropping the sender ends workers | K2, N2 |
| 0416 | fixed_worker_pool | boxed `FnOnce + Send` jobs | K2, N2 |
| 0417 | worker_pool_results_and_panics | collect results, survive a panicking job | K2, N2, C8 |
| 0418 | blocking_queue_condvar | `Condvar` wait/notify | K2 |
| 0419 | barrier_phases | phased simulation with `Barrier` | K2 |
| 0420 | oncelock_global_config | lazy one-time init | K1 |
| 0421 | relaxed_atomic_counter | why `Relaxed` is enough here | K3 |
| 0422 | acquire_release_publish | publish data behind a flag | K3 |
| 0423 | cas_id_allocator | `compare_exchange` loop | K3 |
| 0424 | atomic_requests_per_second | atomic rate counter | K3, A8 |
| 0425 | spin_lock_from_atomics | educational spin lock | K3 |
| 0426 | print_in_order | Adapted LC 1114 | K2 |
| 0427 | print_foobar_alternately | Adapted LC 1115 | K2 |
| 0428 | print_zero_even_odd | Adapted LC 1116 | K2 |
| 0429 | building_h2o | Adapted LC 1117 | K2 |
| 0430 | fizz_buzz_multithreaded | Adapted LC 1195 | K2 |
| 0431 | thread_safe_lru_cache | interview follow-up to 0344 | N8, K1 |
| 0432 | sharded_concurrent_map | N shards of `Mutex<HashMap>` | K1, T5 |
| 0433 | blocking_connection_pool | acquire blocks, guard returns on drop | N7, K2, C4 |
| 0434 | connection_pool_with_timeout | `wait_timeout` | N7, K2 |
| 0435 | thread_event_bus | publish to many subscribers | N4, K2 |
| 0436 | parallel_signature_checks | verify batches on scoped threads | K5, B1 |
| 0437 | sealevel_style_scheduler | batch transactions whose write sets do not overlap | K5, S1 |
| 0438 | read_write_set_conflicts | detect conflicting transactions | K5 |
| 0439 | optimistic_parallel_execution | Block-STM-style: execute transactions speculatively on threads, validate read sets, re-execute conflicts; result equals sequential order | K5, K6 |
| 0440 | parallel_leaf_hashing | hash Merkle leaves in parallel | K5, B2 |
| 0441 | rolling_metrics_aggregator | per-second buckets, rolling window | N6, A8 |
| 0442 | anomaly_stream_processor | take-home: flag anomalies from many producers | N12, K2 |
| 0443 | eight_worker_follow_up | shard state by key across eight workers | K5, N12 |
| 0444 | spsc_ring_buffer | lock-free with atomics | K4 |
| 0445 | mpmc_queue | `Mutex` + `Condvar` queue | K2 |
| 0446 | simple_work_stealing | per-worker deques, steal from tail | K2, N2 |
| 0447 | sequence_numbered_merge | merge per-thread events deterministically | T4 |
| 0448 | single_writer_ledger_actor | one thread owns state, others send commands | K2 |
| 0449 | order_router_actors | actors connected by channels | K2, T1 |
| 0450 | matching_gateway | many producers, one matcher thread, fills broadcast | K2, T1 |

### Level 06 – Async Rust & Backend Services (0501–0550)

| # | Problem | What you build | Traces |
|---|---|---|---|
| 0501 | future_by_hand | `impl Future` for a countdown | A1 |
| 0502 | block_on_with_waker | tiny executor with thread park | A1 |
| 0503 | pin_and_self_reference | why `Pin` exists | A1 |
| 0504 | join_vs_sequential_await | concurrency without threads | A1 |
| 0505 | async_state_machine_desugar | write the state machine by hand | A1 |
| 0506 | spawn_and_join_handles | tokio tasks | A1 |
| 0507 | mpsc_worker_task | task fed by `tokio::sync::mpsc` | A1 |
| 0508 | oneshot_request_response | request/reply over oneshot | A1 |
| 0509 | broadcast_price_updates | `broadcast` channel | A1, A7 |
| 0510 | watch_config_reload | `watch` channel | A1 |
| 0511 | race_rpc_endpoints | `select!` first answer wins | A1 |
| 0512 | timeouts_everywhere | `timeout` wrappers | A1 |
| 0513 | graceful_shutdown | cancellation signal + drain | A1 |
| 0514 | bounded_concurrency_joinset | `JoinSet` + `Semaphore` | A1, A4 |
| 0515 | async_backpressure_slow_consumer | bounded tokio channel, fast producer | A1 |
| 0516 | no_std_mutex_across_await | fix the interview bug | A2 |
| 0517 | spawn_blocking_cpu_work | move CPU work off the runtime | A2 |
| 0518 | retry_with_backoff_and_jitter | exponential backoff | A5, N5 |
| 0519 | retry_only_retryable_errors | classify errors | A5, C8 |
| 0520 | circuit_breaker | closed → open → half-open | A5 |
| 0521 | reconnect_with_heartbeat | simulated WebSocket session | A5, D4 |
| 0522 | idempotency_keys | payment API safe to retry | A3, B6 |
| 0523 | fixed_window_rate_limiter | per-key counters | A4, N1 |
| 0524 | sliding_window_rate_limiter | timestamp log | A4, N1 |
| 0525 | token_bucket_per_key | refill over time | A4, N9 |
| 0526 | outbound_rate_pacing | pace orders to an exchange limit | A4, T3 |
| 0527 | ttl_cache | expiry with an injected clock | A6, N3 |
| 0528 | singleflight_coalescing | one fetch for many waiters | A6 |
| 0529 | log_batcher_size_or_time | flush on size or interval | A10, N10 |
| 0530 | http_request_parse | request line + headers | A3, D4 |
| 0531 | http_402_payment_gate | Axum middleware: answer 402 with payment requirements, verify a signed payment header (expiry, nonce replay, amount), settle once per idempotency key | A3, A12 |
| 0532 | json_tokenizer | lexer for JSON | D5 |
| 0533 | json_value_parser | recursive descent into a `Value` enum | D5 |
| 0534 | json_rpc_batch_dispatcher | JSON-RPC 2.0 with `serde_json`: single, batch and notification requests, standard error codes, `id` echo | A13, A3, D5 |
| 0535 | router_with_path_params | `/accounts/:id` matching | A3 |
| 0536 | middleware_chain | auth and logging layers | A3 |
| 0537 | handlers_with_shared_state | `Arc<AppState>` | A3, K1 |
| 0538 | cursor_pagination_and_errors | cursors + error → status mapping | A3, C8 |
| 0539 | repository_with_transactions | in-memory store with commit/rollback | A11 |
| 0540 | optimistic_concurrency | version check on update | A11 |
| 0541 | async_connection_pool | async acquire/release | A9, N7 |
| 0542 | job_queue_dead_letter | retries then dead-letter queue | A5, A7 |
| 0543 | topic_pub_sub | topics, subscribe, unsubscribe | A7, N4 |
| 0544 | event_sourcing_projection | rebuild balances from events | A7, B3 |
| 0545 | latency_metrics_p99 | histogram + percentiles per endpoint | A8, N6 |
| 0546 | rpc_client_failover | rotate endpoints by health | A5, D2 |
| 0547 | geyser_update_dedup | keep latest by (pubkey, slot, write_version) | D6, D2 |
| 0548 | slot_indexer_with_checkpoint | resume from last processed slot | D6, A11 |
| 0549 | reorg_aware_indexer | roll back on fork switch | D6, B4 |
| 0550 | settlement_engine | reconcile on-chain and off-chain with retries | B6, A5 |

### Level 07 – Blockchain Core & Cryptography (0601–0650)

| # | Problem | What you build | Traces |
|---|---|---|---|
| 0601 | hex_encode_decode | hex both ways with errors | D7 |
| 0602 | schnorr_sign_and_nonce_reuse | Schnorr signatures over a small prime-order group (u128 math): sign, verify, recover the key from two signatures that reuse a nonce | B1, B10 |
| 0603 | base58_encode_decode | Solana/Bitcoin addresses | D7 |
| 0604 | endian_integers | read/write u16–u64 both endians | D3 |
| 0605 | varint_leb128 | unsigned LEB128 | D4 |
| 0606 | bounds_checked_reader | cursor that never panics | D1, C8 |
| 0607 | length_prefixed_framing | encode/decode frames | D4 |
| 0608 | partial_read_decoder | emit frames from a byte stream | D4 |
| 0609 | prime_field_arithmetic | Goldilocks field (p = 2^64 − 2^32 + 1): add, sub, mul through u128, pow, inverse, batch inversion | B11, C9 |
| 0610 | canonical_serialization | deterministic bytes before hashing | B1, D1 |
| 0611 | shamir_secret_sharing | split a key into n shares with threshold t over a prime field; recover it with Lagrange interpolation at 0 | B10, B11 |
| 0612 | roundtrip_property_tests | `decode(encode(x)) == x` with a PRNG | B8 |
| 0613 | sha256_from_scratch | SHA-256 per FIPS 180-4 | B1 |
| 0614 | hash_chained_blocks | link blocks by previous hash | B1 |
| 0615 | verify_chain_integrity | find the first tampered block | B1 |
| 0616 | hmac_sha256 | HMAC on top of 0613 | B1 |
| 0617 | merkle_root | root over transaction hashes | B2 |
| 0618 | merkle_proof_generate | sibling path for a leaf | B2 |
| 0619 | merkle_proof_verify | verify inclusion | B2 |
| 0620 | merkle_second_preimage_defense | domain-separate leaves and nodes | B2 |
| 0621 | threshold_signing_two_of_three | FROST-style 2-of-3 Schnorr: nonce commitments, partial signatures, aggregation; detect a cheating signer | B10 |
| 0622 | append_only_concurrent_merkle | state-compression style appends | B2 |
| 0623 | sparse_merkle_tree | small key space, non-inclusion proofs | B2 |
| 0624 | log_bloom_filter | bloom filter for event topics | B2, D6 |
| 0625 | account_model_transfers | balances + nonces | B3 |
| 0626 | utxo_select_and_spend | coin selection, change output | B3 |
| 0627 | nonce_replay_protection | reject reused nonces | B3 |
| 0628 | recent_blockhash_expiry | Solana-style transaction lifetime | B3, S1 |
| 0629 | state_transition_function | `apply(state, tx) -> Result<State>` | B3 |
| 0630 | atomic_batch_rollback | all-or-nothing batches | B3 |
| 0631 | block_validation_rules | size, ordering, parent, timestamps | B3 |
| 0632 | mempool_by_fee_priority | ordered by fee per unit | B5 |
| 0633 | replace_by_fee_and_eviction | RBF + capacity eviction | B5 |
| 0634 | eip1559_base_fee | next base fee from gas used | B5, E5 |
| 0635 | fiat_shamir_transcript | hash transcript with domain separation: absorb public inputs, squeeze challenges; show the forgot-to-absorb soundness bug | B11, B1 |
| 0636 | fork_choice_rules | longest chain vs heaviest stake | B4 |
| 0637 | finality_and_reorg | confirmations, rollback on reorg | B4, D6 |
| 0638 | stake_weighted_leader_schedule | deterministic weighted selection | B4 |
| 0639 | two_thirds_vote_quorum | stake-weighted 2/3 finality | B4 |
| 0640 | winternitz_one_time_signature | hash-based one-time signature (w = 16) with checksum; refuse to sign twice with one key index | B12, B1 |
| 0641 | seen_cache_and_peer_scoring | dedupe gossip, ban bad peers | B4 |
| 0642 | raft_log_replication | leader appends, followers commit | B4 |
| 0643 | kv_store_with_wal | write-ahead log + crash recovery | B7 |
| 0644 | memtable_flush_and_compaction | tiny LSM | B7 |
| 0645 | state_snapshot_restore | snapshot + replay tail | B7 |
| 0646 | m_of_n_multisig | threshold approvals with a verifier trait | B1, S11 |
| 0647 | payment_channel_latest_state | highest nonce wins, balances conserved | B6 |
| 0648 | bridge_message_verification | inclusion proof + replay protection | B2, B6 |
| 0649 | ledger_invariant_tests | property tests: supply is conserved | B8 |
| 0650 | mini_blockchain_node | mempool → block → validate → apply → fork choice | B3, B4, B5 |

### Level 08 – EVM & Solidity (0701–0750)

Phần A (0701–0725) viết bằng Rust: dựng lại cơ chế của EVM. Phần này luyện cho các job Rust-EVM (X07, J14, J16) và cho nhóm câu Hard/Advanced của R1. Phần B (0726–0750) viết Solidity và test bằng Foundry: luyện cho job Solidity (X10, J06) và lộ trình R2.

| # | Problem | What you build | Traces |
|---|---|---|---|
| 0701 | keccak256_from_scratch | Keccak-f[1600] + Ethereum padding | E8 |
| 0702 | function_selector | first 4 bytes of keccak(signature) | E3 |
| 0703 | abi_encode_static | uint256, address, bool, bytes32 | E3 |
| 0704 | abi_encode_dynamic | bytes, string, uint256[] with offsets | E3 |
| 0705 | abi_decode_with_validation | reject malformed calldata | E3, C8 |
| 0706 | encode_packed_collisions | why abi.encodePacked can collide | E3, E7 |
| 0707 | u256_checked_arithmetic | 4×u64 limbs, checked vs wrapping | E5, C9 |
| 0708 | block_access_list_conflicts | EIP-7928-style block-level access lists: find conflicting transactions from read/write sets, group them into parallel batches, check against sequential execution | E13, K5 |
| 0709 | storage_packing_layout | slot + offset for each state variable | E2 |
| 0710 | mapping_and_array_slots | keccak(key . slot), dynamic arrays | E2 |
| 0711 | typed_tx_envelope_eip7702 | EIP-2718 envelope: route by type byte, decode the EIP-7702 authorization list, compute the authority's signing hash, detect `0xef0100 ‖ address` delegation code | E12, E11, D1 |
| 0712 | eip1967_proxy_slots | implementation/admin/beacon slots | E4 |
| 0713 | erc7201_namespaced_slot | namespaced storage formula | E2, E4 |
| 0714 | storage_collision_detector | compare proxy and implementation layouts | E4, E2 |
| 0715 | selector_clash_detector | find clashing selectors | E4, E3 |
| 0716 | rlp_encode_decode | Ethereum RLP | E11, D1 |
| 0717 | create_and_create2_addresses | contract address prediction | E8, E11 |
| 0718 | address_and_eip55_checksum | address from public key, checksum casing | E8 |
| 0719 | eip712_typed_data_hash | domain separator + struct hash | E8, E7 |
| 0720 | low_s_malleability_check | reject high-s signatures | E7, E8 |
| 0721 | evm_stack_machine | PUSH, ADD, DUP, SWAP, JUMP, JUMPDEST | E5, E11 |
| 0722 | memory_expansion_gas | quadratic memory cost | E5 |
| 0723 | cold_warm_storage_gas | access sets, SSTORE costs, refunds | E5 |
| 0724 | call_context_simulator | call vs delegatecall vs staticcall: msg.sender, storage, balance | E4 |
| 0725 | reentrancy_simulator | vulnerable bank, CEI fix, guard, read-only reentrancy | E7 |
| 0726 | visibility_modifiers_errors | Solidity: onlyOwner, custom errors | E1, E10 |
| 0727 | events_and_indexed_topics | emit and assert events in Foundry | E1, E10 |
| 0728 | receive_fallback_payable | ether handling paths | E1 |
| 0729 | erc20_from_scratch | transfer, approve, transferFrom | E6, E10 |
| 0730 | erc20_permit_eip2612 | gasless approvals with signatures | E6, E8 |
| 0731 | erc721_safe_transfer | mint, transfer, safeTransfer receiver check | E6 |
| 0732 | permissioned_rwa_token | ERC-3643-style token: identity registry, compliance check on every transfer, agent freeze and forced transfer, invariant test | E6, E14, E10 |
| 0733 | erc4626_vault_inflation_defense | shares math + first-depositor attack | E6, E9, E7 |
| 0734 | ownable2step_and_roles | two-step ownership + role-based access | E7, E1 |
| 0735 | fix_reentrancy_bank | checks-effects-interactions + guard | E7 |
| 0736 | fix_tx_origin_auth | replace tx.origin with msg.sender | E7 |
| 0737 | intent_settlement_erc7683 | ERC-7683-style intent: the user signs an order (EIP-712), a filler fills before the deadline, escrow is released exactly once | E14, E8, E7 |
| 0738 | signature_allowlist_nonce_deadline | replay-safe signed mints | E7, E8 |
| 0739 | merkle_airdrop_contract | claim with a Merkle proof once | E8, B2 |
| 0740 | gas_optimized_storage | packing, `unchecked`, caching storage reads | E5, E2 |
| 0741 | uups_proxy_with_initializer | initializer instead of constructor | E4, E7 |
| 0742 | eip7702_batch_executor | contract an EOA delegates to through EIP-7702: batched calls authorized by the EOA's signature and nonce, tested with Foundry's delegation cheatcodes | E12, E7 |
| 0743 | minimal_proxy_clones | EIP-1167 clone factory | E4 |
| 0744 | staking_rewards_per_token | Synthetix-style accumulator | E9 |
| 0745 | constant_product_amm | swap with fee and slippage limit | E9, E7 |
| 0746 | twap_oracle | cumulative price TWAP | E9 |
| 0747 | erc3156_flash_loan | lender + borrower callback | E9 |
| 0748 | lending_ltv_liquidation | borrow within LTV, liquidate unhealthy | E9 |
| 0749 | fuzz_and_invariant_tests | Foundry fuzz + invariant suite for a token | E10, B8 |
| 0750 | audit_and_fix_capstone | five planted bugs, exploit tests must fail after the fix | E7, E10 |

### Level 09 – Solana Program Development (0801–0850)

| # | Problem | What you build | Traces |
|---|---|---|---|
| 0801 | account_fields_and_rent | lamports, owner, data, rent-exempt minimum | S1 |
| 0802 | checked_lamport_transfer | move lamports without overflow | S1, C9 |
| 0803 | borsh_primitives | u8–u64, bool, String | D1 |
| 0804 | token2022_extension_tlv | read a Token-2022 mint or token account from raw bytes: base layout, account-type byte, then TLV extensions (transfer fee, default account state, ...) without copying | S16, D3, S6 |
| 0805 | instruction_dispatch | tag byte → handler | S5 |
| 0806 | anchor_discriminator | 8-byte discriminator from a name hash | S5 |
| 0807 | compact_u16_shortvec | Solana compact-array length | D4, D2 |
| 0808 | transaction_message_parse | header, account keys, blockhash, instructions | D2 |
| 0809 | resolve_instruction_accounts | indexes → keys + signer/writable flags | D2, S1 |
| 0810 | v0_message_lookup_tables | versioned (v0) message: decode address table lookups, resolve the full account list, enforce the 1232-byte packet limit | S15, D2 |
| 0811 | owner_check | reject accounts not owned by the program | S4 |
| 0812 | signer_check | require the authority to sign | S4 |
| 0813 | writable_check | require writable accounts | S4 |
| 0814 | has_one_data_matching | stored authority must equal the signer | S4 |
| 0815 | type_cosplay_defense | reject the wrong account type | S5 |
| 0816 | init_once_and_reinit_attack | initialize exactly once | S7 |
| 0817 | safe_close_and_revival | zero data, mark closed, block revival | S7 |
| 0818 | duplicate_mutable_accounts | reject the same account twice | S8 |
| 0819 | remaining_accounts_validation | validate extra accounts | S8 |
| 0820 | sysvar_clock_checks | time-based logic with an address check | S1 |
| 0821 | checked_math_and_casts | overflow-safe program math | C9 |
| 0822 | counter_program_end_to_end | full instruction flow with all checks | S1, S4, S5 |
| 0823 | find_program_address | bump search with SHA-256 from L07 | S2 |
| 0824 | bump_canonicalization | accept only the canonical bump | S2 |
| 0825 | seed_design_and_collisions | prefixes that cannot collide | S2 |
| 0826 | per_user_pda_vault | deterministic vault per user | S2 |
| 0827 | cpi_program_id_check | block arbitrary CPI | S3 |
| 0828 | invoke_signed_pda_authority | PDA signs a token transfer | S3, S2 |
| 0829 | reload_after_cpi | avoid stale data after CPI | S8 |
| 0830 | cpi_depth_and_reentrancy | enforce depth, guard re-entry | S3 |
| 0831 | spl_mint_and_mint_to | mint authority, supply | S6 |
| 0832 | spl_transfer_and_delegates | transfer, approve, revoke | S6 |
| 0833 | spl_burn_freeze_thaw | burn and freeze rules | S6 |
| 0834 | associated_token_address | derive the ATA | S6, S2 |
| 0835 | token2022_transfer_fee | transfer-fee extension math | S6, C9 |
| 0836 | zero_copy_account_view | Pinocchio-style access without full deserialization | S9, D3, S14 |
| 0837 | token_transfers_from_tx | extract transfers from a parsed transaction | D2, D6, S6 |
| 0838 | escrow_program | initialize, exchange, cancel | S10 |
| 0839 | staking_rewards_per_share | reward accumulator | S10, C9 |
| 0840 | vesting_claims | cliff + linear unlock | S10 |
| 0841 | constant_product_swap | x·y=k with fees | S10 |
| 0842 | kyc_gated_token2022_mint | Token-2022 mint with default account state Frozen; the program thaws only KYC-approved holders and can freeze them again | S16, S6, S4 |
| 0843 | slippage_frontrun_guard | min-out and expected-price checks | S13 |
| 0844 | lending_health_and_liquidation | oracle price + staleness check | S10 |
| 0845 | upgrade_authority_two_step | nominate and accept a new authority | S12 |
| 0846 | session_keys | scoped, expiring delegated keys | S11 |
| 0847 | recurring_subscriptions | pull payments on a schedule | S11 |
| 0848 | compute_budget_estimation | estimate and cut compute units | S9 |
| 0849 | audit_find_the_bugs | Anchor + LiteSVM: find and fix planted vulnerabilities | S4, S5, S7, S8 |
| 0850 | onchain_clob_program | Anchor + LiteSVM: place, cancel, match | T1, S10 |

### Level 10 – Performance, Systems & Trading Engines (0901–0950)

| # | Problem | What you build | Traces |
|---|---|---|---|
| 0901 | benchmark_harness | warm-up, repeat, report with `Instant` | T6 |
| 0902 | latency_histogram | log-scale buckets | T6, A8 |
| 0903 | tail_percentiles | p50, p99, p99.9 | T6 |
| 0904 | allocation_free_hot_path | remove allocations from a loop | T5 |
| 0905 | soa_vs_aos | struct-of-arrays layout | T5 |
| 0906 | repr_c_alignment_padding | field order and size | T5, C12 |
| 0907 | false_sharing_padding | cache-line aligned counters | T5, K3 |
| 0908 | bump_arena | arena allocator | T5 |
| 0909 | design_memory_allocator | LC 2502 | T5 |
| 0910 | object_pool_free_list | reuse objects without the allocator | T5 |
| 0911 | inline_small_string | small-string optimization | T5 |
| 0912 | const_generic_buffer | fixed-capacity buffer `<const N: usize>` | T5, C6 |
| 0913 | raw_pointer_basics | read/write via raw pointers | C12 |
| 0914 | safe_split_at_mut | implement it with unsafe, prove safety | C12 |
| 0915 | maybeuninit_array | initialize an array in place | C12 |
| 0916 | tiny_vec_with_alloc | grow/shrink using `std::alloc` | C12 |
| 0917 | ffi_libc_strlen | call a C function | C12 |
| 0918 | ffi_extern_c_callback | expose a Rust callback to C | C12 |
| 0919 | unsafe_cell_ring_buffer | single-threaded ring buffer | C12, K4 |
| 0920 | lock_free_spsc_queue | atomics + memory ordering | K4, K3 |
| 0921 | seqlock | fast readers, single writer | K4 |
| 0922 | perp_funding_rate | premium index from mark vs index price, clamped funding rate per interval, payments between longs and shorts in fixed point | T7, C9 |
| 0923 | macro_rules_basics | first declarative macros | C11 |
| 0924 | mark_price_from_index | mark price as the median of index plus basis, order book mid and last trade, with staleness checks | T7, T3 |
| 0925 | auto_deleveraging_queue | rank profitable counterparties by PnL × leverage and close a bankrupt position against them once the insurance fund is empty | T7, T2 |
| 0926 | macro_instruction_dispatch | Anchor-like dispatch table | C11, S5 |
| 0927 | macro_require | `require!(cond, Error)` | C11, S4 |
| 0928 | zero_copy_message_view | typed getters over a byte buffer | D3 |
| 0929 | fix_tag_value_parse | FIX `8=FIX.4.4|35=D|...` | D4 |
| 0930 | fix_checksum_body_length | FIX tags 9 and 10 | D4 |
| 0931 | binary_market_data_frames | ITCH-like add/cancel/execute | D4, T3 |
| 0932 | sequence_gap_recovery | detect gaps, request replay | D4 |
| 0933 | design_an_ordered_stream | LC 1656 | D4 |
| 0934 | websocket_frame_header | RFC 6455 header parsing | D4 |
| 0935 | l2_book_from_deltas | apply depth updates | T3 |
| 0936 | fixed_point_price_ticks | price/size as integer ticks | T1, C9 |
| 0937 | order_book_levels_btreemap | bids/asks by price | T1 |
| 0938 | price_time_priority | FIFO queue per level | T1 |
| 0939 | limit_order_matching | cross the spread, emit fills | T1 |
| 0940 | market_order_partial_fills | walk the book | T1 |
| 0941 | constant_time_cancel | order index for O(1) cancel/modify | T1, T5 |
| 0942 | ioc_fok_post_only | time-in-force rules | T1 |
| 0943 | self_trade_prevention | cancel-oldest / cancel-newest modes | T2 |
| 0944 | risk_checks_kill_switch | limits + global kill switch | T2 |
| 0945 | margin_and_liquidation_price | perps margin math | T2, C9 |
| 0946 | l2_depth_snapshot | aggregated depth view | T3 |
| 0947 | journal_and_replay | event journal, deterministic replay | T4 |
| 0948 | market_maker_quotes | quote around mid with inventory skew | T3 |
| 0949 | matching_throughput_benchmark | measure orders/sec and p99 | T1, T6 |
| 0950 | exchange_core_capstone | gateway → risk → match → journal → market data | T1, T2, T3, T4 |

### Level 11 – Interview Practice (1001–1050)

Mỗi bài là một tình huống phỏng vấn có thật hoặc mô phỏng sát một vòng phỏng vấn (nguồn I08–I19). Thứ tự theo vòng:
live coding Rust (1001–1008), DSA ở công ty crypto (1009–1018), concurrency/async (1019–1025), take-home (1026–1033),
code review / tìm bug (1034–1040; starter là code có bug, không có `todo!()`), domain Solana/EVM (1041–1046),
system design bằng code và vòng repo (1047–1050). README của level hướng dẫn thêm phần không viết code được:
quy trình tuyển, vòng behavioral, cách giải thích project, cách dùng AI khi phỏng vấn, checklist cho Upwork.

| # | Problem | What you build | Traces |
|---|---|---|---|
| 1001 | move_borrow_or_clone | make six given signatures compile with as few clones as possible; a counting `Clone` impl fails the test if you clone more | C1, N14 |
| 1002 | lifetimes_in_a_config_parser | `Config<'a>` borrowing keys and values from the input, a helper with two input lifetimes, elision cases | C2, N14 |
| 1003 | generic_vs_dyn_signer | one `Signer` trait used through `impl Trait`, `&dyn` and `Box<dyn Signer + Send>`; fix an object-safety error | C6 |
| 1004 | library_vs_app_errors | library error enum with `source()`, an application layer that adds context, `?` across both layers | C8 |
| 1005 | loop_to_iterator_rewrite | rewrite nested loops as an iterator chain with identical output, then write a `dedup_by_key` adapter | C10 |
| 1006 | single_to_multi_thread_registry | an `Rc<RefCell<_>>` observer registry, then the `Arc<Mutex<_>>` version used from threads | C5, K1 |
| 1007 | send_sync_compile_fixes | four types that fail with E0277 when sent to a thread; fix each with the cheapest correct choice | K1, C3 |
| 1008 | checked_pod_cast | view `&[u8]` as `&[T]` only when size and alignment allow, with a SAFETY argument for the `unsafe` block | C12, D3 |
| 1009 | block_template_by_feerate | pick mempool transactions by ancestor fee rate under a weight limit, parents before children | N15, B5 |
| 1010 | tx_dependency_order | LC 210: order transactions so that dependencies come first; report a cycle | N22 |
| 1011 | median_priority_fee_stream | LC 295: running median of priority fees | N22, N20 |
| 1012 | sliding_window_max_price | LC 239: maximum price over the last k ticks for a circuit-breaker band | N22, T2 |
| 1013 | rpc_method_cooldown_scheduler | LC 621: schedule RPC calls when the same method needs n idle slots between calls | N22, A4 |
| 1014 | cheapest_bridge_route | LC 787: cheapest bridge path with at most k hops | N22 |
| 1015 | token_conversion_rates | LC 399: derive a token price from a graph of known pair rates | N22 |
| 1016 | arbitrage_cycle_detection | Bellman-Ford on −ln(rate): find and return a profitable cycle | N21, N22 |
| 1017 | merge_exchange_trade_feeds | LC 23: merge per-venue trade feeds by (timestamp, venue) | N22, T3 |
| 1018 | balance_range_queries | LC 307: Fenwick tree for balance updates and range sums | N22 |
| 1019 | async_client_retry_timeout_cap | async RPC client: per-call timeout, backoff only on retryable errors, in-flight cap with a semaphore | A1, A5, N17 |
| 1020 | concurrent_nonce_manager | hand out EVM nonces to concurrent senders, reuse a nonce whose send failed, resync from the chain | A1, B5 |
| 1021 | ordered_parallel_block_fetch | fetch blocks N..M with bounded concurrency and emit them strictly in order through a reorder buffer | A1, D6 |
| 1022 | signer_actor_with_oneshot | the key lives in one task; sign requests through mpsc + oneshot with timeouts, no lock across `.await` | A1, A2, B10 |
| 1023 | cancel_safe_select_loop | a `select!` loop loses messages because one branch is not cancellation safe; fix it | A1, A2 |
| 1024 | broadcast_lag_resync | a market-data subscriber hits `RecvError::Lagged`: resync from a snapshot, then resume deltas | A7, T3 |
| 1025 | lease_with_fencing_tokens | tasks compete for a TTL lease; fencing tokens reject a stale leader's writes | A1, B4 |
| 1026 | merkle_tree_service_take_home | append-only depth-32 Merkle tree with zero hashes: insert, root, proof, verify behind Axum endpoints | N17, B2, A3 |
| 1027 | custom_precompile_take_home | precompile registry over an account store; a precompile that counts the zero bytes of an account's code, with gas | N17, E5 |
| 1028 | batch_event_indexer_take_home | apply CommitBatch, RevertBatch and FinalizeBatch events plus chain-reorg notifications to an index | N17, D6 |
| 1029 | block_cache_proxy_take_home | caching proxy for `eth_getBlockByNumber`: LRU, never cache near the tip, invalidate on reorg | N17, A6 |
| 1030 | order_matching_cli_take_home | text protocol BUY/SELL/MODIFY/CANCEL/PRINT with IOC and GFD orders and an exact output format | N17, T1 |
| 1031 | async_frame_parser_take_home | design a length-prefixed protocol; a Tokio `AsyncRead` parser that handles partial and oversized frames | N17, D4 |
| 1032 | withdrawal_pipeline_take_home | validate → reserve → sign → broadcast → confirm with an idempotency key and restart from persisted state | N17, N19 |
| 1033 | deposit_watcher_confirmations | credit deposits after N confirmations, reverse them on reorg, credit each deposit exactly once | N19, B6 |
| 1034 | review_fee_math_overflow | find and fix `as` casts, unchecked multiplication and wrong rounding in a fee calculator | N18, C9 |
| 1035 | review_missing_account_checks | find and fix missing owner and signer checks in a simulated Solana handler | N18, S4 |
| 1036 | review_dispute_state_bugs | find and fix double-chargeback and dispute-of-withdrawal bugs in a payment engine | N18, N11 |
| 1037 | review_lock_across_await | find and fix a std `MutexGuard` held across `.await` and a lock-order deadlock | N18, A2 |
| 1038 | review_stale_state_after_call | find and fix a balance cached before a nested call (the reload-after-CPI bug) | N18, S8 |
| 1039 | review_signature_replay | find and fix a signed message that has no chain id, nonce or contract domain | N18, E7 |
| 1040 | review_hot_path_allocations | remove clones and allocations from a matching loop until a counting allocator reads zero | N18, T5 |
| 1041 | priority_fee_quote | Solana fee: 5,000 lamports per signature plus CU limit × CU price; choose the price from recent fees | N20, S9 |
| 1042 | compute_budget_refactor | a handler on a CU meter is over budget; cut its cost below the limit | N20, S9 |
| 1043 | sandwich_profit_bound | largest front-run on x·y=k that still meets the victim's minimum output, and its profit | N21, S13 |
| 1044 | liquidation_candidate_scan | health factors, close factor, bonus and gas cost: return the most profitable liquidations | N21, T2 |
| 1045 | erc20_approve_race | model the approve front-run and implement the safe allowance-change API | E7, E6 |
| 1046 | pda_seed_collision_hunt | seeds concatenated without length prefixes collide; find a colliding pair and fix the scheme | N20, S2 |
| 1047 | wallet_tier_rebalancer | hot/warm/cold thresholds; a sweep plan that needs approval for moves into or out of cold storage | N19 |
| 1048 | rpc_gateway_design | per-key limits, health-checked upstreams, failover, never blindly retry `eth_sendRawTransaction` | N19, A4, A13 |
| 1049 | exchange_double_entry_ledger | balanced journal entries, idempotency keys, balances by account, audit query | N19, B13 |
| 1050 | repo_round_capstone | repo round: in a small multi-module service, fix a bug, add a feature and answer a review comment | N16, N18 |

### Level 12 – Solana Advanced (1101–1150)

Level nâng cao cho Solana program developer (nguồn J51–J63, X11–X12, U8). Định dạng ghi ở đầu cột "What you build":
[Anchor] là chương trình Anchor 1.2.2 test bằng LiteSVM 0.18 trong `anchor/`; [Pinocchio] là chương trình Pinocchio 0.12
trong cùng workspace; [TS] là client TypeScript (`@solana/kit` + LiteSVM chạy trên Node) trong `ts/`; [Rust] là Rust
thường (std/Tokio) trong `src/`. Không trùng level 09: level 09 dạy kiểm tra owner/signer/PDA/CPI/SPL cơ bản, level 12
dạy Anchor 1.x, Token-2022 trong chương trình, Pinocchio, đo CU, kiểm thử sâu, stablecoin/thanh toán, client TypeScript.

| # | Problem | What you build | Traces |
|---|---|---|---|
| 1101 | anchor1_duplicate_accounts_and_dup | [Anchor] Anchor 1.x rejects the same mutable account passed twice: a transfer handler that must accept `from == to` only where intended, using the `dup` constraint; tests prove the default rejection and the opt-in | S17, S8 |
| 1102 | interface_accounts_token_and_2022 | [Anchor] one deposit instruction that accepts both SPL Token and Token-2022 mints through `InterfaceAccount`/`Interface<TokenInterface>` and moves funds with `transfer_checked` | S17, S6 |
| 1103 | zero_copy_fill_ring | [Anchor] a 10 KB fill history kept in a zero-copy `AccountLoader` ring buffer: append, wrap-around, read the last N without deserialising the whole account | S17, S9 |
| 1104 | realloc_member_list | [Anchor] grow and shrink a member list with `realloc`: rent top-up from the payer, refund on shrink, zero-initialised new space | S17, S7 |
| 1105 | emit_cpi_event_log | [Anchor] emit events with `emit_cpi!` and read them back in tests from the inner instructions, so log truncation cannot drop them | S17 |
| 1106 | init_if_needed_overwrite_guard | [Anchor] `init_if_needed` on a user profile: the second call must not reset balances or change the owner; tests attack the re-init path | S17, S7 |
| 1107 | require_macros_and_error_context | [Anchor] validation with `require_keys_eq!`, `require_gte!` and custom errors; tests assert the exact error numbers for each rejected input | S17 |
| 1108 | config_and_user_pda_tree | [Anchor] a config PDA and per-user PDAs derived from it, stored bumps, `has_one` and `seeds` constraints tying them together | S17, S2 |
| 1109 | upgrade_authority_admin_gate | [Anchor] an admin-only instruction gated on the program's upgrade authority read from its ProgramData account | S17, S12 |
| 1110 | remaining_accounts_batch_payout | [Anchor] pay N recipients in one instruction through `remaining_accounts`: validate owner, writability and duplicates, stop on the first bad account | S17, S8 |
| 1111 | non_transferable_credential_mint | [Anchor] issue a soulbound credential with the Token-2022 NonTransferable extension; transfers fail, burn by the holder works | S18 |
| 1112 | permanent_delegate_clawback | [Anchor] a regulated token whose program is the permanent delegate: claw back only from accounts flagged by the compliance authority, with an on-chain record | S18, S21 |
| 1113 | transfer_fee_harvest_and_withdraw | [Anchor] harvest withheld transfer fees from holder accounts into the mint and withdraw them to the treasury; the accounting must match the fees charged | S18 |
| 1114 | metadata_pointer_token_mint | [Anchor] create a Token-2022 mint with MetadataPointer + TokenMetadata (name, symbol, uri) and let the update authority change one field | S18 |
| 1115 | interest_bearing_ui_amount | [Anchor] an interest-bearing mint: the rate authority changes the rate; compute the UI amount at a timestamp exactly as Token-2022 does | S18, S21 |
| 1116 | transfer_hook_allowlist | [Anchor] a transfer-hook program: `ExtraAccountMetaList` setup and an `execute` handler that only lets allowlisted wallets receive the token | S18, S21 |
| 1117 | memo_required_incoming_payments | [Anchor] a merchant account with the MemoTransfer extension: incoming transfers need a memo; the program pays with a memo CPI first | S18 |
| 1118 | mint_close_authority_reclaim | [Anchor] close a fully burned Token-2022 mint with MintCloseAuthority and return its rent; refuse while supply is not zero | S18, S7 |
| 1119 | pinocchio_first_program | [Pinocchio] the first program without Anchor: parse the account list, check owner, signer and writability by hand, return precise `ProgramError`s | S19, S4 |
| 1120 | pinocchio_instruction_decoder | [Pinocchio] decode a tag byte and fixed-layout little-endian arguments from `&[u8]` without allocation; reject short or trailing data | S19, S14 |
| 1121 | pinocchio_zero_copy_state | [Pinocchio] a `#[repr(C)]` state struct viewed in place over account bytes: size and alignment checks, discriminator, safe accessors | S19, S14 |
| 1122 | pinocchio_create_pda_account | [Pinocchio] create a PDA account through a System program CPI signed with seeds, owned by the program, rent-exempt | S19, S2, S3 |
| 1123 | pinocchio_token_vault_transfer | [Pinocchio] move SPL tokens out of a PDA-owned vault with a `pinocchio-token` TransferChecked CPI | S19, S6 |
| 1124 | cu_budget_optimisation | [Pinocchio] an instruction that must run under a fixed compute-unit budget: remove logging, reuse stored bumps, avoid recomputing hashes; tests read the CU LiteSVM reports | S19, S9 |
| 1125 | lazy_entrypoint_hot_path | [Pinocchio] a single hot instruction behind Pinocchio's lazy entrypoint, reading only the accounts it needs; CU ceiling checked in tests | S19, S9 |
| 1126 | cu_regression_gate | [Pinocchio] tests that fail when any instruction of a given program exceeds its compute-unit ceiling, like a CI performance gate | S19, S20 |
| 1127 | time_travel_dutch_auction | [Anchor] a Dutch auction whose price decays with the clock; tests move the clock with LiteSVM sysvars to hit start, middle, end and after-end | S20, S10 |
| 1128 | mainnet_fixture_accounts | [Anchor] tests that load fixture accounts (an SPL mint and token account in their exact byte layout) into LiteSVM and run the program against them | S20 |
| 1129 | instruction_sequence_properties | [Anchor] seeded random sequences of deposit/withdraw/transfer checked against an in-test model after every step: conservation, no negative balance | S20 |
| 1130 | vault_invariant_harness | [Anchor] an invariant harness for a share vault: after each random operation, total shares and assets keep the exchange rate monotone | S20 |
| 1131 | cpi_failure_path_tests | [Anchor] cover every failure path of a token swap instruction (insufficient funds, wrong mint, frozen account, wrong authority) with exact errors | S20 |
| 1132 | chunked_work_with_cursor | [Anchor] process a large account list across several transactions with a stored cursor, so no transaction exceeds the account or CU limits | S20, S9 |
| 1133 | stablecoin_minter_quotas | [Anchor] a stablecoin issuer program: master minter, per-minter allowances, pause, freeze-based blacklist | S21, S18 |
| 1134 | payment_stream_program | [Anchor] linear payment streams: the sender deposits, the recipient withdraws what has accrued, cancel splits the balance | S21 |
| 1135 | oracle_staleness_and_confidence | [Anchor] read a price account in a documented Pyth-style layout: reject stale prices and wide confidence, scale by the exponent | S21, S10 |
| 1136 | lending_interest_index | [Anchor] a cumulative borrow index accrued on every touch; debts in index units; health check after accrual | S21, S10 |
| 1137 | multisig_proposal_execution | [Anchor] an m-of-n multisig: create a proposal, collect approvals, execute it exactly once, reject changed members | S21, S11 |
| 1138 | timelocked_config_changes | [Anchor] queued admin changes that take effect only after a delay; cancel and execute paths | S21, S12 |
| 1139 | ed25519_signature_introspection | [Anchor] verify an off-chain signed message through the Ed25519 program and the instructions sysvar, checking that the verified data is the data used | S21, S5 |
| 1140 | rwa_redemption_queue | [Anchor] a tokenised fund's redemption queue: holders request, the operator settles in FIFO order at a posted NAV | S21 |
| 1141 | kit_transfer_and_confirm | [TS] build, sign and send a SOL transfer with `@solana/kit` against LiteSVM and check both balances and the fee | S22 |
| 1142 | kit_pda_and_ata_addresses | [TS] derive program addresses and associated token accounts in TypeScript and match the on-chain results | S22, S2 |
| 1143 | kit_encode_anchor_instruction | [TS] encode an Anchor instruction by hand (discriminator + Borsh arguments) with Kit codecs and call a level-12 program | S22, S5 |
| 1144 | kit_decode_program_accounts | [TS] decode program accounts with Kit struct codecs and filter them by owner and field values | S22 |
| 1145 | kit_compute_budget_and_priority_fee | [TS] add compute-budget instructions: simulate to get the CU used, set the limit with a margin and a priority fee | S22, S9 |
| 1146 | kit_parse_program_events | [TS] read `Program data:` events and errors from transaction logs and turn them into typed objects | S22 |
| 1147 | slot_stream_gaps_and_rollback | [Rust] consume an account-update stream with commitment levels: detect slot gaps, request backfill, roll back on a fork | S23 |
| 1148 | transaction_landing_retry | [Rust] resend a transaction until it lands or its blockhash expires: dedupe by signature, back off, stop on final errors (Tokio, paused clock) | S23 |
| 1149 | idempotent_transfer_indexer | [Rust] index token transfers with idempotent upserts, backfill missing slots and a dead-letter queue | S23 |
| 1150 | custody_withdrawal_state_machine | [Rust] withdrawals with idempotency keys, a signer trait, retries and reconciliation against the chain | S23 |

### Level 13 – Solidity Advanced (1201–1250)

Level nâng cao cho Solidity developer (nguồn J64–J80, M24, M25). [Foundry] là Solidity + Foundry 1.11 trong
`solidity/`; [Hardhat TS] là TypeScript (Hardhat 3, viem, node:test) trong `ts/`, gọi các contract cho sẵn trong
`ts/contracts/`. Không trùng level 08: level 08 dạy EVM từ bên trong, ERC cơ bản, proxy, AMM/TWAP/lending cơ bản;
level 13 dạy Foundry nâng cao, toán DeFi nâng cao, stablecoin/RWA, cross-chain, governance và Hardhat + TypeScript.

| # | Problem | What you build | Traces |
|---|---|---|---|
| 1201 | handler_invariant_ghost_variables | [Foundry] a handler-based invariant campaign for a lending pool with ghost variables that track expected totals | E15 |
| 1202 | differential_fuzz_math | [Foundry] differential fuzzing of a gas-optimised square root and mulDiv against a slow reference implementation | E15, E18 |
| 1203 | offline_fork_with_allocs | [Foundry] load a recorded state snapshot with `vm.loadAllocs` and test a liquidation against it without any RPC | E15 |
| 1204 | gas_snapshot_budget | [Foundry] gas budgets with `vm.snapshotGas`/`gasleft()`: optimise a batch transfer until it meets the budget | E15, E5 |
| 1205 | forge_script_deploy_sequence | [Foundry] a deployment script (`forge script`) that deploys and wires a system with deterministic addresses; a test runs the script's `run()` | E15 |
| 1206 | storage_layout_upgrade_check | [Foundry] prove a V1 → V2 upgrade keeps storage: read slots with `vm.load`, use ERC-7201 namespaces, catch a reordered field | E15, E21 |
| 1207 | mutation_killing_tests | [Foundry] write tests for a fee calculator that fail on every one of the given mutants and pass on the original | E15 |
| 1208 | precise_events_and_reverts | [Foundry] exact `vm.expectEmit` checks (topics and data), custom errors with arguments, partial matching | E15 |
| 1209 | full_math_mul_div | [Foundry] `mulDiv` with a 512-bit intermediate product and a rounding-up variant, checked against overflow edge cases | E18 |
| 1210 | kinked_interest_rate_model | [Foundry] a utilisation-based borrow rate with a kink, per-second rates in WAD | E18 |
| 1211 | lending_market_index_accrual | [Foundry] a lending market with a borrow index and an exchange rate accrued per second | E18 |
| 1212 | liquidation_close_factor_bad_debt | [Foundry] liquidation with a close factor and bonus, and bad debt written off when collateral runs out | E18 |
| 1213 | dutch_auction_liquidation | [Foundry] sell seized collateral in a Dutch auction whose price decays from a start premium to a floor | E18 |
| 1214 | chainlink_feed_guards | [Foundry] consume a Chainlink-style feed: staleness, answered-in-round, decimals scaling and an L2 sequencer uptime grace period | E18 |
| 1215 | concentrated_liquidity_tick_math | [Foundry] tick ↔ sqrt price (Q64.96) conversions and the token amounts for a liquidity position in a price range | E18 |
| 1216 | hook_permission_address_bits | [Foundry] hook permissions encoded in the low bits of a contract address and a CREATE2 salt search that yields them | E18 |
| 1217 | stableswap_invariant_newton | [Foundry] the StableSwap invariant D and the output amount solved with Newton's method, with convergence limits | E18 |
| 1218 | vault_strategy_harvest_fees | [Foundry] an ERC-4626 vault with a strategy, harvest and a performance fee taken by minting shares | E18, E6 |
| 1219 | vault_router_slippage | [Foundry] a router for ERC-4626 deposits and withdrawals with min-shares / max-assets slippage limits | E18, E6 |
| 1220 | manipulation_resistant_oracle | [Foundry] a price check that compares spot with a TWAP and rejects large deviations; a flash-loan test proves it | E18 |
| 1221 | fiat_token_minter_allowances | [Foundry] a fiat-backed stablecoin: master minter, minter allowances, blacklist and pause | E19 |
| 1222 | proof_of_reserve_mint_gate | [Foundry] mint only while a reserve feed covers total supply plus the new amount, with a staleness limit | E19 |
| 1223 | compliance_modules_permissioned_token | [Foundry] modular transfer compliance for a permissioned token: country rules, holder cap and a daily limit | E19, E14 |
| 1224 | async_redeem_vault_erc7540 | [Foundry] asynchronous redemption requests for a tokenised fund (ERC-7540 style): request, fulfil, claim | E19 |
| 1225 | permit2_signature_transfer | [Foundry] a Permit2-style signature transfer with an unordered nonce bitmap and deadlines | E19, E8 |
| 1226 | linear_payment_streams | [Foundry] linear token streams: create, withdraw accrued, cancel with a fair split | E19 |
| 1227 | escrow_with_disputes | [Foundry] an escrow with an arbiter, dispute and timeout paths and partial releases | E19 |
| 1228 | fee_on_transfer_safe_vault | [Foundry] a vault that credits what it actually received from fee-on-transfer tokens, measured by balance difference | E19 |
| 1229 | crosschain_message_nonces | [Foundry] a cross-chain endpoint with trusted peers, ordered nonces and replay protection | E20 |
| 1230 | rate_limited_bridge | [Foundry] per-lane token-bucket rate limits on bridge transfers, refilled over time | E20 |
| 1231 | burn_and_mint_bridge_token | [Foundry] burn on the source chain and mint on the destination after an authenticated message | E20 |
| 1232 | l2_withdrawal_challenge_period | [Foundry] withdrawals proven against a posted root and finalised only after a challenge period | E20 |
| 1233 | merkle_batched_messages | [Foundry] messages committed in a Merkle root: verify inclusion and execute each message once | E20 |
| 1234 | beacon_proxy_fleet_upgrade | [Foundry] many beacon proxies upgraded at once through one beacon, with access control | E21 |
| 1235 | governor_timelock_lifecycle | [Foundry] propose, vote, queue and execute through a governor and a timelock, with quorum and delays | E21 |
| 1236 | multisig_transaction_guard | [Foundry] a guard for a multisig that blocks `delegatecall` and selectors outside an allowlist | E21 |
| 1237 | create3_deterministic_deploy | [Foundry] CREATE3 deployment: the same address on every chain whatever the init code | E21 |
| 1238 | emergency_pause_roles | [Foundry] a circuit breaker with separate guardian and admin roles and a delayed unpause | E21 |
| 1239 | hardhat_first_viem_test | [Hardhat TS] the first Hardhat 3 test in TypeScript: deploy a token with viem, transfer, assert balances and events | E16 |
| 1240 | ignition_deploy_module | [Hardhat TS] an Ignition module that deploys and wires two contracts with parameters | E16 |
| 1241 | ignition_uups_upgrade | [Hardhat TS] deploy a UUPS proxy with Ignition, upgrade it to V2 and check that state survives | E16, E21 |
| 1242 | viem_permit_signature | [Hardhat TS] sign an EIP-2612 permit with viem `signTypedData` and submit a gasless approval | E17 |
| 1243 | viem_permit2_batch | [Hardhat TS] sign a Permit2 batch transfer in TypeScript and execute it | E17 |
| 1244 | viem_eip7702_authorization | [Hardhat TS] sign an EIP-7702 authorization with viem and send a type-4 batch call | E17, E12 |
| 1245 | merkle_claims_offchain_tree | [Hardhat TS] build the Merkle tree of an airdrop off-chain, produce proofs and claim on-chain | E16 |
| 1246 | reorg_safe_event_indexer | [Hardhat TS] index events with paginated `getLogs`, a confirmation depth and rewind after a simulated reorg | E22 |
| 1247 | time_travel_vesting_tests | [Hardhat TS] test a vesting contract by moving time with Hardhat's network helpers | E16 |
| 1248 | decode_custom_errors | [Hardhat TS] decode revert data into custom errors with their arguments and map them to user messages | E16 |
| 1249 | op_chain_l1_fee_estimate | [Hardhat TS] estimate the L1 data fee of a transaction on Hardhat's simulated OP chain | E16 |
| 1250 | deploy_script_with_config_variables | [Hardhat TS] a deploy script that reads settings through config variables (no secrets in code), writes an address book and is safe to re-run | E16, E22 |

### Level 14 – Security & Audit (1301–1350)

Level bảo mật cho cả EVM và Solana (nguồn J56, J60, J65, J72–J75, X13, I20–I22, SEC1–SEC8). Ba kiểu bài: Exploit
(viết đòn tấn công; test kiểm tra kẻ tấn công có lời), Fix (starter là code có lỗi, dòng `**Review task:**`; test kiểm
tra đòn tấn công thất bại và chức năng cũ vẫn đúng) và Report (Rust: phân loại, viết, lọc finding). [Foundry] trong
`solidity/`, [Anchor]/[Pinocchio] trong `anchor/`, [Rust] trong `src/`. Vụ hack có thật được dựng lại ở dạng rút gọn,
có link post-mortem chính thức trong Source.

| # | Problem | What you build | Traces |
|---|---|---|---|
| 1301 | cross_function_reentrancy | [Foundry] Exploit then fix: re-enter a different function that shares state with the one making the external call | Z1, Z3 |
| 1302 | read_only_reentrancy_price | [Foundry] Exploit: read a pool's price from a view function during a callback, while its state is inconsistent | Z1, Z3 |
| 1303 | unprotected_initializer_takeover | [Foundry] Fix: an implementation and a proxy whose initializer anyone can call first | Z1 |
| 1304 | crosschain_signature_replay | [Foundry] Exploit then fix: a signed withdrawal without chain id and nonce, replayed on a second deployment | Z1, Z3 |
| 1305 | rounding_direction_drain | [Foundry] Exploit then fix: share math that rounds in the user's favour, repeated until the vault is drained | Z1, Z3 |
| 1306 | spot_price_oracle_manipulation | [Foundry] Exploit: borrow against collateral valued at a pool's spot price moved inside one transaction | Z1, Z3 |
| 1307 | delegatecall_storage_clobber | [Foundry] Exploit then fix: a delegatecall into a library whose storage layout overwrites the owner | Z1 |
| 1308 | missing_slippage_sandwich | [Foundry] Exploit then fix: sandwich a swap that has no minimum output and no deadline | Z1, Z3 |
| 1309 | unbounded_loop_denial_of_service | [Foundry] Fix: a reward distribution that loops over every holder until it runs out of gas | Z1 |
| 1310 | push_payment_revert_dos | [Foundry] Exploit then fix: an auction that refunds the previous bidder with a push payment a contract can refuse | Z1, Z3 |
| 1311 | unchecked_call_return_value | [Foundry] Fix: low-level calls and token transfers whose failure is silently ignored | Z1 |
| 1312 | upgrade_storage_collision_exploit | [Foundry] Exploit: a V2 implementation whose new variable collides with an existing slot and unlocks an admin path | Z1, Z3 |
| 1313 | arbitrary_cpi_fake_token_program | [Anchor] Exploit then fix: a program that invokes whatever token program it is given | Z2, Z3 |
| 1314 | shared_pda_across_users | [Anchor] Exploit then fix: a vault PDA seeded without the user key, so one user withdraws another's funds | Z2, Z3 |
| 1315 | missing_has_one_drain | [Anchor] Exploit: a withdraw instruction that never ties the vault to its authority | Z2, Z3 |
| 1316 | closed_account_revival | [Anchor] Exploit then fix: an account closed by draining lamports only, revived in the same transaction | Z2, Z3 |
| 1317 | pinocchio_type_cosplay | [Pinocchio] Exploit then fix: a native program that reads account data without a type discriminator | Z2, Z3 |
| 1318 | instructions_sysvar_spoof | [Anchor] Exploit then fix: a program that trusts an instructions sysvar account without checking its address | Z2, Z3 |
| 1319 | transfer_fee_ignored_accounting | [Anchor] Fix: a deposit that credits the sent amount, not the received amount, for Token-2022 mints with transfer fees | Z2 |
| 1320 | token_program_mismatch_bypass | [Anchor] Exploit then fix: accepting a mint under the wrong token program so its transfer hook never runs | Z2, Z3 |
| 1321 | dangerous_mint_extensions_check | [Anchor] Fix: collateral mints accepted without rejecting permanent delegate, freeze authority or transfer hooks | Z2 |
| 1322 | stale_oracle_borrow | [Anchor] Exploit then fix: borrowing against a price that has not been updated for hours | Z2, Z3 |
| 1323 | realloc_lamport_drain | [Anchor] Fix: a resize instruction that refunds rent to an account the caller chooses | Z2 |
| 1324 | pda_signer_privilege_escalation | [Anchor] Exploit then fix: a CPI signed with the program's PDA that passes user-chosen accounts through | Z2, Z3 |
| 1325 | euler_donation_liquidation_replay | [Foundry] Rebuild in small form the Euler Finance 2023 donate-then-liquidate exploit, then fix it | Z7, Z3 |
| 1326 | vyper_lock_reentrancy_replay | [Foundry] Rebuild the 2023 Curve pools reentrancy caused by a broken cross-function lock, in Solidity, then fix it | Z7, Z3 |
| 1327 | nomad_zero_root_replay | [Foundry] Rebuild the 2022 Nomad bridge bug where an initialised zero root made every message valid | Z7, Z3 |
| 1328 | wormhole_sysvar_spoof_replay | [Anchor] Rebuild the 2022 Wormhole signature-verification bypass with a fake instructions sysvar | Z7, Z2 |
| 1329 | cashio_fake_collateral_replay | [Anchor] Rebuild the 2022 Cashio exploit: a chain of collateral accounts that is never validated back to a trusted root | Z7, Z2 |
| 1330 | mango_oracle_pump_replay | [Anchor] Rebuild the 2022 Mango Markets exploit: pump a thin market, borrow against the inflated collateral value | Z7, Z2 |
| 1331 | safe_tx_hash_verification | [Rust] Compute a Safe transaction hash (EIP-712) and decode its calldata so a signer can see what the hardware wallet signs, as the Bybit 2025 incident showed | Z6, Z7 |
| 1332 | beanstalk_flash_governance_replay | [Foundry] Rebuild the 2022 Beanstalk flash-loan governance attack and fix it with a voting snapshot and a delay | Z7, Z3 |
| 1333 | invariant_campaign_finds_bug | [Foundry] write handlers and invariants that find the planted accounting bug in a staking contract | Z4 |
| 1334 | differential_fuzz_finds_divergence | [Foundry] a differential fuzz test that exposes where an optimised AMM math library diverges from the reference | Z4 |
| 1335 | property_fuzz_anchor_vault | [Anchor] seeded random instruction sequences that expose a share-accounting bug in a vault program | Z4, Z2 |
| 1336 | stateful_fuzz_amm_k_invariant | [Foundry] stateful fuzzing of swaps and liquidity changes that must never decrease the constant product | Z4 |
| 1337 | access_control_matrix_tests | [Foundry] test every role against every privileged function and find the one that is open | Z4 |
| 1338 | compute_exhaustion_probe | [Anchor] find the attacker-controlled input that makes an instruction exceed its compute budget, then bound it | Z4, Z2 |
| 1339 | upgrade_simulation_before_signing | [Foundry] simulate an upgrade on recorded state and check the protocol invariants before and after | Z4, Z6 |
| 1340 | poc_from_finding_report | [Foundry] turn a written finding into a failing proof-of-concept test, then fix the code until it passes | Z3, Z5 |
| 1341 | severity_matrix_classifier | [Rust] classify findings by impact and likelihood with a published severity matrix, with tie rules | Z5 |
| 1342 | finding_report_builder | [Rust] build and validate audit findings (id, title, severity, location, description, recommendation) and render a report | Z5 |
| 1343 | ai_findings_triage | [Rust] triage findings produced by an AI tool: drop false positives using code facts, merge duplicates, keep the rest | Z5 |
| 1344 | fix_review_regression_check | [Rust] review a fix: decide fixed, partially fixed or not fixed for each finding and flag new risky changes | Z5 |
| 1345 | multisig_calldata_decoder | [Rust] decode a multisig `execTransaction` call (target, value, data, operation) and flag delegatecalls and dangerous selectors | Z6 |
| 1346 | timelock_queue_audit | [Rust] scan queued governance actions for risky calls (upgrade, ownership, oracle changes) before their delay ends | Z6 |
| 1347 | lending_protocol_mini_audit | [Foundry] Capstone: find and fix every bug in a small lending protocol, each proven by a test | Z1, Z3 |
| 1348 | anchor_vault_mini_audit | [Anchor] Capstone: find and fix every bug in an Anchor staking vault, each proven by a test | Z2, Z3 |
| 1349 | bridge_mini_audit | [Foundry] Capstone: audit both contracts of a small lock-and-mint bridge | Z1, Z7 |
| 1350 | timed_audit_with_report | [Rust] Capstone: a time-boxed audit of a Rust model of a program; return the findings as structured data | Z5, Z3 |

## 6. Ma trận bao phủ (tự sinh bởi script)

Đếm tự động từ cột Traces ở mục 5 (650 bài, cập nhật 2026-12-21): mỗi yêu cầu được bao nhiêu bài luyện, nằm ở level nào, có bao nhiêu nguồn chứng minh.

| ID | Yêu cầu | Nguồn | Số bài | Level |
|---|---|---|---|---|
| C1 | Ownership, move/Copy/Clone, quy tắc borrow | 8 | 16 | L02, L11 |
| C2 | Lifetimes và view mượn (`&str`, slice, struct giữ tham chiếu) | 5 | 16 | L02, L11 |
| C3 | Sửa lỗi borrow checker | 2 | 10 | L02, L11 |
| C4 | Drop / RAII / giải phóng tài nguyên | 2 | 5 | L02, L05 |
| C5 | Box, Rc, RefCell, Weak, interior mutability | 2 | 9 | L02, L11 |
| C6 | Traits, generics, static vs dynamic dispatch | 2 | 31 | L03, L04, L10, L11 |
| C7 | Thiết kế dựa trên kiểu: trạng thái sai không biểu diễn được | 1 | 15 | L03 |
| C8 | Xử lý lỗi không panic (Result, `?`, custom error) | 5 | 25 | L02, L03, L04, L05, L06, L07, L08, L11 |
| C9 | Số học checked, ép kiểu an toàn, làm tròn, fixed-point cho tiền | 5 | 23 | L03, L04, L07, L08, L09, L10, L11 |
| C10 | Collections và iterators | 2 | 25 | L02, L03, L04, L11 |
| C11 | Macros | 2 | 3 | L10 |
| C12 | unsafe, FFI, abstraction an toàn | 5 | 9 | L10, L11 |
| K1 | Send/Sync, Arc, Mutex, RwLock, không có data race | 5 | 16 | L05, L06, L11 |
| K2 | Channels, worker pool, backpressure, shutdown | 2 | 23 | L05 |
| K3 | Atomics và memory ordering | 2 | 7 | L05, L10 |
| K4 | Lock-free queue / ring buffer | 2 | 4 | L05, L10 |
| K5 | Thực thi song song, xử lý giao dịch song song | 3 | 8 | L05, L08 |
| K6 | Thực thi song song lạc quan (Block-STM): chạy trước, kiểm tra read set, chạy lại | 2 | 1 | L05 |
| A1 | Tokio: task, channel, select, timeout, cancellation | 7 | 21 | L06, L11 |
| A2 | Bẫy async: giữ lock qua `.await`, blocking trong async | 1 | 5 | L06, L11 |
| A3 | Thiết kế API HTTP/gRPC, service contract | 7 | 10 | L03, L06, L11 |
| A4 | Rate limiting (fixed, sliding, token bucket, pacing) | 3 | 7 | L06, L11 |
| A5 | Retry, backoff, reconnect/heartbeat, phục hồi lỗi | 4 | 8 | L06, L11 |
| A6 | Caching (TTL, LRU) | 6 | 7 | L04, L06, L11 |
| A7 | Event-driven, queue, pub/sub | 4 | 5 | L06, L11 |
| A8 | Observability, metrics, latency histogram | 6 | 5 | L04, L05, L06, L10 |
| A9 | Connection/resource pool | 1 | 2 | L02, L06 |
| A10 | Batching, buffered writer | 1 | 3 | L02, L04, L06 |
| A11 | Persistence và data modeling (kiểu PostgreSQL) | 7 | 4 | L03, L06 |
| A12 | Thanh toán máy-với-máy qua HTTP 402 (x402), xác minh payment có chữ ký | 3 | 1 | L06 |
| A13 | JSON-RPC 2.0 cho node và RPC provider | 2 | 2 | L06, L11 |
| D1 | Serialization nhị phân (Borsh, RLP, ABI) | 3 | 5 | L07, L08, L09 |
| D2 | Decode dữ liệu transaction/account (RPC, Geyser) | 5 | 7 | L06, L09 |
| D3 | Parse zero-copy, bytes, memory layout | 2 | 11 | L02, L07, L09, L10, L11 |
| D4 | Wire protocol: framing, FIX, WebSocket, sequence gap | 4 | 13 | L06, L07, L09, L10, L11 |
| D5 | JSON | 1 | 3 | L06 |
| D6 | Indexing: event, slot, dataset | 6 | 14 | L04, L05, L06, L07, L09, L11 |
| D7 | Encoding: hex, base58, base64 | 2 | 4 | L02, L03, L07 |
| B1 | Hashing, chữ ký, toàn vẹn dữ liệu | 3 | 10 | L05, L07 |
| B2 | Merkle tree / proof / state compression | 3 | 11 | L05, L07, L08, L11 |
| B3 | State transition, quản lý account/state | 3 | 14 | L02, L04, L05, L06, L07 |
| B4 | Consensus, fork choice, mạng P2P | 5 | 9 | L06, L07, L11 |
| B5 | Mempool, sequencing, MEV | 3 | 7 | L04, L07, L11 |
| B6 | Settlement, reconciliation, payment channel | 3 | 6 | L04, L06, L07, L11 |
| B7 | Storage, persistence, WAL/snapshot | 2 | 3 | L07 |
| B8 | Property-based testing / fuzzing | 2 | 4 | L03, L07, L08 |
| B9 | Versioning, thay đổi an toàn khi nâng cấp | 3 | 1 | L03 |
| B10 | Chữ ký số và quản lý khoá: Schnorr, lộ khoá khi dùng lại nonce, threshold/MPC | 3 | 4 | L07, L11 |
| B11 | Nền tảng ZK phía verifier: trường hữu hạn, Fiat-Shamir, soundness | 3 | 3 | L07 |
| B12 | Chữ ký hậu lượng tử dạng hash-based (Lamport/Winternitz) | 1 | 1 | L07 |
| B13 | Stablecoin, tài sản token hoá, sổ cái đạt chuẩn compliance và audit | 5 | 4 | L03, L04, L11 |
| S1 | Account model, lamports, rent, sysvars | 6 | 9 | L02, L03, L05, L07, L09 |
| S2 | PDA: seeds, bump, canonicalization | 8 | 10 | L09, L11, L12 |
| S3 | CPI, `invoke_signed`, arbitrary CPI | 7 | 4 | L09, L12 |
| S4 | Kiểm tra signer/owner/data matching | 7 | 10 | L09, L10, L11, L12 |
| S5 | Instruction dispatch, discriminator, type cosplay | 4 | 10 | L03, L09, L10, L12 |
| S6 | SPL Token / Token-2022 | 5 | 11 | L03, L09, L12 |
| S7 | Init / reinit / close / revival | 3 | 6 | L09, L12 |
| S8 | Duplicate account, remaining_accounts, reload sau CPI | 1 | 8 | L02, L09, L11, L12 |
| S9 | Compute units và tối ưu (Pinocchio, zero-copy) | 4 | 9 | L09, L11, L12 |
| S10 | DeFi primitives: escrow, staking, vesting, AMM, lending, liquidation, oracle, CLOB | 6 | 11 | L03, L09, L12 |
| S11 | Smart wallet, session keys, subscription, multisig | 2 | 4 | L07, L09, L12 |
| S12 | Upgradeability, chuyển authority 2 bước | 2 | 6 | L02, L03, L09, L12 |
| S13 | Frontrunning / slippage protection | 1 | 3 | L03, L09, L11 |
| S14 | Pinocchio/no_std: đọc input của entrypoint, view zero-copy | 4 | 3 | L09, L12 |
| S15 | Versioned transaction, address lookup table, đóng gói transaction | 1 | 1 | L09 |
| S16 | Token-2022 extensions (default account state, freeze/thaw theo KYC) | 3 | 2 | L09 |
| S17 | Anchor 1.x chuyên sâu: `dup`, `InterfaceAccount`, `AccountLoader` zero-copy, `realloc`, `emit_cpi!`, `init_if_needed`, upgrade authority | 4 | 10 | L12 |
| S18 | Token-2022 extensions trong chương trình: non-transferable, permanent delegate, transfer fee, metadata, interest-bearing, transfer hook, memo, close authority | 2 | 9 | L12 |
| S19 | Program không dùng Anchor (Pinocchio) và tối ưu compute unit | 5 | 8 | L12 |
| S20 | Kiểm thử program: LiteSVM, tua thời gian, fixture, property/invariant, đường lỗi | 3 | 7 | L12 |
| S21 | Program stablecoin, thanh toán, RWA, oracle, lending, multisig, timelock | 3 | 11 | L12 |
| S22 | Client TypeScript với `@solana/kit` | 4 | 6 | L12 |
| S23 | Hạ tầng off-chain bằng Rust: stream account, transaction landing, indexer, custody | 3 | 4 | L12 |
| E1 | Ngôn ngữ Solidity: visibility, modifier, error, event, payable/receive/fallback | 4 | 4 | L08 |
| E2 | Storage layout, slot, packing, mapping | 2 | 5 | L08 |
| E3 | ABI encoding, selector, calldata | 2 | 6 | L08 |
| E4 | call/delegatecall/context, proxy và upgradeability | 4 | 7 | L08 |
| E5 | Gas, opcode, memory, số học U256 | 4 | 8 | L07, L08, L11, L13 |
| E6 | Token standards ERC-20/721/1155/4626 | 3 | 8 | L08, L11, L13 |
| E7 | Bảo mật smart contract (reentrancy, access control, tx.origin, replay, malleability) | 6 | 16 | L08, L11 |
| E8 | Hashing & chữ ký: keccak, ecrecover, EIP-712, địa chỉ | 3 | 10 | L08, L13 |
| E9 | Toán DeFi: fixed-point, AMM, lending, staking, vault, TWAP, flash loan | 5 | 6 | L08 |
| E10 | Testing: Foundry unit, fuzz, invariant | 6 | 6 | L08 |
| E11 | Tooling EVM phía Rust (RLP, địa chỉ, execution client) | 4 | 4 | L08 |
| E12 | Typed transaction (EIP-2718) và uỷ quyền EIP-7702 | 2 | 3 | L08, L13 |
| E13 | Thực thi song song kiểu Glamsterdam: block-level access list | 4 | 1 | L08 |
| E14 | Intent/solver (ERC-7683) và token có kiểm soát (ERC-3643) | 3 | 5 | L03, L08, L13 |
| E15 | Foundry nâng cao: invariant theo handler, differential fuzz, fork offline, gas, `forge script`, mutation | 3 | 8 | L13 |
| E16 | Hardhat 3 + TypeScript (viem, node:test): test tích hợp, Ignition, script deploy, network helpers | 6 | 8 | L13 |
| E17 | Ký off-chain bằng TypeScript: EIP-2612 permit, Permit2, EIP-7702 | 3 | 3 | L13 |
| E18 | Toán và giao thức DeFi nâng cao: mulDiv 512-bit, lãi suất, thanh lý, tick math, StableSwap, vault, oracle | 3 | 13 | L13 |
| E19 | Stablecoin, RWA, thanh toán trên EVM: minter, compliance, ERC-7540, Permit2, stream, escrow | 4 | 8 | L13 |
| E20 | Cross-chain messaging và bridge: nonce, replay, rate limit, burn-mint, challenge period | 2 | 5 | L13 |
| E21 | Nâng cấp, governance và vận hành an toàn: beacon, layout, governor/timelock, guard, CREATE3, pause | 2 | 7 | L13 |
| E22 | Dịch vụ cạnh contract: indexer, keeper, relayer, address book | 2 | 2 | L13 |
| T1 | Order book & matching engine (CLOB, price-time priority) | 7 | 19 | L03, L04, L05, L09, L10, L11 |
| T2 | Risk checks, margin, liquidation, kill switch | 3 | 9 | L03, L10, L11 |
| T3 | Market data, kết nối sàn, reconciliation | 4 | 12 | L04, L06, L10, L11 |
| T4 | Deterministic replay, journaling | 1 | 3 | L05, L10 |
| T5 | Memory layout, kiểm soát allocation, cache locality | 4 | 14 | L02, L05, L10, L11 |
| T6 | Đo latency, benchmarking | 4 | 4 | L10 |
| T7 | Perp: funding rate, mark price, ADL, insurance fund | 1 | 3 | L10 |
| N1 | Rate limiter | 2 | 2 | L06 |
| N2 | Worker pool | 2 | 4 | L05 |
| N3 | TTL cache | 1 | 2 | L04, L06 |
| N4 | Pub/sub bus | 1 | 3 | L02, L05, L06 |
| N5 | Retry scheduler | 1 | 1 | L06 |
| N6 | Rolling metrics | 1 | 2 | L05, L06 |
| N7 | Connection pool | 1 | 3 | L05, L06 |
| N8 | LRU (+ thread-safe) | 2 | 3 | L04, L05 |
| N9 | Token bucket | 1 | 1 | L06 |
| N10 | Log batcher | 1 | 1 | L06 |
| N11 | Payment engine take-home | 1 | 6 | L02, L04, L11 |
| N12 | Stream processor take-home | 1 | 2 | L05 |
| N13 | DSA kinh điển (meeting rooms, k nearest, leaderboard) | 1 | 3 | L04 |
| N14 | Câu hỏi sửa lỗi borrow checker | 1 | 8 | L02, L11 |
| N15 | Chọn transaction vào block theo fee rate có phụ thuộc (vòng onsite Coinbase) | 1 | 1 | L11 |
| N16 | Vòng làm việc trên repo có AI: sửa bug, thêm feature, trả lời review | 3 | 1 | L11 |
| N17 | Take-home rồi giải thích lại khi phỏng vấn live | 6 | 8 | L11 |
| N18 | Vòng code review / tìm bug | 5 | 8 | L11 |
| N19 | System design cho crypto: ví nhiều tầng, nạp/rút tiền, sổ cái kép | 1 | 5 | L11 |
| N20 | Vòng kỹ thuật Solana cho freelancer: account model, PDA, CPI, compute unit, priority fee | 1 | 4 | L11 |
| N21 | Toán DeFi/MEV khi phỏng vấn: arbitrage, sandwich, liquidation | 2 | 3 | L11 |
| N22 | DSA đồ thị, heap, cây Fenwick ở công ty crypto | 2 | 9 | L11 |
| Z1 | Lớp lỗi EVM: reentrancy, initializer, replay chữ ký, làm tròn, oracle, delegatecall, slippage, DoS, call không kiểm tra | 4 | 14 | L14 |
| Z2 | Lớp lỗi Solana: CPI tuỳ ý, PDA dùng chung, has_one, revival, type cosplay, sysvar giả, bẫy Token-2022, oracle cũ | 6 | 18 | L14 |
| Z3 | Viết PoC exploit và bản vá có test chứng minh | 4 | 25 | L14 |
| Z4 | Dùng fuzz, invariant, differential để tìm lỗi | 3 | 7 | L14 |
| Z5 | Quy trình audit: mức độ nghiêm trọng, viết finding, lọc báo cáo do AI tạo, review bản vá | 5 | 6 | L14 |
| Z6 | Kiểm tra giao dịch multisig, upgrade và governance trước khi ký | 2 | 4 | L14 |
| Z7 | Dựng lại vụ hack có thật từ post-mortem | 3 | 9 | L14 |

## 7. Đối chiếu với đề phỏng vấn

### 7.1 Đề phỏng vấn Rust → bài

| Câu hỏi / task | Nguồn | Bài |
|---|---|---|
| 3 quy tắc ownership, move vs Copy vs Clone | I01 | 0101–0108 |
| `&T` / `&mut T`, data race bị chặn thế nào | I01, I02 | 0114, 0404, 0409 |
| Lifetime elision, struct giữ tham chiếu, 2 input 1 output | I01, I02 | 0129–0136 |
| Sửa lỗi: push khi đang iterate; trả `&str` tới biến local | I02 | 0123, 0124 |
| impl Trait vs dyn Trait | I01 | 0221, 0222 |
| Result, `?`, custom error, không unwrap | I01, I06 | 0301–0308 |
| Send/Sync, Rc → Arc → lock/atomic | I01, I02 | 0404, 0405, 0421–0423 |
| Giữ std `Mutex` qua `.await`; blocking trong async | I02 | 0516, 0517 |
| SPSC ring buffer, memory ordering | I02 | 0444, 0920 |
| Take-home stream processor, "run across eight worker threads" | I02 | 0442, 0443 |
| Rate limiter, worker pool, cache, pub/sub (40% hiệu quả nhất) | I03 | 0523–0525, 0416, 0527, 0435/0543 |
| Retry queue, rolling metrics, connection pool, LRU, token bucket, log batcher | I03 | 0518, 0441, 0433/0541, 0344/0431, 0525, 0529 |
| Payment engine take-home | I05 | 0332–0334, 0301 |
| Meeting Rooms, K nearest, Leaderboard | I06 | 0342, 0341, 0348 |
| LRU rồi LRU thread-safe | I07 | 0344 → 0431 |
| Order book bằng 2 BTreeMap | I07 | 0937–0940 |
| Owner check, PDA vault, missing signer, compute budget, CPI | I04 | 0811, 0826, 0812, 0848, 0827 |
| Bài test thực hành trên codebase có sẵn; review code người khác | U1, U2 | 0123–0128 (đọc và sửa code cho qua borrow checker), 0750, 0849 (đọc code có lỗi, tìm và sửa), 1034–1040, 1050 |
| Block mining theo fee/size, vòng repo có AI, system design đặt lệnh (Coinbase) | I08, I19 | 1009, 1050, 1047–1049 |
| Take-home: merkle-tree-service, precompile revm, ExEx indexer, proxy cache có reorg, matching engine | I09–I12 | 1026–1030 |
| Vetting Solana cho freelancer: priority fee, CU, PDA, review bảo mật | I14 | 1041, 1042, 1046, 1035 |

### 7.2 155 câu Solidity của RareSkills (R1) → bài

| Nhóm câu hỏi (số câu) | Bài |
|---|---|
| DeFi, AMM, lending, auction (16) | 0733, 0744–0748, 0841–0844 |
| Gas & phí (15) | 0634, 0722, 0723, 0740 |
| Proxy & upgradeability (15) | 0712–0715, 0724, 0741, 0743 |
| Assembly, opcode, compiler (15) | 0707, 0721–0723 |
| Ngôn ngữ, visibility, modifier, style (15) | 0726–0728, 0734 |
| Token standards (11) | 0729–0733 (0732 là token ERC-3643), 1045 |
| call, delegatecall, msg.sender (10) | 0724, 0725 |
| Toán, kiểu số, fixed-point (10) | 0707, 0744, 0936 (số nguyên có dấu / SIGNEXTEND không còn bài riêng sau khi 0708 được thay) |
| Chain, địa chỉ, CREATE/CREATE2, bytecode (10) | 0716–0718 |
| MEV, randomness, oracle (7) | 0745, 0746, 1043 (commit-reveal không còn bài riêng sau khi 0737 được thay bằng intent ERC-7683) |
| Reentrancy & security (6) | 0725, 0735, 0736, 0750 |
| Chữ ký, hash, ecrecover (6) | 0719, 0720, 0730, 0737, 0738, 0742 |
| ABI, selector, calldata (6) | 0702–0706 |
| Storage layout (4) | 0709, 0710, 0713, 0714 |
| Event & log (3) | 0727, 0624 |
| ZK & rollup (3) | nền tảng: 0609, 0611, 0635 và Merkle/hash ở 0617–0623; không có bài viết prover |
| Testing (1) | 0749 |

## 8. Những gì thiết kế này chưa làm được

- **Không có DB thật**: A11 (PostgreSQL) chỉ được luyện qua repository trait và store trong bộ nhớ. SQL thật cần một lộ trình riêng ngoài khoá này.
- **Upwork chỉ có bằng chứng dạng đoạn trích**: trang job Upwork trả về 403, và không có thống kê công khai theo kỹ năng. Đã bù bằng 5 tin cụ thể (U1–U5, tháng 10–12/2026), bảng giá (U6) và số lượng freelancer (U7), nhưng đó vẫn là mẫu nhỏ.
- **Các nguồn vẫn chưa đọc được sau khi thử lại**:
  - Khoá bảo mật của solana.com (429): nội dung của nó đã được SEC1–SEC3 bao phủ.
  - Tin của Tiki (502), ITviec và Monster VN (403), TopDev "Rust Developer – Talent Success" (404).
  - Hai tin Djinni (trang trả về rỗng): chỉ dùng phần trích X03, X04.
- **Dự báo 2027 không có số liệu dự phóng**: M1/M2 là số đo 2023–2026 và khảo sát ý định tuyển. Xu hướng 2027 trong mục 4.2 là suy ra từ các chuỗi số này, không phải dự báo của bên thứ ba.
- **ZK** chỉ có phần nền tảng phía verifier (0609, 0611, 0635). **Cosmos SDK, Substrate** (M6, J26) chưa có bài riêng.
- **Anchor 1.0** (M18, 4/2026) chưa được dùng: level 09 giữ Anchor 0.32 vì bản đó build được bằng bộ công cụ Solana trên máy. Các khái niệm trong bài vẫn áp dụng được.
- **Lần tra cứu 2026-12-19** đọc API tuyển dụng công khai của khoảng 45 công ty (1.589 tin). Upwork, Glassdoor, cryptojobslist chặn bot nên phần freelance vẫn chỉ dựa trên đoạn trích (I14, U1–U7).
