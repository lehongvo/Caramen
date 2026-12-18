# Problem 0714: Storage Collision Detector

- **Difficulty:** Hard
- **Topics:** text parsing, `Result`, interval overlap, `u128` arithmetic, stable sorting, `enum`
- **Source:** Original · [Layout of State Variables in Storage](https://docs.soliditylang.org/en/latest/internals/layout_in_storage.html), [EIP-1967: Proxy Storage Slots](https://eips.ethereum.org/EIPS/eip-1967)

## Real-world context

**From interviews:** storage layout and proxy upgradeability are standard topics in Solidity
interview banks ([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

A proxy runs the implementation's code on the proxy's own storage. If the proxy declares an
`admin` in slot 0 and the implementation declares `initialized` flags in slot 0, they write
to the same bytes. Reviewers run `forge inspect <Contract> storage-layout` on both contracts
and compare the two tables. You automate that comparison.

## Problem

Compare the storage layout of a proxy with the layout of its implementation and report every
place where they use the same bytes. The types are already written:

```text
pub struct Var { pub label: String, pub ty: String, pub slot: u64, pub offset: u8, pub bytes: u64 }

pub enum ParseError { MissingHeader, BadRow(usize) }
pub enum Kind { Alias, TypeMismatch, Overlap }
pub struct Collision { pub slot: u64, pub proxy: String, pub implementation: String, pub kind: Kind }

pub fn parse_layout(table: &str) -> Result<Vec<Var>, ParseError>
pub fn detect_collisions(proxy: &[Var], implementation: &[Var]) -> Vec<Collision>
```

**`parse_layout`** reads the table that `forge inspect <Contract> storage-layout` prints:

```text
╭----------+---------+------+--------+-------+---------------------╮
| Name     | Type    | Slot | Offset | Bytes | Contract            |
+==================================================================+
| owner    | address | 0    | 0      | 20    | src/Pair.sol:Proxy2 |
|----------+---------+------+--------+-------+---------------------|
| paused   | bool    | 2    | 20     | 1     | src/Pair.sol:Proxy2 |
╰----------+---------+------+--------+-------+---------------------╯
```

- A *table row* is a line that, after trimming, starts with `|`, ends with `|` and contains at
  least one ASCII letter or digit. Every other line (borders, blank lines, compiler output) is
  ignored.
- The first table row is the header. Its cells (split on `|`, trimmed) must contain `Name`,
  `Type`, `Slot`, `Offset` and `Bytes` in any order, otherwise `Err(MissingHeader)` (also when
  there is no table row at all). Other columns, such as `Contract`, are ignored.
- Every later table row gives one `Var`. A row with fewer cells than the header, or whose
  `Slot` (`u64`), `Offset` (`u8`) or `Bytes` (`u64`) cell is not a decimal number, is
  `Err(BadRow(n))` with `n` the 1-based line number in `table`. Report the first bad row.

**`detect_collisions`**: a variable occupies the bytes from `slot * 32 + offset` (inclusive) to
`slot * 32 + offset + bytes` (exclusive), counting from the start of slot 0. For every pair
(proxy variable, implementation variable) whose byte ranges share at least one byte, report
one `Collision`, unless the pair is the same variable:

- Identical range (same slot, offset and bytes): `Kind::TypeMismatch` if the `ty` differs,
  else `Kind::Alias` if only the `label` differs, else it is the same variable and nothing is
  reported.
- Different ranges that share bytes (partial overlap, or one range inside the other):
  `Kind::Overlap`.
- `slot` in the report is the first slot the two ranges share.
- `proxy` and `implementation` are the labels. The result is sorted by `slot` ascending; ties
  keep the order of the proxy variables, then of the implementation variables, as given.

## Examples

```text
proxy:  admin address (0,0,20), implementation address (1,0,20), nonce uint256 (2,0,32)
impl:   initialized bool (0,0,1), initializing bool (0,1,1), owner address (0,2,20),
        balances mapping (1,0,32), pos struct (2,0,64), stamp uint64 (4,0,8)
  (the tuples are (slot, offset, bytes))
-> slot 0: admin / initialized  Overlap      slot 0: admin / initializing  Overlap
   slot 0: admin / owner        Overlap
   slot 1: implementation / balances  Overlap
   slot 2: nonce / pos                Overlap

proxy total uint256 (1,0,32) vs impl supply uint256 (1,0,32)  -> Alias, slot 1
proxy treasury address (2,0,20) vs impl cold bytes20 (2,0,20)  -> TypeMismatch, slot 2
proxy owner address (0,0,20) vs impl fee uint96 (0,20,12)      -> nothing (same slot, disjoint bytes)
```

## Constraints

- Layouts have at most a few hundred variables; an `O(n * m)` comparison is fine.
- `slot` can be any `u64`, up to `u64::MAX`: `slot * 32` must not overflow.
- Labels and types are compared as given (case-sensitive).

## Hints

1. Turn each variable into a half-open range `[start, end)` in `u128`. Two ranges share a byte
   exactly when `a.start < b.end && b.start < a.end`.
2. The first shared slot is `max(a.start, b.start) / 32`.
3. Build the list with two nested loops, then sort it by `slot` with a stable sort
   (`sort_by_key` is stable) so ties keep their loop order.

## Starter code

Write your code in [`src/practice/p0714_storage_collision_detector.rs`](../src/practice/p0714_storage_collision_detector.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0714
```

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Var {
    pub label: String,
    pub ty: String,
    pub slot: u64,
    pub offset: u8,
    pub bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    MissingHeader,
    BadRow(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Alias,
    TypeMismatch,
    Overlap,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collision {
    pub slot: u64,
    pub proxy: String,
    pub implementation: String,
    pub kind: Kind,
}

pub fn parse_layout(table: &str) -> Result<Vec<Var>, ParseError> {
    todo!("Write your solution here")
}

pub fn detect_collisions(proxy: &[Var], implementation: &[Var]) -> Vec<Collision> {
    todo!("Write your solution here")
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn var(label: &str, ty: &str, slot: u64, offset: u8, bytes: u64) -> Var {
        Var {
            label: label.into(),
            ty: ty.into(),
            slot,
            offset,
            bytes,
        }
    }

    fn found(c: &[Collision]) -> Vec<(u64, &str, &str, Kind)> {
        c.iter()
            .map(|c| (c.slot, c.proxy.as_str(), c.implementation.as_str(), c.kind))
            .collect()
    }

    const PROXY2: &str = "
Compiling 1 files with Solc 0.8.33
╭----------+---------+------+--------+-------+---------------------╮
| Name     | Type    | Slot | Offset | Bytes | Contract            |
+==================================================================+
| owner    | address | 0    | 0      | 20    | src/Pair.sol:Proxy2 |
|----------+---------+------+--------+-------+---------------------|
| total    | uint256 | 1    | 0      | 32    | src/Pair.sol:Proxy2 |
|----------+---------+------+--------+-------+---------------------|
| treasury | address | 2    | 0      | 20    | src/Pair.sol:Proxy2 |
|----------+---------+------+--------+-------+---------------------|
| paused   | bool    | 2    | 20     | 1     | src/Pair.sol:Proxy2 |
╰----------+---------+------+--------+-------+---------------------╯
";

    const IMPL2: &str = "
╭--------+---------+------+--------+-------+--------------------╮
| Name   | Type    | Slot | Offset | Bytes | Contract           |
+===============================================================+
| owner  | address | 0    | 0      | 20    | src/Pair.sol:Impl2 |
|--------+---------+------+--------+-------+--------------------|
| fee    | uint96  | 0    | 20     | 12    | src/Pair.sol:Impl2 |
|--------+---------+------+--------+-------+--------------------|
| supply | uint256 | 1    | 0      | 32    | src/Pair.sol:Impl2 |
|--------+---------+------+--------+-------+--------------------|
| cold   | bytes20 | 2    | 0      | 20    | src/Pair.sol:Impl2 |
|--------+---------+------+--------+-------+--------------------|
| limit  | uint96  | 2    | 20     | 12    | src/Pair.sol:Impl2 |
╰--------+---------+------+--------+-------+--------------------╯
";

    #[test]
    fn parses_the_forge_inspect_table() {
        let vars = parse_layout(PROXY2).unwrap();
        let expected = [
            var("owner", "address", 0, 0, 20),
            var("total", "uint256", 1, 0, 32),
            var("treasury", "address", 2, 0, 20),
            var("paused", "bool", 2, 20, 1),
        ];
        assert_eq!(vars, expected);
    }

    #[test]
    fn columns_are_found_by_name_and_extra_columns_are_ignored() {
        let table = "| Slot | Contract | Name | Bytes | Offset | Type |\n\
                     | 3 | C | flag | 1 | 7 | bool |";
        assert_eq!(parse_layout(table), Ok(vec![var("flag", "bool", 3, 7, 1)]));
    }

    #[test]
    fn a_table_without_rows_has_no_variables() {
        let table =
            "| Name | Type | Slot | Offset | Bytes |\n|------+------+------+--------+-------|\n";
        assert_eq!(parse_layout(table), Ok(Vec::new()));
    }

    #[test]
    fn missing_header_columns() {
        assert_eq!(parse_layout(""), Err(ParseError::MissingHeader));
        assert_eq!(
            parse_layout("no table here\n+---+---+"),
            Err(ParseError::MissingHeader)
        );
        assert_eq!(
            parse_layout("| Name | Type | Slot | Offset |\n| a | b | 0 | 0 |"),
            Err(ParseError::MissingHeader)
        );
    }

    #[test]
    fn bad_rows_report_the_first_line_number() {
        let header = "| Name | Type | Slot | Offset | Bytes |";
        let ok = "| a | bool | 0 | 0 | 1 |";
        let not_a_number =
            format!("{header}\n{ok}\n| b | bool | x | 0 | 1 |\n| c | bool | -1 | 0 | 1 |");
        assert_eq!(parse_layout(&not_a_number), Err(ParseError::BadRow(3)));
        let too_short = format!("\n{header}\n| a | bool | 0 |\n");
        assert_eq!(parse_layout(&too_short), Err(ParseError::BadRow(3)));
        let offset_too_big = format!("{header}\n| a | bool | 0 | 256 | 1 |");
        assert_eq!(parse_layout(&offset_too_big), Err(ParseError::BadRow(2)));
    }

    #[test]
    fn alias_type_mismatch_and_partial_overlap_on_real_layouts() {
        let proxy = parse_layout(PROXY2).unwrap();
        let implementation = parse_layout(IMPL2).unwrap();
        let collisions = detect_collisions(&proxy, &implementation);
        assert_eq!(
            found(&collisions),
            [
                (1, "total", "supply", Kind::Alias),
                (2, "treasury", "cold", Kind::TypeMismatch),
                (2, "paused", "limit", Kind::Overlap),
            ]
        );
    }

    #[test]
    fn a_proxy_admin_in_slot_zero_collides_with_initializer_flags() {
        let proxy = [
            var("admin", "address", 0, 0, 20),
            var("implementation", "address", 1, 0, 20),
            var("nonce", "uint256", 2, 0, 32),
        ];
        let logic = [
            var("initialized", "bool", 0, 0, 1),
            var("initializing", "bool", 0, 1, 1),
            var("owner", "address", 0, 2, 20),
            var("balances", "mapping(address => uint256)", 1, 0, 32),
            var("pos", "struct LogicV1.Pos", 2, 0, 64),
            var("stamp", "uint64", 4, 0, 8),
        ];
        let collisions = detect_collisions(&proxy, &logic);
        assert_eq!(
            found(&collisions),
            [
                (0, "admin", "initialized", Kind::Overlap),
                (0, "admin", "initializing", Kind::Overlap),
                (0, "admin", "owner", Kind::Overlap),
                (1, "implementation", "balances", Kind::Overlap),
                (2, "nonce", "pos", Kind::Overlap),
            ]
        );
    }

    #[test]
    fn the_same_variable_and_disjoint_bytes_are_not_collisions() {
        let proxy = [var("owner", "address", 0, 0, 20)];
        let logic = [
            var("owner", "address", 0, 0, 20),
            var("fee", "uint96", 0, 20, 12),
            var("next", "uint256", 1, 0, 32),
        ];
        assert_eq!(detect_collisions(&proxy, &logic), []);
        assert_eq!(detect_collisions(&[], &logic), []);
    }

    #[test]
    fn a_multi_slot_variable_reports_the_first_shared_slot() {
        // A 96-byte struct in slots 0..=2 against a word in slot 2.
        let proxy = [var("config", "struct Config", 0, 0, 96)];
        let logic = [var("limit", "uint256", 2, 0, 32)];
        let collisions = detect_collisions(&proxy, &logic);
        assert_eq!(found(&collisions), [(2, "config", "limit", Kind::Overlap)]);
    }

    #[test]
    fn results_are_sorted_by_slot_then_by_input_order() {
        let proxy = [
            var("late", "uint256", 3, 0, 32),
            var("early", "uint256", 0, 0, 32),
        ];
        let logic = [
            var("a", "uint256", 0, 0, 32),
            var("b", "uint256", 3, 0, 32),
            var("c", "uint128", 3, 0, 16),
        ];
        let collisions = detect_collisions(&proxy, &logic);
        assert_eq!(
            found(&collisions),
            [
                (0, "early", "a", Kind::Alias),
                (3, "late", "b", Kind::Alias),
                (3, "late", "c", Kind::Overlap),
            ]
        );
    }

    #[test]
    fn the_largest_slot_does_not_overflow() {
        let proxy = [var("x", "uint256", u64::MAX, 0, 32)];
        let logic = [var("y", "uint256", u64::MAX, 0, 32)];
        let collisions = detect_collisions(&proxy, &logic);
        assert_eq!(found(&collisions), [(u64::MAX, "x", "y", Kind::Alias)]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** parsing keeps only the table rows, finds each column by its header name and parses the
numbers strictly. Collision detection converts every variable to a byte range in `u128` (so
`slot * 32` cannot overflow), tests every pair with the standard half-open interval overlap
condition and classifies the pair by comparing the ranges, types and labels.

**Complexity:** `O(n * m)` time for `n` proxy and `m` implementation variables, plus the sort of
the collisions found; `O(c)` space for `c` collisions.

**Rust concepts:**
- [`str::strip_prefix`](https://doc.rust-lang.org/std/primitive.str.html#method.strip_prefix) and
  `strip_suffix` check that a line is delimited by `|` and remove the delimiters in one step.
- [`Iterator::collect`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.collect)
  into `Result<Vec<_>, _>` stops at the first `Err`, which gives "report the first bad row".
- [`slice::sort_by_key`](https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by_key)
  is a stable sort: equal keys keep their relative order.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Var {
    pub label: String,
    pub ty: String,
    pub slot: u64,
    pub offset: u8,
    pub bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    MissingHeader,
    BadRow(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Alias,
    TypeMismatch,
    Overlap,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collision {
    pub slot: u64,
    pub proxy: String,
    pub implementation: String,
    pub kind: Kind,
}

/// The trimmed cells of a table row, or `None` if the line is not a table row.
fn table_cells(line: &str) -> Option<Vec<&str>> {
    let inner = line.trim().strip_prefix('|')?.strip_suffix('|')?;
    inner
        .chars()
        .any(|c| c.is_ascii_alphanumeric())
        .then(|| inner.split('|').map(str::trim).collect())
}

/// The half-open byte range `[start, end)` of a variable, counted from the start of slot 0.
fn byte_range(var: &Var) -> (u128, u128) {
    let start = u128::from(var.slot) * 32 + u128::from(var.offset);
    (start, start + u128::from(var.bytes))
}

pub fn parse_layout(table: &str) -> Result<Vec<Var>, ParseError> {
    let mut rows = table
        .lines()
        .enumerate()
        .filter_map(|(index, line)| table_cells(line).map(|cells| (index + 1, cells)));
    let (_, header) = rows.next().ok_or(ParseError::MissingHeader)?;
    let column = |name: &str| {
        header
            .iter()
            .position(|cell| *cell == name)
            .ok_or(ParseError::MissingHeader)
    };
    let (label_at, ty_at) = (column("Name")?, column("Type")?);
    let (slot_at, offset_at, bytes_at) = (column("Slot")?, column("Offset")?, column("Bytes")?);
    rows.map(|(line, cells)| {
        let bad = ParseError::BadRow(line);
        if cells.len() < header.len() {
            return Err(bad);
        }
        Ok(Var {
            label: cells[label_at].to_string(),
            ty: cells[ty_at].to_string(),
            slot: cells[slot_at].parse().map_err(|_| bad)?,
            offset: cells[offset_at].parse().map_err(|_| bad)?,
            bytes: cells[bytes_at].parse().map_err(|_| bad)?,
        })
    })
    .collect()
}

pub fn detect_collisions(proxy: &[Var], implementation: &[Var]) -> Vec<Collision> {
    let mut collisions = Vec::new();
    for p in proxy {
        let (p_start, p_end) = byte_range(p);
        for i in implementation {
            let (i_start, i_end) = byte_range(i);
            if p_start >= i_end || i_start >= p_end {
                continue;
            }
            let kind = if (p_start, p_end) != (i_start, i_end) {
                Kind::Overlap
            } else if p.ty != i.ty {
                Kind::TypeMismatch
            } else if p.label != i.label {
                Kind::Alias
            } else {
                continue;
            };
            collisions.push(Collision {
                // The first shared byte lies in this slot, which is at most `u64::MAX`.
                slot: (p_start.max(i_start) / 32) as u64,
                proxy: p.label.clone(),
                implementation: i.label.clone(),
                kind,
            });
        }
    }
    collisions.sort_by_key(|c| c.slot);
    collisions
}
```

Full tested solution: [`src/solutions/p0714_storage_collision_detector.rs`](../src/solutions/p0714_storage_collision_detector.rs)

</details>
