#!/usr/bin/env python3
"""Generate Markdown exercises, practice starter code and the README table from solution files.

For every level, `src/solutions/pNNNN_name.rs` is the SINGLE SOURCE OF TRUTH. This tool generates:

    exercises/pNNNN_name.md     the exercise: statement, examples, hints, starter code, tests, answer (collapsed)
    src/practice/pNNNN_name.rs  starter code where the learner writes a solution and runs the tests
    README.md                   the problem table (between the two PROBLEM_TABLE markers)

Solution code is marked with a pair of comments:

    // @solution-start              -> in the starter code the whole region becomes `todo!("...")`
    // @solution-start remove       -> the whole region is removed
    // @solution-start replace: X   -> the whole region becomes the line `X`
    ...
    // @solution-end

Solidity problems (level 8) live in `solidity/src/solutions/pNNNN_name.sol` inside the level directory, use
the same `//!` statement lines and markers, and generate `solidity/src/practice/pNNNN_name.sol` (a plain
`// @solution-start` region becomes `revert("Write your solution here");`) plus `exercises/pNNNN_name.md`.
Their tests are the contracts after the first `contract X is ... Test` line, run with `forge test`.

Anchor problems (level 9) are Solana programs in the Cargo workspace `anchor/` of the level directory:
`anchor/solutions/pNNNN_name/src/lib.rs` (statement, program and LiteSVM tests) with its `Cargo.toml`. They
generate `anchor/practice/pNNNN_name/` (same files; the package is renamed `pNNNN_name_practice`) plus
`exercises/pNNNN_name.md`. Build with `cargo build-sbf`, test with `cargo test -p <package>` inside `anchor/`.
Pinocchio programs (levels 12 and 14) live in the same workspace and use the same layout.

TypeScript problems (levels 12 and 13) live in the Node project `ts/` of the level directory:
`ts/src/solutions/pNNNN_name.ts` (statement in `//!` lines, code, then `node:test` tests) generates
`ts/src/practice/pNNNN_name.ts` (a plain `// @solution-start` region becomes
`throw new Error("Write your solution here");`) plus `exercises/pNNNN_name.md`. Run one file with
`node --test src/practice/pNNNN_name.ts` inside `ts/`; when `ts/hardhat.config.ts` exists, run
`npx hardhat build` first so the given contracts in `ts/contracts/` are compiled.

Usage (run from the learn_11_leetcode_practice directory):

    python3 -I tools/generate.py level_01_basics            # refresh exercises/, src/practice/ and the README table
    python3 -I tools/generate.py level_01_basics --force    # same (kept for compatibility)
    python3 -I tools/generate.py level_01_basics --reset-practice   # ALSO discard your own code in src/practice/

Your work is safe: src/practice/.generated records a hash of every generated starter file. A starter file is
only rewritten while it is still exactly what the tool generated; files you edited are kept (unless you pass
--reset-practice).
"""

from __future__ import annotations

import hashlib
import re
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path

START = re.compile(r"^(?P<indent>[ \t]*)// @solution-start(?:[ \t]+(?P<mode>remove|replace:)(?P<text>.*?))?[ \t]*$")
END = re.compile(r"^[ \t]*// @solution-end[ \t]*$")
MOD_LINE = re.compile(r"^pub mod (p\d{4}_[a-z0-9_]+);\s*$")
TODO_TEXT = 'todo!("Write your solution here")'
SOL_TODO_TEXT = 'revert("Write your solution here");'
SOL_DIR = "solidity"  # Foundry project inside a level directory (level 8)
SOL_TEST_START = re.compile(r"^contract \w+ is [^{]*\bTest\b")
ANCHOR_DIR = "anchor"  # Cargo workspace of Anchor programs inside a level directory (level 9)
ANCHOR_PRACTICE_GLOBS = ("p[0-9]*/src/lib.rs", "p[0-9]*/Cargo.toml")
TS_DIR = "ts"  # Node project of TypeScript problems inside a level directory (levels 12 and 13)
TS_TODO_TEXT = 'throw new Error("Write your solution here");'
TS_TEST_START = re.compile(r"^(?:describe|test)\(")

TITLE = re.compile(r"^//! # Problem (\d{4}): (.+?)\s*$", re.M)
DIFFICULTY = re.compile(r"^//! - \*\*Difficulty:\*\* (.+?)\s*$", re.M)
TOPICS = re.compile(r"^//! - \*\*Topics:\*\* (.+?)\s*$", re.M)
SOURCE = re.compile(r"^//! - \*\*Source:\*\* (.+?)\s*$", re.M)
LEETCODE_REF = re.compile(
    r"(?P<adapted>Adapted from )?\[LeetCode (?P<num>\d+)\. (?P<title>[^\]]+)\]\(https://leetcode\.com/problems/(?P<slug>[a-z0-9-]+)/\)"
)

TABLE_START = "<!-- PROBLEM_TABLE:START -->"
TABLE_END = "<!-- PROBLEM_TABLE:END -->"
PRACTICE_HEADER_LINES = 6  # number of comment lines this tool puts at the top of each practice file
MANIFEST = ".generated"  # in src/practice: one '<sha256> <file name>' line per generated file


class FormatError(Exception):
    """A formatting problem in a solution file."""


@dataclass
class ProblemInfo:
    number: int
    title: str
    difficulty: str
    topics: str
    source: str
    module: str


# ---------------------------------------------------------------- practice starter code (src/practice)


def to_practice(content: str, file_name: str, module: str, lang: str = "rust") -> str:
    """Strip the marked solution regions and return the starter code (before rustfmt)."""
    todo_text = {"solidity": SOL_TODO_TEXT, "typescript": TS_TODO_TEXT}.get(lang, TODO_TEXT)
    out: list[str] = []
    inside = False
    start_line = 0
    for line_no, line in enumerate(content.splitlines(), start=1):
        m = START.match(line)
        if m:
            if inside:
                raise FormatError(f"{file_name}:{line_no}: @solution-start nested inside the region opened at line {start_line}")
            inside, start_line = True, line_no
            mode, indent = m.group("mode"), m.group("indent")
            if mode is None:
                out.append(f"{indent}{todo_text}")
            elif mode == "replace:":
                text = (m.group("text") or "").strip()
                if not text:
                    raise FormatError(f"{file_name}:{line_no}: 'replace:' needs replacement code")
                out.append(f"{indent}{text}")
            continue
        if END.match(line):
            if not inside:
                raise FormatError(f"{file_name}:{line_no}: @solution-end without a matching @solution-start")
            inside = False
            continue
        if "@solution" in line:
            raise FormatError(f"{file_name}:{line_no}: malformed marker line: {line.strip()!r}")
        if not inside:
            out.append(line)
    if inside:
        raise FormatError(f"{file_name}:{start_line}: @solution-start is never closed with @solution-end")

    number = module[1:5]
    if lang == "solidity":
        header = [
            "// ==================================================================",
            f"// PRACTICE {number}: replace every `{SOL_TODO_TEXT}` with your code; keep the tests unchanged.",
            f"// Full problem statement: exercises/{module}.md (in the level directory)",
            f"// Run the tests (inside solidity/): forge test --match-path src/practice/{module}.sol",
            "// ==================================================================",
        ]
    elif lang == "typescript":
        header = [
            "// ==================================================================",
            f"// PRACTICE {number}: replace every `throw new Error(...)` stub with your code; keep the tests unchanged.",
            f"// Full problem statement: exercises/{module}.md (in the level directory)",
            f"// Run the tests (inside {TS_DIR}/): node --test src/practice/{module}.ts",
            "// ==================================================================",
        ]
    elif lang == "anchor":
        header = [
            "// ==================================================================",
            f"// PRACTICE {number}: replace every `todo!(...)` with your code; keep the tests unchanged.",
            f"// Full problem statement: exercises/{module}.md (in the level directory)",
            f"// Build, then test (inside {ANCHOR_DIR}/): cargo build-sbf --manifest-path practice/{module}/Cargo.toml"
            f" && cargo test -p {module}_practice",
            "// ==================================================================",
        ]
    else:
        header = [
            "// ==================================================================",
            f"// PRACTICE {number}: replace every `todo!(...)` with your code; keep the tests unchanged.",
            f"// Full problem statement: exercises/{module}.md",
            f"// Run the tests:          cargo test practice::p{number}",
            "// ==================================================================",
        ]
    assert len(header) + 1 == PRACTICE_HEADER_LINES
    return "\n".join(header + [""] + out) + "\n"


# ---------------------------------------------------------------- Markdown exercise (exercises/*.md)


def _trim(lines: list[str]) -> list[str]:
    while lines and not lines[0].strip():
        lines = lines[1:]
    while lines and not lines[-1].strip():
        lines = lines[:-1]
    return lines


def _split_doc_and_code(content: str, lang: str = "rust") -> tuple[list[str], list[str], list[str]]:
    """Return (markdown doc lines, code lines before the tests, test code lines). Marker lines are dropped.

    Rust tests start at `#[cfg(test)]`; Solidity tests start at the first `contract X is ... Test` line.
    """
    doc, code = [], []
    for line in content.splitlines():
        s = line.lstrip()
        if s.startswith("//!"):
            rest = s[3:]
            doc.append(rest[1:] if rest.startswith(" ") else rest)
        elif START.match(line) or END.match(line):
            continue
        else:
            code.append(line)
    if lang == "solidity":
        test_at = next((i for i, d in enumerate(code) if SOL_TEST_START.match(d)), len(code))
    elif lang == "typescript":
        test_at = next((i for i, d in enumerate(code) if TS_TEST_START.match(d)), len(code))
    else:
        test_at = next((i for i, d in enumerate(code) if d.strip() == "#[cfg(test)]"), len(code))
    return doc, _trim(code[:test_at]), _trim(code[test_at:])


def to_markdown(solution: str, practice: str, module: str, lang: str = "rust") -> str:
    doc, solution_code, test_code = _split_doc_and_code(solution, lang)
    if "## Solution" in doc:
        i = doc.index("## Solution")
        statement, explanation = _trim(doc[:i]), _trim(doc[i + 1 :])
    else:
        statement, explanation = _trim(doc), []
    practice_lines = practice.splitlines()[PRACTICE_HEADER_LINES:]
    _, starter_code, _ = _split_doc_and_code("\n".join(practice_lines), lang)
    number = module[1:5]
    if lang == "solidity":
        fence, solution_path = "solidity", f"{SOL_DIR}/src/solutions/{module}.sol"
        how = [f"Write your code in [`{SOL_DIR}/src/practice/{module}.sol`](../{SOL_DIR}/src/practice/{module}.sol) "
               f"(replace every `{SOL_TODO_TEXT}`, keep the tests unchanged), then run:",
               "", "```bash", f"cd {SOL_DIR}", f"forge test --match-path src/practice/{module}.sol -vv", "```"]
    elif lang == "typescript":
        fence, solution_path = "ts", f"{TS_DIR}/src/solutions/{module}.ts"
        how = [f"Write your code in [`{TS_DIR}/src/practice/{module}.ts`](../{TS_DIR}/src/practice/{module}.ts) "
               f"(replace every `{TS_TODO_TEXT}`, keep the tests unchanged), then run:",
               "", "```bash", f"cd {TS_DIR}", f"node --test src/practice/{module}.ts", "```"]
    elif lang == "anchor":
        fence, solution_path = "rust", f"{ANCHOR_DIR}/solutions/{module}/src/lib.rs"
        how = [f"Write your code in [`{ANCHOR_DIR}/practice/{module}/src/lib.rs`](../{ANCHOR_DIR}/practice/{module}/src/lib.rs) "
               "(replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:",
               "", "```bash", f"cd {ANCHOR_DIR}", f"cargo build-sbf --manifest-path practice/{module}/Cargo.toml",
               f"cargo test -p {module}_practice", "```"]
    else:
        fence, solution_path = "rust", f"src/solutions/{module}.rs"
        how = [f"Write your code in [`src/practice/{module}.rs`](../src/practice/{module}.rs) "
               "(replace every `todo!(...)`, keep the tests unchanged), then run:",
               "", "```bash", f"cargo test practice::p{number}", "```"]

    md: list[str] = []
    md += statement
    md += [
        "",
        "## Starter code",
        "",
        *how,
        "",
        f"```{fence}",
        *starter_code,
        "```",
        "",
        "## Tests",
        "",
        "<details>",
        "<summary>Show the tests used to check your solution</summary>",
        "",
        f"```{fence}",
        *test_code,
        "```",
        "",
        "</details>",
        "",
        "## Answer",
        "",
        "<details>",
        "<summary>Show the answer</summary>",
        "",
        *explanation,
        "",
        f"```{fence}",
        *solution_code,
        "```",
        "",
        f"Full tested solution: [`{solution_path}`](../{solution_path})",
        "",
        "</details>",
    ]
    return "\n".join(md) + "\n"


# ---------------------------------------------------------------- module list + README


def has_rust(level_dir: Path) -> bool:
    """False for a level without a Cargo package (level 13 has only Solidity and TypeScript problems)."""
    return (level_dir / "Cargo.toml").exists()


def read_modules(level_dir: Path) -> list[str]:
    if not has_rust(level_dir):
        return []
    mod_rs = level_dir / "src" / "solutions" / "mod.rs"
    if not mod_rs.exists():
        raise FormatError(f"missing {mod_rs}")
    modules = []
    for line in mod_rs.read_text(encoding="utf-8").splitlines():
        m = MOD_LINE.match(line)
        if m:
            modules.append(m.group(1))
    return modules


def practice_mod_rs(modules: list[str]) -> str:
    lines = [
        "//! Practice starter code for this level. One file per problem: read the statement in `exercises/`,",
        "//! replace `todo!(...)` with your code, then run `cargo test practice::pNNNN`.",
        "",
    ]
    lines += [f"pub mod {m};" for m in modules]
    return "\n".join(lines) + "\n"


def rustfmt(files: list[Path], edition: str = "2024") -> None:
    for i in range(0, len(files), 100):
        r = subprocess.run(["rustfmt", "--edition", edition, *[str(f) for f in files[i : i + 100]]], capture_output=True, text=True)
        if r.returncode != 0:
            raise FormatError("rustfmt failed:\n" + r.stderr)


def generate(level_dir: Path) -> tuple[dict[str, str], dict[str, str]]:
    """Return ({file name in src/practice: content}, {file name in exercises: markdown})."""
    if not has_rust(level_dir):
        return {}, {}
    modules = read_modules(level_dir)
    practice: dict[str, str] = {"mod.rs": practice_mod_rs(modules)}
    markdown: dict[str, str] = {}
    with tempfile.TemporaryDirectory() as tmp:
        tmp_dir = Path(tmp)
        files = []
        for module in modules:
            src = level_dir / "src" / "solutions" / f"{module}.rs"
            if not src.exists():
                raise FormatError(f"mod.rs declares {module} but {src} does not exist")
            dst = tmp_dir / f"{module}.rs"
            dst.write_text(to_practice(src.read_text(encoding="utf-8"), str(src), module), encoding="utf-8")
            files.append(dst)
        rustfmt(files)
        for module in modules:
            text = (tmp_dir / f"{module}.rs").read_text(encoding="utf-8")
            practice[f"{module}.rs"] = text
            solution = (level_dir / "src" / "solutions" / f"{module}.rs").read_text(encoding="utf-8")
            markdown[f"{module}.md"] = to_markdown(solution, text, module)
    return practice, markdown


def sol_modules(level_dir: Path) -> list[str]:
    """Solidity problems of a level (file stems in solidity/src/solutions), in order; [] if none."""
    return sorted(f.stem for f in (level_dir / SOL_DIR / "src" / "solutions").glob("p[0-9]*.sol"))


def generate_solidity(level_dir: Path) -> tuple[dict[str, str], dict[str, str]]:
    """Return ({file name in solidity/src/practice: content}, {file name in exercises: markdown})."""
    practice: dict[str, str] = {}
    markdown: dict[str, str] = {}
    for module in sol_modules(level_dir):
        src = level_dir / SOL_DIR / "src" / "solutions" / f"{module}.sol"
        solution = src.read_text(encoding="utf-8")
        text = to_practice(solution, str(src), module, "solidity")
        practice[f"{module}.sol"] = text
        markdown[f"{module}.md"] = to_markdown(solution, text, module, "solidity")
    return practice, markdown


def anchor_modules(level_dir: Path) -> list[str]:
    """Anchor problems of a level (directory names in anchor/solutions), in order; [] if none."""
    return sorted(d.parent.parent.name for d in (level_dir / ANCHOR_DIR / "solutions").glob("p[0-9]*/src/lib.rs"))


def practice_cargo_toml(text: str, module: str, path: str) -> str:
    """The solution package's Cargo.toml with the package renamed to `<module>_practice`."""
    old = f'name = "{module}"'
    if text.count(old) != 1:
        raise FormatError(f"{path}: the [package] section must contain exactly one line `{old}`")
    return text.replace(old, f'name = "{module}_practice"')


def generate_anchor(level_dir: Path) -> tuple[dict[str, str], dict[str, str]]:
    """Return ({path in anchor/practice: content}, {file name in exercises: markdown})."""
    practice: dict[str, str] = {}
    markdown: dict[str, str] = {}
    modules = anchor_modules(level_dir)
    with tempfile.TemporaryDirectory() as tmp:
        tmp_dir = Path(tmp)
        files = []
        for module in modules:
            src = level_dir / ANCHOR_DIR / "solutions" / module / "src" / "lib.rs"
            dst = tmp_dir / f"{module}.rs"
            dst.write_text(to_practice(src.read_text(encoding="utf-8"), str(src), module, "anchor"), encoding="utf-8")
            files.append(dst)
        if files:
            rustfmt(files, "2021")
        for module in modules:
            sol_dir = level_dir / ANCHOR_DIR / "solutions" / module
            text = (tmp_dir / f"{module}.rs").read_text(encoding="utf-8")
            cargo = (sol_dir / "Cargo.toml").read_text(encoding="utf-8")
            practice[f"{module}/Cargo.toml"] = practice_cargo_toml(cargo, module, str(sol_dir / "Cargo.toml"))
            practice[f"{module}/src/lib.rs"] = text
            solution = (sol_dir / "src" / "lib.rs").read_text(encoding="utf-8")
            markdown[f"{module}.md"] = to_markdown(solution, text, module, "anchor")
    return practice, markdown


def ts_modules(level_dir: Path) -> list[str]:
    """TypeScript problems of a level (file stems in ts/src/solutions), in order; [] if none."""
    return sorted(f.stem for f in (level_dir / TS_DIR / "src" / "solutions").glob("p[0-9]*.ts"))


def generate_ts(level_dir: Path) -> tuple[dict[str, str], dict[str, str]]:
    """Return ({file name in ts/src/practice: content}, {file name in exercises: markdown})."""
    practice: dict[str, str] = {}
    markdown: dict[str, str] = {}
    for module in ts_modules(level_dir):
        src = level_dir / TS_DIR / "src" / "solutions" / f"{module}.ts"
        solution = src.read_text(encoding="utf-8")
        text = to_practice(solution, str(src), module, "typescript")
        practice[f"{module}.ts"] = text
        markdown[f"{module}.md"] = to_markdown(solution, text, module, "typescript")
    return practice, markdown


def join_wrapped_metadata(text: str) -> str:
    """Join metadata lines such as Topics that continue on indented `//!   ` lines."""
    return re.sub(r"(^//! - \*\*(?:Topics|Source):\*\*[^\n]*(?:\n//!   [^\n]*)+)",
                  lambda m: re.sub(r"\n//!\s+", " ", m.group(1)), text, flags=re.M)


def read_problem_info(level_dir: Path) -> list[ProblemInfo]:
    out = []
    files = [(level_dir / "src" / "solutions" / f"{m}.rs", m) for m in read_modules(level_dir)]
    files += [(level_dir / SOL_DIR / "src" / "solutions" / f"{m}.sol", m) for m in sol_modules(level_dir)]
    files += [(level_dir / ANCHOR_DIR / "solutions" / m / "src" / "lib.rs", m) for m in anchor_modules(level_dir)]
    files += [(level_dir / TS_DIR / "src" / "solutions" / f"{m}.ts", m) for m in ts_modules(level_dir)]
    for f, module in files:
        text = join_wrapped_metadata(f.read_text(encoding="utf-8"))
        t, d, tp, s = TITLE.search(text), DIFFICULTY.search(text), TOPICS.search(text), SOURCE.search(text)
        if not (t and d and tp and s):
            raise FormatError(f"{f}: missing a well-formed Problem title / Difficulty / Topics / Source line")
        out.append(ProblemInfo(int(t.group(1)), t.group(2), d.group(1), tp.group(1), s.group(1), module))
    return sorted(out, key=lambda p: p.number)


def problem_table(problems: list[ProblemInfo]) -> str:
    lines = [
        "| # | Problem | Difficulty | Topics | Source |",
        "| --- | ------- | ---------- | ------ | ------ |",
    ]
    for p in problems:
        m = LEETCODE_REF.search(p.source)
        if m:
            label = "Adapted from LC" if m.group("adapted") else "LC"
            source = f"[{label} {m.group('num')}](https://leetcode.com/problems/{m.group('slug')}/)"
        else:
            source = "Original"
        title = p.title.replace("|", "\\|")
        topics = p.topics.replace("|", "\\|")
        lines.append(f"| {p.number:04d} | [{title}](exercises/{p.module}.md) | {p.difficulty} | {topics} | {source} |")
    return "\n".join(lines)


def updated_readme(level_dir: Path) -> str:
    readme = level_dir / "README.md"
    text = readme.read_text(encoding="utf-8")
    if TABLE_START not in text or TABLE_END not in text:
        raise FormatError(f"{readme}: missing the {TABLE_START} / {TABLE_END} markers")
    head, rest = text.split(TABLE_START, 1)
    _, tail = rest.split(TABLE_END, 1)
    return f"{head}{TABLE_START}\n\n{problem_table(read_problem_info(level_dir))}\n\n{TABLE_END}{tail}"


# ---------------------------------------------------------------- practice manifest (protects learner work)


def sha256(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def read_manifest(practice_dir: Path) -> dict[str, str] | None:
    f = practice_dir / MANIFEST
    if not f.exists():
        return None
    out = {}
    for line in f.read_text(encoding="utf-8").splitlines():
        if line.strip():
            digest, name = line.split(None, 1)
            out[name.strip()] = digest
    return out


def is_learner_modified(practice_dir: Path, name: str, manifest: dict[str, str] | None) -> bool:
    """True if the learner edited this practice file after the tool generated it."""
    dst = practice_dir / name
    if manifest is None or not dst.exists():
        return False
    return manifest.get(name) != sha256(dst.read_text(encoding="utf-8"))


def write_practice(practice_dir: Path, files: dict[str, str], reset: bool, ext: str = "rs",
                   patterns: tuple[str, ...] = ()) -> tuple[int, int, int]:
    """Write starter files, keeping every file the learner has edited (unless reset).

    Names may contain `/` (Anchor packages); `patterns` are the globs of generated files that may be removed
    (default: `p[0-9]*.<ext>`).
    """
    practice_dir.mkdir(parents=True, exist_ok=True)
    manifest = read_manifest(practice_dir)
    new_manifest: dict[str, str] = {}
    written = kept = removed = 0
    for name, text in files.items():
        dst = practice_dir / name
        current = dst.read_text(encoding="utf-8") if dst.exists() else None
        if current == text:
            new_manifest[name] = sha256(text)
            continue
        if current is None or name == "mod.rs" or reset or not is_learner_modified(practice_dir, name, manifest):
            dst.parent.mkdir(parents=True, exist_ok=True)
            dst.write_text(text, encoding="utf-8")
            new_manifest[name] = sha256(text)
            written += 1
        else:
            kept += 1
            if manifest and name in manifest:
                new_manifest[name] = manifest[name]  # still marked as "edited by the learner"
    for pattern in patterns or (f"p[0-9]*.{ext}",):
        for f in practice_dir.glob(pattern):
            name = f.relative_to(practice_dir).as_posix()
            if name not in files and (reset or not is_learner_modified(practice_dir, name, manifest)):
                f.unlink()
                removed += 1
    (practice_dir / MANIFEST).write_text("".join(f"{h} {n}\n" for n, h in sorted(new_manifest.items())), encoding="utf-8")
    return written, kept, removed


# ---------------------------------------------------------------- main


def write_dir(directory: Path, files: dict[str, str], always: bool) -> tuple[int, int, int]:
    directory.mkdir(parents=True, exist_ok=True)
    written = kept = removed = 0
    for name, text in files.items():
        dst = directory / name
        if dst.exists() and not always and name != "mod.rs":
            kept += 1
            continue
        if not dst.exists() or dst.read_text(encoding="utf-8") != text:
            dst.write_text(text, encoding="utf-8")
            written += 1
    if always:
        for f in directory.glob("p[0-9]*.*"):
            if f.name not in files:
                f.unlink()
                removed += 1
    return written, kept, removed


def main(argv: list[str]) -> int:
    args = [a for a in argv if not a.startswith("--")]
    reset = "--reset-practice" in argv
    if len(args) != 1:
        print(__doc__)
        return 2
    level_dir = Path(args[0]).resolve()
    try:
        practice, markdown = generate(level_dir)
        sol_practice, sol_markdown = generate_solidity(level_dir)
        anchor_practice, anchor_markdown = generate_anchor(level_dir)
        ts_practice, ts_markdown = generate_ts(level_dir)
        readme = updated_readme(level_dir)
    except FormatError as e:
        print(f"ERROR: {e}", file=sys.stderr)
        return 1
    a = write_practice(level_dir / "src" / "practice", practice, reset) if practice else (0, 0, 0)
    b = write_dir(level_dir / "exercises", {**markdown, **sol_markdown, **anchor_markdown, **ts_markdown}, True)
    (level_dir / "README.md").write_text(readme, encoding="utf-8")
    print(
        f"{level_dir.name}: exercises/*.md written {b[0]}, removed {b[2]}; "
        f"src/practice written {a[0]}, kept {a[1]} edited by you, removed {a[2]}; README table updated."
    )
    if sol_practice:
        s = write_practice(level_dir / SOL_DIR / "src" / "practice", sol_practice, reset, "sol")
        print(f"{SOL_DIR}/src/practice written {s[0]}, kept {s[1]} edited by you, removed {s[2]}.")
    if anchor_practice:
        s = write_practice(level_dir / ANCHOR_DIR / "practice", anchor_practice, reset,
                           patterns=ANCHOR_PRACTICE_GLOBS)
        print(f"{ANCHOR_DIR}/practice written {s[0]}, kept {s[1]} edited by you, removed {s[2]}.")
    if ts_practice:
        s = write_practice(level_dir / TS_DIR / "src" / "practice", ts_practice, reset, "ts")
        print(f"{TS_DIR}/src/practice written {s[0]}, kept {s[1]} edited by you, removed {s[2]}.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
