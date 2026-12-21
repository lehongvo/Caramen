#!/usr/bin/env python3
"""Measure your practice progress and update the progress table in the repository README.

A problem counts as SOLVED when every test of your file in `src/practice/` passes.
A problem counts as STARTED when you edited its practice file but not all tests pass yet.
Solidity problems (`solidity/src/practice/*.sol`) run with `forge test`, Anchor and Pinocchio programs
(`anchor/practice/<problem>/`) are built with `cargo build-sbf` and tested, and TypeScript problems
(`ts/src/practice/*.ts`) run with `node --test`; only the starters you edited are run there, because an
untouched starter cannot pass.

Usage (from anywhere):

    python3 -I learn_11_leetcode_practice/tools/progress.py            # run tests, update ../README.md
    python3 -I learn_11_leetcode_practice/tools/progress.py --dry-run  # only print the table
"""

from __future__ import annotations

import datetime
import importlib.util
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent  # learn_11_leetcode_practice
REPO_README = ROOT.parent / "README.md"
START = "<!-- PRACTICE_PROGRESS:START -->"
END = "<!-- PRACTICE_PROGRESS:END -->"

_spec = importlib.util.spec_from_file_location("generate", Path(__file__).resolve().parent / "generate.py")
gen = importlib.util.module_from_spec(_spec)
sys.modules["generate"] = gen
_spec.loader.exec_module(gen)

_spec2 = importlib.util.spec_from_file_location("check", Path(__file__).resolve().parent / "check.py")
chk = importlib.util.module_from_spec(_spec2)
sys.modules["check"] = chk
_spec2.loader.exec_module(chk)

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
    11: "Interview Practice",
    12: "Solana Advanced",
    13: "Solidity Advanced",
    14: "Security & Audit",
}


def bar(done: int, total: int, width: int = 10) -> str:
    if total == 0:
        return "░" * width + "   0%"
    filled = round(width * done / total)
    return "█" * filled + "░" * (width - filled) + f" {round(100 * done / total):3d}%"


TEST_ATTR = re.compile(r"^\s*#\[(?:test|tokio::test(?:\(.*\))?)\]", re.M)


def solidity_progress(level_dir: Path) -> tuple[list[str], list[str], list[str]]:
    """(problems, solved, started) for the Foundry problems of a level; ([], [], []) if it has none."""
    modules = gen.sol_modules(level_dir)
    practice_dir = level_dir / gen.SOL_DIR / "src" / "practice"
    manifest = gen.read_manifest(practice_dir)
    edited = [m for m in modules if gen.is_learner_modified(practice_dir, f"{m}.sol", manifest)]
    if not edited:
        return modules, [], []
    r = subprocess.run([chk.forge_bin(), "test", "--match-path", "src/practice/*"],
                       cwd=level_dir / gen.SOL_DIR, capture_output=True, text=True)
    results = chk.forge_results(r.stdout)
    solved = []
    for m in edited:
        mine = [ok for f, _, ok in results if Path(f).stem == m]
        if mine and all(mine):
            solved.append(m)
    return modules, solved, [m for m in edited if m not in solved]


def anchor_progress(level_dir: Path) -> tuple[list[str], list[str], list[str]]:
    """(problems, solved, started) for the Anchor programs of a level; ([], [], []) if it has none."""
    modules = gen.anchor_modules(level_dir)
    ws = level_dir / gen.ANCHOR_DIR
    practice_dir = ws / "practice"
    manifest = gen.read_manifest(practice_dir)
    edited = [m for m in modules if gen.is_learner_modified(practice_dir, f"{m}/src/lib.rs", manifest)]
    solved = []
    for m in edited:
        build = subprocess.run(["cargo", "build-sbf", "--manifest-path", f"practice/{m}/Cargo.toml"],
                               cwd=ws, capture_output=True, text=True)
        if build.returncode != 0:
            continue
        r = subprocess.run(["cargo", "test", "-p", f"{m}_practice"], cwd=ws, capture_output=True, text=True)
        results = [ok for _, name, ok in chk.cargo_test_results(r.stdout) if name != "test_id"]
        if results and all(results):
            solved.append(m)
    return modules, solved, [m for m in edited if m not in solved]


def ts_progress(level_dir: Path) -> tuple[list[str], list[str], list[str]]:
    """(problems, solved, started) for the TypeScript problems of a level; ([], [], []) if it has none."""
    modules = gen.ts_modules(level_dir)
    ts = level_dir / gen.TS_DIR
    practice_dir = ts / "src" / "practice"
    manifest = gen.read_manifest(practice_dir)
    edited = [m for m in modules if gen.is_learner_modified(practice_dir, f"{m}.ts", manifest)]
    solved = []
    for m in edited:
        if not (ts / "node_modules").exists():
            break
        passed, failed, _ = chk.node_test(ts, f"src/practice/{m}.ts")
        if passed and not failed:
            solved.append(m)
    return modules, solved, [m for m in edited if m not in solved]


def level_progress(level: int) -> dict:
    level_dir = ROOT / chk.LEVELS[level]
    info = {"level": level, "dir": chk.LEVELS[level], "total": 0, "solved": [], "started": [], "next": None, "error": None}
    try:
        modules = gen.read_modules(level_dir)
    except gen.FormatError:
        return info
    info["total"] = len(modules)
    if modules:
        rust_progress(level_dir, modules, info)
    for extra in (solidity_progress, anchor_progress, ts_progress):
        more, more_solved, more_started = extra(level_dir)
        info["total"] += len(more)
        info["solved"] += more_solved
        info["started"] += more_started
        modules = modules + more
    solved = set(info["solved"])
    info["next"] = next((m for m in sorted(modules) if m not in solved), None)
    return info


def rust_progress(level_dir: Path, modules: list[str], info: dict) -> None:
    """Fill info["solved"], info["started"] and info["error"] from the level's Rust practice tests."""
    test_counts = {}
    for m in modules:
        text = (level_dir / "src" / "solutions" / f"{m}.rs").read_text(encoding="utf-8")
        test_counts[m] = len(TEST_ATTR.findall(text))

    practice_dir = level_dir / "src" / "practice"
    manifest = gen.read_manifest(practice_dir)
    edited = {m for m in modules if gen.is_learner_modified(practice_dir, f"{m}.rs", manifest)}

    r = subprocess.run(
        ["cargo", "test", "--lib", "practice::", "--", "--test-threads=8"],
        cwd=level_dir,
        capture_output=True,
        text=True,
    )
    if "could not compile" in r.stderr:
        broken = sorted(set(re.findall(r"src/practice/(p\d{4}_\w+)\.rs", r.stderr)))
        info["error"] = "does not compile" + (f" ({', '.join(b[:5] for b in broken[:3])})" if broken else "")
        info["started"] = sorted(edited)
    else:
        passed: dict[str, int] = {}
        for module, status in re.findall(r"^test practice::(p\d{4}_\w+)::tests::\S+ \.\.\. (ok|FAILED)$", r.stdout, re.M):
            if status == "ok":
                passed[module] = passed.get(module, 0) + 1
        info["solved"] = [m for m in modules if test_counts[m] > 0 and passed.get(m, 0) == test_counts[m]]
        info["started"] = [m for m in modules if m in edited and m not in info["solved"]]


def render(rows: list[dict]) -> str:
    now = datetime.datetime.now().strftime("%Y-%m-%d %H:%M")
    lines = [
        f"_Last updated: {now}. Run `python3 -I learn_11_leetcode_practice/tools/progress.py` to refresh._",
        "",
        "| Level | Solved | Progress | Started | Next problem |",
        "| ----- | ------ | -------- | ------- | ------------ |",
    ]
    total_solved = total_problems = 0
    for row in rows:
        name = f"[{row['level']}. {TITLES[row['level']]}](learn_11_leetcode_practice/{row['dir']}/README.md)"
        if (ROOT / row["dir"] / "PLAN.md").exists():
            name += " (being written)"
        if row["total"] == 0:
            lines.append(f"| {name} | - | not available yet | - | - |")
            continue
        solved, total = len(row["solved"]), row["total"]
        total_solved += solved
        total_problems += total
        started = str(len(row["started"])) if row["started"] else "-"
        if row["error"]:
            nxt = f"⚠️ {row['error']}"
        elif row["next"]:
            m = row["next"]
            nxt = f"[{m[1:5]}](learn_11_leetcode_practice/{row['dir']}/exercises/{m}.md)"
        else:
            nxt = "✅ level complete"
        lines.append(f"| {name} | {solved}/{total} | `{bar(solved, total)}` | {started} | {nxt} |")
    grand_total = sum(chk.PROBLEMS_PER_LEVEL.values())
    lines.append(f"| **Total** | **{total_solved}/{grand_total}** | `{bar(total_solved, grand_total)}` | | |")
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    rows = []
    for level in chk.LEVELS:
        print(f"checking {chk.LEVELS[level]} ...", file=sys.stderr)
        rows.append(level_progress(level))
    table = render(rows)
    print(table)
    if "--dry-run" in argv:
        return 0
    text = REPO_README.read_text(encoding="utf-8")
    if START not in text or END not in text:
        print(f"ERROR: {REPO_README} has no {START} / {END} markers", file=sys.stderr)
        return 1
    head, rest = text.split(START, 1)
    _, tail = rest.split(END, 1)
    REPO_README.write_text(f"{head}{START}\n\n{table}\n\n{END}{tail}", encoding="utf-8")
    print(f"\nUpdated {REPO_README}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
