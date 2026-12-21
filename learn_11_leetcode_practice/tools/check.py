#!/usr/bin/env python3
"""Automated checks for one level (or all levels) of learn_11_leetcode_practice.

Usage (run from the learn_11_leetcode_practice directory):

    python3 -I tools/check.py level_01_basics           # full check of one level
    python3 -I tools/check.py level_01_basics --quick   # skip clippy, rustfmt and practice tests (while authoring)
    python3 -I tools/check.py --all                     # every level + LeetCode problems reused across levels
    add --links to verify that every doc.rust-lang.org link resolves (needs network)

Exit code 0 means no ERRORs (WARNINGs do not fail the check).
"""

from __future__ import annotations

import csv
import importlib.util
import re
import shutil
import subprocess
import sys
import urllib.request
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CACHE = ROOT / "tools" / ".cache" / "leetcode_index.csv"
INDEX_URL = "https://huggingface.co/datasets/kaysss/leetcode-problem-set/raw/main/data.csv"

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
    11: "level_11_interview_prep",
    12: "level_12_solana_advanced",
    13: "level_13_solidity_advanced",
    14: "level_14_security_audit",
}
# Level 1 keeps its original 100 problems; the job-aligned levels 2-14 have 50 each.
PROBLEMS_PER_LEVEL = {1: 100, **{k: 50 for k in range(2, 15)}}

DIFFICULTIES = {"Easy", "Medium", "Hard"}
# LeetCode problems WITHOUT a Rust template (special Node types, node identity, concurrency...).
# They may only be used as "Adapted from".
NO_RUST = {
    116, 117, 133, 138, 141, 142, 160, 237, 426, 429, 430, 558, 559, 589, 590, 708, 1114, 1115, 1116,
    1117, 1195, 1226, 1242, 1279, 1474, 1485, 1490, 1506, 1516, 1522, 1650, 1660, 1586,
}
EXCLUDED_TAGS = {"Database", "Shell", "Concurrency"}
REQUIRED_SECTIONS = ("## Problem", "## Examples", "## Constraints", "## Hints", "## Solution")
# Levels 2-14 are job-aligned: every statement says which job requirement it trains, with a source link.
JOB_SECTION = "## Real-world context"
JOB_LEAD = re.compile(r"\*\*From (?:job descriptions|interviews|security reviews):\*\*")

# Load the generator from the same directory without relying on sys.path (works with python3 -I).
_spec = importlib.util.spec_from_file_location("generate", Path(__file__).resolve().parent / "generate.py")
gen = importlib.util.module_from_spec(_spec)
sys.modules["generate"] = gen  # dataclass needs the module in sys.modules
_spec.loader.exec_module(gen)


class Report:
    def __init__(self, name: str):
        self.name = name
        self.errors: list[str] = []
        self.warnings: list[str] = []

    def err(self, msg: str) -> None:
        self.errors.append(msg)

    def warn(self, msg: str) -> None:
        self.warnings.append(msg)

    def show(self) -> None:
        print(f"\n===== {self.name} =====")
        for m in self.errors:
            print(f"  ERROR: {m}")
        for m in self.warnings:
            print(f"  WARNING: {m}")
        print(f"  => {len(self.errors)} errors, {len(self.warnings)} warnings")


def load_index() -> dict[int, dict]:
    if not CACHE.exists():
        CACHE.parent.mkdir(parents=True, exist_ok=True)
        print(f"Downloading the LeetCode problem index from {INDEX_URL} ...")
        urllib.request.urlretrieve(INDEX_URL, CACHE)
    index = {}
    with CACHE.open(encoding="utf-8") as f:
        for row in csv.DictReader(f):
            try:
                index[int(row["frontendQuestionId"])] = row
            except ValueError:
                continue
    return index


def run(cmd: list[str], cwd: Path) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)


def check_file(path: Path, expected: int, index: dict[int, dict], rep: Report) -> tuple[int | None, int]:
    """Check the format of one solution file. Return (LeetCode number if referenced, number of tests)."""
    text = path.read_text(encoding="utf-8")
    anchor = path.name == "lib.rs"  # an Anchor program: <level>/anchor/solutions/<module>/src/lib.rs
    module = path.parent.parent.name if anchor else path.stem
    name = f"{module}/src/lib.rs" if anchor else path.name
    lc_num = None

    title = gen.TITLE.search(text)
    if not text.startswith("//! # Problem "):
        rep.err(f"{name}: the first line must be '//! # Problem {expected:04d}: <Title>'")
    if not title:
        rep.err(f"{name}: missing title '//! # Problem NNNN: Title'")
    elif int(title.group(1)) != expected:
        rep.err(f"{name}: title says problem {title.group(1)} but the file name says {expected:04d}")

    diff = gen.DIFFICULTY.search(text)
    if not diff or diff.group(1) not in DIFFICULTIES:
        rep.err(f"{name}: '- **Difficulty:**' must be one of {sorted(DIFFICULTIES)}")
    if not gen.TOPICS.search(text):
        rep.err(f"{name}: missing '- **Topics:**'")
    source = gen.SOURCE.search(text)
    if not source:
        rep.err(f"{name}: missing '- **Source:**'")
    else:
        m = gen.LEETCODE_REF.search(source.group(1))
        if "leetcode" in source.group(1).lower() and not m:
            rep.err(f"{name}: Source mentions LeetCode but is not '[LeetCode N. Title](https://leetcode.com/problems/slug/)'")
        if m:
            lc_num = int(m.group("num"))
            row = index.get(lc_num)
            adapted = bool(m.group("adapted"))
            if row is None:
                rep.err(f"{name}: there is no LeetCode problem {lc_num}")
            else:
                if row["titleSlug"] != m.group("slug"):
                    rep.err(f"{name}: LeetCode {lc_num} has slug '{row['titleSlug']}', file says '{m.group('slug')}'")
                if row["title"] != m.group("title"):
                    rep.err(f"{name}: LeetCode {lc_num} is titled '{row['title']}', file says '{m.group('title')}'")
                if row["paidOnly"] == "True":
                    rep.err(f"{name}: LeetCode {lc_num} is Premium (paid only); pick another problem")
                tags = set(re.findall(r"'([^']+)'", row.get("topicTags", "")))
                if tags & EXCLUDED_TAGS and not adapted:
                    rep.err(f"{name}: LeetCode {lc_num} is {tags & EXCLUDED_TAGS} (no Rust); use 'Adapted from'")
                if not tags:
                    rep.warn(f"{name}: LeetCode {lc_num} has no topic tags (maybe a JavaScript/SQL problem); double-check")
                if lc_num in NO_RUST and not adapted:
                    rep.err(f"{name}: LeetCode {lc_num} has no Rust template; write 'Adapted from [LeetCode ...]'")
                if not adapted and diff and row["difficulty"] != diff.group(1):
                    rep.err(f"{name}: LeetCode {lc_num} is '{row['difficulty']}', file says '{diff.group(1)}'")
                # LeetCode "design" problems use their own struct with `fn new(...)` instead of `impl Solution`.
                if not adapted and "impl Solution" not in text and not re.search(r"\bfn new\(", text):
                    rep.warn(f"{name}: a direct LeetCode problem should use `impl Solution` with LeetCode's exact Rust signature")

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
    if "//! ## Solution" in text:
        after = text.split("//! ## Solution", 1)[1]
        if "**Idea:**" not in after:
            rep.err(f"{name}: the Solution section needs '**Idea:**'")
        concepts = {".sol": "**Solidity concepts:**", ".ts": "**TypeScript concepts:**"}.get(path.suffix, "**Rust concepts:**")
        if concepts not in after:
            rep.err(f"{name}: the Solution section needs '{concepts}'")
        if lc_num is not None and "**Complexity:**" not in after:
            rep.err(f"{name}: LeetCode-based problems need '**Complexity:**' in the Solution section")

    solidity = path.suffix == ".sol"
    typescript = path.suffix == ".ts"
    try:
        lang = "solidity" if solidity else "typescript" if typescript else "anchor" if anchor else "rust"
        practice = gen.to_practice(text, name, module, lang)
        if "## Solution" in practice:
            rep.err(f"{name}: the '## Solution' section must be inside a '// @solution-start remove' region")
        code_lines = [d for d in practice.splitlines() if not d.lstrip().startswith("//")]
        stubs = (gen.SOL_TODO_TEXT,) if solidity else (gen.TS_TODO_TEXT,) if typescript else ("todo!(", "unimplemented!(")
        # Code-review problems (level 11) start from working-looking code with planted bugs, not todo!().
        review_task = "//! **Review task:**" in text
        if not review_task and not any(s in d for d in code_lines for s in stubs):
            rep.warn(f"{name}: the starter code has no {stubs[0]}; are the solution regions marked?")
    except gen.FormatError as e:
        rep.err(str(e))

    # Code blocks inside doc comments must be ```text (avoid doctests)
    open_block = False
    for line_no, line in enumerate(text.splitlines(), start=1):
        s = line.strip()
        if s.startswith("//!") or s.startswith("///"):
            inner = s[3:].strip()
            if inner.startswith("```"):
                if not open_block and inner != "```text":
                    rep.err(f"{name}:{line_no}: code blocks in doc comments must open with ```text (found {inner!r})")
                open_block = not open_block
    if open_block:
        rep.err(f"{name}: unclosed ``` block in doc comments")

    # The statement must be English: flag Vietnamese diacritics anywhere in the file.
    vi = re.search(r"[ăâđêôơưĂÂĐÊÔƠƯàáảãạằắẳẵặầấẩẫậèéẻẽẹềếểễệìíỉĩịòóỏõọồốổỗộờớởỡợùúủũụừứửữựỳýỷỹỵ]", text)
    if vi:
        rep.err(f"{name}: contains Vietnamese text ({vi.group(0)!r}); problems must be written in English")

    if solidity:
        tests = len(re.findall(r"^\s*function (?:test|invariant_)\w*\(", text, re.M))
        if not any(gen.SOL_TEST_START.match(line) for line in text.splitlines()):
            rep.err(f"{name}: missing the test contract ('contract XTest is Test')")
        if tests < 3:
            rep.err(f"{name}: needs at least 3 test functions, found {tests}")
        if re.search(r"vm\.expectRevert\(\s*\)", text):
            rep.err(f"{name}: bare vm.expectRevert() also accepts the starter's revert; expect a specific error")
        return lc_num, tests
    if typescript:
        tests = len(re.findall(r"^\s*(?:test|it)\(", text, re.M))
        if not re.search(r"""from "node:test";""", text):
            rep.err(f"{name}: tests must use node:test (import {{ test }} from \"node:test\")")
        if tests < 3:
            rep.err(f"{name}: needs at least 3 tests, found {tests}")
        if re.search(r"\b(?:test|it)\.(?:skip|todo|only)\(", text):
            rep.err(f"{name}: test.skip / test.todo / test.only are not allowed")
        return lc_num, tests
    tests = len(re.findall(r"^\s*#\[(?:test|tokio::test(?:\(.*\))?)\]", text, re.M))
    if "#[cfg(test)]" not in text:
        rep.err(f"{name}: missing the #[cfg(test)] test module")
    if tests < 3:
        rep.err(f"{name}: needs at least 3 tests, found {tests}")
    for m in re.finditer(r"#\[should_panic(.*)\]", text):
        if "expected" not in m.group(1):
            rep.err(f"{name}: #[should_panic] needs expected = \"...\" (otherwise todo!() passes the test)")
    if re.search(r"^\s*#\[ignore", text, re.M):
        rep.err(f"{name}: #[ignore] is not allowed")
    return lc_num, tests


def forge_bin() -> str:
    """`forge` from PATH, else the default Foundry install location."""
    return shutil.which("forge") or str(Path.home() / ".foundry" / "bin" / "forge")


def forge_results(output: str) -> list[tuple[str, str, bool]]:
    """Parse `forge test` output into (file, test name, passed) tuples."""
    results, current = [], ""
    for line in output.splitlines():
        m = re.match(r"^Ran \d+ tests? for (\S+?):\S+", line)
        if m:
            current = m.group(1)
            continue
        # forge 1.11 prints fuzz/unit tests as "name(...)" and invariant tests as a bare "name"
        m = re.match(r"^\[(PASS|FAIL)[^\]]*\] (\w+)(?:\(|\s|$)", line)
        if m:
            results.append((current, m.group(2), m.group(1) == "PASS"))
    return results


def check_solidity(level_dir: Path, modules: list[str], n_tests: int, learner_files: set[str], quick: bool, rep: Report) -> None:
    """Build and test the Foundry project in <level>/solidity: solutions pass, starter tests all fail."""
    sol = level_dir / gen.SOL_DIR
    forge = forge_bin()
    if not (sol / "lib" / "forge-std" / "src" / "Test.sol").exists():
        rep.err(f"{gen.SOL_DIR}/lib/forge-std is missing: run `forge install --no-git foundry-rs/forge-std` inside {gen.SOL_DIR}/")
        return
    r = run([forge, "build", "--force"], sol)
    out = r.stdout + r.stderr
    if r.returncode != 0:
        broken_by_learner = any(f.endswith(".sol") for f in learner_files) and "src/solutions/" not in out.split("Error", 1)[-1][:400]
        (rep.warn if broken_by_learner else rep.err)("forge build failed: " + out[-800:])
        return
    warned = sorted(set(re.findall(r"Warning \(\d+\): [^\n]+\n\s*--> (src/solutions/[^:]+)", out)))
    if warned:
        rep.err(f"solc warnings in solution files: {warned[:5]}")

    r = run([forge, "test", "--match-path", "src/solutions/*"], sol)
    results = forge_results(r.stdout)
    failed = [f"{Path(f).stem}::{t}" for f, t, ok in results if not ok]
    if r.returncode != 0 or failed or not results:
        rep.err(f"forge test (solutions) failed: {failed[:10] or (r.stdout + r.stderr)[-500:]}")
    else:
        print(f"  {level_dir.name}/{gen.SOL_DIR}: {len(modules)} problems, all {len(results)} solution tests pass")
        if len(results) != n_tests:
            rep.warn(f"forge ran {len(results)} solution tests but the files contain {n_tests} test functions")

    if quick:
        return
    r = run([forge, "test", "--match-path", "src/practice/*"], sol)
    results = forge_results(r.stdout)
    passing = [f"{Path(f).stem}::{t}" for f, t, ok in results if ok and Path(f).name not in learner_files]
    if passing:
        rep.err(f"{len(passing)} Solidity starter tests PASS before any work (solution leaked or test checks nothing): {passing[:10]}")
    ran = {Path(f).stem for f, _, _ in results}
    missing = [m for m in modules if m not in ran and f"{m}.sol" not in learner_files]
    if missing:
        rep.err(f"no Solidity starter tests ran for {missing[:5]}")
    r = run([forge, "fmt", "--check", "src/solutions"], sol)
    if r.returncode != 0:
        files = sorted(set(re.findall(r"(src/solutions/\S+?\.sol)", r.stdout + r.stderr)))
        rep.err(f"forge fmt --check is not clean for {files[:5] or 'the solutions'}: run `forge fmt src/solutions` in {gen.SOL_DIR}/")


def cargo_test_results(output: str) -> list[tuple[str, str, bool]]:
    """(package, test name, passed) for every test in `cargo test` output (workspace runs)."""
    results = []
    package = "?"
    for line in output.splitlines():
        m = re.match(r"\s*Running unittests src/lib\.rs \(target/debug/deps/(\w+)-[0-9a-f]+\)", line)
        if m:
            package = m.group(1)
        m = re.match(r"^test (\S+) \.\.\. (ok|FAILED)$", line)
        if m:
            results.append((package, m.group(1), m.group(2) == "ok"))
    return results


def check_anchor(level_dir: Path, modules: list[str], n_tests: int, learner_files: set[str], quick: bool, rep: Report) -> None:
    """Build the Anchor workspace in <level>/anchor (cargo build-sbf) and run the LiteSVM tests: every solution
    test passes and every starter test fails. `test_id` (generated by declare_id!) is ignored."""
    ws = level_dir / gen.ANCHOR_DIR
    learner_pkgs = {f"{n.split('/')[0]}_practice" for n in learner_files if n.endswith("/src/lib.rs")}
    # One program at a time: `--workspace` would also try to build test-utils (host-only) for SBF.
    for group in ("solutions",) if quick else ("solutions", "practice"):
        for m in modules:
            r = run(["cargo", "build-sbf", "--manifest-path", f"{group}/{m}/Cargo.toml"], ws)
            if r.returncode != 0:
                by_learner = group == "practice" and f"{m}_practice" in learner_pkgs
                (rep.warn if by_learner else rep.err)(f"cargo build-sbf failed for {group}/{m}: {(r.stdout + r.stderr)[-600:]}")
                if not by_learner:
                    return
    # cargo prints "Running <binary>" on stderr and the test lines on stdout: merge them to keep the order.
    r = subprocess.run(["cargo", "test", "--no-fail-fast", *[a for m in modules for a in ("-p", m)]], cwd=ws,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    results = [x for x in cargo_test_results(r.stdout) if x[1] != "test_id"]
    failed = [f"{pkg}::{name}" for pkg, name, ok in results if not ok]
    if failed or not results or "error[" in r.stdout:
        errors = [d for d in r.stdout.splitlines() if d.startswith("error")][:10]
        rep.err(f"anchor solution tests failed: {failed[:10]} {errors}")
    else:
        print(f"  {level_dir.name}/{gen.ANCHOR_DIR}: {len(modules)} programs, all {len(results)} solution tests pass")
        if len(results) != n_tests:
            rep.warn(f"cargo test ran {len(results)} anchor solution tests but the files contain {n_tests} #[test]")
    if quick:
        return
    r = subprocess.run(["cargo", "test", "--no-fail-fast", *[a for m in modules for a in ("-p", f"{m}_practice")]],
                       cwd=ws, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    results = [x for x in cargo_test_results(r.stdout) if x[1] != "test_id"]
    passing = [f"{pkg}::{name}" for pkg, name, ok in results if ok and pkg not in learner_pkgs]
    if passing:
        rep.err(f"{len(passing)} Anchor starter tests PASS before any work (solution leaked or test checks nothing): {passing[:10]}")
    ran = {pkg for pkg, _, _ in results}
    missing = [m for m in modules if f"{m}_practice" not in ran and f"{m}_practice" not in learner_pkgs]
    if missing:
        rep.err(f"no Anchor starter tests ran for {missing[:5]}")
    r = run(["cargo", "clippy", "--tests", "--quiet", "--message-format=short", *[a for m in modules for a in ("-p", m)]], ws)
    lints = [d for d in r.stderr.splitlines() if re.match(r"^solutions/.*: (warning|error)", d)]
    if lints:
        rep.err(f"clippy reports {len(lints)} warnings/errors in the Anchor solutions, e.g. {lints[:5]}")
    r = run(["cargo", "fmt", "--check"], ws)
    if r.returncode != 0:
        unformatted = sorted(set(re.findall(r"^Diff in (\S+?\.rs):\d+:", r.stdout, re.M)))
        ours = [f for f in unformatted if not any(f.endswith(f"{n.split('/')[0]}/src/lib.rs") and "/practice/" in f
                                                   for n in learner_files if n.endswith("/src/lib.rs"))]
        if ours or not unformatted:
            rep.err(f"cargo fmt --check is not clean in {gen.ANCHOR_DIR}/: {ours[:5] or r.stdout[:300]}")


def node_test(ts: Path, file: str) -> tuple[int, int, str]:
    """Run one TypeScript test file with node:test; return (passed, failed, output)."""
    r = subprocess.run(["node", "--test", "--test-reporter=tap", file], cwd=ts, stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT, text=True, timeout=600)
    count = lambda key: int(m.group(1)) if (m := re.search(rf"^# {key} (\d+)$", r.stdout, re.M)) else 0
    return count("pass"), count("fail") + count("cancelled"), r.stdout


def check_ts(level_dir: Path, modules: list[str], n_tests: dict[str, int], learner_files: set[str], quick: bool, rep: Report) -> None:
    """Type-check and test the Node project in <level>/ts: every solution test passes, every starter test fails.
    With ts/hardhat.config.ts, the given contracts are compiled first (`npx hardhat build`)."""
    ts = level_dir / gen.TS_DIR
    if not (ts / "node_modules").exists():
        rep.err(f"{gen.TS_DIR}/node_modules is missing: run `npm ci` inside {gen.TS_DIR}/")
        return
    if (ts / "hardhat.config.ts").exists():
        r = run(["npx", "hardhat", "build"], ts)
        if r.returncode != 0:
            rep.err("npx hardhat build failed: " + (r.stdout + r.stderr)[-800:])
            return
    r = run(["npx", "tsc", "--noEmit", "-p", "."], ts)
    if r.returncode != 0:
        errors = [d for d in (r.stdout + r.stderr).splitlines() if "error" in d]
        ours = [d for d in errors if not any(d.startswith(f"src/practice/{f}") for f in learner_files if f.endswith(".ts"))]
        (rep.err if ours else rep.warn)(f"tsc --noEmit reports {len(errors)} errors, e.g. {(ours or errors)[:5]}")
    total = 0
    for m in modules:
        passed, failed, out = node_test(ts, f"src/solutions/{m}.ts")
        total += passed
        if failed or not passed:
            rep.err(f"TypeScript solution tests failed for {m}: {passed} passed, {failed} failed. {out[-600:]}")
        elif passed != n_tests[m]:
            rep.warn(f"{m}: node ran {passed} solution tests but the file contains {n_tests[m]} test( calls")
    print(f"  {level_dir.name}/{gen.TS_DIR}: {len(modules)} problems, {total} solution tests pass")
    if quick:
        return
    for m in modules:
        if f"{m}.ts" in learner_files:
            continue
        passed, failed, out = node_test(ts, f"src/practice/{m}.ts")
        if passed:
            rep.err(f"{passed} TypeScript starter tests of {m} PASS before any work (solution leaked or test checks nothing)")
        if not failed:
            rep.err(f"no TypeScript starter tests ran for {m}: {out[-300:]}")


def check_rust(level: int, level_dir: Path, modules: list[str], total_tests: int, learner_files: set[str],
               quick: bool, rep: Report) -> None:
    """The level's Cargo package: solution tests pass, starter tests fail, clippy and rustfmt are clean."""
    r = run(["cargo", "test", "--lib", "--quiet", "solutions::"], level_dir)
    m = re.search(r"test result: (\w+)\. (\d+) passed; (\d+) failed", r.stdout)
    if r.returncode != 0 or not m:
        compile_errors = [d for d in r.stderr.splitlines() if d.startswith("error")][:10]
        failed = re.findall(r"^\s*(solutions::\S+)$", r.stdout, re.M)[:20]
        rep.err(f"cargo test solutions failed. Compile errors: {compile_errors} Failing tests: {failed}")
    else:
        passed = int(m.group(2))
        if passed != total_tests:
            rep.warn(f"tests run ({passed}) differ from #[test] count ({total_tests})")
        print(f"  {LEVELS[level]}: {len(modules)} problems, all {passed} solution tests pass")

    if not quick:
        # Practice starter code: NO test may pass (a pass means the solution leaked or the test calls nothing)
        r = run(["cargo", "test", "--lib", "practice::", "--", "--test-threads=8"], level_dir)
        if "could not compile" in r.stderr and learner_files:
            rep.warn("src/practice does not compile, probably because of the learner's unfinished code; practice tests skipped")
        elif "could not compile" in r.stderr:
            rep.err("starter code (src/practice) does not compile: " + " | ".join(d for d in r.stderr.splitlines() if d.startswith("error"))[:500])
        else:
            passing = re.findall(r"^test (practice::\S+) \.\.\. ok$", r.stdout, re.M)
            passing = [t for t in passing if f"{t.split('::')[1]}.rs" not in learner_files]
            if passing:
                rep.err(f"{len(passing)} starter-code tests PASS before any work (solution leaked or test calls nothing): {passing[:10]}")
        r = run(["cargo", "clippy", "--lib", "--tests", "--quiet", "--message-format=short"], level_dir)
        lints = [d for d in r.stderr.splitlines() if re.match(r"^src/.*: (warning|error)", d)]
        if lints:
            rep.err(f"clippy reports {len(lints)} warnings/errors, e.g. {lints[:5]}")
        r = run(["cargo", "fmt", "--check"], level_dir)
        if r.returncode != 0:
            unformatted = sorted({Path(p).name for p in re.findall(r"^Diff in (\S+?\.rs):\d+:", r.stdout, re.M)})
            ours = [f for f in unformatted if f not in learner_files]
            if ours or not unformatted:
                rep.err(f"cargo fmt --check is not clean: {ours[:5] or r.stdout[:300]}")


def check_level(level: int, index: dict[int, dict], quick: bool, links: bool) -> tuple[Report, dict[int, list[str]]]:
    level_dir = ROOT / LEVELS[level]
    rep = Report(LEVELS[level])
    lc_used: dict[int, list[str]] = defaultdict(list)
    if not level_dir.exists():
        rep.err("level directory does not exist")
        return rep, lc_used

    first = (level - 1) * 100 + 1
    last = first + PROBLEMS_PER_LEVEL[level] - 1
    try:
        modules = gen.read_modules(level_dir)
    except gen.FormatError as e:
        rep.err(str(e))
        return rep, lc_used

    numbers = [int(m[1:5]) for m in modules]
    if numbers != sorted(numbers):
        rep.err("src/solutions/mod.rs: problems must be listed in increasing order")
    sol_modules = gen.sol_modules(level_dir)  # Solidity problems (level 8 only)
    numbers += [int(m[1:5]) for m in sol_modules]
    anchor_modules = gen.anchor_modules(level_dir)  # Anchor/Pinocchio programs (levels 9, 12, 14)
    numbers += [int(m[1:5]) for m in anchor_modules]
    ts_modules = gen.ts_modules(level_dir)  # TypeScript problems (levels 12, 13)
    numbers += [int(m[1:5]) for m in ts_modules]
    if len(set(numbers)) != len(numbers):
        rep.err("duplicate problem numbers (src/solutions/mod.rs, solidity/src/solutions, anchor/solutions and ts/src/solutions)")
    outside = [n for n in numbers if not first <= n <= last]
    if outside:
        rep.err(f"problems outside {first:04d}-{last:04d}: {outside}")
    missing = sorted(set(range(first, last + 1)) - set(numbers))
    if missing:
        rep.err(f"{len(missing)} problems missing: {', '.join(f'{n:04d}' for n in missing[:20])}{' ...' if len(missing) > 20 else ''}")
    stray = {f.stem for f in (level_dir / "src" / "solutions").glob("p[0-9]*.rs")} - set(modules)
    if stray:
        rep.err(f"solution files not declared in mod.rs: {sorted(stray)}")

    total_tests = 0
    doc_links: set[str] = set()
    for module in modules:
        f = level_dir / "src" / "solutions" / f"{module}.rs"
        if not f.exists():
            rep.err(f"missing file {f.name}")
            continue
        lc_num, n_tests = check_file(f, int(module[1:5]), index, rep)
        total_tests += n_tests
        if lc_num is not None:
            lc_used[lc_num].append(module)
        doc_links |= set(re.findall(r"https://doc\.rust-lang\.org/[^\s)>\]`]+", f.read_text(encoding="utf-8")))
    sol_tests = 0
    for module in sol_modules:
        f = level_dir / gen.SOL_DIR / "src" / "solutions" / f"{module}.sol"
        _, n_tests = check_file(f, int(module[1:5]), index, rep)
        sol_tests += n_tests
        doc_links |= set(re.findall(r"https://doc\.rust-lang\.org/[^\s)>\]`]+", f.read_text(encoding="utf-8")))
    anchor_tests = 0
    for module in anchor_modules:
        f = level_dir / gen.ANCHOR_DIR / "solutions" / module / "src" / "lib.rs"
        _, n_tests = check_file(f, int(module[1:5]), index, rep)
        anchor_tests += n_tests
        doc_links |= set(re.findall(r"https://doc\.rust-lang\.org/[^\s)>\]`]+", f.read_text(encoding="utf-8")))
    ts_tests: dict[str, int] = {}
    for module in ts_modules:
        f = level_dir / gen.TS_DIR / "src" / "solutions" / f"{module}.ts"
        _, ts_tests[module] = check_file(f, int(module[1:5]), index, rep)
        doc_links |= set(re.findall(r"https://doc\.rust-lang\.org/[^\s)>\]`]+", f.read_text(encoding="utf-8")))
    for num, mods in lc_used.items():
        if len(mods) > 1:
            rep.err(f"LeetCode {num} is used more than once in this level: {mods}")

    readme = level_dir / "README.md"
    if not readme.exists():
        rep.err("missing README.md")
    else:
        rtext = readme.read_text(encoding="utf-8")
        if "WRITE_THIS_SECTION" in rtext:
            rep.err("README.md still contains the WRITE_THIS_SECTION placeholder")
        vi = re.search(r"[ăâđêôơưàáảãạằắẳẵặầấẩẫậèéẻẽẹềếểễệìíỉĩịòóỏõọồốổỗộờớởỡợùúủũụừứửữựỳýỷỹỵ]", rtext)
        if vi:
            rep.err("README.md contains Vietnamese text; write it in English")
        try:
            if gen.updated_readme(level_dir) != rtext:
                rep.err("the README problem table is stale; run tools/generate.py")
        except gen.FormatError as e:
            rep.err(str(e))

    practice_dir = level_dir / "src" / "practice"
    sol_practice_dir = level_dir / gen.SOL_DIR / "src" / "practice"
    learner_files: set[str] = set()
    try:
        practice, markdown = gen.generate(level_dir)
        sol_practice, sol_markdown = gen.generate_solidity(level_dir)
        anchor_practice, anchor_markdown = gen.generate_anchor(level_dir)
        ts_practice, ts_markdown = gen.generate_ts(level_dir)
        targets = [(practice_dir, practice, "rs")] if practice else []
        targets += [(level_dir / "exercises", {**markdown, **sol_markdown, **anchor_markdown, **ts_markdown}, "md")]
        if sol_practice:
            targets.append((sol_practice_dir, sol_practice, "sol"))
        if anchor_practice:
            targets.append((level_dir / gen.ANCHOR_DIR / "practice", anchor_practice, "anchor"))
        if ts_practice:
            targets.append((level_dir / gen.TS_DIR / "src" / "practice", ts_practice, "ts"))
        for sub, expected_files, ext in targets:
            stale = [n for n, c in expected_files.items() if not (sub / n).exists() or (sub / n).read_text(encoding="utf-8") != c]
            if ext in ("rs", "sol", "anchor", "ts"):
                manifest = gen.read_manifest(sub)
                edited = {n for n in stale if n != "mod.rs" and gen.is_learner_modified(sub, n, manifest)}
                learner_files |= edited
                stale = [n for n in stale if n not in edited]
                if edited:
                    rep.warn(f"{len(edited)} practice files in {sub.relative_to(level_dir)} contain the learner's own code "
                             "and were not checked against the generator")
            if stale:
                rep.err(f"{len(stale)} files in {sub.relative_to(level_dir)} are not regenerated (e.g. {stale[:3]}); run tools/generate.py --force")
            globs = gen.ANCHOR_PRACTICE_GLOBS if ext == "anchor" else (f"p[0-9]*.{ext}",)
            extra = [f.relative_to(sub).as_posix() for g in globs for f in sub.glob(g)
                     if f.relative_to(sub).as_posix() not in expected_files]
            if extra:
                rep.err(f"extra files in {sub.relative_to(level_dir)}: {extra[:5]}")
    except gen.FormatError as e:
        rep.err(str(e))

    if gen.has_rust(level_dir):
        check_rust(level, level_dir, modules, total_tests, learner_files, quick, rep)
    if sol_modules:
        check_solidity(level_dir, sol_modules, sol_tests, learner_files, quick, rep)
    if anchor_modules:
        check_anchor(level_dir, anchor_modules, anchor_tests, learner_files, quick, rep)
    if ts_modules:  # after Anchor: level-12 TypeScript tests load programs from anchor/target/deploy
        check_ts(level_dir, ts_modules, ts_tests, learner_files, quick, rep)

    if links:
        for url in sorted(doc_links):
            base = url.split("#", 1)[0]
            try:
                req = urllib.request.Request(base, method="HEAD", headers={"User-Agent": "learn-rust-checker"})
                with urllib.request.urlopen(req, timeout=20) as resp:
                    if resp.status != 200:
                        rep.err(f"link {url} returned {resp.status}")
            except Exception as e:  # noqa: BLE001
                rep.err(f"broken link {url}: {e}")
    return rep, lc_used


def main(argv: list[str]) -> int:
    quick, links, all_levels = "--quick" in argv, "--links" in argv, "--all" in argv
    args = [a for a in argv if not a.startswith("--")]
    index = load_index()
    if all_levels:
        targets = [k for k, v in LEVELS.items() if (ROOT / v).exists()]
        not_created = [v for k, v in LEVELS.items() if k not in targets]
        if not_created:
            print(f"Not created yet, skipped: {', '.join(not_created)}")
    elif len(args) == 1:
        name = Path(args[0]).resolve().name
        targets = [k for k, v in LEVELS.items() if v == name]
        if not targets:
            print(f"Unknown level '{name}'. Levels: {list(LEVELS.values())}")
            return 2
    else:
        print(__doc__)
        return 2

    total_errors = 0
    lc_all: dict[int, list[str]] = defaultdict(list)
    for level in targets:
        rep, lc_used = check_level(level, index, quick, links)
        rep.show()
        total_errors += len(rep.errors)
        for num, mods in lc_used.items():
            lc_all[num] += [f"{LEVELS[level]}/{m}" for m in mods]

    if all_levels:
        shared = {n: ms for n, ms in lc_all.items() if len({m.split('/')[0] for m in ms}) > 1}
        print(f"\n===== LeetCode problems used in more than one level: {len(shared)} =====")
        for n, ms in sorted(shared.items()):
            print(f"  LeetCode {n}: {ms}")
        print(f"\nDistinct LeetCode problems: {len(lc_all)}")
    print(f"\nTOTAL: {total_errors} errors")
    return 1 if total_errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
