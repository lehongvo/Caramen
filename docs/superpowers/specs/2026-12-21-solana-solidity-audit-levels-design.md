# Thiết kế level 12–14: Solana nâng cao, Solidity nâng cao, Security & Audit

- Ngày: 2026-12-21
- Trạng thái: đã duyệt (phần 1 và 2 qua câu hỏi; bạn yêu cầu "chủ động làm a->z", nên phần 3 được ghi thẳng vào đây)
- Đã làm xong 2026-12-21: 150 bài ở `level_12_solana_advanced/`, `level_13_solidity_advanced/`, `level_14_security_audit/`; lịch học 47 ngày ở `docs/learning-plan/2026-12-21-ke-hoach-47-ngay-den-tet.md`
- Báo cáo thị trường: `docs/research/2026-12-21-solidity-solana-audit-market.md`
- Danh sách bài, nguồn và mã yêu cầu: spec chính `2026-12-18-job-aligned-rust-curriculum-design.md`, mục 2.8, 3.6,
  3.7, 3.10, 4.6 và level 12–14 ở mục 5

## 1. Mục tiêu

Bạn nhắm cùng lúc **Solana program developer** (ưu tiên hơn một chút) và **Solidity developer**, cộng hướng
**auditor/bảo mật**; muốn dùng cả Foundry lẫn Hardhat và học TypeScript. Nghiên cứu ngày 2026-12-21 cho thấy:

- hai thị trường đều nhỏ và nghiêng về senior, không có vị trí junior viết Solidity hay Solana production;
- bảo mật là kỹ năng sàng lọc chung (40% tin Solidity, 58% tin viết chương trình Solana);
- hồ sơ khớp nhiều tin nhất là Rust + Solidity + TypeScript + bảo mật;
- Foundry là công cụ chính (57%), Hardhat 3 là công cụ thứ hai (33%); Anchor đã lên 1.x.

## 2. Cấu trúc (phần 1, đã duyệt)

| Level | Thư mục | Bài | Định dạng |
|---|---|---|---|
| 12 Solana Advanced | `level_12_solana_advanced` | 1101–1150 | Anchor 1.2.2 và Pinocchio 0.12 trong `anchor/`, TypeScript trong `ts/`, Rust trong `src/` |
| 13 Solidity Advanced | `level_13_solidity_advanced` | 1201–1250 | Foundry 1.11 trong `solidity/`, Hardhat 3 + TypeScript trong `ts/` |
| 14 Security & Audit | `level_14_security_audit` | 1301–1350 | Foundry trong `solidity/`, Anchor/Pinocchio trong `anchor/`, Rust trong `src/` |

- Lộ trình: 01 → 02 → 03 → 04 → 07, rồi hai nhánh song song Solana (09 → 12) và EVM (08 → 13), rồi 14 → 11.
  Level 05, 06, 10 là tuỳ chọn, cho vị trí backend, hạ tầng, trading.
- Level 09 lên Anchor 1.2.2 + LiteSVM 0.18.4, build bằng `cargo build-sbf` của Agave 4.1.2 (platform-tools v1.54).
  Đã thử bài 0811: chỉ đổi `Cargo.toml`, cả 6 test pass.
- Level 08 thêm `hardhat.config.ts` để biên dịch và deploy contract sẵn có bằng Hardhat; bài TypeScript nằm ở
  level 12–13 (đã duyệt).
- Bỏ Mollusk: Mollusk 0.18 dùng bộ crate Solana khác major với LiteSVM 0.18, tốn thêm build và dung lượng; LiteSVM
  cũng báo compute unit (`compute_units_consumed`).

## 3. Nội dung (phần 2, đã duyệt)

Xem các bảng level 12–14 ở mục 5 của spec chính. Tóm tắt:

- Level 12: Anchor 1.x chuyên sâu (10), Token-2022 trong chương trình (8), Pinocchio và CU (8), kiểm thử (6),
  stablecoin/thanh toán/DeFi (8), client TypeScript (6), hạ tầng off-chain Rust (4).
- Level 13: Foundry nâng cao (8), toán DeFi (12), stablecoin/RWA/thanh toán (8), cross-chain (5), nâng cấp và
  governance (5), Hardhat 3 + TypeScript (12).
- Level 14: lớp lỗi EVM (12), lớp lỗi Solana (12), dựng lại vụ hack (8), kiểm thử để tìm lỗi (8), quy trình audit (6),
  capstone (4). Ba kiểu bài: Exploit, Fix (dòng `**Review task:**`), Report.

## 4. Cách làm (phần 3)

### 4.1 Công cụ trong repo

- `tools/generate.py`: thêm làn TypeScript. Bài nằm ở `<level>/ts/src/solutions/pNNNN_<tên>.ts`, đề là các dòng
  `//!` như Rust/Solidity; vùng `// @solution-start` trở thành `throw new Error("Write your solution here");`; starter
  ở `<level>/ts/src/practice/`, có manifest `.generated` để không ghi đè bài bạn đang làm.
- `tools/check.py`: thêm level 12–14 và làn TypeScript: `tsc --noEmit`, mọi test của lời giải phải pass, mọi test của
  starter phải fail. Level có `ts/hardhat.config.ts` chạy bằng `npx hardhat test nodejs` (biến `VARIANT` chọn
  `solutions` hay `practice`); level không có chạy bằng `node --test` (Node 25 chạy thẳng file `.ts`).
- `tools/progress.py`: đếm cả bài TypeScript.
- Làn Anchor dùng chung cho Pinocchio: mỗi bài vẫn là một crate trong `anchor/solutions/`, build bằng
  `cargo build-sbf`, test bằng LiteSVM qua crate `test-utils`.

### 4.2 Viết bài

- Spec chính là nguồn sự thật: `setup_batches.py` tạo gói bài cho agent từ mục 5, `validate_batch.py` đối chiếu
  trích dẫn với mục 2 (mọi câu trong ngoặc kép phải nguyên văn).
- Khoảng 27 gói, mỗi gói 4–8 bài cùng định dạng, giao cho agent Sonnet chạy song song theo đợt. Mỗi gói chỉ xong khi
  validator in `BATCH OK`; mình tự chạy lại validator trước khi gộp.
- Giữ dung lượng thấp: dùng chung một `node_modules` cho các gói TypeScript, xoá `target/` của gói ngay khi gộp xong,
  không chạy quá nhiều gói Anchor cùng lúc.

### 4.3 Kiểm tra và hoàn tất

1. Gộp từng level, viết README theo khung của các level trước (Focus, Prerequisites, What you will practice, Roadmap,
   How to work on a problem, Problems).
2. Port level 09 sang Anchor 1.2.2; sửa đề và link tài liệu cho khớp bản mới.
3. Cập nhật README gốc (lộ trình, bảng tiến độ 750 bài), `CONVENTIONS.md`, ma trận bao phủ.
4. `check.py --all` phải 0 lỗi (trừ lỗi clippy có sẵn ở level_01).
5. Commit, push, rồi xoá mọi thư mục build (`target/`, `out/`, `cache/`, `node_modules/`, `artifacts/`) để không chiếm
   dung lượng máy; bạn học tới đâu tự build tới đó.
