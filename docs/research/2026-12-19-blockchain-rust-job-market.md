# Thị trường việc làm blockchain-Rust: hiện trạng 2026 và dự báo 2027–2028

- Ngày tra cứu: 2026-12-19
- Mục đích: kiểm tra lại 450 bài của learn_11 (level 02–10) có bám yêu cầu tuyển dụng không, và thiết kế level 11 (luyện phỏng vấn).
- Bản thiết kế khoá học đi kèm: `docs/superpowers/specs/2026-12-18-job-aligned-rust-curriculum-design.md` (mục 2.7 chứa toàn bộ nguồn mới: J27–J50, I08–I19, SEC5, M7–M23; hai tin Matter Labs và Polygon Labs trùng với J14, J16 đã có nên được gộp vào hai dòng đó).

## Cách làm và giới hạn

- Bốn agent tra cứu song song bốn mảng: Solana, EVM, hạ tầng (ZK, node, sàn, custody, stablecoin) và quy trình phỏng vấn.
- Ở mảng hạ tầng, agent đọc API tuyển dụng công khai (Ashby, Greenhouse, Lever) của khoảng 45 công ty crypto, tổng cộng **1.589 tin có ngày đăng chính xác**.
- Mỗi tin được ghi lại công ty, vị trí, ngày đăng, link và vài câu trích nguyên văn. Mình đã đọc lại 6 câu trích (OKX, Zama, Gazelle Global, Coinbase, Blockchain.com) để đối chiếu, và cả 6 câu đều khớp.
- Giới hạn của cách làm:
  - Mẫu thiên về các công ty có trang tuyển dụng đọc được; không thấy tin công khai không có nghĩa là công ty không tuyển.
  - Upwork, Glassdoor và cryptojobslist chặn bot (403), nên phần freelance chỉ dựa trên đoạn trích kết quả tìm kiếm.
  - Một số số liệu chỉ đọc được qua tài liệu của nhà cung cấp hoặc đoạn trích. Những chỗ đó được ghi rõ ngay bên cạnh.
  - Phần dự báo 2027–2028 (mục 5) là suy luận từ dữ liệu 2026, không phải dự báo của bên thứ ba.

## 1. Kết luận nhanh

1. **Rust vẫn là kỹ năng hiếm.** Chỉ 97/1.589 tin (6%) của 45 công ty crypto có nhắc Rust, và chỉ 19 tin năm 2026 là tuyển Rust thật sự (Rust nằm trong tiêu đề hoặc được nhắc từ 3 lần). Ít người cạnh tranh, nhưng cũng ít vị trí, nên mỗi hồ sơ phải khớp sát yêu cầu.
2. **Sàn giao dịch và trading là nơi tuyển Rust nhiều nhất.** 17/19 tin Rust thuộc mảng này: order book, margin, thanh lý, ADL, settlement, risk engine. Ví dụ OKX, Kraken, FalconX, Blockchain.com, Wintermute.
3. **Ở EVM, Rust là yêu cầu chính, Solidity là điểm cộng.** 18/21 tin EVM nhắc Rust, 14 tin cần hiểu EVM ở mức thấp, 8 tin cần biết client (reth, op-node, kona). Các vị trí thuần Solidity đang chuyển sang token hoá tài sản thật (RWA) và kiểm thử bảo mật.
4. **Solana chia làm hai hướng:**
   - Hạ tầng: Anza, Jito, Helius, Triton, Syndica. Cần Rust hệ thống, storage, streaming, profiling.
   - Program: Zama, M0, DTCC. Cần Anchor, Token-2022, tối ưu compute unit, test bằng invariant/fuzz.

   Pinocchio (no_std, zero-copy) đang là điểm cộng (3/17 tin) và có dấu hiệu sắp thành yêu cầu.
5. **Mảng mới nổi có nguồn rõ ràng:**
   - chain thanh toán bằng stablecoin (Tempo, Circle Arc);
   - luật stablecoin GENIUS (có hiệu lực 2027-01-18);
   - thanh toán cho AI agent (x402);
   - quản lý khoá MPC/threshold;
   - chữ ký hậu lượng tử (Ethereum đặt mục tiêu nửa đầu 2027).
6. **ZK và DA gần như không tuyển công khai năm 2026.** Succinct, Aztec, Celestia, StarkWare, Eigen đều không có tin Rust nào. Kiến thức ZK nên học ở mức nền tảng (trường hữu hạn, Fiat-Shamir), chưa nên dồn cả lộ trình vào đây.
7. **Phỏng vấn đã thay đổi:**
   - Take-home có giới hạn thời gian, sau đó giải thích lại khi phỏng vấn live.
   - Vòng làm việc trên repo có cho dùng AI: Coinbase áp dụng từ 3/2026.
   - Vòng code review / tìm bug thay cho câu đố thuật toán.
   - Bài DSA vẫn còn, nhưng gắn với domain, ví dụ chọn transaction vào block theo fee.

## 2. Số liệu tổng hợp

### 2.1 Kỹ năng xuất hiện nhiều nhất

| Mảng (cỡ mẫu) | Kỹ năng và số tin nhắc tới |
|---|---|
| Hạ tầng / sàn (19 tin Rust năm 2026) | trading/sàn/order book 17; ký số và quản lý khoá 12; async/concurrency/lock-free 12; độ trễ thấp và profiling 11; hệ phân tán 10; Kafka/event-driven/RPC 10; payments/stablecoin 9; C++ hoặc Java đi kèm Rust 9; fuzz/property test 4; storage engine 4; ZK 2–3; MPC/TEE (Coinbase, Helius) |
| EVM (21 tin) | Rust 18; hiểu EVM ở mức thấp 14; Solidity 9; client reth/geth/op-node/kona 8; hệ phân tán/consensus 7; độ trễ thấp 6; DeFi 5; Foundry/fuzz/audit 4; ZK/WASM 3; RWA 3; MEV 2 |
| Solana (17 tin) | Rust 17; hệ thống/hiệu năng 8; Anchor 8; bảo mật/audit 5; hệ phân tán/storage/streaming 4; Go/TypeScript đi kèm 4; Pinocchio 3; SPL/Token-2022 3; tối ưu compute unit 3; account model/PDA/CPI 3; test invariant/fuzz 2 |

Nhận xét chung:
- Ba yêu cầu xuất hiện ở cả ba mảng: Rust async + concurrency, bảo mật, và test bằng fuzz/invariant.
- Kỹ năng "dùng công cụ AI" đã được ghi thẳng vào tin tuyển (Coinbase, Matter Labs, Aptos, Circle).

### 2.2 Tin tuyển dụng tiêu biểu (đã mở trang)

| Công ty – vị trí | Ngày | Câu trích nguyên văn |
|---|---|---|
| OKX – Rust Developer, Exchange OS Trading Engine | 2026-10-06 | "order book design, margin systems, liquidation and ADL" |
| Coinbase – Staff Blockchain Security Engineer | 2026-12-10 | "MPC/threshold cryptography" |
| Blockchain.com – Rust & DeFi Back-End Engineer | 2026-12-11 | "Experience with cross-chain bridges, stablecoin or tokenised-asset flows" |
| Polygon Labs – Senior Rust Engineer (Agglayer) | 2026-11-27 | "reason about protocol state transitions, signatures, and data integrity" |
| Matter Labs – Software Engineer, Node (ZKsync OS) | 2026-11-26 | "used property-based testing or fuzzing on real code" |
| Circle – Senior Software Engineer, Arc | ~2026-11 | "Production experience with Rust-based blockchain clients or execution engines" |
| Tempo – Rust Engineer | 2026-06-23 | "as well as reth and consensus mechanisms" |
| Zama – Solana Program Engineer | ~2026-12-08 | "tests, invariants and fuzzing" |
| M0 – Senior Solana Engineer (đã đóng) | ~2026-05 | "Optimize programs for compute unit usage, account size, and transaction packing." |
| Gazelle Global – Senior Solidity Developer | ~2026-12-17 | "Implement permissioned token standards, including ERC-3643 and ERC-1400." |
| Ritual – Core Protocol Engineer | không rõ | "Strong experience implementing and optimizing precompiles" |
| Ripple – Staff SWE, Trust Platform | 2026-12-16 | "regulator-grade audit trails" |

Danh sách đầy đủ (24 tin mới, có link) nằm ở mục 2.7 của spec.

## 3. Theo từng mảng

### 3.1 Solana

- **Program:**
  - Anchor vẫn là yêu cầu chính.
  - Token-2022 được nhắc cụ thể: Zama ghi "mint and freeze authorities", M0 ghi "Token-2022 extensions".
  - Nhà tuyển dụng muốn tối ưu compute unit, kích thước account và cách đóng gói transaction.
  - Test được kỳ vọng ở mức invariant/fuzz.
- **Pinocchio / no_std:**
  - R3, Reflect và lightcone.trade ghi đây là điểm cộng.
  - p-token (SIMD-0266) giảm chi phí một lệnh transfer từ 4.645 xuống 76 CU (nguồn: blog của Anza).
  - Anza đang viết lại các program lõi theo no_std.
- **Hạ tầng:**
  - Anza tuyển mảng storage: mmap, page cache, index, io_uring.
  - Helius tuyển data platform và mảng privacy (ZK, TEE).
  - Triton cần XDP.
- **Thay đổi cần biết:**
  - Anchor 1.0 (4/2026): template test mặc định là LiteSVM, và duplicate mutable account bị chặn mặc định.
  - Alpenglow lên mainnet 10/2026, `confirmed` = `finalized`. Nguồn là tài liệu của Chainstack, chưa đối chiếu được với solana.com vì trang này giới hạn tốc độ.
  - Khối 100M CU và độ sâu CPI tăng từ 4 lên 8: chỉ đọc được đoạn trích.

### 3.2 EVM

- **Client và execution:**
  - Nhiều công ty xây node riêng trên reth: Tempo, Circle Arc, Base, Conduit.
  - OP Labs chuyển dần code từ Go sang Rust (kona, op-reth).
  - Ritual tuyển người viết precompile.
- **Nâng cấp mạng:**
  - Pectra (2025-05-07) có EIP-7702: EOA uỷ quyền chạy code của contract.
  - Fusaka (2025-12-03) có PeerDAS.
  - Glamsterdam: mainnet dự kiến 2027-01-26. Gồm ePBS, block-level access list (EIP-7928, mở đường cho thực thi song song) và định giá lại gas cho state.
  - EOF đã bị bỏ.
- **Thư viện:** alloy v1.0 (5/2025) thay ethers-rs, vốn đã ngừng bảo trì từ 2024.
- **Solidity:**
  - Gắn với RWA (ERC-3643, ERC-1400) và công cụ bảo mật (Slither, Echidna, Foundry invariant).
  - Intent/solver (ERC-7683) có nhắc tới (Alpaca: "indexers, signers, solvers"), nhưng chuẩn này vẫn là Draft.

### 3.3 Hạ tầng, sàn, custody, ZK

- **Sàn là nơi tuyển Rust nhiều nhất.** OKX ghi rõ "ADL waterfall, ecosystem insurance fund mechanics"; FalconX cần "lock-free programming".
- **Payments và stablecoin:**
  - Paxos, Ripple, Circle, Blockchain.com cần sổ cái có audit trail, cả hai mô hình account và UTXO, và ký số.
  - Tempo (Stripe) lên mainnet 2026-03-18, Circle Arc lên mainnet 2026-09-16.
  - Quy tắc của OCC theo GENIUS Act có hiệu lực 2027-01-18. Chỉ đọc được đoạn trích.
- **Quản lý khoá:** Coinbase và Helius cần MPC/threshold, HSM, TEE.
- **ZK:**
  - Ethereum Foundation cho biết real-time proving đã đạt được; trọng tâm chuyển sang soundness 128 bit.
  - Số tin tuyển công khai rất ít.
- **Hậu lượng tử:** pq.ethereum.org đặt mục tiêu nửa đầu 2027 cho lộ trình chữ ký hậu lượng tử.
- **AI agent:** x402 Foundation (Linux Foundation, 2026-07-14) chuẩn hoá thanh toán HTTP 402. Thành viên gồm Coinbase, Stripe, Circle, Cloudflare, Visa, Mastercard và Google.

### 3.4 Phỏng vấn

- **Sàn lớn (Coinbase):**
  - Bài online có cho dùng AI.
  - Onsite gồm: vòng block mining (chọn transaction theo fee/size, cha trước con); vòng repo có AI (sửa bug, thêm feature, review PR, debug production); system design đặt lệnh crypto; behavioral có hỏi cách dùng AI.
- **Startup protocol/hạ tầng:** take-home 3–8 giờ, sau đó giải thích lại khi phỏng vấn live.
  - Bilinear: cây Merkle độ sâu 32, giới hạn 3 giờ, nộp kèm prompt.
  - Scroll: viết precompile trong revm và một ExEx index sự kiện.
  - Một công ty không nêu tên: proxy cache `eth_getBlockByNumber` có xử lý reorg.
  - Akuna: matching engine.
  - Kraken, Cow Protocol, Chainlink, Input Output cũng dùng take-home.
- **Vòng Rust hệ thống:**
  - Một bài thuật toán tầm trung, rồi hỏi tiếp về ownership và concurrency.
  - Một bài take-home 3–5 giờ.
- **Freelance (Lemon.io, Upwork):**
  - Lemon.io: review các program đã chạy trên mainnet; một bài 15 phút; phỏng vấn kỹ thuật (account model, PDA, CPI, compute unit, priority fee, tấn công); review bảo mật program của người phỏng vấn; tối ưu CU.
  - Upwork: xem GitHub/portfolio, có khi có milestone thử việc trả phí.
- **Thay đổi năm 2025–2026:**
  - Take-home thường cho dùng AI; vòng live sau đó mới là phần đánh giá thật.
  - Quỹ quant cấm dùng AI.
  - Vòng review code và debug repo dần thay câu đố thuật toán.

## 4. Thay đổi 2025–2026 cần nắm

| Thay đổi | Thời điểm | Ảnh hưởng tới công việc | Nguồn |
|---|---|---|---|
| EIP-7702 (Pectra) | 2025-05 | ví thường dùng được tính năng smart wallet; xuất hiện transaction type 0x04 | M8 |
| alloy thay ethers-rs | 2025-05 | code Rust cho EVM chuyển sang alloy | M9 |
| PeerDAS (Fusaka) | 2025-12 | chi phí blob cho rollup giảm | M23 |
| Tempo mainnet | 2026-03 | chain thanh toán stablecoin xây trên reth | M11 |
| Anchor 1.0 | 2026-04 | LiteSVM làm test mặc định, chặn duplicate mutable account | M18 |
| p-token, Pinocchio | 2026 | program no_std, zero-copy, rẻ CU hơn | M19, M20 |
| x402 Foundation | 2026-07 | thanh toán HTTP 402 cho agent | M15 |
| Circle Arc mainnet | 2026-09 | gas trả bằng USDC, validator được cấp phép | M12 |
| Alpenglow | 2026-10 (theo nhà cung cấp) | finality nhanh hơn, `confirmed` = `finalized` | M21 |
| GENIUS Act (OCC rule) | hiệu lực 2027-01-18 | yêu cầu compliance cho đơn vị phát hành stablecoin | M16 |
| Glamsterdam | dự kiến 2027-01-26 | block-level access list, ePBS, định giá lại gas | M7 |
| Lộ trình hậu lượng tử Ethereum | mục tiêu nửa đầu 2027 | chữ ký hash-based, gom chữ ký bằng zkVM | M17 |

## 5. Dự báo 2027–2028 (suy luận)

1. **Sàn và perp DEX vẫn là nơi tuyển Rust nhiều nhất.** Kỹ năng cần có: matching engine, margin, funding, mark price, ADL, journal/replay, độ trễ thấp.
2. **Payments/stablecoin tăng mạnh** nhờ GENIUS Act, Tempo, Arc, x402. Cần biết: sổ cái kép có audit trail, rule compliance, token có kiểm soát (KYC, freeze), idempotency, đối soát.
3. **EVM phía Rust:** viết node trên reth, precompile, typed transaction và EIP-7702, thực thi song song dựa trên access list sau Glamsterdam.
4. **Solana:** Anchor kết hợp Token-2022 extensions, Pinocchio và zero-copy, tối ưu CU và kích thước transaction (address lookup table), test bằng LiteSVM/Mollusk kèm fuzz.
5. **Ký số và quản lý khoá:** Schnorr, threshold/MPC, lỗi dùng lại nonce. Chữ ký hậu lượng tử bắt đầu có nhu cầu thật.
6. **ZK:** nhu cầu chủ yếu ở phía verifier và tích hợp (trường hữu hạn, transcript Fiat-Shamir, kiểm tra proof). Vị trí viết prover vẫn hiếm.
7. **Phỏng vấn:** sẽ có thêm take-home cho dùng AI, vòng review/debug repo, và câu hỏi về cách bạn dùng AI. Phải giải thích được code của chính mình.

## 6. Ảnh hưởng tới khoá học (đã áp dụng)

| Level | Đánh giá sau khi đối chiếu | Thay đổi |
|---|---|---|
| 01 Basics | phần bạn đã tự làm | giữ nguyên, không sửa bài của bạn |
| 02 Ownership | khớp mọi vòng phỏng vấn Rust (mượn khi đang iterate, trả tham chiếu tới biến local, lifetime, Rc/Weak) và Pinocchio zero-copy (0135, 0136) | không đổi |
| 03 Types & Traits | thiếu domain 2027: intent, RWA, stablecoin | thay 3 bài: 0230 intent_order_model, 0231 permissioned_transfer_rules, 0233 stablecoin_issuer_roles |
| 04 Errors & Collections | đã có payment engine, DSA; thiếu sổ cái stablecoin | thay 0339 → stablecoin_reserve_ledger |
| 05 Concurrency | đã có Sealevel scheduler; thiếu thực thi song song lạc quan kiểu Block-STM (Aptos dùng; OKX ghi "parallel/concurrent execution engines" là điểm cộng) | thay 0439 → optimistic_parallel_execution |
| 06 Async & Backend | thiếu x402 và JSON-RPC (giao thức của mọi node/RPC) | thay 0531 → http_402_payment_gate, 0534 → json_rpc_batch_dispatcher |
| 07 Blockchain Core | thiếu ký số thật, MPC, ZK, hậu lượng tử | thay 6 bài: Schnorr và lỗi dùng lại nonce, trường Goldilocks, Shamir, threshold 2-of-3, Fiat-Shamir, Winternitz |
| 08 EVM & Solidity | thiếu EIP-7702, Glamsterdam, RWA, intent | thay 5 bài: 0708 block_access_list_conflicts, 0711 typed_tx_envelope_eip7702, 0732 permissioned_rwa_token, 0737 intent_settlement_erc7683, 0742 eip7702_batch_executor |
| 09 Solana | đã có Pinocchio zero-copy (0836); thiếu v0 transaction + lookup table và Token-2022 extension | thay 3 bài: 0804 token2022_extension_tlv, 0810 v0_message_lookup_tables, 0842 kyc_gated_token2022_mint |
| 10 Performance & Trading | 5 bài macro là quá nhiều; thiếu funding, mark price, ADL (OKX) | thay 3 bài: 0922 perp_funding_rate, 0924 mark_price_from_index, 0925 auto_deleveraging_queue |
| **11 Interview Practice (mới)** | các vòng phỏng vấn thật của mục 3.4 | 50 bài (1001–1050) chia 7 vòng |

Tiêu chí chọn bài để thay:
- Chỉ thay những bài không có bài nào khác import.
- Kỹ năng của bài cũ đã được luyện ở chỗ khác, hoặc bài cũ không có bằng chứng tuyển dụng năm 2026. Ví dụ base64, CRC32 và proof-of-work nhường chỗ cho ký số và ZK.

## 7. Gợi ý khi đi tìm việc

- **Portfolio:**
  - Ưu tiên 2–3 project giống take-home thật: matching engine có journal/replay, indexer có xử lý reorg, program Anchor có test LiteSVM và một bài audit.
  - Viết README nêu rõ các đánh đổi bạn đã chọn.
- **Upwork/freelance:**
  - Đưa program đã deploy (devnet/mainnet) lên GitHub.
  - Ghi rõ vai trò của bạn trong từng project.
  - Chuẩn bị trả lời nhanh về account model, PDA, CPI, compute unit, priority fee.
- **Phỏng vấn:** làm level 11 theo đúng time box và tập nói to lý do chọn từng thiết kế. Ở vòng có AI, người phỏng vấn chấm cách bạn kiểm tra lại output của AI.
- **Ghép kỹ năng:**
  - Tin Rust thường đòi thêm Go (QuickNode, Helius, Coinbase, Paxos) hoặc C++/Java (Wintermute: "Rust, C++ or C"; FalconX: "Rust and/or Java").
  - Solidity là điểm cộng lớn cho vị trí EVM.

## 8. Những gì nghiên cứu này chưa làm được

- Không có số liệu Upwork theo kỹ năng (trang trả 403); phần freelance chỉ dựa trên đoạn trích và Lemon.io.
- Không tìm được bài viết kể lại vòng phỏng vấn ở Anza, Helius, Jito, Solana Foundation.
- Các mốc Alpenglow, 100M CU và độ sâu CPI 8 chưa đối chiếu được với trang chính thức của Solana (trang bị giới hạn tốc độ).
- Level 09 dùng Anchor 0.32 vì bản đó build được bằng bộ công cụ Solana trên máy. Anchor 1.0 đổi một số mặc định (mục 3.1), nhưng kiến thức trong các bài vẫn dùng được.
