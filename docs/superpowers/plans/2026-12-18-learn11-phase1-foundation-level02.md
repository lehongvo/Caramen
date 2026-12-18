# learn_11 giai đoạn 1: tooling + Level 02 (Ownership & Memory) – Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Xoá 900 bài cũ của level 02–10, chuyển tooling sang cấu trúc "level 1 có 100 bài, level 2–10 mỗi level 50 bài", bắt mọi bài mới phải trích yêu cầu từ JD thật, rồi viết xong 50 bài Level 02 (Ownership & Memory Management) qua được `tools/check.py`.

**Architecture:** Giữ nguyên framework đang có. `src/solutions/` là nguồn gốc duy nhất; `tools/generate.py` sinh `exercises/*.md`, `src/practice/` và bảng README từ đó. Plan này chỉ sửa `tools/check.py` và `tools/progress.py` (số bài theo level, mục `## Real-world context`), `generate.py` giữ nguyên. Level 02 là một Cargo package mới, chỉ dùng thư viện chuẩn.

**Tech Stack:** Rust 1.99.1 (edition 2024, std-only), Python 3.14 (luôn chạy `python3 -I`), `cargo clippy`, `cargo fmt`.

**Spec:** `docs/superpowers/specs/2026-12-18-job-aligned-rust-curriculum-design.md`. Đọc mục 4.3, 4.4 và bảng "Level 02" ở mục 5.

**Phạm vi:** spec có 9 level độc lập nhau. Plan này chỉ làm giai đoạn 1 (tooling + L02). Mỗi level sau sẽ có plan riêng, viết ngay trước khi làm level đó (xem mục "Các plan tiếp theo" ở cuối), vì L06, L08 và L09 cần tra phiên bản Tokio/Axum, Foundry, Anchor/LiteSVM vào đúng lúc làm.

## Global Constraints

- Mọi thứ trong `learn_11_leetcode_practice/` viết bằng **tiếng Anh**: đề, gợi ý, lời giải, tên test, comment, README. `tools/check.py` báo lỗi nếu gặp dấu tiếng Việt.
- Toolchain: Rust **1.99.1**, edition **2024**. Level 02 **chỉ dùng thư viện chuẩn**, phần `[dependencies]` để trống.
- Đánh số: level 1 là `0001–0100` (giữ nguyên). Level k (2–10) là `(k-1)*100+1 … (k-1)*100+50`, nên level 02 là `0101–0150`.
- Tên thư mục: `level_02_ownership_memory`, `level_03_types_traits_modeling`, `level_04_errors_collections_iterators`, `level_05_concurrency`, `level_06_async_backend`, `level_07_blockchain_core`, `level_08_evm_solidity`, `level_09_solana_programs`, `level_10_performance_trading`.
- Số và tên của mỗi bài phải khớp đúng bảng Level 02 ở mục 5 của spec. File có dạng `p<số>_<tên>.rs`, ví dụ `p0101_move_a_transaction.rs`.
- **Bám sát JD (yêu cầu của người dùng):**
  - Mọi bài từ level 02 trở đi có mục `//! ## Real-world context`, đặt ngay trước `//! ## Problem`.
  - Câu đầu của mục này là một dòng trích dẫn copy nguyên từ "Bảng trích dẫn JD" bên dưới.
  - Sau đó là 1–2 câu tự viết, nói đoạn code này xuất hiện ở đâu khi đi làm.
  - Chỉ đặt trong ngoặc kép những cụm đã có trong bảng. Không bịa trích dẫn.
  - Đề dùng dữ liệu của domain thật (account, lamports, order, transaction, log line), không dùng ví dụ kiểu sách giáo khoa.
- Định dạng file theo `tools/CONVENTIONS.md`, và theo file mẫu `p0101` ở mục "Mẫu file bài" bên dưới.
- Test:
  - Mỗi bài có ít nhất 3 test.
  - Mỗi test phải gọi ít nhất một hàm có thân nằm trong vùng `// @solution-start`, để mọi test của starter code đều fail.
- Không bao giờ đặt `todo!()` trong `Drop::drop`: nếu panic xảy ra trong lúc đang unwind thì cả binary test bị abort. Thay vào đó dùng `// @solution-start replace: <một dòng không làm gì>`.
- Doc comment phải qua clippy `doc_lazy_continuation`: dòng nối của một mục danh sách thụt vào bằng đúng độ rộng ký hiệu đầu mục (`- ` thụt 2 khoảng trắng, `1. ` thụt 3).
- Solution không được có field hay hàm thừa: cảnh báo `dead_code` cũng làm `check.py` báo lỗi clippy.
- Không động vào `level_01_basics/`. Đó là bài làm của người học, trong đó có file chưa commit `p0097_climbing_stairs.rs`.
- Không dùng `git add -A` hay `git add .`. Chỉ add đúng những đường dẫn được liệt kê.
- Commit: chỉ chạy các bước commit khi người dùng đã đồng ý cho commit trong lần chạy này. Nếu chưa, bỏ qua bước commit và làm tiếp.
- **Lỗi đã biết, ngoài phạm vi:** `check.py level_01_basics` báo 1 ERROR, do clippy 1.99 có lint mới `manual_is_multiple_of` (11 cảnh báo, ở p0013, p0016, …). Plan này không sửa lỗi đó.

Mọi lệnh chạy từ `/Users/user/Desktop/Caramen/learn_11_leetcode_practice`, trừ khi ghi khác.

---

## Bảng trích dẫn JD (dùng cho mọi bài level 02)

Mỗi bài ở Task 3–7 có dòng `Cite: <KEY>`. Copy nguyên dòng tương ứng dưới đây vào ngay sau `//! ## Real-world context` và một dòng `//!` trống (mỗi dòng có tiền tố `//! `, ngắt dòng tại khoảng 100 ký tự). Sau đó thêm một dòng `//!` trống và 1–2 câu về chỗ dùng ở nơi làm việc. Có thể lấy câu gợi ý trong dòng `Work:` của từng bài.

```text
U2    **From job descriptions:** "Strong Rust programming skills, including ownership, borrowing, and lifetimes" ([Upwork: Rust Blockchain Engineer, verification/escrow marketplace](https://www.upwork.com/freelance-jobs/apply/Rust-Blockchain-Engineer-Verification-Escrow-Marketplace_~022113633810982208774/)).
J16   **From job descriptions:** Rust's "ownership model", error handling and state transitions ([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).
J19A  **From job descriptions:** "ownership, borrowing, concurrency and unsafe code" ([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).
J19B  **From job descriptions:** "lock-free queues, memory layout, zero-copy message handling" ([Blockchain.com: Low-latency Back-End Engineer, Trading Execution](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)).
J10   **From job descriptions:** a "real-time settlement engine reconciling on-chain and off-chain" ([Senior Backend Engineer, Rust, stablecoin platform](https://arc.dev/remote-jobs/j/the-crypto-recruiters-senior-backend-engineer-rust-stablecoin-platform-mwyx6bpvrx)).
J20   **From job descriptions:** "order book, margin, liquidation" ([OKX: Rust Developer, Exchange OS Trading Engine](https://freehire.me/jobs/rust-developer-exchange-os-trading-engine-okx-a6tbmrqi)).
X05   **From job descriptions:** custom `Drop` implementations and the boundary between safe and `unsafe` code ([Orion Innovation: Rust Systems Engineer](https://jobgether.com/offer/6a75fa11490731f1e18a8f0c-rust-systems-engineer)).
X06   **From job descriptions:** a no-panic rule described as "non-negotiable" ([Parry Labs: Senior Rust Systems Engineer](https://www.theladders.com/job/senior-rust-systems-engineer-parry-labs-llc-alexandria-va_86467073)).
X09   **From job descriptions:** ownership rules, lifetimes and concurrency ([Intetics: Lead Rust Engineer](https://apply.workable.com/intetics-2/jobs/view/9F6CFC8368.md)).
I01   **From interviews:** ownership rules, move vs `Copy` vs `Clone`, lifetime elision and smart pointers ([techinterview.org: Rust interview questions](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).
I02   **From interviews:** fixing code the borrow checker rejects, such as pushing to a `Vec` while iterating it or returning `&str` to a local ([techinterview.org: How Rust interviews really go](https://www.techinterview.org/post/3233477224/rust-interview-questions-autonomy-systems/)).
I03   **From interviews:** building a connection pool, a pub/sub bus or a log batcher from scratch ([Bobby Interview Notes: scratch-building problems](https://interview-tpq.pages.dev/scratch-building-problems)).
I05   **From interviews:** the payment-engine take-home: deposits, withdrawals and disputes streamed from a CSV file ([example solution](https://github.com/junjunjd/PaymentEngine)).
SEC1A **From security reviews:** two-step authority transfer, so a typo can never hand a program to an unowned key ([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).
SEC1D **From security reviews:** duplicate mutable accounts passed to one instruction ([Helius: A Hitchhiker's Guide to Solana Program Security](https://helius.dev/blog/a-hitchhikers-guide-to-solana-program-security)).
```

## Mẫu file bài (p0101, viết hoàn chỉnh)

Đây là định dạng chuẩn của level 02. Các bài khác có cùng thứ tự mục: metadata, Real-world context, Problem, Examples, Constraints, Hints, Solution (bị ẩn), code, tests.

```rust
//! # Problem 0101: Move a Transaction
//!
//! - **Difficulty:** Easy
//! - **Topics:** moves, ownership transfer, destructuring, `format!`
//! - **Source:** Original · [The Rust Book 4.1](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
//!
//! ## Real-world context
//!
//! **From job descriptions:** Rust's "ownership model", error handling and state transitions
//! ([Polygon Labs: Senior Rust Engineer](https://jobs.ashbyhq.com/polygon-labs/b07d2908-84a7-45b6-87d6-0b96f2f258d9)).
//!
//! A settlement pipeline takes a transaction by value once it is final. After that call the type
//! system guarantees that nobody settles or edits the same transaction again.
//!
//! ## Problem
//!
//! A `Transaction` has a sender `from`, a receiver `to` and an `amount`. Implement
//! `settle(tx: Transaction) -> Receipt`. It **consumes** the transaction and returns a `Receipt`
//! whose `summary` is `"<from> -> <to>: <amount>"` and whose `amount` is the transaction's amount.
//!
//! Because `settle` takes `tx` by value, the caller cannot use `tx` after the call.
//!
//! ## Examples
//!
//! ```text
//! Input:  Transaction { from: "alice", to: "bob", amount: 50 }
//! Output: Receipt { summary: "alice -> bob: 50", amount: 50 }
//!
//! Input:  Transaction { from: "a", to: "b", amount: 0 }
//! Output: Receipt { summary: "a -> b: 0", amount: 0 }
//! ```
//!
//! ## Constraints
//!
//! - `from` and `to` may be empty.
//! - `amount` can be any `u64`, including `u64::MAX`.
//!
//! ## Hints
//!
//! 1. `format!("{} -> {}: {}", ...)` builds the summary.
//! 2. After your tests pass, add a line that uses `tx` after `settle(tx)` and read the compiler
//!    error (E0382). Then delete that line again.
// @solution-start remove
//!
//! ## Solution
//!
//! **Idea:** destructure the owned transaction and build the summary with `format!`.
//!
//! **Rust concepts:**
//! - Passing a non-`Copy` value by value moves it: `tx` now belongs to `settle` and is dropped at
//!   the end of the function unless its parts move somewhere else.
//! - `let Transaction { from, to, amount } = tx;` moves the fields out one by one.
// @solution-end
#[derive(Debug, PartialEq)]
pub struct Transaction {
    pub from: String,
    pub to: String,
    pub amount: u64,
}

#[derive(Debug, PartialEq)]
pub struct Receipt {
    pub summary: String,
    pub amount: u64,
}

pub fn settle(tx: Transaction) -> Receipt {
    // @solution-start
    let Transaction { from, to, amount } = tx;
    Receipt {
        summary: format!("{from} -> {to}: {amount}"),
        amount,
    }
    // @solution-end
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tx(from: &str, to: &str, amount: u64) -> Transaction {
        Transaction { from: from.into(), to: to.into(), amount }
    }

    #[test]
    fn example_alice_pays_bob() {
        let expected = Receipt { summary: "alice -> bob: 50".into(), amount: 50 };
        assert_eq!(settle(tx("alice", "bob", 50)), expected);
    }

    #[test]
    fn zero_amount() {
        assert_eq!(settle(tx("a", "b", 0)).summary, "a -> b: 0");
    }

    #[test]
    fn largest_amount() {
        assert_eq!(settle(tx("x", "y", u64::MAX)).summary, "x -> y: 18446744073709551615");
    }
}
```

**Cách đọc "hợp đồng" của từng bài ở Task 3–7:**
- **Header:** tên file, title, độ khó, `Cite:` (khoá trong bảng trích dẫn), `Work:` (gợi ý câu về chỗ dùng khi đi làm), `Docs:` (link cho dòng Source).
- **Khối `API`:** toàn bộ phần code công khai. Starter code giữ nguyên những gì test cần dùng. Phần ghi "given" là code hoàn chỉnh, không đặt trong vùng solution. Phần ghi `;` thay cho thân hàm là thân mà người học phải viết, đặt trong `// @solution-start` … `// @solution-end`.
- **Khối `Rules`:** những luật mà phần `## Problem` phải nói rõ.
- **Khối `Tests`:** các lệnh assert. Mỗi nhóm cách nhau bởi dòng trống là một `#[test]` có tên snake_case mô tả nội dung. Các hàm helper viết trong một nhóm (`fn acc`, `fn cfg`, `fn entries`, `fn encode`, `fn all`, …) phải đặt ở cấp module `tests`, để mọi test trong module đều dùng được.

**Chạy song song (người dùng chọn, 2026-12-18):**
- Task 1 và khung của Task 3 (Step 1) làm tuần tự trước.
- Sau đó, mỗi nhóm bài 0101–0110, 0111–0122, 0123–0128, 0129–0136, 0137–0150 giao cho một agent riêng (model Sonnet), chạy cùng lúc.
- Mỗi agent chỉ làm trong một bản sao package riêng ở thư mục tạm: tự sinh code, tự chạy red/green/clippy/fmt, rồi kiểm định dạng bằng `check.check_file`.
- Người điều phối chép các file solution về `level_02_ownership_memory/src/solutions/`, ghép `mod.rs`, rồi chạy Task 8.
- Điểm dừng duyệt ở Task 3 Step 7 dời tới sau khi đủ 50 bài.

---

### Task 1: Xoá level cũ, tooling 50 bài/level, kiểm tra mục Real-world context

**Files:**
- Delete (đã kiểm tra: không có file nào người học đã sửa):
  - `level_02_ownership_strings/`, `level_03_structs_enums_match/`, `level_04_collections/`
  - `level_05_errors_closures_iterators/`, `level_06_generics_traits_lifetimes/`, `level_07_smart_pointers_lists_trees/`
  - `level_08_algorithms/`, `level_09_dp_graphs_concurrency/`, `level_10_advanced/`
- Modify: `tools/check.py`: `LEVELS`, các hằng số mới, `check_file`, `check_level`, `main`
- Modify: `tools/progress.py`: `TITLES`, `render`

**Interfaces:**
- Produces:
  - `check.LEVELS: dict[int, str]` (tên thư mục mới)
  - `check.PROBLEMS_PER_LEVEL: dict[int, int]` (`{1: 100, 2..10: 50}`)
  - `check.JOB_SECTION = "## Real-world context"`, `check.JOB_LEAD` (regex)

- [ ] **Step 1: Viết test (chưa chạy được) cho các luật mới**

Chạy lệnh dưới đây. Đây là bài test tạm, không lưu vào repo:

```bash
cat > "${TMPDIR:-/tmp}/learn11_check_test.py" <<'EOF'
import importlib.util, sys, tempfile
from pathlib import Path
root = Path(sys.argv[1])
spec = importlib.util.spec_from_file_location("check", root / "tools" / "check.py")
chk = importlib.util.module_from_spec(spec); sys.modules["check"] = chk; spec.loader.exec_module(chk)
assert chk.PROBLEMS_PER_LEVEL == {1: 100, **{k: 50 for k in range(2, 11)}}
assert chk.LEVELS[2] == "level_02_ownership_memory" and chk.LEVELS[10] == "level_10_performance_trading"
ref = (root / "level_01_basics/src/solutions/p0001_fizz_buzz.rs").read_text(encoding="utf-8")
src = ref.replace("# Problem 0001:", "# Problem 0101:")
ctx = ("//! ## Real-world context\n//!\n"
       "//! **From interviews:** a warm-up screen ([LeetCode](https://leetcode.com/problems/fizz-buzz/)).\n"
       "//!\n//! ## Problem")
index = chk.load_index()
def errors(text, number):
    with tempfile.TemporaryDirectory() as tmp:
        f = Path(tmp) / f"p{number:04d}_fizz_buzz.rs"
        f.write_text(text, encoding="utf-8")
        rep = chk.Report("t"); chk.check_file(f, number, index, rep)
        return rep.errors
assert any("Real-world context" in e for e in errors(src, 101)), "missing section must be an error"
no_lead = src.replace("//! ## Problem", ctx.replace("**From interviews:** ", ""), 1)
assert any("From job descriptions" in e for e in errors(no_lead, 101)), "missing lead-in must be an error"
no_link = src.replace("//! ## Problem", ctx.replace(" ([LeetCode](https://leetcode.com/problems/fizz-buzz/))", ""), 1)
assert any("link" in e for e in errors(no_link, 101)), "missing source link must be an error"
assert errors(src.replace("//! ## Problem", ctx, 1), 101) == [], "a complete section must pass"
assert errors(ref, 1) == [], "level 1 files do not need the section"
print("OK")
EOF
```

- [ ] **Step 2: Chạy test, xác nhận nó fail**

Run: `python3 -I "${TMPDIR:-/tmp}/learn11_check_test.py" "$PWD"`
Expected: FAIL với `AttributeError: module 'check' has no attribute 'PROBLEMS_PER_LEVEL'`

- [ ] **Step 3: Xoá 9 level cũ**

```bash
OLD="level_02_ownership_strings level_03_structs_enums_match level_04_collections level_05_errors_closures_iterators level_06_generics_traits_lifetimes level_07_smart_pointers_lists_trees level_08_algorithms level_09_dp_graphs_concurrency level_10_advanced"
git rm -r -q $OLD
rm -rf $OLD          # leftovers git ignores, e.g. target/
ls -d level_*        # expected: level_01_basics
```

- [ ] **Step 4: Sửa `tools/check.py`, phần hằng số**

Thay toàn bộ khối `LEVELS = { ... }` bằng:

```python
LEVELS = {
    1: "level_01_basics",
    2: "level_02_ownership_memory",
    3: "level_03_types_traits_modeling",
    4: "level_04_errors_collections_iterators",
    5: "level_05_concurrency",
    6: "level_06_async_backend",
    7: "level_07_blockchain_core",
    8: "level_08_evm_solidity",
    9: "level_09_solana_programs",
    10: "level_10_performance_trading",
}
# Level 1 keeps its original 100 problems; the job-aligned levels 2-10 have 50 each.
PROBLEMS_PER_LEVEL = {1: 100, **{k: 50 for k in range(2, 11)}}
```

Ngay dưới dòng `REQUIRED_SECTIONS = (...)`, thêm:

```python
# Levels 2-10 are job-aligned: every statement says which job requirement it trains, with a source link.
JOB_SECTION = "## Real-world context"
JOB_LEAD = re.compile(r"\*\*From (?:job descriptions|interviews|security reviews):\*\*")
```

- [ ] **Step 5: Sửa `check_file`**

Thay khối:

```python
    for section in REQUIRED_SECTIONS:
        if f"//! {section}" not in text:
            rep.err(f"{name}: missing section '{section}'")
```

bằng:

```python
    sections = REQUIRED_SECTIONS + ((JOB_SECTION,) if expected > 100 else ())
    for section in sections:
        if f"//! {section}" not in text:
            rep.err(f"{name}: missing section '{section}'")
    if expected > 100 and f"//! {JOB_SECTION}" in text:
        after = text.split(f"//! {JOB_SECTION}", 1)[1]
        if "//! ## Problem" not in after:
            rep.err(f"{name}: '{JOB_SECTION}' must come right before '## Problem'")
        else:
            context = after.split("//! ## Problem", 1)[0]
            if not JOB_LEAD.search(context):
                rep.err(f"{name}: '{JOB_SECTION}' must start with **From job descriptions:**, "
                        "**From interviews:** or **From security reviews:**")
            if "](https://" not in context:
                rep.err(f"{name}: '{JOB_SECTION}' must link the job posting or interview source")
```

- [ ] **Step 6: Sửa `check_level` và `main`**

Trong `check_level`, thay `first, last = (level - 1) * 100 + 1, level * 100` bằng:

```python
    first = (level - 1) * 100 + 1
    last = first + PROBLEMS_PER_LEVEL[level] - 1
```

Trong `main`, thay `targets = list(LEVELS)` bằng:

```python
        targets = [k for k, v in LEVELS.items() if (ROOT / v).exists()]
        not_created = [v for k, v in LEVELS.items() if k not in targets]
        if not_created:
            print(f"Not created yet, skipped: {', '.join(not_created)}")
```

Khi chạy `check.py <level>` cho một level cụ thể mà thư mục chưa có, vẫn phải báo lỗi như cũ.

- [ ] **Step 7: Sửa `tools/progress.py`**

Thay khối `TITLES = { ... }` bằng:

```python
TITLES = {
    1: "Basics",
    2: "Ownership & Memory Management",
    3: "Types, Traits & Domain Modeling",
    4: "Errors, Collections & Iterators",
    5: "Concurrency & Thread Safety",
    6: "Async Rust & Backend Services",
    7: "Blockchain Core & Cryptography",
    8: "EVM & Solidity",
    9: "Solana Program Development",
    10: "Performance, Systems & Trading Engines",
}
```

Trong `render`, thay dòng tổng:

```python
    lines.append(f"| **Total** | **{total_solved}/1000** | `{bar(total_solved, 1000)}` | | |")
```

bằng:

```python
    grand_total = sum(chk.PROBLEMS_PER_LEVEL.values())
    lines.append(f"| **Total** | **{total_solved}/{grand_total}** | `{bar(total_solved, grand_total)}` | | |")
```

- [ ] **Step 8: Chạy lại test, xác nhận đã pass**

Run: `python3 -I "${TMPDIR:-/tmp}/learn11_check_test.py" "$PWD"`
Expected: `OK`

- [ ] **Step 9: Kiểm tra toàn bộ**

Run: `python3 -I tools/check.py --all 2>&1 | grep -E "Not created|=====|=> |TOTAL"`
Expected:
- `Not created yet, skipped: level_02_ownership_memory, …, level_10_performance_trading`
- Khối `level_01_basics` chỉ có lỗi clippy đã biết: `=> 1 errors, 1 warnings`
- `TOTAL: 1 errors`

Run: `python3 -I tools/check.py level_02_ownership_memory | grep ERROR`
Expected: `ERROR: level directory does not exist`

Run: `python3 -I tools/progress.py --dry-run 2>/dev/null | tail -11`
Expected:
- 10 dòng level; các level 2–10 hiện `not available yet`.
- Dòng cuối là `| **Total** | **<N>/550** | …`, với `<N>` là số bài level 01 đã giải.

- [ ] **Step 10: Commit** (chỉ khi người dùng đã cho phép)

```bash
git add tools/check.py tools/progress.py
git commit -m "learn_11: replace levels 02-10 with job-aligned 50-problem layout in tooling" \
  -m "Delete the old 900 problems (kept in git history), add PROBLEMS_PER_LEVEL and require a sourced '## Real-world context' section for levels 2-10." \
  -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 2: Tài liệu: README của learn_11, CONVENTIONS, bảng tiến độ ở README repo

**Files:**
- Modify: `learn_11_leetcode_practice/README.md` (từ tiêu đề đến hết bảng Levels; dòng Requirements)
- Modify: `learn_11_leetcode_practice/tools/CONVENTIONS.md` (§1, §2, §3, §4)
- Modify: `/Users/user/Desktop/Caramen/README.md` (hiện chỉ có `# Caramen`; thêm marker để `progress.py` ghi bảng vào)
- Add to git: `docs/superpowers/specs/2026-12-18-job-aligned-rust-curriculum-design.md`, `docs/superpowers/plans/2026-12-18-learn11-phase1-foundation-level02.md`

- [ ] **Step 1: Xác nhận `progress.py` đang fail vì thiếu marker**

Run: `cd /Users/user/Desktop/Caramen && python3 -I learn_11_leetcode_practice/tools/progress.py 2>&1 | tail -1`
Expected: `ERROR: /Users/user/Desktop/Caramen/README.md has no <!-- PRACTICE_PROGRESS:START --> / <!-- PRACTICE_PROGRESS:END --> markers`

- [ ] **Step 2: Thêm marker vào README của repo**

Ghi đè `/Users/user/Desktop/Caramen/README.md` bằng:

```markdown
# Caramen

## Rust practice progress (learn_11)

<!-- PRACTICE_PROGRESS:START -->
<!-- PRACTICE_PROGRESS:END -->
```

- [ ] **Step 3: Viết lại phần đầu `learn_11_leetcode_practice/README.md`**

Thay từ dòng đầu tiên đến hết bảng `## Levels` (tức là ngay trước `## How to practise`) bằng:

```markdown
# Rust Practice: 550 Problems for Rust Blockchain & Backend Jobs

> Lesson 11 of this repository. Level 1 (100 problems) covers the language basics. Levels 2-10
> (50 problems each) are built from real job descriptions and interview questions for Rust
> blockchain (Solana, EVM) and Rust backend roles. Every problem in levels 2-10 starts with a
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
| [7. Blockchain Core & Cryptography](level_07_blockchain_core/README.md) | 0601-0650 | encodings, SHA-256, Merkle trees, mempool, fee markets, consensus, write-ahead logs |
| [8. EVM & Solidity](level_08_evm_solidity/README.md) | 0701-0750 | ABI, storage slots, keccak, an EVM stack machine in Rust; Solidity contracts with Foundry |
| [9. Solana Program Development](level_09_solana_programs/README.md) | 0801-0850 | accounts, PDAs, CPI, security checks, SPL tokens, Anchor + LiteSVM |
| [10. Performance, Systems & Trading Engines](level_10_performance_trading/README.md) | 0901-0950 | benchmarks, memory layout, `unsafe`, lock-free queues, FIX, order books, matching engines |

Levels 2-10 are being rebuilt one at a time; a level's link works once its folder exists.
```

Thay dòng `Requirements: Rust 1.87 or newer (edition 2024). No external crates are used.` bằng:

```markdown
Requirements: Rust 1.99 or newer (edition 2024). Levels 1-2 use no external crates; each later
level's README lists the crates or tools it needs.
```

- [ ] **Step 4: Sửa `tools/CONVENTIONS.md`**

(a) Trong §1, thay dòng `- Level \`k\` holds exactly 100 problems numbered \`(k-1)*100+1\` to \`k*100\`, always 4 digits (\`0001\`...\`1000\`).` bằng:

```markdown
- Level 1 holds 100 problems (`0001`-`0100`). Levels 2-10 hold exactly 50 problems each, numbered
  `(k-1)*100+1` to `(k-1)*100+50` (level 2: `0101`-`0150`, ..., level 10: `0901`-`0950`). Always 4 digits.
- Levels 2-10 are job-aligned. Their problem list (number, name, what to build) is fixed by the design
  spec `docs/superpowers/specs/2026-12-18-job-aligned-rust-curriculum-design.md` (section 5) at the
  repository root. Do not add, rename or renumber problems without updating the spec.
```

(b) Trong §2, chèn một mục mới ngay sau mục 1 (Title and metadata). Đánh lại số các mục phía sau: `2. **\`//! ## Problem\`**` thành `3.`, `3.` thành `4.`, …, `8. **Tests**` thành `9.`. Mục mới:

```markdown
2. **`//! ## Real-world context`** (levels 2-10 only, right before `## Problem`). It starts with one
   of `**From job descriptions:**`, `**From interviews:**` or `**From security reviews:**`, followed
   by the requirement as the source states it and a Markdown link to the source. Put only the source's
   own words in quotes. Then 1-2 sentences on where this exact code shows up at work (the system,
   the task, the interview round). Statements use real domain data (accounts, orders, transactions,
   log lines), not textbook examples. `tools/check.py` checks the section, the lead-in and the link.
```

(c) Trong §3, ngay sau gạch đầu dòng `- A test using \`#[should_panic]\` must have ...`, thêm:

```markdown
- Never put `todo!()` in a `Drop::drop` body: a panic while a failing test is already unwinding
  aborts the whole test binary. Use `// @solution-start replace: let _ = &self.field;` (a no-op) so
  the tests fail cleanly.
```

(d) Trong §4, thay gạch đầu dòng **Toolchain** bằng:

```markdown
- **Toolchain**: the machine runs **Rust 1.99.1** (edition 2024). Features stable in 1.99 are allowed
  (for example let chains). `tools/check.py` catches compile errors and runs that toolchain's clippy.
```

và thêm vào cuối §4:

```markdown
- **Borrow-checker "fix" problems** (interview style): show the broken code in a ` ```text ` block in
  `## Problem`, with the error code it produces (for example E0502). The starter code itself must
  compile: it contains the fixed signature with `todo!()`, and the tests check behaviour.
```

- [ ] **Step 5: Kiểm tra tiếng Việt và chạy `progress.py`**

```bash
cd /Users/user/Desktop/Caramen
python3 -I -c "import re,sys; t=open('learn_11_leetcode_practice/README.md').read()+open('learn_11_leetcode_practice/tools/CONVENTIONS.md').read(); m=re.search(r'[ăâđêôơưàáảãạằắẳẵặầấẩẫậèéẻẽẹềếểễệìíỉĩịòóỏõọồốổỗộờớởỡợùúủũụừứửữựỳýỷỹỵ]', t); print('VI FOUND', m.group(0)) if m else print('no Vietnamese')"
python3 -I learn_11_leetcode_practice/tools/progress.py 2>&1 | tail -2
```

Expected:
- `no Vietnamese`
- `Updated /Users/user/Desktop/Caramen/README.md`
- `README.md` giờ có bảng với dòng `| **Total** | **<N>/550** | …`

- [ ] **Step 6: Commit** (chỉ khi người dùng đã cho phép)

```bash
cd /Users/user/Desktop/Caramen
git add README.md learn_11_leetcode_practice/README.md learn_11_leetcode_practice/tools/CONVENTIONS.md \
  docs/superpowers/specs/2026-12-18-job-aligned-rust-curriculum-design.md \
  docs/superpowers/plans/2026-12-18-learn11-phase1-foundation-level02.md
git commit -m "learn_11: document the job-aligned layout and add the progress table" \
  -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 3: Khung Level 02 + bài 0101–0110 (move, Copy/Clone, borrow, `&mut`)

**Files:**
- Create:
  - `level_02_ownership_memory/Cargo.toml`, `README.md`
  - `src/lib.rs`, `src/solutions/mod.rs`
  - `src/solutions/p0101_move_a_transaction.rs` … `p0110_first_field_of_log_line.rs`
- Generated: `Cargo.lock`, `src/practice/*`, `src/practice/.generated`, `exercises/*.md`

**Interfaces:**
- Consumes: `check.PROBLEMS_PER_LEVEL`, `JOB_SECTION` (Task 1)
- Produces: package `level_02_ownership_memory`; `src/solutions/mod.rs` liệt kê các bài theo thứ tự tăng dần

- [ ] **Step 1: Tạo khung package**

`level_02_ownership_memory/Cargo.toml`:

```toml
[package]
name = "level_02_ownership_memory"
version = "0.1.0"
edition = "2024"

[dependencies]
```

`level_02_ownership_memory/src/lib.rs`:

```rust
//! # Level 2: Ownership & Memory Management (problems 0101-0150)
//!
//! - Problem statements: the Markdown files in `exercises/`.
//! - [`practice`]: starter code where you write your solutions (`src/practice/`).
//! - [`solutions`]: complete, tested reference solutions (`src/solutions/`).

// The starter code still contains `todo!()`, so silence unused-code lints for it only.
#[allow(unused, clippy::all)]
pub mod practice;
pub mod solutions;
```

`level_02_ownership_memory/src/solutions/mod.rs` (thêm dòng `pub mod` khi viết thêm bài ở các task sau):

```rust
//! Reference solutions for level 2. One file per problem; see each file's "Solution" section.

pub mod p0101_move_a_transaction;
pub mod p0102_copy_vs_clone_amounts;
pub mod p0103_give_ownership_back;
pub mod p0104_borrow_to_sum_balances;
pub mod p0105_mutate_through_mut_ref;
pub mod p0106_unique_signers_as_refs;
pub mod p0107_option_take_pending_authority;
pub mod p0108_swap_two_balances;
pub mod p0109_str_vs_string_api;
pub mod p0110_first_field_of_log_line;
```

`level_02_ownership_memory/README.md`:

````markdown
# Level 2: Ownership & Memory Management (problems 0101-0150)

> Focus: moves, `Copy` vs `Clone`, borrowing, slices, borrow-checker fixes, lifetimes, `Drop` and
> RAII guards, `Box`, `Rc`, `RefCell`, `Weak`, `Cow`.

Every Rust job checks this level. Job descriptions ask for "Strong Rust programming skills,
including ownership, borrowing, and lifetimes" ([Upwork, 2026](https://www.upwork.com/freelance-jobs/apply/Rust-Blockchain-Engineer-Verification-Escrow-Marketplace_~022113633810982208774/))
and "zero-copy message handling" ([Blockchain.com](https://standout.work/jobs/low-latency-back-end-engineer-trading-execution-at-blockchain-com)),
and interviews ask you to fix code the borrow checker rejects. All 50 problems are original and use
data from real systems: Solana accounts and lamports, transactions, order books, log lines and
network frames. Each problem's **Real-world context** section names the job requirement it trains.

## Prerequisites

- Level 1, or chapters 1-6 of [The Rust Book](https://doc.rust-lang.org/book/).
- Read [Book chapter 4](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html) before
  problem 0101, [10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html) before 0129 and
  [chapter 15](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html) before 0137.

## What you will practice

- Moves, `Copy` and `Clone`, references and the borrowing rules:
  [Book 4.1](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html),
  [4.2](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html).
- Slices and zero-copy parsing: [Book 4.3](https://doc.rust-lang.org/book/ch04-03-slices.html).
- Fixing borrow-checker errors E0499, E0502, E0382 and E0515:
  [error code index](https://doc.rust-lang.org/error_codes/error-index.html).
- Lifetime annotations, elision and structs that borrow:
  [Book 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html),
  [Reference: lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html).
- `Box`, `Drop`, `Rc`, `RefCell`, `Weak`:
  [Book chapter 15](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html).
- `Cow`, `mem::take`, `mem::swap` and `mem::replace`:
  [`std::borrow::Cow`](https://doc.rust-lang.org/std/borrow/enum.Cow.html),
  [`std::mem`](https://doc.rust-lang.org/std/mem/index.html).

## Roadmap

| Problems | Theme |
| -------- | ----- |
| 0101-0110 | Moves, `Copy` vs `Clone`, `&` and `&mut`, `Option::take`, `mem::swap`, `&str` vs `String` |
| 0111-0122 | Slices and buffers: zero-copy parsing, `split_at_mut`, `chunks`, `retain`/`drain`/`dedup`, buffer reuse, UTF-8 boundaries |
| 0123-0128 | Interview tasks: fix code the borrow checker rejects |
| 0129-0136 | Lifetimes: annotations, borrowing structs, elision, `impl Iterator`, `'static`, zero-copy views |
| 0137-0150 | Heap and shared ownership: `Box`, `Drop` guards, `Rc`, `RefCell`, `Weak`, `Cow`, `mem::take`, arenas |

## How to work on a problem

```bash
cd learn_11_leetcode_practice/level_02_ownership_memory

cargo test practice::p0101      # run the tests for the problem you are solving
cargo test solutions::p0101     # run the tests against the reference solution
```

1. Read the statement in `exercises/` (click a problem in the table below).
2. Write your code in the file with the same name in `src/practice/`: replace each `todo!(...)`. **Do not edit the tests.**
3. Run `cargo test practice::pNNNN` until every test passes.
4. Open the **Answer** section at the bottom of the Markdown file to compare.

## Problems

<!-- PROBLEM_TABLE:START -->
<!-- PROBLEM_TABLE:END -->
````

- [ ] **Step 2: Viết 10 file bài theo hợp đồng dưới đây** (theo định dạng của "Mẫu file bài"; p0101 chính là file mẫu)

#### 0101 `p0101_move_a_transaction.rs`: Move a Transaction (Easy)

Viết đúng nguyên văn như mục "Mẫu file bài".

#### 0102 `p0102_copy_vs_clone_amounts.rs`: Copy vs Clone Amounts (Easy)
- **Cite:** I01.
- **Work:** Amount newtypes like `Lamports(u64)` are `Copy` in Solana programs. Memos and keys that own heap data are only `Clone`, so every copy of them is explicit and visible in review.
- **Docs:**
  - [`Copy`](https://doc.rust-lang.org/std/marker/trait.Copy.html)
  - [`Clone`](https://doc.rust-lang.org/std/clone/trait.Clone.html)

```rust
// API
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Lamports(pub u64);                       // given
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memo(pub String);                        // given
pub fn split_payment(total: Lamports, parts: u64) -> Vec<Lamports>;
pub fn stamp_memos(memo: &Memo, count: usize) -> Vec<Memo>;
```

```text
Rules:
- split_payment: split total.0 into `parts` equal parts. The first part also gets the whole
  remainder. parts == 0 returns an empty Vec.
- stamp_memos: return `count` memos "<text> #1", "<text> #2", ...
- The explanation says why Lamports can be Copy (u64 only) and Memo cannot (it owns a String).
```

```rust
// Tests
assert_eq!(split_payment(Lamports(10), 3), vec![Lamports(4), Lamports(3), Lamports(3)]);

assert_eq!(split_payment(Lamports(9), 3), vec![Lamports(3); 3]);
assert_eq!(split_payment(Lamports(11), 3), vec![Lamports(5), Lamports(3), Lamports(3)]);

assert_eq!(split_payment(Lamports(5), 0), Vec::<Lamports>::new());

let total = Lamports(7);
let parts = split_payment(total, 2);
assert_eq!((total, parts), (Lamports(7), vec![Lamports(4), Lamports(3)])); // `total` is Copy: still usable

let memo = Memo("rent".into());
assert_eq!(stamp_memos(&memo, 3), vec![Memo("rent #1".into()), Memo("rent #2".into()), Memo("rent #3".into())]);
assert_eq!(stamp_memos(&memo, 0), Vec::<Memo>::new());
```

#### 0103 `p0103_give_ownership_back.rs`: Give Ownership Back (Easy)
- **Cite:** J19B.
- **Work:** Codecs take a buffer by value and hand it back, so one allocation is reused for every message on a connection.
- **Docs:** [Book 4.1, return values and scope](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html#return-values-and-scope)

```rust
// API
pub fn append_checksum(buf: Vec<u8>) -> (Vec<u8>, u8);
```

```text
Rules: checksum = wrapping sum of all bytes (mod 256). Append it to the buffer and return
(buffer, checksum). The buffer must not be copied: return the same Vec.
```

```rust
// Tests
assert_eq!(append_checksum(vec![1, 2, 3]), (vec![1, 2, 3, 6], 6));

assert_eq!(append_checksum(vec![]), (vec![0], 0));

assert_eq!(append_checksum(vec![200, 100]), (vec![200, 100, 44], 44)); // 300 mod 256

let mut v = Vec::with_capacity(8);
v.extend([1u8, 2]);
let p = v.as_ptr();
let (out, sum) = append_checksum(v);
assert_eq!((out.as_ptr(), sum), (p, 3)); // same allocation came back
```

#### 0104 `p0104_borrow_to_sum_balances.rs`: Borrow to Sum Balances (Easy)
- **Cite:** J10.
- **Work:** Reconciliation jobs sum balances from a borrowed slice that other code still owns. Overflow must be reported, never wrapped.
- **Docs:** [Book 4.2](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)

```rust
// API
pub fn total_balance(balances: &[u64]) -> Option<u64>;
```

```text
Rules: checked sum; None on overflow; empty slice gives Some(0).
```

```rust
// Tests
let v = vec![1u64, 2, 3];
assert_eq!(total_balance(&v), Some(6));
assert_eq!(v.len(), 3); // the caller still owns `v`

assert_eq!(total_balance(&[]), Some(0));

assert_eq!(total_balance(&[u64::MAX, 1]), None);

assert_eq!(total_balance(&[u64::MAX - 1, 1]), Some(u64::MAX));
```

#### 0105 `p0105_mutate_through_mut_ref.rs`: Mutate Through a Mutable Reference (Easy)
- **Cite:** J16.
- **Work:** Every fee or transfer handler changes an account through `&mut` and must leave it untouched when it returns an error.
- **Docs:** [Book 4.2, mutable references](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html#mutable-references)

```rust
// API
#[derive(Debug, PartialEq)]
pub struct Account { pub owner: String, pub lamports: u64 }                      // given
#[derive(Debug, PartialEq)]
pub enum FeeError { InsufficientFunds { needed: u64, available: u64 } }          // given
pub fn charge_fee(account: &mut Account, fee: u64) -> Result<(), FeeError>;
```

```rust
// Tests
let mut acc = Account { owner: "alice".into(), lamports: 100 };
assert_eq!(charge_fee(&mut acc, 30), Ok(()));
assert_eq!(acc.lamports, 70);

let mut poor = Account { owner: "bob".into(), lamports: 10 };
assert_eq!(charge_fee(&mut poor, 30), Err(FeeError::InsufficientFunds { needed: 30, available: 10 }));
assert_eq!(poor.lamports, 10);

let mut exact = Account { owner: "c".into(), lamports: 30 };
assert_eq!(charge_fee(&mut exact, 30), Ok(()));
assert_eq!(exact.lamports, 0);

let mut free = Account { owner: "d".into(), lamports: 5 };
assert_eq!(charge_fee(&mut free, 0), Ok(()));
assert_eq!(free.lamports, 5);
```

#### 0106 `p0106_unique_signers_as_refs.rs`: Unique Signers as References (Easy)
- **Cite:** U2.
- **Work:** Transaction signers are deduplicated before signature checks. Returning `&str` views into the input avoids copying every key.
- **Docs:** [`HashSet`](https://doc.rust-lang.org/std/collections/struct.HashSet.html)

```rust
// API
pub fn unique_signers(signers: &[String]) -> Vec<&str>;
```

```text
Rules: keep the first occurrence of each signer, in input order.
```

```rust
// Tests
let s: Vec<String> = ["a", "b", "a", "c", "b"].iter().map(|x| x.to_string()).collect();
assert_eq!(unique_signers(&s), vec!["a", "b", "c"]);

assert!(unique_signers(&[]).is_empty());

let same = vec!["k".to_string(); 3];
assert_eq!(unique_signers(&same), vec!["k"]);

let s: Vec<String> = vec!["key1".into(), "key2".into()];
let out = unique_signers(&s);
assert_eq!(out[1].as_ptr(), s[1].as_ptr()); // borrowed from the input, not copied
```

#### 0107 `p0107_option_take_pending_authority.rs`: Accept a Pending Authority (Easy)
- **Cite:** SEC1A.
- **Work:** Solana programs and EVM contracts (Ownable2Step) change their admin in two steps: propose, then the new key accepts. `Option::take` moves the pending key out.
- **Docs:** [`Option::take`](https://doc.rust-lang.org/std/option/enum.Option.html#method.take)

```rust
// API
#[derive(Debug, PartialEq)]
pub struct Config { pub authority: String, pub pending_authority: Option<String> }  // given
#[derive(Debug, PartialEq)]
pub enum AuthorityError { NoPendingAuthority, WrongSigner }                         // given
impl Config {
    pub fn propose(&mut self, new_authority: String);
    pub fn accept(&mut self, signer: &str) -> Result<(), AuthorityError>;
}
```

```text
Rules:
- propose replaces any earlier proposal.
- accept: no pending -> NoPendingAuthority. A signer that is not the pending key -> WrongSigner,
  and the proposal stays.
- On success, `authority` = the pending key and `pending_authority` = None. No clone.
```

```rust
// Tests
fn cfg() -> Config { Config { authority: "alice".into(), pending_authority: None } }

let mut c = cfg(); c.propose("bob".into());
assert_eq!(c.accept("bob"), Ok(()));
assert_eq!(c, Config { authority: "bob".into(), pending_authority: None });

let mut c = cfg();
assert_eq!(c.accept("bob"), Err(AuthorityError::NoPendingAuthority));

let mut c = cfg(); c.propose("bob".into());
assert_eq!(c.accept("eve"), Err(AuthorityError::WrongSigner));
assert_eq!(c.pending_authority.as_deref(), Some("bob"));
assert_eq!(c.authority, "alice");

let mut c = cfg(); c.propose("bob".into()); c.propose("carol".into());
assert_eq!(c.accept("bob"), Err(AuthorityError::WrongSigner));
assert_eq!(c.accept("carol"), Ok(()));
```

#### 0108 `p0108_swap_two_balances.rs`: Swap Without Copying (Easy)
- **Cite:** I01.
- **Work:** Rotating hot and cold key sets, or swapping double buffers in a market-data feed, must not copy the data. `mem::swap` exchanges the two values in place.
- **Docs:** [`std::mem::swap`](https://doc.rust-lang.org/std/mem/fn.swap.html)

```rust
// API
#[derive(Debug, PartialEq)]
pub struct Vault { pub hot: Vec<u64>, pub cold: Vec<u64> }   // given
impl Vault { pub fn rotate(&mut self); }
pub fn swap_slots(balances: &mut [u64], i: usize, j: usize) -> bool;
```

```text
Rules:
- rotate swaps `hot` and `cold` without cloning.
- swap_slots swaps two entries and returns true. If an index is out of range it returns false and
  changes nothing. i == j returns true.
```

```rust
// Tests
let mut v = Vault { hot: vec![1, 2], cold: vec![3] };
let cold_ptr = v.cold.as_ptr();
v.rotate();
assert_eq!(v, Vault { hot: vec![3], cold: vec![1, 2] });
assert_eq!(v.hot.as_ptr(), cold_ptr);

let mut v = Vault { hot: vec![1], cold: vec![2] };
v.rotate(); v.rotate();
assert_eq!(v, Vault { hot: vec![1], cold: vec![2] });

let mut b = [10, 20, 30];
assert!(swap_slots(&mut b, 0, 2));
assert_eq!(b, [30, 20, 10]);

let mut b = [10, 20, 30];
assert!(!swap_slots(&mut b, 0, 3));
assert_eq!(b, [10, 20, 30]);
assert!(swap_slots(&mut b, 1, 1));
```

#### 0109 `p0109_str_vs_string_api.rs`: Normalize a Ticker (Easy)
- **Cite:** I01.
- **Work:** API handlers take `&str` and return `String`, so callers can pass literals, `String`s or slices of a request body. Exchanges send tickers as `" $sol "`, `"SOL"` or `"sol"`.
- **Docs:** [Book 4.3, string slices as parameters](https://doc.rust-lang.org/book/ch04-03-slices.html#string-slices-as-parameters)

```rust
// API
pub fn normalize_ticker(raw: &str) -> String;
```

```text
Rules: trim whitespace, remove one leading '$', then trim again, then ASCII-uppercase.
```

```rust
// Tests
assert_eq!(normalize_ticker(" $sol "), "SOL");
assert_eq!(normalize_ticker("usdc"), "USDC");

assert_eq!(normalize_ticker("$"), "");
assert_eq!(normalize_ticker(""), "");
assert_eq!(normalize_ticker("$ eth"), "ETH");

let s = String::from(" eth ");
assert_eq!(normalize_ticker(&s), "ETH"); // &String coerces to &str
assert_eq!(s, " eth ");                  // the caller still owns `s`
```

#### 0110 `p0110_first_field_of_log_line.rs`: First Field of a Log Line (Easy)
- **Cite:** J19B.
- **Work:** Indexers and log shippers parse millions of lines a minute. Returning a slice of the line instead of a new `String` removes one allocation per line.
- **Docs:** [Book 4.3](https://doc.rust-lang.org/book/ch04-03-slices.html)

```rust
// API
pub fn first_field(line: &str) -> &str;
```

```text
Rules: fields are separated by '|'. Return the first field with surrounding whitespace trimmed.
A line without '|' is one field.
```

```rust
// Tests
assert_eq!(first_field("INFO | slot 5 | ok"), "INFO");
assert_eq!(first_field("no-separator"), "no-separator");

assert_eq!(first_field(""), "");
assert_eq!(first_field(" | x"), "");

let line = String::from("WARN|slot 9");
let f = first_field(&line);
assert_eq!(f.as_ptr(), line.as_ptr()); // a view into `line`, not a copy
```

- [ ] **Step 3: Sinh starter code và bài Markdown**

Run: `python3 -I tools/generate.py level_02_ownership_memory`
Expected: `level_02_ownership_memory: exercises/*.md written 10, removed 0; src/practice written 11, kept 0 edited by you, removed 0; README table updated.`

- [ ] **Step 4: Red: test của starter code phải fail hết**

Run: `cd level_02_ownership_memory && cargo test --lib practice:: 2>&1 | grep "test result"; cd ..`
Expected: `test result: FAILED. 0 passed; <N> failed`, với N là tổng số `#[test]` của 10 file.

- [ ] **Step 5: Green: test của lời giải phải pass hết, clippy và fmt sạch**

```bash
cd level_02_ownership_memory
cargo test --lib --quiet solutions:: 2>&1 | grep "test result"     # expected: ok. <N> passed; 0 failed
cargo clippy --lib --tests --quiet --message-format=short 2>&1 | grep -E "^src/" || echo "clippy clean"
cargo fmt && cd .. && python3 -I tools/generate.py level_02_ownership_memory
```

- [ ] **Step 6: Chạy `check.py` (chỉ còn thiếu số bài)**

Run: `python3 -I tools/check.py level_02_ownership_memory --quick | grep -E "ERROR|WARNING|TOTAL"`
Expected (đúng như sau, không có dòng nào khác):

```text
  ERROR: 40 problems missing: 0111, 0112, 0113, 0114, 0115, 0116, 0117, 0118, 0119, 0120, 0121, 0122, 0123, 0124, 0125, 0126, 0127, 0128, 0129, 0130 ...
TOTAL: 1 errors
```

- [ ] **Step 7: Điểm dừng để người dùng duyệt**

Cho người dùng xem `exercises/p0101_move_a_transaction.md` và `exercises/p0107_option_take_pending_authority.md`. Hỏi họ: văn phong, độ dài và mức bám JD như vậy đã ổn chưa. Chỉ làm tiếp Task 4 khi họ đồng ý; nếu họ góp ý, sửa 10 bài này trước.

- [ ] **Step 8: Commit** (chỉ khi người dùng đã cho phép)

```bash
git add level_02_ownership_memory
git commit -m "learn_11: level 02 scaffold and problems 0101-0110" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 4: Bài 0111–0122 (slice, buffer, zero-copy)

**Files:**
- Create: `level_02_ownership_memory/src/solutions/p0111_split_key_value_pairs.rs` … `p0122_truncate_memo_on_char_boundary.rs` (12 file)
- Modify: `src/solutions/mod.rs`: thêm 12 dòng `pub mod`, đúng thứ tự số
- Generated: `src/practice/*`, `exercises/*`, `README.md` (bảng)

**Interfaces:**
- Consumes: package và `mod.rs` từ Task 3
- Produces: 12 module mới

- [ ] **Step 1: Viết 12 file theo hợp đồng dưới đây** (định dạng giống "Mẫu file bài")

#### 0111 `p0111_split_key_value_pairs.rs`: Split Key-Value Pairs (Easy)
- **Cite:** J19B.
- **Work:** Config strings, query strings and FIX-style `tag=value` messages are parsed into borrowed pairs without allocating.
- **Docs:** [`str::split_once`](https://doc.rust-lang.org/std/primitive.str.html#method.split_once)

```rust
// API
pub fn parse_pairs(input: &str) -> Vec<(&str, &str)>;
```

```text
Rules: split on ';'. Skip segments that are empty after trimming. Split each segment at the first
'=' and trim both sides. Skip segments without '='.
```

```rust
// Tests
assert_eq!(parse_pairs("k=v;k2=v2"), vec![("k", "v"), ("k2", "v2")]);

assert_eq!(parse_pairs(" a = 1 ; ; b=2=3 "), vec![("a", "1"), ("b", "2=3")]);

assert_eq!(parse_pairs("novalue;x=1"), vec![("x", "1")]);
assert!(parse_pairs("").is_empty());

let s = String::from("rpc=https://x;ws=wss://y");
let pairs = parse_pairs(&s);
assert_eq!(pairs[0].0.as_ptr(), s.as_ptr()); // borrowed from `s`
```

#### 0112 `p0112_trim_and_validate_address.rs`: Trim and Validate an Address (Easy)
- **Cite:** U2.
- **Work:** Wallet backends validate the base58 address a user pastes before any RPC call. Returning the trimmed slice avoids a copy.
- **Docs:** [`str::trim`](https://doc.rust-lang.org/std/primitive.str.html#method.trim)

```rust
// API
#[derive(Debug, PartialEq)]
pub enum AddressError { Empty, BadChar(char), BadLength(usize) }   // given
pub fn validate_address(input: &str) -> Result<&str, AddressError>;
```

```text
Rules:
- Trim whitespace first.
- Check in this order: empty -> Empty; the first char not in the base58 alphabet
  "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz" -> BadChar(c);
  a length (in chars) outside 32..=44 -> BadLength(len).
- Ok returns the trimmed slice.
```

```rust
// Tests
let ones = "1".repeat(32);
let padded = format!("  {ones}  ");
assert_eq!(validate_address(&padded), Ok(ones.as_str()));

assert!(validate_address("So11111111111111111111111111111111111111112").is_ok()); // wrapped SOL mint

assert_eq!(validate_address("   "), Err(AddressError::Empty));

assert_eq!(validate_address(&format!("0{}", "1".repeat(31))), Err(AddressError::BadChar('0')));
assert_eq!(validate_address(&format!("{}I", "1".repeat(31))), Err(AddressError::BadChar('I')));

assert_eq!(validate_address("abc"), Err(AddressError::BadLength(3)));
assert_eq!(validate_address(&"2".repeat(45)), Err(AddressError::BadLength(45)));
```

#### 0113 `p0113_read_u32_at_offset.rs`: Read a u32 at an Offset (Easy)
- **Cite:** X06.
- **Work:** Programs read fixed fields from account data and packets. Indexing past the end panics on malformed input, which security reviews flag as a denial-of-service bug.
- **Docs:** [`u32::from_le_bytes`](https://doc.rust-lang.org/std/primitive.u32.html#method.from_le_bytes), [`slice::get`](https://doc.rust-lang.org/std/primitive.slice.html#method.get)

```rust
// API
pub fn read_u32_le(data: &[u8], offset: usize) -> Option<u32>;
```

```text
Rules: never panic. None if offset + 4 overflows or goes past the end.
```

```rust
// Tests
assert_eq!(read_u32_le(&[1, 0, 0, 0], 0), Some(1));
assert_eq!(read_u32_le(&[0xff, 0x78, 0x56, 0x34, 0x12], 1), Some(0x1234_5678));

assert_eq!(read_u32_le(&[1, 2, 3], 0), None);
assert_eq!(read_u32_le(&[0; 8], 5), None);

assert_eq!(read_u32_le(&[0; 8], usize::MAX), None); // no overflow panic
assert_eq!(read_u32_le(&[0, 0, 0, 0, 9, 0, 0, 0], 4), Some(9));
```

#### 0114 `p0114_split_at_mut_transfer.rs`: Two Mutable Accounts at Once (Medium)
- **Cite:** J19A.
- **Work:** A transfer needs `&mut` to two accounts at the same time. `split_at_mut` is how safe Rust proves that the two do not alias, which is the same question Solana programs must answer about duplicate accounts.
- **Docs:**
  - [`slice::split_at_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_at_mut)
  - [`slice::get_disjoint_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.get_disjoint_mut)

```rust
// API
#[derive(Debug, Clone, PartialEq)]
pub struct Account { pub key: String, pub lamports: u64 }                          // given
#[derive(Debug, PartialEq)]
pub enum TransferError { SameAccount, OutOfRange, InsufficientFunds, Overflow }    // given
pub fn pair_mut<T>(items: &mut [T], i: usize, j: usize) -> Option<(&mut T, &mut T)>;
pub fn transfer(accounts: &mut [Account], from: usize, to: usize, amount: u64) -> Result<(), TransferError>;
```

```text
Rules:
- pair_mut returns (&mut items[i], &mut items[j]); None if i == j or either index is out of range.
  Implement it with split_at_mut (the explanation mentions get_disjoint_mut as the newer API).
- transfer checks, in order: SameAccount, OutOfRange, InsufficientFunds, Overflow (receiver).
  On any error nothing changes.
```

```rust
// Tests
let mut v = [1, 2, 3];
if let Some((a, b)) = pair_mut(&mut v, 2, 0) { std::mem::swap(a, b); }
assert_eq!(v, [3, 2, 1]);

let mut v = [1, 2, 3];
assert!(pair_mut(&mut v, 1, 1).is_none());
assert!(pair_mut(&mut v, 0, 3).is_none());

fn acc(k: &str, l: u64) -> Account { Account { key: k.into(), lamports: l } }
let mut a = vec![acc("a", 100), acc("b", 5)];
assert_eq!(transfer(&mut a, 0, 1, 40), Ok(()));
assert_eq!((a[0].lamports, a[1].lamports), (60, 45));

let mut a = vec![acc("a", 100), acc("b", 5)];
assert_eq!(transfer(&mut a, 1, 1, 1), Err(TransferError::SameAccount));
assert_eq!(transfer(&mut a, 0, 9, 1), Err(TransferError::OutOfRange));
assert_eq!(transfer(&mut a, 1, 0, 1000), Err(TransferError::InsufficientFunds));
assert_eq!(a, vec![acc("a", 100), acc("b", 5)]);

let mut a = vec![acc("a", 10), acc("b", u64::MAX)];
assert_eq!(transfer(&mut a, 0, 1, 5), Err(TransferError::Overflow));
assert_eq!(a[0].lamports, 10);
```

#### 0115 `p0115_chunk_transactions_into_batches.rs`: Batch Requests (Easy)
- **Cite:** I03.
- **Work:** RPC calls such as `getMultipleAccounts` and bulk database inserts cap the batch size, so services send borrowed chunks of one large list.
- **Docs:** [`slice::chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.chunks)

```rust
// API
pub fn batches<T>(items: &[T], max_batch: usize) -> Vec<&[T]>;
```

```text
Rules: consecutive chunks of at most max_batch items; max_batch == 0 returns an empty Vec
(slice::chunks would panic).
```

```rust
// Tests
let v = [1, 2, 3, 4, 5];
assert_eq!(batches(&v, 2), vec![&v[0..2], &v[2..4], &v[4..5]]);

assert!(batches::<u8>(&[], 3).is_empty());
assert!(batches(&v, 0).is_empty());

assert_eq!(batches(&v, 10), vec![&v[..]]);
assert_eq!(batches(&v, 2)[1].as_ptr(), v[2..].as_ptr()); // borrowed, not copied
```

#### 0116 `p0116_longest_common_path_prefix.rs`: Common Path Prefix (Medium)
- **Cite:** X09.
- **Work:** Storage and routing layers find the common parent of object keys or HTTP routes, for example `/v1/accounts` for a group of account routes.
- **Docs:** [Book 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)

```rust
// API
pub fn common_path_prefix<'a>(paths: &[&'a str]) -> &'a str;
```

```text
Rules:
- Split every path on '/'. Let k = the number of leading segments that are equal in all paths.
- Return the slice of the FIRST path made of its first k segments joined by '/'.
- k == 0 gives "". ["/a", "/b"] gives "" (only the empty first segment is shared).
- An empty list gives "".
- The explanation says why the result borrows the strings ('a) and not the outer slice.
```

```rust
// Tests
assert_eq!(common_path_prefix(&["/a/b/c", "/a/b/d"]), "/a/b");
assert_eq!(common_path_prefix(&["/a/bc", "/a/bd"]), "/a");

assert_eq!(common_path_prefix(&["/a/b", "/a/b/c"]), "/a/b");
assert_eq!(common_path_prefix(&["/x"]), "/x");

assert_eq!(common_path_prefix(&["a/b", "c/d"]), "");
assert_eq!(common_path_prefix(&["/a", "/b"]), "");
assert_eq!(common_path_prefix(&[]), "");

let owned = String::from("/v1/accounts/7");
let r = { let paths = [owned.as_str(), "/v1/accounts/9"]; common_path_prefix(&paths) };
assert_eq!(r, "/v1/accounts"); // outlives the array of paths
```

#### 0117 `p0117_dedup_sorted_slots_in_place.rs`: Deduplicate Slots in Place (Easy)
- **Cite:** J19B.
- **Work:** Slot and block streams merged from several RPC nodes contain duplicates. Dedup in place keeps the existing allocation on the hot path.
- **Docs:** [`Vec::dedup`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.dedup)

```rust
// API
pub fn dedup_slots(slots: &mut Vec<u64>) -> usize; // returns how many were removed
```

```text
Rules: the input is sorted; keep one copy of each value; do not reallocate.
```

```rust
// Tests
let mut v = vec![1, 1, 2, 3, 3, 3];
assert_eq!(dedup_slots(&mut v), 3);
assert_eq!(v, [1, 2, 3]);

let mut e: Vec<u64> = vec![];
assert_eq!(dedup_slots(&mut e), 0);
let mut one = vec![5];
assert_eq!(dedup_slots(&mut one), 0);

let mut big: Vec<u64> = (0..1000).flat_map(|x| [x, x]).collect();
let cap = big.capacity();
assert_eq!(dedup_slots(&mut big), 1000);
assert_eq!((big.len(), big.capacity()), (1000, cap));
```

#### 0118 `p0118_retain_valid_orders.rs`: Prune Expired Orders (Easy)
- **Cite:** J20.
- **Work:** An order book removes filled and expired orders in place and publishes the removed ids as cancel events.
- **Docs:** [`Vec::retain`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.retain)

```rust
// API
#[derive(Debug, Clone, PartialEq)]
pub struct Order { pub id: u64, pub price: u64, pub qty: u64, pub expires_at: u64 }   // given
pub fn prune_orders(orders: &mut Vec<Order>, now: u64) -> Vec<u64>;
```

```text
Rules: keep orders with qty > 0 and expires_at > now. Return the removed ids in their original
order. Use retain, with a closure that also records the removed ids.
```

```rust
// Tests
fn o(id: u64, qty: u64, exp: u64) -> Order { Order { id, price: 100, qty, expires_at: exp } }

let mut v = vec![o(1, 5, 50), o(2, 0, 50), o(3, 5, 10), o(4, 1, 11)];
assert_eq!(prune_orders(&mut v, 10), vec![2, 3]);
assert_eq!(v.iter().map(|x| x.id).collect::<Vec<_>>(), [1, 4]);

let mut v = vec![o(1, 1, 99)];
assert!(prune_orders(&mut v, 0).is_empty());
assert_eq!(v.len(), 1);

let mut v = vec![o(7, 0, 1), o(8, 1, 1)];
assert_eq!(prune_orders(&mut v, 5), vec![7, 8]);
assert!(v.is_empty());
```

#### 0119 `p0119_drain_processed_queue.rs`: Drain Processed Items (Easy)
- **Cite:** I03.
- **Work:** A worker takes the processed prefix of its queue and hands ownership to the next stage (a database writer or a sender) without cloning.
- **Docs:** [`Vec::drain`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.drain)

```rust
// API
pub fn take_processed(queue: &mut Vec<String>, n: usize) -> Vec<String>;
```

```text
Rules: remove and return the first min(n, len) items, moved and not cloned.
```

```rust
// Tests
let mut q: Vec<String> = vec!["a".into(), "b".into(), "c".into()];
assert_eq!(take_processed(&mut q, 2), ["a", "b"]);
assert_eq!(q, ["c"]);

let mut q: Vec<String> = vec!["a".into()];
assert!(take_processed(&mut q, 0).is_empty());
assert_eq!(q.len(), 1);

let mut q: Vec<String> = vec!["a".into(), "b".into()];
assert_eq!(take_processed(&mut q, 10).len(), 2);
assert!(q.is_empty());

let a = String::from("tx-a");
let p = a.as_ptr();
let mut q = vec![a, "tx-b".to_string()];
assert_eq!(take_processed(&mut q, 1)[0].as_ptr(), p); // moved, not cloned
```

#### 0120 `p0120_reuse_frame_buffer.rs`: Reuse a Frame Buffer (Medium)
- **Cite:** J19B.
- **Work:** Low-latency encoders keep one buffer per connection. Length-prefixed frames are how TCP protocols (including FIX over TCP) separate messages.
- **Docs:** [`Vec::clear`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.clear), [`u16::to_be_bytes`](https://doc.rust-lang.org/std/primitive.u16.html#method.to_be_bytes)

```rust
// API
pub struct FrameWriter {
    // @solution-start remove
    buf: Vec<u8>,
    // @solution-end
}
impl FrameWriter {
    pub fn with_capacity(cap: usize) -> Self;
    pub fn encode(&mut self, payloads: &[&[u8]]) -> &[u8];
    pub fn capacity(&self) -> usize;
}
```

```text
Rules:
- encode clears the buffer, then writes each payload as a u16 big-endian length followed by the
  bytes, and returns a view of the buffer.
- Payloads are at most 65535 bytes (guaranteed).
- The explanation says why the returned slice must be dropped before the next call.
```

```rust
// Tests
let mut w = FrameWriter::with_capacity(64);
assert_eq!(w.encode(&[&b"hi"[..], &b""[..]]), &[0, 2, b'h', b'i', 0, 0][..]);

let mut w = FrameWriter::with_capacity(64);
w.encode(&[&b"first"[..]]);
assert_eq!(w.encode(&[&b"x"[..]]), &[0, 1, b'x'][..]); // previous frames are gone

let mut w = FrameWriter::with_capacity(64);
let cap = w.capacity();
for _ in 0..100 { w.encode(&[&[7u8; 20][..]]); }
assert_eq!(w.capacity(), cap); // no reallocation

let mut w = FrameWriter::with_capacity(4);
let big = vec![1u8; 300];
assert_eq!(&w.encode(&[&big[..]])[..2], &[1, 44]); // 300 = 0x012C
```

#### 0121 `p0121_build_csv_line_with_capacity.rs`: Build a CSV Line (Easy)
- **Cite:** J10.
- **Work:** Reconciliation and accounting exports write millions of CSV lines. They preallocate the `String` and must quote fields correctly, or the finance team's import breaks.
- **Docs:** [`String::with_capacity`](https://doc.rust-lang.org/std/string/struct.String.html#method.with_capacity), [`std::fmt::Write`](https://doc.rust-lang.org/std/fmt/trait.Write.html)

```rust
// API
pub fn csv_line(fields: &[&str]) -> String;
```

```text
Rules: join with ','. A field that contains ',', '"', '\n' or '\r' is wrapped in double quotes,
and each '"' inside it is doubled. Preallocate with String::with_capacity.
```

```rust
// Tests
assert_eq!(csv_line(&["a", "b"]), "a,b");
assert_eq!(csv_line(&[]), "");

assert_eq!(csv_line(&["x,y", "z"]), "\"x,y\",z");
assert_eq!(csv_line(&["say \"hi\""]), "\"say \"\"hi\"\"\"");

assert_eq!(csv_line(&["deposit", "1", "", "1.5"]), "deposit,1,,1.5");
assert_eq!(csv_line(&["two\nlines"]), "\"two\nlines\"");
```

#### 0122 `p0122_truncate_memo_on_char_boundary.rs`: Truncate a Memo Safely (Medium)
- **Cite:** X06.
- **Work:** Memos, push notifications and database columns have byte limits. Slicing UTF-8 in the middle of a character panics, so a user-supplied emoji could crash the service.
- **Docs:** [`str::is_char_boundary`](https://doc.rust-lang.org/std/primitive.str.html#method.is_char_boundary)

```rust
// API
pub fn truncate_utf8(s: &str, max_bytes: usize) -> &str;
```

```text
Rules: return the longest prefix of at most max_bytes bytes that ends on a char boundary.
```

```rust
// Tests
assert_eq!(truncate_utf8("hello", 3), "hel");
assert_eq!(truncate_utf8("abc", 10), "abc");

assert_eq!(truncate_utf8("héllo", 2), "h");
assert_eq!(truncate_utf8("日本", 4), "日");

assert_eq!(truncate_utf8("", 0), "");
assert_eq!(truncate_utf8("é", 1), "");
assert_eq!(truncate_utf8("ok🚀", 5), "ok");
```

Ghi chú: `héllo`, `日本`, `🚀` không phải tiếng Việt, nên không vướng kiểm tra dấu tiếng Việt. Nhưng **`é` có trong regex tiếng Việt của `check.py`**. Vì vậy, trong file, viết `é` bằng escape `"h\u{e9}llo"` và `"\u{e9}"`, kể cả trong ví dụ của đề (chỗ đó ghi `"h\u{e9}llo"` (h, é, l, l, o)), để `check.py` không báo lỗi.

- [ ] **Step 2: Thêm 12 dòng vào `mod.rs`** (từ `pub mod p0111_split_key_value_pairs;` đến `pub mod p0122_truncate_memo_on_char_boundary;`, đúng thứ tự)

- [ ] **Step 3: Generate, red, green, fmt**

```bash
python3 -I tools/generate.py level_02_ownership_memory
cd level_02_ownership_memory
cargo test --lib practice:: 2>&1 | grep "test result"               # expected: FAILED. 0 passed; <N> failed
cargo test --lib --quiet solutions:: 2>&1 | grep "test result"      # expected: ok. <M> passed; 0 failed
cargo clippy --lib --tests --quiet --message-format=short 2>&1 | grep -E "^src/" || echo "clippy clean"
cargo fmt && cd .. && python3 -I tools/generate.py level_02_ownership_memory
```

- [ ] **Step 4: `check.py`**

Run: `python3 -I tools/check.py level_02_ownership_memory --quick | grep -E "ERROR|WARNING|TOTAL"`
Expected:

```text
  ERROR: 28 problems missing: 0123, 0124, 0125, 0126, 0127, 0128, 0129, 0130, 0131, 0132, 0133, 0134, 0135, 0136, 0137, 0138, 0139, 0140, 0141, 0142 ...
TOTAL: 1 errors
```

- [ ] **Step 5: Commit** (chỉ khi người dùng đã cho phép)

```bash
git add level_02_ownership_memory
git commit -m "learn_11: level 02 problems 0111-0122 (slices and buffers)" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 5: Bài 0123–0128 (sửa lỗi borrow checker, dạng câu phỏng vấn)

**Files:**
- Create: `p0123_fix_push_while_iterating.rs` … `p0128_fix_closure_capture_conflict.rs` (6 file)
- Modify: `mod.rs`: thêm 6 dòng

**Interfaces:** Consumes package from Task 3–4. Produces 6 modules.

Cả 6 bài dùng **Cite: I02**. Phần `## Problem` của mỗi bài phải có:
- Code lỗi trong khối ` ```text `, kèm dòng `error[EXXXX]: ...` như dưới đây.
- Một câu giải thích luật nào bị vi phạm.
- Yêu cầu: "Write a version that compiles and does what the broken code meant to do."

Phần **Docs** của mỗi bài trỏ tới trang mã lỗi `https://doc.rust-lang.org/error_codes/EXXXX.html`.

- [ ] **Step 1: Viết 6 file**

#### 0123 `p0123_fix_push_while_iterating.rs`: Fix: Push While Iterating (Medium)
- **Work:** Appending derived entries (fees, interest) while scanning a ledger is the classic E0502 interview task.

```text
Broken (for the statement):
fn add_fee_entries(entries: &mut Vec<u64>) {
    for e in entries.iter() {
        if *e > 100 {
            entries.push(*e / 100);   // error[E0502]: cannot borrow `*entries` as mutable because it is also borrowed as immutable
        }
    }
}
Rules: for every ORIGINAL entry > 100, append entry / 100 at the end, in order. Appended
entries are not processed again.
```

```rust
// API
pub fn add_fee_entries(entries: &mut Vec<u64>);
// Tests
let mut v = vec![50, 250, 1000]; add_fee_entries(&mut v); assert_eq!(v, [50, 250, 1000, 2, 10]);

let mut v: Vec<u64> = vec![]; add_fee_entries(&mut v); assert!(v.is_empty());
let mut v = vec![100]; add_fee_entries(&mut v); assert_eq!(v, [100]);

let mut v = vec![20_000]; add_fee_entries(&mut v); assert_eq!(v, [20_000, 200]); // 200 is not processed again
```

#### 0124 `p0124_fix_return_ref_to_local.rs`: Fix: Return a Reference to a Local (Medium)
- **Work:** Returning a reference to a value created inside the function is the most common lifetime mistake asked about in interviews.

```text
Broken:
fn label(account: &str, slot: u64) -> &str {
    let s = format!("{account}@{slot}");
    &s            // error[E0515]: cannot return reference to local variable `s`
}
Rules: label returns an owned String. longest_label may return a borrow, because it points into
its input. Ties go to the first label; an empty slice gives None.
```

```rust
// API
pub fn label(account: &str, slot: u64) -> String;
pub fn longest_label(labels: &[String]) -> Option<&str>;
// Tests
assert_eq!(label("alice", 7), "alice@7");
assert_eq!(label("", 0), "@0");

let v: Vec<String> = vec!["a".into(), "abc".into(), "ab".into()];
assert_eq!(longest_label(&v), Some("abc"));

let v: Vec<String> = vec!["ab".into(), "cd".into()];
assert_eq!(longest_label(&v), Some("ab")); // first on ties (max_by_key returns the last!)
assert_eq!(longest_label(&[]), None);
```

#### 0125 `p0125_fix_two_mut_borrows_in_map.rs`: Fix: Two Mutable Borrows in a Map (Medium)
- **Work:** Every payment take-home has a transfer between two balances in one `HashMap`, and the naive version hits E0499.

```text
Broken:
fn move_funds(balances: &mut HashMap<String, u64>, from: &str, to: &str, amount: u64) {
    let a = balances.get_mut(from).unwrap();
    let b = balances.get_mut(to).unwrap();   // error[E0499]: cannot borrow `*balances` as mutable more than once at a time
    *a -= amount;
    *b += amount;
}
Rules: check, in order: SameAccount; unknown `from` -> UnknownAccount(from); unknown `to` ->
UnknownAccount(to); InsufficientFunds. Nothing changes on error. (The explanation mentions
HashMap::get_disjoint_mut as the newer API.)
```

```rust
// API
#[derive(Debug, PartialEq)]
pub enum MoveError { UnknownAccount(String), SameAccount, InsufficientFunds }   // given
pub fn move_funds(balances: &mut HashMap<String, u64>, from: &str, to: &str, amount: u64) -> Result<(), MoveError>;
// Tests
fn book() -> HashMap<String, u64> { HashMap::from([("a".to_string(), 100), ("b".to_string(), 5)]) }

let mut m = book(); assert_eq!(move_funds(&mut m, "a", "b", 40), Ok(())); assert_eq!((m["a"], m["b"]), (60, 45));

let mut m = book();
assert_eq!(move_funds(&mut m, "x", "b", 1), Err(MoveError::UnknownAccount("x".into())));
assert_eq!(move_funds(&mut m, "a", "y", 1), Err(MoveError::UnknownAccount("y".into())));
assert_eq!(m["a"], 100);

let mut m = book();
assert_eq!(move_funds(&mut m, "a", "a", 1), Err(MoveError::SameAccount));
assert_eq!(move_funds(&mut m, "b", "a", 6), Err(MoveError::InsufficientFunds));
assert_eq!(m, book());
```

#### 0126 `p0126_fix_borrow_across_method_call.rs`: Fix: Borrow Across a Method Call (Medium)
- **Work:** Calling a `&mut self` helper while iterating one of `self`'s fields is a daily refactoring problem in service structs; the fix is borrowing fields separately.

```text
Broken:
impl Ledger {
    fn add_total(&mut self, x: u64) { self.total += x; self.updates += 1; }
    fn recompute(&mut self) {
        self.total = 0;
        for e in self.entries.iter() {
            self.add_total(*e);   // error[E0502]: cannot borrow `*self` as mutable because it is also borrowed as immutable
        }
    }
}
Rules: recompute resets total to 0, then adds every entry; updates grows by 1 per entry added
(it is NOT reset).
```

```rust
// API
pub struct Ledger { pub entries: Vec<u64>, pub total: u64, pub updates: u32 }
impl Ledger {
    pub fn new(entries: Vec<u64>) -> Self { Self { entries, total: 0, updates: 0 } }   // given
    pub fn recompute(&mut self);
}
// Tests
let mut l = Ledger::new(vec![1, 2, 3]); l.recompute(); assert_eq!((l.total, l.updates), (6, 3));

let mut l = Ledger::new(vec![1, 2, 3]); l.recompute(); l.recompute(); assert_eq!((l.total, l.updates), (6, 6));

let mut l = Ledger::new(vec![]); l.recompute(); assert_eq!((l.total, l.updates), (0, 0));
```

#### 0127 `p0127_fix_moved_value_in_loop.rs`: Fix: Moved Value in a Loop (Medium)
- **Work:** Building one event or message per item from a shared tag (a topic, a batch id) hits E0382 the first time you write it.

```text
Broken:
fn tag_all(ids: &[u64], tag: String) -> Vec<(u64, String)> {
    let mut out = Vec::new();
    for id in ids {
        out.push((*id, tag));   // error[E0382]: use of moved value: `tag` (value moved here, in previous iteration of loop)
    }
    out
}
Rules: same signature. Clone for every item except the last, which receives `tag` itself
(the explanation shows this saves one allocation).
```

```rust
// API
pub fn tag_all(ids: &[u64], tag: String) -> Vec<(u64, String)>;
// Tests
assert_eq!(tag_all(&[1, 2, 3], "x".into()), [(1, "x".to_string()), (2, "x".to_string()), (3, "x".to_string())]);

assert!(tag_all(&[], "x".into()).is_empty());

let tag = String::from("vip");
let p = tag.as_ptr();
let out = tag_all(&[7], tag);
assert_eq!((out[0].0, out[0].1.as_ptr()), (7, p)); // the last item got the original String
```

#### 0128 `p0128_fix_closure_capture_conflict.rs`: Fix: Closure Capture Conflict (Medium)
- **Work:** Event handlers and callbacks that share state (one updates a balance, another reads it) produce E0502 when both closures capture the same variable.

```text
Broken:
fn replay(deltas: &[i64]) -> (i64, Option<usize>) {
    let mut balance = 0i64;
    let mut apply = |d: i64| balance += d;
    let is_overdrawn = || balance < 0;   // error[E0502]: cannot borrow `balance` as immutable because it is also borrowed as mutable
    ...
}
Rules: apply the deltas in order; return the final balance and the index of the first delta
after which the balance is negative.
```

```rust
// API
pub fn replay(deltas: &[i64]) -> (i64, Option<usize>);
// Tests
assert_eq!(replay(&[10, -5, -10, 20]), (15, Some(2)));

assert_eq!(replay(&[]), (0, None));
assert_eq!(replay(&[5, -5]), (0, None));

assert_eq!(replay(&[-1]), (-1, Some(0)));
assert_eq!(replay(&[-1, -1]), (-2, Some(0))); // first index only
```

- [ ] **Step 2: Thêm 6 dòng `pub mod` vào `mod.rs`**

- [ ] **Step 3: Generate, red, green, fmt** (giống hệt các lệnh ở Task 4 Step 3)

```bash
python3 -I tools/generate.py level_02_ownership_memory
cd level_02_ownership_memory
cargo test --lib practice:: 2>&1 | grep "test result"
cargo test --lib --quiet solutions:: 2>&1 | grep "test result"
cargo clippy --lib --tests --quiet --message-format=short 2>&1 | grep -E "^src/" || echo "clippy clean"
cargo fmt && cd .. && python3 -I tools/generate.py level_02_ownership_memory
```

- [ ] **Step 4: `check.py`**

Run: `python3 -I tools/check.py level_02_ownership_memory --quick | grep -E "ERROR|WARNING|TOTAL"`
Expected:

```text
  ERROR: 22 problems missing: 0129, 0130, 0131, 0132, 0133, 0134, 0135, 0136, 0137, 0138, 0139, 0140, 0141, 0142, 0143, 0144, 0145, 0146, 0147, 0148 ...
TOTAL: 1 errors
```

- [ ] **Step 5: Commit** (chỉ khi người dùng đã cho phép)

```bash
git add level_02_ownership_memory
git commit -m "learn_11: level 02 problems 0123-0128 (borrow-checker interview fixes)" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 6: Bài 0129–0136 (lifetimes)

**Files:**
- Create: `p0129_longest_with_lifetimes.rs` … `p0136_zero_copy_csv_row.rs` (8 file)
- Modify: `mod.rs`: thêm 8 dòng

**Interfaces:** Consumes package from Task 3–5. Produces 8 modules.

- [ ] **Step 1: Viết 8 file**

#### 0129 `p0129_longest_with_lifetimes.rs`: The Longer of Two Strings (Easy)
- **Cite:** U2.
- **Work:** Choosing between two borrowed inputs (two config sources, two RPC responses) without copying requires naming the lifetime. This is a standard interview warm-up.
- **Docs:** [Book 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)

```rust
// API
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str;   // ties return `a`
// Tests
assert_eq!(longer("abc", "de"), "abc");
assert_eq!(longer("a", "bc"), "bc");

let (a, b) = ("ab", "cd");
assert!(std::ptr::eq(longer(a, b), a));

let outer = String::from("long string");
let len = { let inner = String::from("xyz"); longer(&outer, &inner).len() };
assert_eq!(len, 11);
```

#### 0130 `p0130_tokenizer_struct_with_lifetime.rs`: A Tokenizer That Borrows (Medium)
- **Cite:** X09.
- **Work:** Lexers for instruction formats, JSON or SQL keep `&'a str` and return tokens that stay valid after the lexer is gone.
- **Docs:** [Book 10.3, lifetime annotations in struct definitions](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html#lifetime-annotations-in-struct-definitions)

```rust
// API
pub struct Tokenizer<'a> { rest: &'a str }       // the field stays in the starter (a struct must use 'a)
impl<'a> Tokenizer<'a> {
    pub fn new(input: &'a str) -> Self;
    pub fn next_token(&mut self) -> Option<&'a str>;
}
```

```text
Rules: skip whitespace; each of '(' ')' ',' is a one-char token; any other run of chars up to
whitespace or one of those three is a token. The explanation says why the return type is &'a str
and not tied to &mut self.
```

```rust
// Tests
fn all(s: &str) -> Vec<&str> { let mut t = Tokenizer::new(s); let mut out = Vec::new(); while let Some(x) = t.next_token() { out.push(x); } out }
assert_eq!(all("transfer(alice, 5)"), ["transfer", "(", "alice", ",", "5", ")"]);

assert!(all("   ").is_empty());
assert_eq!(all("a  b"), ["a", "b"]);

let tok = { let mut t = Tokenizer::new("x y"); t.next_token() };
assert_eq!(tok, Some("x")); // the token outlives the tokenizer

let mut t = Tokenizer::new("a b");
let first = t.next_token();
let second = t.next_token();
assert_eq!((first, second, t.next_token()), (Some("a"), Some("b"), None));
```

#### 0131 `p0131_lifetime_elision_methods.rs`: Lifetime Elision in Methods (Medium)
- **Cite:** I01.
- **Work:** Getter and lookup methods on service structs compile without annotations thanks to elision rule 3. Interviewers ask why `find(&self, key: &str) -> Option<&str>` borrows from `self`.
- **Docs:** [Reference: lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html)

```rust
// API
pub struct Registry {
    // @solution-start remove
    names: Vec<String>,
    // @solution-end
}
impl Registry {
    pub fn new(names: &[&str]) -> Self;
    pub fn first(&self) -> Option<&str>;
    pub fn find(&self, prefix: &str) -> Option<&str>;         // first name starting with prefix
    pub fn longest_or<'a>(&'a self, fallback: &'a str) -> &'a str;   // first longest; fallback if empty
}
// Tests
let reg = Registry::new(&["alice", "bob", "alicia"]);
assert_eq!(reg.first(), Some("alice"));
assert_eq!(reg.find("z"), None);

let reg = Registry::new(&["alice", "bob", "alicia"]);
let found = { let p = String::from("ali"); reg.find(&p) };
assert_eq!(found, Some("alice")); // compiles because the result borrows `reg`, not `p`

let reg = Registry::new(&["alice", "bob", "alicia"]);
assert_eq!(reg.longest_or("none"), "alicia");
assert_eq!(Registry::new(&["ab", "cd"]).longest_or("x"), "ab");

let empty = Registry::new(&[]);
assert_eq!((empty.first(), empty.longest_or("none")), (None, "none"));
```

#### 0132 `p0132_borrowed_record_iterator.rs`: Iterate Records Without Copying (Medium)
- **Cite:** J19B.
- **Work:** Streaming log and CSV readers return `impl Iterator<Item = &str>`, so nothing is copied. Edition 2024 changed which lifetimes such a return type captures.
- **Docs:** [Edition guide: RPIT lifetime capture rules](https://doc.rust-lang.org/edition-guide/rust-2024/rpit-lifetime-capture.html)

```rust
// API
pub fn records(log: &str) -> impl Iterator<Item = &str>;
// starter: `// @solution-start replace: std::iter::from_fn(|| todo!())`
```

```text
Rules: one record per line (str::lines), trimmed; skip empty lines and lines that start with '#'
after trimming. Lazy: do not collect.
```

```rust
// Tests
assert_eq!(records("a\n\n# comment\n b \n").collect::<Vec<_>>(), ["a", "b"]);

assert_eq!(records("").count(), 0);
assert_eq!(records("  # only\r\n\r\n").count(), 0);

let big = "x\n".repeat(1_000_000);
assert_eq!(records(&big).take(2).collect::<Vec<_>>(), ["x", "x"]);

let log = String::from("  first  \nsecond");
assert_eq!(records(&log).next().map(str::as_ptr), Some(log[2..].as_ptr()));
```

#### 0133 `p0133_two_distinct_lifetimes.rs`: Two Distinct Lifetimes (Medium)
- **Cite:** X09.
- **Work:** A config lookup returns data owned by the config, not by the temporary key used to search. Two lifetimes make that contract explicit.
- **Docs:** [Book 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)

```rust
// API
pub struct Config { pub entries: Vec<(String, String)> }
impl Config {
    pub fn new(pairs: &[(&str, &str)]) -> Self {                                    // given
        Self { entries: pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() }
    }
}
#[allow(clippy::needless_lifetimes)] // both lifetimes are written out on purpose: this problem teaches them
pub fn pick<'k, 'c>(key: &'k str, cfg: &'c Config) -> Option<&'c str>;   // first entry with that key
// Tests
let cfg = Config::new(&[("rpc", "https://api.mainnet-beta.solana.com"), ("commitment", "confirmed")]);
assert_eq!(pick("commitment", &cfg), Some("confirmed"));
assert_eq!(pick("missing", &cfg), None);

let cfg = Config::new(&[("rpc", "https://api.mainnet-beta.solana.com")]);
let v = { let k = String::from("rpc"); pick(&k, &cfg) };
assert_eq!(v, Some("https://api.mainnet-beta.solana.com")); // outlives the key

let cfg = Config::new(&[("a", "1"), ("a", "2")]);
assert_eq!(pick("a", &cfg), Some("1"));
```

#### 0134 `p0134_static_error_messages.rs`: Static Error Messages (Easy)
- **Cite:** J16.
- **Work:** Program error codes (like Anchor's) and HTTP status reasons map to `&'static str` messages that cost no allocation and can be returned from anywhere.
- **Docs:** [Book 10.3, the static lifetime](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html#the-static-lifetime)

```rust
// API
pub fn error_message(code: u32) -> &'static str;
pub fn describe(code: u32, account: &str) -> String;   // "<message> (account: <account>)"
```

```text
Rules: 0 "success", 1 "insufficient funds", 2 "invalid account owner", 3 "missing signature",
anything else "unknown error".
```

```rust
// Tests
assert_eq!(error_message(1), "insufficient funds");
assert_eq!(error_message(999), "unknown error");

fn needs_static(s: &'static str) -> usize { s.len() }
let msg = { let code = 2u32; error_message(code) };
assert_eq!(needs_static(msg), 21);

assert_eq!(describe(3, "Vault111"), "missing signature (account: Vault111)");
assert_eq!(describe(0, ""), "success (account: )");
```

#### 0135 `p0135_borrowed_account_view.rs`: A Zero-Copy Account View (Medium)
- **Cite:** J19B.
- **Work:** Solana's `AccountInfo` and Anchor's `zero_copy` accounts borrow key, owner and data straight from the input buffer instead of deserializing into new allocations.
- **Docs:** [`TryFrom<&[T]> for &[T; N]`](https://doc.rust-lang.org/std/primitive.array.html#impl-TryFrom%3C%26%5BT%5D%3E-for-%26%5BT;+N%5D)

```rust
// API
#[derive(Debug, PartialEq)]
pub struct AccountView<'a> { pub key: &'a [u8; 32], pub owner: &'a [u8; 32], pub lamports: u64, pub data: &'a [u8] }  // given
pub fn parse_account(bytes: &[u8]) -> Option<AccountView<'_>>;
```

```text
Rules: layout = key[32] | owner[32] | lamports u64 LE [8] | data_len u32 LE [4] | data[data_len].
None if too short or if data_len goes past the end. Trailing bytes are ignored. Never panic.
```

```rust
// Tests
fn encode(key: u8, owner: u8, lamports: u64, data: &[u8]) -> Vec<u8> {
    let mut v = vec![key; 32]; v.extend([owner; 32]); v.extend(lamports.to_le_bytes());
    v.extend((data.len() as u32).to_le_bytes()); v.extend(data); v
}
let bytes = encode(1, 2, 500, &[9, 9, 9]);
let view = parse_account(&bytes).unwrap();
assert_eq!((view.key, view.owner, view.lamports, view.data), (&[1u8; 32], &[2u8; 32], 500, &[9u8, 9, 9][..]));

assert_eq!(parse_account(&encode(1, 2, 0, &[])[..75]), None);

let mut bad = encode(1, 2, 0, &[7, 7, 7]); bad[72..76].copy_from_slice(&10u32.to_le_bytes());
assert_eq!(parse_account(&bad), None);

let mut extra = encode(1, 2, 0, &[5]); extra.push(0xee);
let view = parse_account(&extra).unwrap();
assert_eq!(view.data, &[5]);
assert_eq!(view.data.as_ptr(), extra[76..].as_ptr()); // borrowed from the input
```

#### 0136 `p0136_zero_copy_csv_row.rs`: Parse a Payment CSV Row (Medium)
- **Cite:** I05.
- **Work:** The payment-engine take-home streams `type, client, tx, amount` rows. Borrowing `&str` fields keeps the reader fast; the amount is parsed later (Level 4).
- **Docs:** [`str::split`](https://doc.rust-lang.org/std/primitive.str.html#method.split), [`str::parse`](https://doc.rust-lang.org/std/primitive.str.html#method.parse)

```rust
// API
#[derive(Debug, PartialEq)]
pub struct Row<'a> { pub kind: &'a str, pub client: u16, pub tx: u32, pub amount: Option<&'a str> }  // given
#[derive(Debug, PartialEq)]
pub enum RowError { WrongFieldCount(usize), BadClient, BadTx }                                     // given
pub fn parse_row(line: &str) -> Result<Row<'_>, RowError>;
```

```text
Rules: split on ','; trim each field; 3 or 4 fields, otherwise WrongFieldCount(n); a missing or
empty 4th field gives amount None.
```

```rust
// Tests
assert_eq!(parse_row("deposit, 1, 1, 1.5"), Ok(Row { kind: "deposit", client: 1, tx: 1, amount: Some("1.5") }));

assert_eq!(parse_row("dispute,2,5,"), Ok(Row { kind: "dispute", client: 2, tx: 5, amount: None }));
assert_eq!(parse_row("dispute,2,5"), Ok(Row { kind: "dispute", client: 2, tx: 5, amount: None }));

assert_eq!(parse_row("deposit,1"), Err(RowError::WrongFieldCount(2)));
assert_eq!(parse_row("deposit,x,1,2"), Err(RowError::BadClient));
assert_eq!(parse_row("deposit,1,99999999999,1"), Err(RowError::BadTx));
```

- [ ] **Step 2: Thêm 8 dòng `pub mod` vào `mod.rs`**

- [ ] **Step 3: Generate, red, green, fmt**

```bash
python3 -I tools/generate.py level_02_ownership_memory
cd level_02_ownership_memory
cargo test --lib practice:: 2>&1 | grep "test result"
cargo test --lib --quiet solutions:: 2>&1 | grep "test result"
cargo clippy --lib --tests --quiet --message-format=short 2>&1 | grep -E "^src/" || echo "clippy clean"
cargo fmt && cd .. && python3 -I tools/generate.py level_02_ownership_memory
```

- [ ] **Step 4: `check.py`**

Run: `python3 -I tools/check.py level_02_ownership_memory --quick | grep -E "ERROR|WARNING|TOTAL"`
Expected:

```text
  ERROR: 14 problems missing: 0137, 0138, 0139, 0140, 0141, 0142, 0143, 0144, 0145, 0146, 0147, 0148, 0149, 0150
TOTAL: 1 errors
```

- [ ] **Step 5: Commit** (chỉ khi người dùng đã cho phép)

```bash
git add level_02_ownership_memory
git commit -m "learn_11: level 02 problems 0129-0136 (lifetimes)" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 7: Bài 0137–0150 (heap, Drop/RAII, Rc/RefCell/Weak, Cow, arena)

**Files:**
- Create: `p0137_box_a_large_buffer.rs` … `p0150_arena_indices_instead_of_refs.rs` (14 file)
- Modify: `mod.rs`: thêm 14 dòng

**Interfaces:** Consumes package from Task 3–6. Produces 14 modules (đủ 50 bài).

- [ ] **Step 1: Viết 14 file**

#### 0137 `p0137_box_a_large_buffer.rs`: Put a Large Buffer on the Heap (Easy)
- **Cite:** J19B.
- **Work:** Pages, account data and packet batches belong on the heap. Building a 4 MiB array on the stack first overflows a test thread's 2 MiB stack.
- **Docs:** [Book 15.1](https://doc.rust-lang.org/book/ch15-01-box.html)

```rust
// API
pub const PAGE_SIZE: usize = 4 * 1024 * 1024;                  // given
pub fn new_page(fill: u8) -> Box<[u8; PAGE_SIZE]>;
pub fn checksum(page: &[u8; PAGE_SIZE]) -> u64;                // sum of all bytes
```

```text
Rules: new_page must not build the array on the stack. Box::new([fill; PAGE_SIZE]) may crash in
debug builds; the statement says so. Build it with vec![fill; PAGE_SIZE].into_boxed_slice() and
convert with try_into.
```

```rust
// Tests
let p = new_page(7);
assert_eq!((p[0], p[PAGE_SIZE - 1]), (7, 7));

assert_eq!(checksum(&new_page(7)), 7 * PAGE_SIZE as u64);
assert_eq!(checksum(&new_page(0)), 0);

let p = new_page(1);
let addr = p.as_ptr();
let moved = p;
assert_eq!(moved.as_ptr(), addr); // moving a Box moves the pointer, not 4 MiB
```

#### 0138 `p0138_recursive_instruction_tree.rs`: A Recursive Instruction Tree (Medium)
- **Cite:** I01.
- **Work:** Instruction trees, ASTs and nested batches are recursive enums. They need indirection (`Box` or `Vec`) to have a known size.
- **Docs:** [Book 15.1, enabling recursive types with boxes](https://doc.rust-lang.org/book/ch15-01-box.html#enabling-recursive-types-with-boxes)

```rust
// API
#[derive(Debug, Clone, PartialEq)]
pub enum Instr { Transfer(u64), Fee(u64), Batch(Vec<Instr>), Conditional { min_balance: u64, then: Box<Instr> } }  // given
pub fn execute(instr: &Instr, balance: u64) -> Option<u64>;
pub fn depth(instr: &Instr) -> usize;
```

```text
Rules:
- execute: Transfer and Fee subtract (None on underflow). Batch runs its children in order and
  stops with None on the first failure. Conditional runs `then` only if balance >= min_balance,
  and otherwise returns Some(balance).
- depth: a leaf is 1; Batch is 1 + the deepest child (an empty Batch is 1); Conditional is
  1 + depth(then).
- The explanation says why Batch needs no Box.
```

```rust
// Tests
use Instr::*;
assert_eq!(execute(&Batch(vec![Transfer(30), Fee(5)]), 100), Some(65));
assert_eq!(execute(&Transfer(200), 100), None);

let c = Conditional { min_balance: 50, then: Box::new(Transfer(10)) };
assert_eq!(execute(&c, 40), Some(40));
assert_eq!(execute(&c, 60), Some(50));

assert_eq!(execute(&Batch(vec![Fee(5), Transfer(100), Fee(1)]), 50), None);

assert_eq!(depth(&Transfer(1)), 1);
assert_eq!(depth(&Batch(vec![])), 1);
let nested = Batch(vec![Transfer(1), Conditional { min_balance: 0, then: Box::new(Batch(vec![Fee(1)])) }]);
assert_eq!(depth(&nested), 4);
```

#### 0139 `p0139_drop_order_audit.rs`: Audit Drop Order (Medium)
- **Cite:** X05.
- **Work:** Drop order decides when locks are released, files flushed and connections returned to a pool. Auditors and interviewers ask about it.
- **Docs:** [Book 15.3](https://doc.rust-lang.org/book/ch15-03-drop.html), [Reference: destructors](https://doc.rust-lang.org/reference/destructors.html)

```rust
// API
pub type Log = Rc<RefCell<Vec<String>>>;                                                    // given
pub struct Noisy { pub name: String, pub log: Log }                                         // given
impl Noisy { pub fn new(name: &str, log: &Log) -> Self { Self { name: name.into(), log: Rc::clone(log) } } }  // given
impl Drop for Noisy { fn drop(&mut self); }   // pushes "drop <name>"; starter: `// @solution-start replace: let _ = (&self.name, &self.log);`
pub fn drop_reversed(items: Vec<Noisy>);                         // drops the last item first
pub fn keep_one(items: Vec<Noisy>, keep: &str) -> Option<Noisy>; // drops the others in order, before returning
// Tests
fn entries(log: &Log) -> Vec<String> { log.borrow().clone() }

let log = Log::default();
{ let _a = Noisy::new("a", &log); let _b = Noisy::new("b", &log); }
assert_eq!(entries(&log), ["drop b", "drop a"]);

let log = Log::default();
drop(vec![Noisy::new("a", &log), Noisy::new("b", &log), Noisy::new("c", &log)]);
assert_eq!(entries(&log), ["drop a", "drop b", "drop c"]);

let log = Log::default();
let _ = Noisy::new("now", &log);
assert_eq!(entries(&log), ["drop now"]); // `let _ =` drops immediately

let log = Log::default();
drop_reversed(vec![Noisy::new("a", &log), Noisy::new("b", &log), Noisy::new("c", &log)]);
assert_eq!(entries(&log), ["drop c", "drop b", "drop a"]);

let log = Log::default();
let kept = keep_one(vec![Noisy::new("a", &log), Noisy::new("b", &log), Noisy::new("c", &log)], "b");
assert_eq!(entries(&log), ["drop a", "drop c"]);
assert_eq!(kept.as_ref().map(|n| n.name.as_str()), Some("b"));
drop(kept);
assert_eq!(entries(&log).last().map(String::as_str), Some("drop b"));

let log = Log::default();
assert!(keep_one(vec![Noisy::new("a", &log)], "z").is_none());
assert_eq!(entries(&log), ["drop a"]);
```

#### 0140 `p0140_raii_lock_guard.rs`: An RAII Lock Guard (Medium)
- **Cite:** X05.
- **Work:** `MutexGuard`, database transactions and semaphore permits release in `Drop`. Writing a guard yourself shows you know why an early return cannot leak a lock.
- **Docs:** [Book 15.3](https://doc.rust-lang.org/book/ch15-03-drop.html), [`std::mem::forget`](https://doc.rust-lang.org/std/mem/fn.forget.html)

```rust
// API
#[derive(Default)]
pub struct Lock { locked: Cell<bool> }                                                       // given
impl Lock {
    pub fn new() -> Self { Self::default() }                                                 // given
    pub fn is_locked(&self) -> bool { self.locked.get() }                                    // given
    pub fn try_lock(&self) -> Option<LockGuard<'_>>;
}
pub struct LockGuard<'a> { lock: &'a Lock }                                                  // given
impl Drop for LockGuard<'_> { fn drop(&mut self); }   // unlocks; starter: `// @solution-start replace: let _ = self.lock;`
// Tests
let lock = Lock::new();
let g = lock.try_lock();
assert!(g.is_some() && lock.is_locked());
assert!(lock.try_lock().is_none());

let lock = Lock::new();
{ let _g = lock.try_lock().unwrap(); }
assert!(!lock.is_locked());
assert!(lock.try_lock().is_some());

let lock = Lock::new();
let g = lock.try_lock().unwrap();
std::mem::forget(g);
assert!(lock.is_locked()); // leaking is safe, but the lock is never released
```

#### 0141 `p0141_rollback_guard.rs`: A Rollback Guard (Hard)
- **Cite:** J16.
- **Work:** Database transactions and state transitions must roll back on any error. A guard that restores a snapshot unless `commit()` is called makes `?` safe to use everywhere.
- **Docs:** [Book 15.3](https://doc.rust-lang.org/book/ch15-03-drop.html), [Book 9.2, the ? operator](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html#a-shortcut-for-propagating-errors-the--operator)

```rust
// API
#[derive(Debug, PartialEq)]
pub enum LedgerError { NoSuchAccount, InsufficientFunds, Overflow }        // given
pub struct Ledger { pub balances: Vec<u64> }                               // given
pub struct TxGuard<'a> {
    ledger: &'a mut Ledger,
    // @solution-start remove
    snapshot: Vec<u64>,
    committed: bool,
    // @solution-end
}
impl Ledger { pub fn begin(&mut self) -> TxGuard<'_>; }
impl TxGuard<'_> {
    pub fn credit(&mut self, i: usize, amount: u64) -> Result<(), LedgerError>;
    pub fn debit(&mut self, i: usize, amount: u64) -> Result<(), LedgerError>;
    pub fn commit(mut self);
}
impl Drop for TxGuard<'_> { fn drop(&mut self); }   // restore unless committed; starter: `// @solution-start replace: let _ = &self.ledger;`
pub fn transfer(ledger: &mut Ledger, from: usize, to: usize, amount: u64) -> Result<(), LedgerError>;
```

```text
Rules: transfer = begin, debit(from)?, credit(to)?, commit, in that order. A failed credit
therefore rolls back a debit that already happened.
```

```rust
// Tests
let mut l = Ledger { balances: vec![100, 0] };
{ let mut tx = l.begin(); tx.debit(0, 30).unwrap(); tx.credit(1, 30).unwrap(); tx.commit(); }
assert_eq!(l.balances, [70, 30]);

let mut l = Ledger { balances: vec![70, 30] };
{ let mut tx = l.begin(); tx.debit(0, 70).unwrap(); }   // dropped without commit
assert_eq!(l.balances, [70, 30]);

let mut l = Ledger { balances: vec![70, 30] };
assert_eq!(transfer(&mut l, 0, 5, 10), Err(LedgerError::NoSuchAccount));
assert_eq!(l.balances, [70, 30]); // the debit was rolled back
assert_eq!(transfer(&mut l, 1, 0, 31), Err(LedgerError::InsufficientFunds));
assert_eq!(transfer(&mut l, 1, 0, 30), Ok(()));
assert_eq!(l.balances, [100, 0]);

let mut l = Ledger { balances: vec![5, u64::MAX] };
assert_eq!(transfer(&mut l, 0, 1, 5), Err(LedgerError::Overflow));
assert_eq!(l.balances, [5, u64::MAX]);
```

#### 0142 `p0142_buffer_pool_return_on_drop.rs`: A Buffer Pool That Refills Itself (Hard)
- **Cite:** I03.
- **Work:** Trading and networking code pools buffers so the hot path never allocates. Buffers are zeroed on return so one client's data never leaks to the next.
- **Docs:** [Book 15.4](https://doc.rust-lang.org/book/ch15-04-rc.html), [`std::mem::take`](https://doc.rust-lang.org/std/mem/fn.take.html)

```rust
// API
pub struct BufferPool { /* fields in a `remove` region */ }
impl BufferPool {
    pub fn new(count: usize, buf_size: usize) -> Self;
    pub fn available(&self) -> usize;
    pub fn acquire(&self) -> Option<PooledBuf>;
}
pub struct PooledBuf { /* fields in a `remove` region */ }
impl PooledBuf {
    pub fn as_slice(&self) -> &[u8];
    pub fn as_mut_slice(&mut self) -> &mut [u8];
}
impl Drop for PooledBuf { fn drop(&mut self); }   // zero the buffer, return it; starter: `// @solution-start replace: let _ = self;`
```

```text
Rules: acquire hands out the most recently returned buffer first (LIFO). A buffer may outlive its
pool without panicking (share the free list with Rc). Same allocation on reuse.
```

```rust
// Tests
let pool = BufferPool::new(2, 16);
assert_eq!(pool.available(), 2);
let a = pool.acquire().unwrap();
assert_eq!((pool.available(), a.as_slice().len()), (1, 16));
drop(a);
assert_eq!(pool.available(), 2);

let pool = BufferPool::new(2, 16);
let _x = pool.acquire();
let _y = pool.acquire();
assert!(pool.acquire().is_none());

let pool = BufferPool::new(1, 8);
let mut b = pool.acquire().unwrap();
b.as_mut_slice().fill(0xAB);
let ptr = b.as_slice().as_ptr();
drop(b);
let b2 = pool.acquire().unwrap();
assert_eq!(b2.as_slice().as_ptr(), ptr);
assert!(b2.as_slice().iter().all(|&x| x == 0));

let pool = BufferPool::new(1, 4);
let b = pool.acquire().unwrap();
drop(pool);
drop(b); // must not panic
```

#### 0143 `p0143_rc_shared_config.rs`: Share One Config (Easy)
- **Cite:** I01.
- **Work:** Many components (indexer, API, cron) share one read-only RPC config through `Rc` (or `Arc` across threads, in Level 5) instead of copying it.
- **Docs:** [Book 15.4](https://doc.rust-lang.org/book/ch15-04-rc.html)

```rust
// API
#[derive(Debug, PartialEq)]
pub struct RpcConfig { pub url: String, pub commitment: String }      // given
pub struct Client { pub name: String, pub config: Rc<RpcConfig> }     // given
pub fn make_clients(config: RpcConfig, names: &[&str]) -> Vec<Client>;
pub fn share_count(clients: &[Client]) -> usize;   // Rc::strong_count of the shared config; 0 if empty
// Tests
fn cfg() -> RpcConfig { RpcConfig { url: "https://api.devnet.solana.com".into(), commitment: "confirmed".into() } }

let clients = make_clients(cfg(), &["indexer", "api", "cron"]);
assert_eq!((clients.len(), clients[2].name.as_str()), (3, "cron"));
assert!(Rc::ptr_eq(&clients[0].config, &clients[2].config));

let clients = make_clients(cfg(), &["indexer", "api", "cron"]);
assert_eq!(share_count(&clients), 3);

let mut clients = make_clients(cfg(), &["a", "b"]);
clients.pop();
assert_eq!(share_count(&clients), 1);

assert!(make_clients(cfg(), &[]).is_empty());
assert_eq!(share_count(&[]), 0);
```

#### 0144 `p0144_refcell_logger.rs`: Log Through a Shared Reference (Easy)
- **Cite:** I01.
- **Work:** Components that log or collect metrics are called through `&self`. Interior mutability lets them record data without requiring `&mut` everywhere.
- **Docs:** [Book 15.5](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html)

```rust
// API
#[derive(Default)]
pub struct Logger { lines: RefCell<Vec<String>> }   // the field stays in the starter
impl Logger {
    pub fn new() -> Self;
    pub fn log(&self, msg: &str);
    pub fn lines(&self) -> Vec<String>;
    pub fn count(&self) -> usize;
}
pub struct Processor<'a> { pub name: &'static str, pub logger: &'a Logger }   // given
impl Processor<'_> { pub fn process(&self, slot: u64) -> u64; }   // logs "<name> processed slot <slot>", returns slot * 2
// Tests
let logger = Logger::new();
logger.log("start");
assert_eq!((logger.lines(), logger.count()), (vec!["start".to_string()], 1));

let logger = Logger::new();
let a = Processor { name: "a", logger: &logger };
let b = Processor { name: "b", logger: &logger };
assert_eq!((a.process(1), b.process(5)), (2, 10));
assert_eq!(logger.lines(), ["a processed slot 1", "b processed slot 5"]);

assert_eq!(Logger::new().count(), 0);
```

#### 0145 `p0145_try_borrow_without_panic.rs`: Borrow Without Panicking (Medium)
- **Cite:** X06.
- **Work:** Solana programs borrow account data with `try_borrow_mut` and return `AccountBorrowFailed` instead of panicking when the data is already borrowed.
- **Docs:** [`RefCell::try_borrow_mut`](https://doc.rust-lang.org/std/cell/struct.RefCell.html#method.try_borrow_mut)

```rust
// API
#[derive(Debug, PartialEq)]
pub enum AccessError { AlreadyBorrowed, OutOfRange }                                  // given
pub struct AccountCell { pub data: RefCell<Vec<u8>> }                                 // given
impl AccountCell {
    pub fn new(data: Vec<u8>) -> Self { Self { data: RefCell::new(data) } }           // given
    pub fn write_byte(&self, index: usize, value: u8) -> Result<(), AccessError>;
    pub fn read_byte(&self, index: usize) -> Result<u8, AccessError>;
}
// Tests
let c = AccountCell::new(vec![0; 4]);
assert_eq!(c.write_byte(1, 9), Ok(()));
assert_eq!(c.read_byte(1), Ok(9));

let c = AccountCell::new(vec![0; 4]);
let reader = c.data.borrow();
assert_eq!(c.write_byte(0, 1), Err(AccessError::AlreadyBorrowed));
assert_eq!(c.read_byte(0), Ok(0)); // many readers are fine
drop(reader);
assert_eq!(c.write_byte(0, 1), Ok(()));

let c = AccountCell::new(vec![5]);
let writer = c.data.borrow_mut();
assert_eq!(c.read_byte(0), Err(AccessError::AlreadyBorrowed));
drop(writer);

let c = AccountCell::new(vec![5]);
assert_eq!(c.write_byte(3, 1), Err(AccessError::OutOfRange));
assert_eq!(c.read_byte(3), Err(AccessError::OutOfRange));
```

#### 0146 `p0146_weak_subscriber_list.rs`: Weak Subscribers (Medium)
- **Cite:** I03.
- **Work:** Event buses and WebSocket subscription managers hold subscribers weakly, so a closed client is cleaned up instead of leaking.
- **Docs:** [Book 15.6](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html), [`Weak`](https://doc.rust-lang.org/std/rc/struct.Weak.html)

```rust
// API
pub struct Subscriber { pub name: String, pub received: RefCell<Vec<u64>> }
impl Subscriber { pub fn new(name: &str) -> Rc<Self> { Rc::new(Self { name: name.into(), received: RefCell::default() }) } }  // given
#[derive(Default)]
pub struct Feed { /* fields in a `remove` region */ }
impl Feed {
    pub fn new() -> Self;
    pub fn subscribe(&mut self, sub: &Rc<Subscriber>);
    pub fn publish(&mut self, slot: u64) -> usize;   // deliver to live subscribers, drop dead ones, return how many received it
    pub fn subscriber_count(&self) -> usize;
}
// Tests
let (a, b) = (Subscriber::new("a"), Subscriber::new("b"));
let mut feed = Feed::new(); feed.subscribe(&a); feed.subscribe(&b);
assert_eq!(feed.publish(1), 2);
assert_eq!((a.received.borrow().clone(), b.received.borrow().clone()), (vec![1], vec![1]));

let a = Subscriber::new("a");
let mut feed = Feed::new(); feed.subscribe(&a);
assert_eq!((Rc::strong_count(&a), Rc::weak_count(&a)), (1, 1)); // the feed does not keep it alive

let (a, b) = (Subscriber::new("a"), Subscriber::new("b"));
let mut feed = Feed::new(); feed.subscribe(&a); feed.subscribe(&b);
drop(b);
assert_eq!(feed.publish(7), 1);
assert_eq!(feed.subscriber_count(), 1);
assert_eq!(*a.received.borrow(), [7]);

let mut feed = Feed::new();
assert_eq!((feed.publish(1), feed.subscriber_count()), (0, 0));
```

#### 0147 `p0147_cow_normalize_only_when_needed.rs`: Allocate Only When Needed (Medium)
- **Cite:** J19B.
- **Work:** Parsers and API layers normalize input on the hot path. With `Cow`, most inputs are already clean and cost no allocation.
- **Docs:** [`Cow`](https://doc.rust-lang.org/std/borrow/enum.Cow.html)

```rust
// API
pub fn normalize_memo(memo: &str) -> Cow<'_, str>;
```

```text
Rules: trim; if the trimmed text contains '\t', '\n' or '\r', return Owned with each of them
replaced by ' '; otherwise return Borrowed(trimmed).
```

```rust
// Tests
assert!(matches!(normalize_memo("hello"), Cow::Borrowed("hello")));
assert!(matches!(normalize_memo("  hi  "), Cow::Borrowed("hi")));

assert_eq!(normalize_memo("a\tb"), "a b");
assert!(matches!(normalize_memo("a\tb"), Cow::Owned(_)));

assert_eq!(normalize_memo(" line1\r\nline2 "), "line1  line2");
assert!(matches!(normalize_memo(""), Cow::Borrowed("")));
```

#### 0148 `p0148_mem_take_pending_queue.rs`: Take the Whole Pending Queue (Easy)
- **Cite:** I03.
- **Work:** Block producers and batchers take every pending item at once and leave an empty queue behind, without cloning and without reallocating.
- **Docs:** [`std::mem::take`](https://doc.rust-lang.org/std/mem/fn.take.html), [`std::mem::replace`](https://doc.rust-lang.org/std/mem/fn.replace.html)

```rust
// API
#[derive(Debug, Default)]
pub struct Mempool { pub pending: Vec<String>, pub batches_taken: u32 }   // given
impl Mempool {
    pub fn take_batch(&mut self) -> Vec<String>;                         // batches_taken += 1 only for a non-empty batch
    pub fn replace_pending(&mut self, txs: Vec<String>) -> Vec<String>;  // returns the old queue
}
// Tests
let mut m = Mempool::default();
m.pending.push("tx1".into()); m.pending.push("tx2".into());
let ptr = m.pending.as_ptr();
let batch = m.take_batch();
assert_eq!(batch, ["tx1", "tx2"]);
assert_eq!(batch.as_ptr(), ptr);
assert!(m.pending.is_empty());
assert_eq!(m.batches_taken, 1);

let mut m = Mempool::default();
assert!(m.take_batch().is_empty());
assert_eq!(m.batches_taken, 0);

let mut m = Mempool::default();
m.pending.push("old".into());
assert_eq!(m.replace_pending(vec!["new".into()]), ["old"]);
assert_eq!((m.pending.clone(), m.batches_taken), (vec!["new".to_string()], 0));
```

#### 0149 `p0149_shared_account_data_refcell.rs`: Shared Account Data and Duplicate Accounts (Hard)
- **Cite:** SEC1D.
- **Work:** Solana's `AccountInfo` shares lamports and data through `Rc<RefCell<..>>`. An attacker can pass the same account twice, so a program must detect aliasing instead of trusting distinct keys.
- **Docs:** [Book 15.5](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html), [`Rc::ptr_eq`](https://doc.rust-lang.org/std/rc/struct.Rc.html#method.ptr_eq)

```rust
// API
pub struct AccountInfo { pub key: u8, pub data: Rc<RefCell<Vec<u8>>> }                       // given
impl AccountInfo {
    pub fn new(key: u8, balance: u64) -> Self { Self { key, data: Rc::new(RefCell::new(balance.to_le_bytes().to_vec())) } }  // given
}
#[derive(Debug, PartialEq)]
pub enum ProgramError { DuplicateAccount, AccountBorrowFailed, InvalidAccountData, InsufficientFunds, ArithmeticOverflow }  // given
pub fn balance_of(acc: &AccountInfo) -> Result<u64, ProgramError>;  // u64 LE in data[0..8]
pub fn transfer(from: &AccountInfo, to: &AccountInfo, amount: u64) -> Result<(), ProgramError>;
```

```text
Rules: check in this order: DuplicateAccount (Rc::ptr_eq on data, NOT the key);
try_borrow_mut on both -> AccountBorrowFailed; data shorter than 8 bytes -> InvalidAccountData;
InsufficientFunds; ArithmeticOverflow. Write only after every check passes. Never panic.
```

```rust
// Tests
let (a, b) = (AccountInfo::new(1, 100), AccountInfo::new(2, 5));
assert_eq!(transfer(&a, &b, 40), Ok(()));
assert_eq!((balance_of(&a), balance_of(&b)), (Ok(60), Ok(45)));

let a = AccountInfo::new(1, 100);
assert_eq!(transfer(&a, &a, 10), Err(ProgramError::DuplicateAccount));

let a = AccountInfo::new(1, 100);
let alias = AccountInfo { key: 9, data: Rc::clone(&a.data) }; // different key, same data
assert_eq!(transfer(&a, &alias, 10), Err(ProgramError::DuplicateAccount));
assert_eq!(balance_of(&a), Ok(100));

let (a, b) = (AccountInfo::new(1, 100), AccountInfo::new(2, 0));
let hold = b.data.borrow();
assert_eq!(transfer(&a, &b, 1), Err(ProgramError::AccountBorrowFailed));
drop(hold);
assert_eq!(balance_of(&a), Ok(100));

let (a, b) = (AccountInfo::new(1, 3), AccountInfo::new(2, u64::MAX));
assert_eq!(transfer(&a, &b, 4), Err(ProgramError::InsufficientFunds));
assert_eq!(transfer(&a, &b, 1), Err(ProgramError::ArithmeticOverflow));

let short = AccountInfo { key: 3, data: Rc::new(RefCell::new(vec![1, 2])) };
assert_eq!(balance_of(&short), Err(ProgramError::InvalidAccountData));
```

#### 0150 `p0150_arena_indices_instead_of_refs.rs`: Indices Instead of References (Hard)
- **Cite:** J19B.
- **Work:** Graphs with cycles (delegations between accounts, order dependencies, entity systems) are stored as `Vec`s plus `Copy` indices instead of references or `Rc<RefCell<..>>`. The layout is compact and cache-friendly.
- **Docs:** [Book 15.6](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html)

```rust
// API
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(pub usize);                                    // given
#[derive(Default)]
pub struct AccountGraph { /* fields in a `remove` region */ }
impl AccountGraph {
    pub fn new() -> Self;
    pub fn add_account(&mut self, name: &str) -> NodeId;        // ids are 0, 1, 2, ...
    pub fn add_delegation(&mut self, from: NodeId, to: NodeId);
    pub fn name(&self, id: NodeId) -> &str;
    pub fn reachable(&self, from: NodeId) -> Vec<NodeId>;       // sorted ascending; never includes `from`
    pub fn has_cycle(&self) -> bool;                            // a self-loop counts
}
```

```text
Rules: ids always come from add_account (guaranteed).
```

```rust
// Tests
let mut g = AccountGraph::new();
let (a, b, c) = (g.add_account("alice"), g.add_account("bob"), g.add_account("carol"));
assert_eq!((a, b, c), (NodeId(0), NodeId(1), NodeId(2)));
assert_eq!(g.name(b), "bob");

let mut g = AccountGraph::new();
let (a, b, c) = (g.add_account("alice"), g.add_account("bob"), g.add_account("carol"));
g.add_delegation(a, b); g.add_delegation(b, c);
assert_eq!(g.reachable(a), [b, c]);
assert!(g.reachable(c).is_empty());
assert!(!g.has_cycle());
g.add_delegation(c, a);
assert!(g.has_cycle());
assert_eq!(g.reachable(b), [a, c]);

let mut g = AccountGraph::new();
let x = g.add_account("x");
g.add_delegation(x, x);
assert!(g.has_cycle());
assert!(g.reachable(x).is_empty());

assert!(!AccountGraph::new().has_cycle());
```

- [ ] **Step 2: Thêm 14 dòng `pub mod` vào `mod.rs`**

- [ ] **Step 3: Generate, red, green, fmt**

```bash
python3 -I tools/generate.py level_02_ownership_memory
cd level_02_ownership_memory
cargo test --lib practice:: 2>&1 | grep "test result"               # expected: FAILED. 0 passed; <all> failed (no abort)
cargo test --lib --quiet solutions:: 2>&1 | grep "test result"
cargo clippy --lib --tests --quiet --message-format=short 2>&1 | grep -E "^src/" || echo "clippy clean"
cargo fmt && cd .. && python3 -I tools/generate.py level_02_ownership_memory
```

Nếu `cargo test --lib practice::` in ra `process didn't exit successfully ... SIGABRT`, nghĩa là có `todo!()` nằm trong một `Drop`, hoặc một bài làm tràn stack. Sửa trước khi đi tiếp.

- [ ] **Step 4: `check.py` (đủ 50 bài)**

Run: `python3 -I tools/check.py level_02_ownership_memory --quick | grep -E "ERROR|WARNING|TOTAL"`
Expected: `TOTAL: 0 errors`

- [ ] **Step 5: Commit** (chỉ khi người dùng đã cho phép)

```bash
git add level_02_ownership_memory
git commit -m "learn_11: level 02 problems 0137-0150 (heap, Drop, Rc/RefCell/Weak, Cow, arenas)" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 8: Kiểm tra cuối Level 02 và đối chiếu với spec

**Files:**
- Modify (nếu check báo lỗi): các file trong `level_02_ownership_memory/`
- Modify: `/Users/user/Desktop/Caramen/README.md` (do `progress.py` sinh)
- Modify: dòng "Trạng thái" trong spec

- [ ] **Step 1: Chạy check đầy đủ (clippy, fmt, practice, link)**

```bash
cargo fmt --manifest-path level_02_ownership_memory/Cargo.toml
python3 -I tools/generate.py level_02_ownership_memory
python3 -I tools/check.py level_02_ownership_memory --links | tail -4
```

Expected:
- `level_02_ownership_memory: 50 problems, all <N> solution tests pass`
- `=> 0 errors, 0 warnings`
- `TOTAL: 0 errors`

Mọi link doc.rust-lang.org phải trả về 200. Nếu link nào hỏng, thay bằng trang mục lục của chương đó.

- [ ] **Step 2: Đối chiếu tên bài với bảng Level 02 của spec**

```bash
diff <(sed -n '/^### Level 02/,/^### Level 03/p' ../docs/superpowers/specs/2026-12-18-job-aligned-rust-curriculum-design.md \
        | grep -oE '^\| 01[0-9]{2} \| [a-z0-9_]+' | sed -E 's/^\| ([0-9]+) \| /p\1_/') \
     <(ls level_02_ownership_memory/src/solutions | grep '^p0' | sed 's/\.rs$//') && echo "names match spec"
```

Expected: `names match spec`

- [ ] **Step 3: Đối chiếu nguồn JD được trích**

```bash
grep -L "## Real-world context" level_02_ownership_memory/src/solutions/p*.rs || true   # expected: no output
grep -ohE '\]\(https://[^)]+\)' level_02_ownership_memory/src/solutions/p*.rs | grep -vE 'doc\.rust-lang\.org' | sort | uniq -c | sort -rn
```

Expected:
- Lệnh đầu không in gì.
- Lệnh sau chỉ liệt kê các URL có trong "Bảng trích dẫn JD" (Upwork, Polygon, Blockchain.com, arc.dev, OKX, Orion, Parry Labs, Intetics, techinterview ×2, Bobby Interview Notes, PaymentEngine, Helius). Không được có URL nào khác.

- [ ] **Step 4: Toàn bộ repo và bảng tiến độ**

```bash
python3 -I tools/check.py --all | tail -3        # expected: TOTAL: 1 errors (only the known level_01 clippy error)
cd /Users/user/Desktop/Caramen && python3 -I learn_11_leetcode_practice/tools/progress.py 2>&1 | grep -E "Ownership|Total"
```

Expected: `| [2. Ownership & Memory Management](…) | 0/50 | … | [0101](…) |` và `| **Total** | **<N>/550** |`

- [ ] **Step 5: Cập nhật trạng thái trong spec**

Trong `docs/superpowers/specs/2026-12-18-job-aligned-rust-curriculum-design.md`, thay dòng `- Trạng thái: …` bằng:

```markdown
- Trạng thái: **giai đoạn 1 xong** (tooling + level 02, 50 bài). Level 03–10 làm theo các plan tiếp theo.
```

- [ ] **Step 6: Commit** (chỉ khi người dùng đã cho phép)

```bash
cd /Users/user/Desktop/Caramen
git add README.md docs/superpowers/specs/2026-12-18-job-aligned-rust-curriculum-design.md learn_11_leetcode_practice/level_02_ownership_memory
git commit -m "learn_11: finish level 02 checks and progress table" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

## Các plan tiếp theo (viết khi bắt đầu từng level)

| Plan | Level | Việc cần chuẩn bị riêng |
|---|---|---|
| 2 | L03 Types, Traits & Domain Modeling | Thêm vào bảng trích dẫn: J14 "make invalid states unrepresentable" |
| 3 | L04 Errors, Collections & Iterators | Bài LeetCode: kiểm `check.py` với index (không dùng bài Premium); bài payment engine 0332–0334 dùng I05 |
| 4 | L05 Concurrency | Test phải tất định (Barrier, channel, không dùng sleep) |
| 5 | L06 Async & Backend | Tra tài liệu mới nhất của Tokio, Axum, tower, serde (Context7) để chốt phiên bản; sửa quy ước "std-only" thành ngoại lệ cho L06; `check.py` chạy được khi có crate (lần build đầu cần mạng) |
| 6 | L07 Blockchain Core | std-only; SHA-256 tự viết phải khớp test vector của NIST |
| 7 | L08 EVM & Solidity | Mở rộng `generate.py`/`check.py` cho `.sol` + `forge test` (forge 1.5.1 ở `~/.foundry/bin`); keccak tự viết phải khớp test vector |
| 8 | L09 Solana | **Hỏi lại người dùng cách chia ở mục 4.4 Q2** (17 bài mini-runtime / 33 bài Anchor + LiteSVM); tra phiên bản Anchor 0.32 và LiteSVM tương thích |
| 9 | L10 Performance & Trading | `unsafe`/FFI chỉ nằm trong level này; benchmark không được làm test chậm hay chập chờn |
