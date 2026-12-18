# Thiết kế lại learn_11 (level 02–10) theo thị trường Rust blockchain/backend 2027

- Ngày: 2026-12-18
- Trạng thái: **xong toàn bộ level 02–10 (2026-12-19)**: 450 bài, mỗi level 50 bài, `check.py` 0 lỗi. Level 06 dùng Tokio + Axum; level 08 gồm 25 bài Rust + 25 bài Solidity/Foundry (`solidity/`); level 09 gồm 17 bài Rust thuần (mini-runtime std: 0801–0810, 0823–0825, 0834, 0836, 0837, 0848) + 33 chương trình Anchor 0.32 test bằng LiteSVM (`anchor/`). Giai đoạn 1 (level 02): `docs/superpowers/plans/2026-12-18-learn11-phase1-foundation-level02.md`.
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
| 10 | 0901–0950 | Performance, Systems & Trading Engines | J19–J25, J18, J04 (CLOB), M2, M3 |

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
| J14 | [Software Engineer, Node – Matter Labs](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92) | core protocol | **mở** (2026-11-26) | networking, consensus, storage, RPC, "make invalid states unrepresentable", property-based testing, fuzzing |
| J15 | [Senior SE, Production – Matter Labs](https://jobs.ashbyhq.com/matter-labs/3f9c88b4-ae4e-4075-bec8-4f7d3cf8bcff) | core protocol | **mở** (2026-11-12) | root-cause debugging, sequencer, provers |
| J16 | [Senior Rust Engineer – Polygon Labs](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9) | core protocol + payments | **mở** (2026-11-27) | "ownership model", async, concurrency, error handling, state transitions, signatures, payment channels, settlement, benchmarks |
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
| SEC1 | [Helius – A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security) | 21 lớp lỗ hổng: signer, owner, data matching, type cosplay, init, arbitrary CPI, bump, seed collision, closing, duplicate mut, reload, realloc, authority transfer, frontrunning, overflow, precision, sysvar, remaining_accounts, unsafe, panics |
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

### 3.8 T – Trading

| ID | Yêu cầu | Nguồn |
|---|---|---|
| T1 | Order book & matching engine (CLOB, price-time priority) | J04, J18, J19, J20, J23, J24, I07 |
| T2 | Risk checks, margin, liquidation, kill switch | J18, J20, J24 |
| T3 | Market data, kết nối sàn, reconciliation | J19, J21, J22, J25 |
| T4 | Deterministic replay, journaling | J24 |
| T5 | Memory layout, kiểm soát allocation, cache locality | J19, J20, J22, J24 |
| T6 | Đo latency, benchmarking | J16, J17, J18, J19 |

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
| Rust cho AI infra / agent tooling | M5 | các kỹ năng chung ở L05–L06 (pool, backpressure, latency); không có topic AI riêng |
| ZK / zkVM | M6 | chỉ phần nền tảng (Merkle, hash); không mở rộng thêm (cần level riêng nếu muốn đi hướng này) |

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

## 5. Danh sách 450 bài và yêu cầu mà mỗi bài luyện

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
| 0230 | deref_signer_list | `Deref` to a slice | C6 |
| 0231 | asref_generic_api | `fn f(k: impl AsRef<str>)` | C6 |
| 0232 | default_and_struct_update | `Default` + `..Default::default()` | C6 |
| 0233 | case_insensitive_symbol_hash | consistent `Eq` and `Hash` | C6 |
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
| 0339 | simple_bank_system | LC 2043 | B3, C9 |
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
| 0439 | parallel_log_word_count | map-reduce over log chunks | K5 |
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
| 0531 | cache_aside_redirect_service | Redis-style cache lookup, database fallback, health check (Upwork gig U4) | A6, A11, A3 |
| 0532 | json_tokenizer | lexer for JSON | D5 |
| 0533 | json_value_parser | recursive descent into a `Value` enum | D5 |
| 0534 | json_path_get | read `result.value.data[0]` | D5, D2 |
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
| 0602 | base64_encode_decode | base64 both ways | D7 |
| 0603 | base58_encode_decode | Solana/Bitcoin addresses | D7 |
| 0604 | endian_integers | read/write u16–u64 both endians | D3 |
| 0605 | varint_leb128 | unsigned LEB128 | D4 |
| 0606 | bounds_checked_reader | cursor that never panics | D1, C8 |
| 0607 | length_prefixed_framing | encode/decode frames | D4 |
| 0608 | partial_read_decoder | emit frames from a byte stream | D4 |
| 0609 | crc32_checksum | table-driven CRC32 | D4 |
| 0610 | canonical_serialization | deterministic bytes before hashing | B1, D1 |
| 0611 | versioned_records | read old and new record versions | B9 |
| 0612 | roundtrip_property_tests | `decode(encode(x)) == x` with a PRNG | B8 |
| 0613 | sha256_from_scratch | SHA-256 per FIPS 180-4 | B1 |
| 0614 | hash_chained_blocks | link blocks by previous hash | B1 |
| 0615 | verify_chain_integrity | find the first tampered block | B1 |
| 0616 | hmac_sha256 | HMAC on top of 0613 | B1 |
| 0617 | merkle_root | root over transaction hashes | B2 |
| 0618 | merkle_proof_generate | sibling path for a leaf | B2 |
| 0619 | merkle_proof_verify | verify inclusion | B2 |
| 0620 | merkle_second_preimage_defense | domain-separate leaves and nodes | B2 |
| 0621 | merkle_airdrop_claims | allowlist claims with proofs | B2, E8 |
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
| 0635 | proof_of_work_and_difficulty | toy PoW + retargeting | B4 |
| 0636 | fork_choice_rules | longest chain vs heaviest stake | B4 |
| 0637 | finality_and_reorg | confirmations, rollback on reorg | B4, D6 |
| 0638 | stake_weighted_leader_schedule | deterministic weighted selection | B4 |
| 0639 | two_thirds_vote_quorum | stake-weighted 2/3 finality | B4 |
| 0640 | network_delay_time | LC 743, gossip propagation | B4 |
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
| 0708 | int256_twos_complement | `-1` in hex, SIGNEXTEND | E5 |
| 0709 | storage_packing_layout | slot + offset for each state variable | E2 |
| 0710 | mapping_and_array_slots | keccak(key . slot), dynamic arrays | E2 |
| 0711 | string_storage_encoding | short vs long string layout | E2 |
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
| 0732 | erc1155_multi_token | batch balances and transfers | E6 |
| 0733 | erc4626_vault_inflation_defense | shares math + first-depositor attack | E6, E9, E7 |
| 0734 | ownable2step_and_roles | two-step ownership + role-based access | E7, E1 |
| 0735 | fix_reentrancy_bank | checks-effects-interactions + guard | E7 |
| 0736 | fix_tx_origin_auth | replace tx.origin with msg.sender | E7 |
| 0737 | commit_reveal_game | rock-paper-scissors without cheating | E7 |
| 0738 | signature_allowlist_nonce_deadline | replay-safe signed mints | E7, E8 |
| 0739 | merkle_airdrop_contract | claim with a Merkle proof once | E8, B2 |
| 0740 | gas_optimized_storage | packing, `unchecked`, caching storage reads | E5, E2 |
| 0741 | uups_proxy_with_initializer | initializer instead of constructor | E4, E7 |
| 0742 | transparent_proxy_admin | admin vs user call routing | E4 |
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
| 0804 | borsh_struct_vec_option_enum | composite Borsh encoding | D1 |
| 0805 | instruction_dispatch | tag byte → handler | S5 |
| 0806 | anchor_discriminator | 8-byte discriminator from a name hash | S5 |
| 0807 | compact_u16_shortvec | Solana compact-array length | D4, D2 |
| 0808 | transaction_message_parse | header, account keys, blockhash, instructions | D2 |
| 0809 | resolve_instruction_accounts | indexes → keys + signer/writable flags | D2, S1 |
| 0810 | program_logs_call_tree | "invoke [1]" logs → CPI tree | D2, S3 |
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
| 0836 | zero_copy_account_view | Pinocchio-style access without full deserialization | S9, D3 |
| 0837 | token_transfers_from_tx | extract transfers from a parsed transaction | D2, D6, S6 |
| 0838 | escrow_program | initialize, exchange, cancel | S10 |
| 0839 | staking_rewards_per_share | reward accumulator | S10, C9 |
| 0840 | vesting_claims | cliff + linear unlock | S10 |
| 0841 | constant_product_swap | x·y=k with fees | S10 |
| 0842 | lp_token_liquidity | add/remove liquidity | S10 |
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
| 0922 | design_circular_queue | LC 622 | K4 |
| 0923 | macro_rules_basics | first declarative macros | C11 |
| 0924 | macro_repetition | `$(...),*` patterns | C11 |
| 0925 | macro_newtype_generator | generate amount newtypes | C11 |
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

## 6. Ma trận bao phủ (tự sinh bởi script)

Đếm tự động từ cột Traces ở mục 5: mỗi yêu cầu được bao nhiêu bài luyện, nằm ở level nào, có bao nhiêu nguồn chứng minh.

| ID | Yêu cầu | Nguồn | Số bài | Level |
|---|---|---|---|---|
| C1 | Ownership, move/Copy/Clone, quy tắc borrow | 7 | 15 | L02 |
| C2 | Lifetimes và view mượn (`&str`, slice, struct giữ tham chiếu) | 4 | 15 | L02 |
| C3 | Sửa lỗi borrow checker | 2 | 9 | L02 |
| C4 | Drop / RAII / giải phóng tài nguyên | 2 | 5 | L02, L05 |
| C5 | Box, Rc, RefCell, Weak, interior mutability | 2 | 8 | L02 |
| C6 | Traits, generics, static vs dynamic dispatch | 2 | 32 | L03, L04, L10 |
| C7 | Thiết kế dựa trên kiểu: trạng thái sai không biểu diễn được | 1 | 13 | L03 |
| C8 | Xử lý lỗi không panic (Result, `?`, custom error) | 5 | 23 | L02, L03, L04, L05, L06, L07, L08 |
| C9 | Số học checked, ép kiểu an toàn, làm tròn, fixed-point cho tiền | 5 | 21 | L03, L04, L08, L09, L10 |
| C10 | Collections và iterators | 2 | 23 | L02, L03, L04 |
| C11 | Macros | 2 | 5 | L10 |
| C12 | unsafe, FFI, abstraction an toàn | 5 | 8 | L10 |
| K1 | Send/Sync, Arc, Mutex, RwLock, không có data race | 5 | 14 | L05, L06 |
| K2 | Channels, worker pool, backpressure, shutdown | 2 | 23 | L05 |
| K3 | Atomics và memory ordering | 2 | 7 | L05, L10 |
| K4 | Lock-free queue / ring buffer | 2 | 5 | L05, L10 |
| K5 | Thực thi song song, xử lý giao dịch song song | 3 | 7 | L05 |
| A1 | Tokio: task, channel, select, timeout, cancellation | 5 | 15 | L06 |
| A2 | Bẫy async: giữ lock qua `.await`, blocking trong async | 1 | 2 | L06 |
| A3 | Thiết kế API HTTP/gRPC, service contract | 5 | 8 | L03, L06 |
| A4 | Rate limiting (fixed, sliding, token bucket, pacing) | 3 | 5 | L06 |
| A5 | Retry, backoff, reconnect/heartbeat, phục hồi lỗi | 4 | 7 | L06 |
| A6 | Caching (TTL, LRU) | 5 | 6 | L04, L06 |
| A7 | Event-driven, queue, pub/sub | 4 | 4 | L06 |
| A8 | Observability, metrics, latency histogram | 5 | 5 | L04, L05, L06, L10 |
| A9 | Connection/resource pool | 1 | 2 | L02, L06 |
| A10 | Batching, buffered writer | 1 | 3 | L02, L04, L06 |
| A11 | Persistence và data modeling (kiểu PostgreSQL) | 6 | 4 | L03, L06 |
| D1 | Serialization nhị phân (Borsh, RLP, ABI) | 3 | 5 | L07, L08, L09 |
| D2 | Decode dữ liệu transaction/account (RPC, Geyser) | 5 | 8 | L06, L09 |
| D3 | Parse zero-copy, bytes, memory layout | 2 | 9 | L02, L07, L09, L10 |
| D4 | Wire protocol: framing, FIX, WebSocket, sequence gap | 4 | 13 | L06, L07, L09, L10 |
| D5 | JSON | 1 | 3 | L06 |
| D6 | Indexing: event, slot, dataset | 6 | 12 | L04, L05, L06, L07, L09 |
| D7 | Encoding: hex, base58, base64 | 2 | 5 | L02, L03, L07 |
| B1 | Hashing, chữ ký, toàn vẹn dữ liệu | 3 | 7 | L05, L07 |
| B2 | Merkle tree / proof / state compression | 3 | 11 | L05, L07, L08 |
| B3 | State transition, quản lý account/state | 3 | 15 | L02, L04, L05, L06, L07 |
| B4 | Consensus, fork choice, mạng P2P | 5 | 10 | L06, L07 |
| B5 | Mempool, sequencing, MEV | 3 | 5 | L04, L07 |
| B6 | Settlement, reconciliation, payment channel | 3 | 5 | L04, L06, L07 |
| B7 | Storage, persistence, WAL/snapshot | 2 | 3 | L07 |
| B8 | Property-based testing / fuzzing | 2 | 4 | L03, L07, L08 |
| B9 | Versioning, thay đổi an toàn khi nâng cấp | 3 | 2 | L03, L07 |
| S1 | Account model, lamports, rent, sysvars | 5 | 9 | L02, L03, L05, L07, L09 |
| S2 | PDA: seeds, bump, canonicalization | 8 | 6 | L09 |
| S3 | CPI, `invoke_signed`, arbitrary CPI | 7 | 4 | L09 |
| S4 | Kiểm tra signer/owner/data matching | 7 | 7 | L09, L10 |
| S5 | Instruction dispatch, discriminator, type cosplay | 4 | 8 | L03, L09, L10 |
| S6 | SPL Token / Token-2022 | 4 | 7 | L03, L09 |
| S7 | Init / reinit / close / revival | 3 | 3 | L09 |
| S8 | Duplicate account, remaining_accounts, reload sau CPI | 1 | 5 | L02, L09 |
| S9 | Compute units và tối ưu (Pinocchio, zero-copy) | 4 | 2 | L09 |
| S10 | DeFi primitives: escrow, staking, vesting, AMM, lending, liquidation, oracle, CLOB | 4 | 9 | L03, L09 |
| S11 | Smart wallet, session keys, subscription, multisig | 2 | 3 | L07, L09 |
| S12 | Upgradeability, chuyển authority 2 bước | 2 | 4 | L02, L03, L09 |
| S13 | Frontrunning / slippage protection | 1 | 2 | L03, L09 |
| E1 | Ngôn ngữ Solidity: visibility, modifier, error, event, payable/receive/fallback | 4 | 4 | L08 |
| E2 | Storage layout, slot, packing, mapping | 2 | 6 | L08 |
| E3 | ABI encoding, selector, calldata | 2 | 6 | L08 |
| E4 | call/delegatecall/context, proxy và upgradeability | 4 | 8 | L08 |
| E5 | Gas, opcode, memory, số học U256 | 3 | 7 | L07, L08 |
| E6 | Token standards ERC-20/721/1155/4626 | 3 | 5 | L08 |
| E7 | Bảo mật smart contract (reentrancy, access control, tx.origin, replay, malleability) | 5 | 13 | L08 |
| E8 | Hashing & chữ ký: keccak, ecrecover, EIP-712, địa chỉ | 3 | 9 | L07, L08 |
| E9 | Toán DeFi: fixed-point, AMM, lending, staking, vault, TWAP, flash loan | 5 | 6 | L08 |
| E10 | Testing: Foundry unit, fuzz, invariant | 5 | 5 | L08 |
| E11 | Tooling EVM phía Rust (RLP, địa chỉ, execution client) | 4 | 3 | L08 |
| T1 | Order book & matching engine (CLOB, price-time priority) | 7 | 18 | L03, L04, L05, L09, L10 |
| T2 | Risk checks, margin, liquidation, kill switch | 3 | 6 | L03, L10 |
| T3 | Market data, kết nối sàn, reconciliation | 4 | 9 | L04, L06, L10 |
| T4 | Deterministic replay, journaling | 1 | 3 | L05, L10 |
| T5 | Memory layout, kiểm soát allocation, cache locality | 4 | 13 | L02, L05, L10 |
| T6 | Đo latency, benchmarking | 4 | 4 | L10 |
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
| N11 | Payment engine take-home | 1 | 5 | L02, L04 |
| N12 | Stream processor take-home | 1 | 2 | L05 |
| N13 | DSA kinh điển (meeting rooms, k nearest, leaderboard) | 1 | 3 | L04 |
| N14 | Câu hỏi sửa lỗi borrow checker | 1 | 6 | L02 |

Đếm tự động từ cột Traces ở mục 5: mỗi yêu cầu được bao nhiêu bài luyện, nằm ở level nào, có bao nhiêu nguồn chứng minh.

| ID | Yêu cầu | Nguồn | Số bài | Level |
|---|---|---|---|---|
| C1 | Ownership, move/Copy/Clone, quy tắc borrow | 8 | 15 | L02 |
| C2 | Lifetimes và view mượn (`&str`, slice, struct giữ tham chiếu) | 5 | 15 | L02 |
| C3 | Sửa lỗi borrow checker | 2 | 9 | L02 |
| C4 | Drop / RAII / giải phóng tài nguyên | 2 | 5 | L02, L05 |
| C5 | Box, Rc, RefCell, Weak, interior mutability | 2 | 8 | L02 |
| C6 | Traits, generics, static vs dynamic dispatch | 2 | 32 | L03, L04, L10 |
| C7 | Thiết kế dựa trên kiểu: trạng thái sai không biểu diễn được | 1 | 13 | L03 |
| C8 | Xử lý lỗi không panic (Result, `?`, custom error) | 5 | 23 | L02, L03, L04, L05, L06, L07, L08 |
| C9 | Số học checked, ép kiểu an toàn, làm tròn, fixed-point cho tiền | 5 | 21 | L03, L04, L08, L09, L10 |
| C10 | Collections và iterators | 2 | 23 | L02, L03, L04 |
| C11 | Macros | 2 | 5 | L10 |
| C12 | unsafe, FFI, abstraction an toàn | 5 | 8 | L10 |
| K1 | Send/Sync, Arc, Mutex, RwLock, không có data race | 5 | 14 | L05, L06 |
| K2 | Channels, worker pool, backpressure, shutdown | 2 | 23 | L05 |
| K3 | Atomics và memory ordering | 2 | 7 | L05, L10 |
| K4 | Lock-free queue / ring buffer | 2 | 5 | L05, L10 |
| K5 | Thực thi song song, xử lý giao dịch song song | 3 | 7 | L05 |
| A1 | Tokio: task, channel, select, timeout, cancellation | 7 | 15 | L06 |
| A2 | Bẫy async: giữ lock qua `.await`, blocking trong async | 1 | 2 | L06 |
| A3 | Thiết kế API HTTP/gRPC, service contract | 7 | 8 | L03, L06 |
| A4 | Rate limiting (fixed, sliding, token bucket, pacing) | 3 | 5 | L06 |
| A5 | Retry, backoff, reconnect/heartbeat, phục hồi lỗi | 4 | 7 | L06 |
| A6 | Caching (TTL, LRU) | 6 | 7 | L04, L06 |
| A7 | Event-driven, queue, pub/sub | 4 | 4 | L06 |
| A8 | Observability, metrics, latency histogram | 6 | 5 | L04, L05, L06, L10 |
| A9 | Connection/resource pool | 1 | 2 | L02, L06 |
| A10 | Batching, buffered writer | 1 | 3 | L02, L04, L06 |
| A11 | Persistence và data modeling (kiểu PostgreSQL) | 7 | 5 | L03, L06 |
| D1 | Serialization nhị phân (Borsh, RLP, ABI) | 3 | 5 | L07, L08, L09 |
| D2 | Decode dữ liệu transaction/account (RPC, Geyser) | 5 | 8 | L06, L09 |
| D3 | Parse zero-copy, bytes, memory layout | 2 | 9 | L02, L07, L09, L10 |
| D4 | Wire protocol: framing, FIX, WebSocket, sequence gap | 4 | 13 | L06, L07, L09, L10 |
| D5 | JSON | 1 | 3 | L06 |
| D6 | Indexing: event, slot, dataset | 6 | 12 | L04, L05, L06, L07, L09 |
| D7 | Encoding: hex, base58, base64 | 2 | 5 | L02, L03, L07 |
| B1 | Hashing, chữ ký, toàn vẹn dữ liệu | 3 | 7 | L05, L07 |
| B2 | Merkle tree / proof / state compression | 3 | 11 | L05, L07, L08 |
| B3 | State transition, quản lý account/state | 3 | 15 | L02, L04, L05, L06, L07 |
| B4 | Consensus, fork choice, mạng P2P | 5 | 10 | L06, L07 |
| B5 | Mempool, sequencing, MEV | 3 | 5 | L04, L07 |
| B6 | Settlement, reconciliation, payment channel | 3 | 5 | L04, L06, L07 |
| B7 | Storage, persistence, WAL/snapshot | 2 | 3 | L07 |
| B8 | Property-based testing / fuzzing | 2 | 4 | L03, L07, L08 |
| B9 | Versioning, thay đổi an toàn khi nâng cấp | 3 | 2 | L03, L07 |
| S1 | Account model, lamports, rent, sysvars | 6 | 9 | L02, L03, L05, L07, L09 |
| S2 | PDA: seeds, bump, canonicalization | 8 | 6 | L09 |
| S3 | CPI, `invoke_signed`, arbitrary CPI | 7 | 4 | L09 |
| S4 | Kiểm tra signer/owner/data matching | 7 | 7 | L09, L10 |
| S5 | Instruction dispatch, discriminator, type cosplay | 4 | 8 | L03, L09, L10 |
| S6 | SPL Token / Token-2022 | 5 | 7 | L03, L09 |
| S7 | Init / reinit / close / revival | 3 | 3 | L09 |
| S8 | Duplicate account, remaining_accounts, reload sau CPI | 1 | 5 | L02, L09 |
| S9 | Compute units và tối ưu (Pinocchio, zero-copy) | 4 | 2 | L09 |
| S10 | DeFi primitives: escrow, staking, vesting, AMM, lending, liquidation, oracle, CLOB | 6 | 9 | L03, L09 |
| S11 | Smart wallet, session keys, subscription, multisig | 2 | 3 | L07, L09 |
| S12 | Upgradeability, chuyển authority 2 bước | 2 | 4 | L02, L03, L09 |
| S13 | Frontrunning / slippage protection | 1 | 2 | L03, L09 |
| E1 | Ngôn ngữ Solidity: visibility, modifier, error, event, payable/receive/fallback | 4 | 4 | L08 |
| E2 | Storage layout, slot, packing, mapping | 2 | 6 | L08 |
| E3 | ABI encoding, selector, calldata | 2 | 6 | L08 |
| E4 | call/delegatecall/context, proxy và upgradeability | 4 | 8 | L08 |
| E5 | Gas, opcode, memory, số học U256 | 4 | 7 | L07, L08 |
| E6 | Token standards ERC-20/721/1155/4626 | 3 | 5 | L08 |
| E7 | Bảo mật smart contract (reentrancy, access control, tx.origin, replay, malleability) | 6 | 13 | L08 |
| E8 | Hashing & chữ ký: keccak, ecrecover, EIP-712, địa chỉ | 3 | 9 | L07, L08 |
| E9 | Toán DeFi: fixed-point, AMM, lending, staking, vault, TWAP, flash loan | 5 | 6 | L08 |
| E10 | Testing: Foundry unit, fuzz, invariant | 6 | 5 | L08 |
| E11 | Tooling EVM phía Rust (RLP, địa chỉ, execution client) | 4 | 3 | L08 |
| T1 | Order book & matching engine (CLOB, price-time priority) | 7 | 18 | L03, L04, L05, L09, L10 |
| T2 | Risk checks, margin, liquidation, kill switch | 3 | 6 | L03, L10 |
| T3 | Market data, kết nối sàn, reconciliation | 4 | 9 | L04, L06, L10 |
| T4 | Deterministic replay, journaling | 1 | 3 | L05, L10 |
| T5 | Memory layout, kiểm soát allocation, cache locality | 4 | 13 | L02, L05, L10 |
| T6 | Đo latency, benchmarking | 4 | 4 | L10 |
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
| N11 | Payment engine take-home | 1 | 5 | L02, L04 |
| N12 | Stream processor take-home | 1 | 2 | L05 |
| N13 | DSA kinh điển (meeting rooms, k nearest, leaderboard) | 1 | 3 | L04 |
| N14 | Câu hỏi sửa lỗi borrow checker | 1 | 6 | L02 |

Tổng: 450 bài, 88 yêu cầu, 62 nguồn, 645 liên kết bài → yêu cầu.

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
| Bài test thực hành trên codebase có sẵn; review code người khác | U1, U2 | 0123–0128 (đọc và sửa code cho qua borrow checker), 0750, 0849 (đọc code có lỗi, tìm và sửa) |

### 7.2 155 câu Solidity của RareSkills (R1) → bài

| Nhóm câu hỏi (số câu) | Bài |
|---|---|
| DeFi, AMM, lending, auction (16) | 0733, 0744–0748, 0841–0844 |
| Gas & phí (15) | 0634, 0722, 0723, 0740 |
| Proxy & upgradeability (15) | 0712–0715, 0724, 0741–0743 |
| Assembly, opcode, compiler (15) | 0707, 0708, 0721–0723 |
| Ngôn ngữ, visibility, modifier, style (15) | 0726–0728, 0734 |
| Token standards (11) | 0729–0733 |
| call, delegatecall, msg.sender (10) | 0724, 0725 |
| Toán, kiểu số, fixed-point (10) | 0707, 0708, 0744, 0936 |
| Chain, địa chỉ, CREATE/CREATE2, bytecode (10) | 0716–0718 |
| MEV, randomness, oracle (7) | 0737, 0745, 0746 |
| Reentrancy & security (6) | 0725, 0735, 0736, 0750 |
| Chữ ký, hash, ecrecover (6) | 0719, 0720, 0730, 0738 |
| ABI, selector, calldata (6) | 0702–0706 |
| Storage layout (4) | 0709–0711 |
| Event & log (3) | 0727, 0624 |
| ZK & rollup (3) | ngoài phạm vi (chỉ có Merkle/hash ở 0617–0623) |
| Testing (1) | 0749 |

## 8. Những gì thiết kế này chưa làm được

- **Không có DB thật**: A11 (PostgreSQL) chỉ được luyện qua repository trait và store trong bộ nhớ. SQL thật cần một lộ trình riêng ngoài khoá này.
- **Upwork chỉ có bằng chứng dạng đoạn trích**: trang job Upwork trả về 403, và không có thống kê công khai theo kỹ năng. Đã bù bằng 5 tin cụ thể (U1–U5, tháng 10–12/2026), bảng giá (U6) và số lượng freelancer (U7), nhưng đó vẫn là mẫu nhỏ.
- **Các nguồn vẫn chưa đọc được sau khi thử lại**:
  - Khoá bảo mật của solana.com (429): nội dung của nó đã được SEC1–SEC3 bao phủ.
  - Tin của Tiki (502), ITviec và Monster VN (403), TopDev "Rust Developer – Talent Success" (404).
  - Hai tin Djinni (trang trả về rỗng): chỉ dùng phần trích X03, X04.
- **Dự báo 2027 không có số liệu dự phóng**: M1/M2 là số đo 2023–2026 và khảo sát ý định tuyển. Xu hướng 2027 trong mục 4.2 là suy ra từ các chuỗi số này, không phải dự báo của bên thứ ba.
- **ZK, Cosmos SDK, Substrate** (M6, J26) chưa có bài riêng.
