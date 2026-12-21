# Thị trường việc làm Solidity, Rust Solana và audit (đo ngày 2026-12-21) – định hướng 2027–2028

Báo cáo này bổ sung cho `docs/research/2026-12-19-blockchain-rust-job-market.md`. Lần này tập trung vào ba hướng
bạn chọn: **Solana program developer (hơi ưu tiên), Solidity developer, auditor/bảo mật**, và câu hỏi Foundry hay
Hardhat. Dữ liệu chi tiết, trích dẫn nguyên văn và toàn bộ link nằm trong bốn file ghi chú nghiên cứu (mục 11).

Ký hiệu: **[đã kiểm]** = mình tự mở nguồn và đối chiếu lại; còn lại do agent nghiên cứu thu thập, có link trong file
ghi chú. **[DỰ BÁO]** = suy luận từ dữ liệu 2026, không phải số đo.

## 1. Cách đo và giới hạn

- Bảng việc: web3.career (đọc 421 tin trong 30 ngày gần nhất và 60 trang tag Solidity), cryptocurrencyjobs.co,
  jobs.solana.com (393 dòng), cryptojobslist (bị chặn script, chỉ xem được 10 tin mới nhất mỗi tag), Upwork (khi
  chưa đăng nhập, trang đầu).
- Trang tuyển dụng của công ty (Greenhouse, Lever, Ashby, Workable): 71 công ty EVM (2.349 tin đang mở), 41 bảng
  của 38 công ty Solana (802 tin), và 109 bảng cho phép đo Foundry/Hardhat (5.232 tin).
- Khảo sát: Solidity Developer Survey 2024 và 2025.
- Giới hạn: đếm bằng từ khoá (tin có nhắc tới, không phải bắt buộc); nhiều công ty không có ATS công khai (Drift,
  Jupiter, Zellic, Neodyme, OtterSec...); TopDev, ITviec, TopCV chặn truy cập tự động nên số Việt Nam là tối thiểu.

## 2. Kết luận nhanh

1. **"Rất nhiều việc Solidity" chủ yếu là số lưu trữ.** web3.career ghi "3,164 jobs found" cho Solidity **[đã kiểm]**,
   nhưng con số này gồm tin tới khoảng 5 năm tuổi. Trong 30 ngày gần nhất chỉ có 24 tin Solidity (21 công ty).
   Tính tin mới, **Solidity và Rust gần ngang nhau**; Solidity chỉ nhiều hơn rõ trên Upwork.
2. **Cả hai thị trường đều nhỏ và nghiêng về senior.** 48% tin Solidity có ghi số năm đòi từ 5 năm trở lên. Khoảng
   8 vị trí viết chương trình Solana on-chain đang mở, đều đòi từ 2 năm kinh nghiệm Solana, đã ship mainnet, có audit.
   Không tìm thấy vị trí junior viết Solidity hay Solana production.
3. **Junior vào nghề qua vị trí tổng quát**: backend, data, quant, solutions engineer, new-grad Rust/TypeScript,
   nơi Solidity hoặc Solana là "điểm cộng" (Ellipsis new-grad, Gauntlet early career 0–2 năm, Helius Solutions
   Engineer 1–2 năm, Circle SWE II...).
4. **Bảo mật là kỹ năng sàng lọc chung.** Audit/auditor xuất hiện ở 40% tin Solidity và 58% tin viết chương trình
   Solana; fuzz/invariant ở 27% tin Solidity. Nhưng **audit boutique và contest đang co lại**: Code4rena đã đóng
   cửa năm 2026 **[đã kiểm]**, Sherlock chuyển sang mời/nộp đơn, Cantina chuyển hướng AI security. Việc bảo mật nằm
   nhiều hơn ở **đội in-house** của issuer, sàn, ngân hàng.
5. **Người tuyển đang dịch sang stablecoin, RWA, thanh toán và TradFi.** Stablecoin có mặt trong 31% và RWA/token hoá
   trong 38% tin Solidity; khoảng 1/4 tin Solidity trên web3.career đến từ ngân hàng, tư vấn, staffing (BNY, Citi...).
   GENIUS Act có hiệu lực 2027-01-18. DeFi TVL giảm gần một nửa trong năm 2026 (112,6 tỷ USD → 59,3 tỷ USD,
   DefiLlama) **[đã kiểm]**.
6. **Rust đi kèm Solidity rất thường xuyên**: Rust có trong 54–58% tin nhắc Solidity, TypeScript 29%, Solana 29%.
   Phía Solana, 4/12 tin viết chương trình có Solidity và 5/12 có TypeScript. Hồ sơ "Rust + Solidity + TypeScript +
   bảo mật" khớp với nhiều tin nhất.
7. **Foundry là công cụ chính, Hardhat 3 là công cụ thứ hai được công nhận** (chi tiết mục 6).
8. **Anchor đã lên 1.x**: Anchor 1.0.0 ra 2026-04-02, bản ổn định mới nhất 1.2.2 (2026-10-28), 2.0 đang rc.4
   **[đã kiểm]**. Level 09 hiện dùng 0.32.1 nên cần nâng cấp.
9. **Nhà tuyển dụng chấm hồ sơ bằng việc thật**: "shipped a Solana program to mainnet that holds real value... at
   least one external audit" (Zama), dự án làm theo tutorial có thể bị loại (RareSkills), và ngày càng nhiều nơi
   kiểm tra cách dùng AI kèm kiểm chứng bằng test/fuzz (khoảng 16% tin Solidity; OpenZeppelin có vòng "Paid work
   trial (paid code review assessment)" **[đã kiểm]**).
10. **Việt Nam rất mỏng**: chỉ khoảng 4 tin dev/bảo mật blockchain đang mở, đều mid–senior; không tìm thấy junior
    Solidity/Solana. Hướng thực tế là **remote cho công ty nước ngoài** và freelance.

## 3. Khối lượng việc

| Nguồn (2026-12-21) | Solidity | Rust | Solana | Rust + Solana |
|---|---|---|---|---|
| web3.career, tin trong 30 ngày (421 tin đọc) | 24 | 45 | 39 | 9 |
| 71 công ty EVM, 2.349 tin đang mở | 39 (30 tiêu đề kỹ thuật) | 127 (bị đẩy lên bởi sàn: Kraken 23, OKX 13, Tether 9) | 50 | 11 |
| Upwork (tìm kiếm mờ, có trùng) | 144 | 61 | 25 | – |
| jobs.solana.com (393 dòng, 376 tin) | – | 55 nhắc Rust, 8 có Rust trong tiêu đề | – | – |

Các lab EVM lớn gần như không mở vị trí Solidity: Uniswap, Aave, Morpho, Ondo mỗi nơi 1; ether.fi 3; Chainlink,
OP Labs, Offchain Labs, Polygon, Securitize, Paxos: 0 tại thời điểm đo. Lương công bố ở mức senior (Uniswap
226–282 nghìn USD, ether.fi Smart Contract Lead 240–300 nghìn USD).

## 4. Kỹ năng trong tin Solidity (45 tin web3.career 60 ngày)

| Kỹ năng | Tỉ lệ | Ghi chú |
|---|---|---|
| Cross-chain | 44% | bridge, messaging |
| Audit / làm việc với auditor | 40% | |
| Oracle | 33% | |
| Lending / liquidation | 27–36% | toán fixed-point, health factor |
| AMM | 24–28% | |
| Fuzz / invariant | 27% | Foundry |
| Foundry / Hardhat | 22% / 9% | thường ghi "Foundry or Hardhat" |
| Proxy / nâng cấp | 20% | UUPS, transparent |
| ERC-4626 / vault | 20% | |
| Formal verification | 16% | Certora, Halmos |
| EIP-712 / permit | 11% | |
| Account abstraction / EIP-7702 | 7% | ít |
| viem / ethers | 7% | trong tin; khảo sát: ethers 70%, viem 39% |
| Yul, Vyper, restaking, diamond | 0–2% | không ưu tiên |
| Rust / TypeScript / Solana đi kèm | 58% / 29% / 29% | |

## 5. Kỹ năng trong tin Solana (36 tin kỹ thuật: 12 viết chương trình, 24 off-chain)

| Kỹ năng | Tỉ lệ | Ghi chú |
|---|---|---|
| Rust | 86% | |
| Bảo mật / audit | 44% (58% phía chương trình) | |
| Anchor | 41% tin viết chương trình, 0 tin off-chain | |
| Off-chain: Go / C/C++ đi cùng Rust | 54% / 54% | hạ tầng là kỹ năng hệ thống trước, Solana sau |
| TypeScript | 5/12 tin viết chương trình | client `@solana/kit` |
| Solidity / EVM | 4/12 tin viết chương trình | |
| Pinocchio | 2/802 tài liệu | ít trong tin, nhưng p-token (Pinocchio) đã kích hoạt: transfer 4.645 → 76 CU |
| Tên công cụ cụ thể (LiteSVM, Mollusk, Surfpool, Trident, Yellowstone, Codama) | 0–1 tin | tin ghi chung "Solana runtime"; sàng lọc bằng "đã ship, đã audit" |

Xu hướng kỹ thuật: Anchor 1.x với template test LiteSVM; Firedancer chiếm 18,8% stake (2026-12-01); Transaction V1
(SIMD-0385) đã kích hoạt và SIMD-0741 đề xuất bỏ V0, nên kỹ năng address lookup table có thể mất giá **[DỰ BÁO]**.

## 6. Foundry hay Hardhat

| Chỉ số | Foundry | Hardhat |
|---|---|---|
| Solidity Developer Survey 2025 (công bố 2026-04-15), framework chính | 57% | 33% (v3 18%, v2 15%) **[đã kiểm]** |
| Survey 2024 | 51,1% | 32,9% |
| 618 tin nhắc Solidity | 20,6% | 18,9% (96/127 tin Foundry cũng ghi Hardhat) |
| 90 tin có Solidity/smart contract/EVM trong tiêu đề | 48,9% | 44,4% |
| Tin kỹ thuật 90 ngày gần nhất (n=39) | 25,6% | 10,3% |
| Bản mới nhất | v1.11.0 (2026-12-17) **[đã kiểm]**; máy bạn đang dùng 1.5.1 | 3.25.0 **[đã kiểm]**; Hardhat 2 hết hỗ trợ chậm nhất 2027-06-01 |

- **Hardhat 3** chạy được test Solidity kiểu forge-std (cheatcode, fuzz, invariant, fork) và test TypeScript
  (node:test + viem, hoặc Mocha + ethers), có Ignition để deploy, `--coverage`, `--gas-stats`, keystore. Cần Node
  22.13+ (máy bạn có Node 25.9).
- **Đã thử thật** trên bản sao level 08: một thư mục chứa được cả `foundry.toml` lẫn `hardhat.config.ts`. Hardhat 3
  chạy lại test Solidity sẵn có pass 24/25 bài; bài EIP-7702 (0742) phải viết test bằng TypeScript + viem vì Hardhat
  chưa hỗ trợ cheatcode `signAndAttachDelegation`.
- Nhà tuyển dụng dùng Foundry cho unit/fuzz/invariant, còn TypeScript + viem/ethers cho tích hợp backend và full-stack
  ("Foundry or Hardhat, and integration libraries such as Viem or Ethers.js", Bullish). Tin tuyển ở Việt Nam và một số
  take-home ghi Hardhat; take-home phương Tây chủ yếu Foundry.

## 7. Bảo mật và audit

- Phổ biến trong tin, nhưng **ít cửa cho junior**: vị trí gần "entry level" nhất là AuditAgent triager của Nethermind
  (đã đóng, 170 người nộp); Sky Mavis (TP.HCM) tuyển Web3 Security Engineer đòi "2+ years in software engineering.
  Audited smart contracts."
- Kênh contest hẹp lại (Code4rena đóng, Sherlock theo lời mời, Cantina 1 contest mở ngày đo), AI đang tự động hoá
  một phần (EVMbench của Paradigm: GPT-5.3-Codex khai thác được hơn 70% lỗi critical của Code4rena).
- Trail of Bits vẫn viết "Your performance on these public leaderboards becomes your resume" và có 6 vị trí mở.
- Immunefi ghi 13 protocol chỉ chạy trên Solana bị hack trong 2026, thiệt hại 347,4 triệu USD: nhu cầu bảo mật Solana
  là có thật, nhưng ở mức mid–senior.
- **[DỰ BÁO]** Đường hợp lý: học audit như kỹ năng của developer (đọc code, viết finding, invariant/fuzz) để vào vị
  trí in-house hoặc developer có trách nhiệm bảo mật, rồi mới tính auditor chuyên nghiệp sau 1–2 năm.

## 8. Quy trình tuyển và hồ sơ

- 22 take-home công khai (2025–2026): Solidity là cơ chế DeFi có để ý gas, chấm bằng test, gas report và phần trình
  bày (ví dụ: token chia cổ tức ETH theo tỉ lệ với Hardhat; matching engine cho vay P2P với Foundry "4 tests + gas
  report"; fork test flashswap Uniswap V3; multisig n-of-m; thử thách của OtterSec). Solana: indexer giao dịch token
  có backfill và dead-letter (Helius), vault Anchor + app devnet.
- Rubric công khai duy nhất (Paxos) chấm cách suy nghĩ: "more interested in learning about your thought process than
  the final solution."
- Hồ sơ nên có: hackathon, nghiên cứu công bố, contract đã deploy, repo, audit, bài viết kỹ thuật, thứ hạng contest
  hoặc bug bounty (trích từ KOR, Rain, Gauntlet); PR được merge vào Anchor, Pinocchio, LiteSVM, Mollusk, Surfpool,
  Codama (các dự án này đều có release trong 4 tuần gần nhất).
- Upwork: Solidity có khoảng 11/40 tin là việc build contract thật (40–120 USD/giờ hoặc giá cố định); Solana khoảng
  10 tin thật, phần lớn là bot giao dịch và tool launch token; khách nói rõ không muốn người "experience is mainly
  tutorials".

## 9. Việt Nam

- Joboko: "solidity" 0 tin, "blockchain" 29 tin (khoảng 3 tin dev, còn lại sales/BA/PM/ops), "solana" 1 tin (spam).
  VietnamWorks: "blockchain" 1 tin.
- Tin dev/bảo mật đang mở tìm được: Varmeta Senior Smart Contract Engineer (Hà Nội, 4–10 năm, "Hardhat, Foundry,
  Truffle"), TCBS Blockchain SWE (backend, token hoá và lưu ký, không Solidity), Sky Mavis Web3 Security Engineer,
  Loyalversal fullstack (1+ năm). Kyber chỉ tuyển marketing, growth và một vị trí Go backend.
- Nhu cầu trong nước tập trung ở sàn được cấp phép và token hoá (cấp phép mở từ 2026-01-20) và outsourcing.
- TopDev, ITviec, TopCV chặn truy cập tự động nên có thể còn tin chưa đếm được.

## 10. Dự báo 2027–2028 [DỰ BÁO]

- 2027 H1 tuyển chọn lọc; người tuyển tăng ở **stablecoin, thanh toán, token hoá, ngân hàng** (GENIUS Act từ
  2027-01-18), ít hơn ở DeFi thuần (Uniswap, Aave, Morpho) trừ khi TVL hồi phục.
- Cửa vào tốt nhất cho người mới: **hồ sơ kết hợp** Rust (backend/infra) + contract có test Foundry + một chương
  trình Anchor có test + ít nhất một bài review/audit viết tử tế, nhắm vào vị trí 0–2 năm ở các công ty trên và
  remote cho công ty nước ngoài.
- Kỹ năng bền tới 2028: kiểm tra tài khoản và quyền (signer, owner, PDA), toán fixed-point và làm tròn, invariant/fuzz,
  bố cục byte và zero-copy, chữ ký (EIP-712, replay), nâng cấp an toàn, quy tắc token có kiểm soát; ít bền: address
  lookup table, Bankrun, web3.js cũ, Hardhat 2, Truffle.

## 11. Tác động tới khoá học (đề xuất, chờ bạn duyệt)

1. Nâng level 09 lên Anchor 1.x (và Solana/Agave, LiteSVM bản mới).
2. Thêm lớp Hardhat 3 + TypeScript (viem) cho khoảng 8–9 bài Solidity của level 08; Foundry vẫn là công cụ chính.
3. Thêm bài Solidity nâng cao (DeFi fixed-point, vault 4626, oracle, cross-chain, stablecoin/RWA, nâng cấp, fork test,
   deploy bằng `forge script` và Ignition).
4. Thêm bài Solana nâng cao (Anchor 1.x, Pinocchio, Token-2022, tối ưu CU, client TypeScript `@solana/kit`).
5. Thêm mảng bảo mật cho cả hai chuỗi: tìm lỗi, viết finding (mức độ, đường khai thác, cách sửa), invariant/fuzz,
   review code do AI viết.
6. Đánh dấu level 05, 06, 10 là tuỳ chọn hoặc học sau trong lộ trình đề xuất (không xoá).

## 12. Nguồn

Toàn bộ link và trích dẫn nguyên văn nằm trong bốn file ghi chú ở `docs/research/notes/` (cùng thư mục có các ghi chú ngày 19/12 của báo cáo trước):

- `docs/research/notes/solidity_jobs_2026b.md` (việc Solidity/EVM, 318 dòng)
- `docs/research/notes/solana_jobs_2026b.md` (việc Rust Solana, 276 dòng)
- `docs/research/notes/foundry_hardhat_2026b.md` (Foundry, Hardhat 3, thử nghiệm, 359 dòng)
- `docs/research/notes/hiring_paths_2026b.md` (phỏng vấn, audit, hồ sơ, Việt Nam, 302 dòng)

Các nguồn mình tự kiểm lại:

- web3.career Solidity: https://web3.career/solidity-jobs
- Code4rena: https://code4rena.com/
- OpenZeppelin (Greenhouse): https://boards-api.greenhouse.io/v1/boards/openzeppelin/jobs?content=true
- Solidity Developer Survey 2025: https://www.soliditylang.org/blog/2026/04/15/solidity-developer-survey-2025-results/
- Solidity Developer Survey 2024: https://soliditylang.org/blog/2025/04/25/solidity-developer-survey-2024-results/
- DefiLlama TVL: https://api.llama.fi/v2/historicalChainTvl
- anchor-lang trên crates.io: https://crates.io/crates/anchor-lang
- Agave releases: https://github.com/anza-xyz/agave/releases
- Foundry releases: https://github.com/foundry-rs/foundry/releases
- Hardhat trên npm: https://www.npmjs.com/package/hardhat
