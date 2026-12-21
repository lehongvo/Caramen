# Problem 1342: Build and Validate an Audit Report

- **Difficulty:** Medium
- **Topics:** validation with `Result`, slice patterns, `rsplit_once`, `chars().count()`, sorting, `String` building
- **Source:** Original · [`str::rsplit_once`](https://doc.rust-lang.org/std/primitive.str.html#method.rsplit_once), [The Rust Book 9.2](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html), [Slice patterns](https://doc.rust-lang.org/reference/patterns.html#slice-patterns)

## Real-world context

**From interviews:** OpenZeppelin's hiring process for a Blockchain Security Researcher includes a "Paid work trial (paid code review assessment)" ([OpenZeppelin: Blockchain Security Researcher, hiring process](https://boards-api.greenhouse.io/v1/boards/openzeppelin/jobs?content=true)).

A code review assessment ends in a written report. A report is only useful if every finding has
a stable id, a precise location and a recommendation, so audit teams check that in tooling
before a human reads the text.

## Problem

Write a `ReportBuilder` that accepts findings one at a time, rejects malformed ones with a
precise error, and renders the accepted ones as a Markdown report. `Severity` is the enum of
problem 1341 (`Low < Medium < High`) and is already imported.

```text
pub struct Finding {
    pub id: String,
    pub title: String,
    pub severity: Severity,
    pub location: String,
    pub description: String,
    pub recommendation: String,
}

pub enum FindingError {
    BadId, IdSeverityMismatch, BadTitle, BadLocation,
    EmptyDescription, EmptyRecommendation, DuplicateId,
}

impl ReportBuilder {
    pub fn new(project: &str) -> Self
    pub fn add(&mut self, finding: Finding) -> Result<(), FindingError>
    pub fn render(&self) -> String
}
```

**`add` checks the finding in this order and returns the first error; a rejected finding
leaves the builder unchanged.**

1. `BadId`: the id is exactly `<letter>-<two digits>` with the letter `H`, `M` or `L` and the
   digits not `00` (for example `H-01`, `M-12`).
2. `IdSeverityMismatch`: the letter must match the severity (`H` is High, `M` is Medium, `L` is
   Low).
3. `BadTitle`: the title is empty or only whitespace, has more than 80 characters (count
   characters, not bytes), or contains `\n` or `\r`.
4. `BadLocation`: the location is `<path>:<line>` or `<path>:<start>-<end>`. The path is not
   empty and has no whitespace. Every line number is made of ASCII digits only and is at least
   1, and `start <= end`. The path ends at the **last** `:`.
5. `EmptyDescription` and 6. `EmptyRecommendation`: empty or whitespace-only text.
7. `DuplicateId`: a finding with the same id was already accepted.

**`render`** returns this text. Findings are sorted by severity (High first), then by id in
ascending order. The description and the recommendation are trimmed. The text ends with exactly
one `\n`, and `{severity}` is the variant name (`High`, `Medium`, `Low`).

```text
# Audit report: {project}

Findings: {total} (High: {h}, Medium: {m}, Low: {l})

## [{id}] {title}

- Severity: {severity}
- Location: `{location}`

{description}

**Recommendation:** {recommendation}
```

The block from `## [{id}]` to the recommendation line repeats once per finding, each block
preceded by one blank line. With no findings the report is the first three lines only.

## Examples

```text
add(id "H-01", High, location "src/Vault.sol:42")        -> Ok(())
add(id "h-01", ...)                                       -> Err(BadId)             (lowercase letter)
add(id "M-01", severity High, ...)                        -> Err(IdSeverityMismatch)
add(location "src/Vault.sol:25-10")                       -> Err(BadLocation)       (start after end)
add(location "src/Vault.sol:+5")                          -> Err(BadLocation)       (only digits allowed)

new("Vault").render()
    -> "# Audit report: Vault\n\nFindings: 0 (High: 0, Medium: 0, Low: 0)\n"
```

## Constraints

- A line number fits in a `u32`; a longer number is a `BadLocation`.
- Descriptions may span several lines; keep their inner newlines.

## Hints

1. A slice pattern such as `[letter @ (b'H' | b'M' | b'L'), b'-', d1, d2]` on `id.as_bytes()`
   checks the id shape in one `match`.
2. `"+5".parse::<u32>()` succeeds, so check `bytes().all(|b| b.is_ascii_digit())` yourself.
3. `str::len` counts bytes. A title of 80 characters can be 160 bytes long.

## Starter code

Write your code in [`src/practice/p1342_finding_report_builder.rs`](../src/practice/p1342_finding_report_builder.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1342
```

```rust
use crate::solutions::p1341_severity_matrix_classifier::Severity;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub id: String,
    pub title: String,
    pub severity: Severity,
    pub location: String,
    pub description: String,
    pub recommendation: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindingError {
    BadId,
    IdSeverityMismatch,
    BadTitle,
    BadLocation,
    EmptyDescription,
    EmptyRecommendation,
    DuplicateId,
}

pub struct ReportBuilder {}

impl ReportBuilder {
    pub fn new(project: &str) -> Self {
        todo!("Write your solution here")
    }

    pub fn add(&mut self, finding: Finding) -> Result<(), FindingError> {
        todo!("Write your solution here")
    }

    pub fn render(&self) -> String {
        todo!("Write your solution here")
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn finding(id: &str, severity: Severity) -> Finding {
        Finding {
            id: id.to_string(),
            title: "Missing owner check in withdraw".to_string(),
            severity,
            location: "programs/vault/src/lib.rs:10-25".to_string(),
            description: "Anyone can burn another user's shares.".to_string(),
            recommendation: "Require the signer to be the position owner.".to_string(),
        }
    }

    fn high(id: &str) -> Finding {
        finding(id, Severity::High)
    }

    fn rejects(mut f: Finding, change: impl FnOnce(&mut Finding)) -> FindingError {
        change(&mut f);
        let mut builder = ReportBuilder::new("Vault");
        builder.add(f).unwrap_err()
    }

    #[test]
    fn empty_report_is_three_lines() {
        assert_eq!(
            ReportBuilder::new("Vault").render(),
            "# Audit report: Vault\n\nFindings: 0 (High: 0, Medium: 0, Low: 0)\n"
        );
    }

    #[test]
    fn renders_one_finding_exactly_and_trims_free_text() {
        let mut builder = ReportBuilder::new("Vault");
        let mut f = high("H-01");
        f.description = "  Line one.\nLine two.\n\n".to_string();
        f.recommendation = "\tFix it.  ".to_string();
        builder.add(f).unwrap();
        let expected = "# Audit report: Vault\n\n\
            Findings: 1 (High: 1, Medium: 0, Low: 0)\n\n\
            ## [H-01] Missing owner check in withdraw\n\n\
            - Severity: High\n\
            - Location: `programs/vault/src/lib.rs:10-25`\n\n\
            Line one.\nLine two.\n\n\
            **Recommendation:** Fix it.\n";
        assert_eq!(builder.render(), expected);
    }

    #[test]
    fn renders_by_severity_then_id_whatever_the_insert_order() {
        let mut builder = ReportBuilder::new("Vault");
        for (id, severity) in [
            ("L-01", Severity::Low),
            ("H-02", Severity::High),
            ("M-01", Severity::Medium),
            ("H-01", Severity::High),
        ] {
            builder.add(finding(id, severity)).unwrap();
        }
        let report = builder.render();
        assert!(report.contains("Findings: 4 (High: 2, Medium: 1, Low: 1)\n"));
        let ids: Vec<&str> = report
            .lines()
            .filter(|l| l.starts_with("## "))
            .map(|l| &l[4..8])
            .collect();
        assert_eq!(ids, ["H-01", "H-02", "M-01", "L-01"]);
    }

    #[test]
    fn rejects_malformed_ids() {
        for id in [
            "", "h-01", "H-1", "H-001", "H-00", "X-01", "H_01", "H-0a", " H-01", "HH-01",
        ] {
            let error = rejects(high("H-01"), |f| f.id = id.to_string());
            assert_eq!(error, FindingError::BadId, "id {id:?}");
        }
    }

    #[test]
    fn id_letter_must_match_the_severity() {
        assert_eq!(
            rejects(high("H-01"), |f| f.id = "M-01".to_string()),
            FindingError::IdSeverityMismatch
        );
        assert_eq!(
            rejects(finding("L-01", Severity::Low), |f| f.severity =
                Severity::Medium),
            FindingError::IdSeverityMismatch
        );
    }

    #[test]
    fn title_rules_count_characters_not_bytes() {
        let mut builder = ReportBuilder::new("Vault");
        let mut ok = high("H-01");
        ok.title = "\u{e9}".repeat(80);
        assert_eq!(builder.add(ok), Ok(()));
        for title in ["", "   ", "line\nbreak", "carriage\rreturn"] {
            let error = rejects(high("H-01"), |f| f.title = title.to_string());
            assert_eq!(error, FindingError::BadTitle, "title {title:?}");
        }
        let too_long = rejects(high("H-01"), |f| f.title = "a".repeat(81));
        assert_eq!(too_long, FindingError::BadTitle);
    }

    #[test]
    fn accepts_single_lines_and_ranges() {
        let mut builder = ReportBuilder::new("Vault");
        for (n, location) in ["src/Vault.sol:42", "a.rs:7-7", "dir/with.colon:name.rs:3-9"]
            .into_iter()
            .enumerate()
        {
            let mut f = high(&format!("H-0{}", n + 1));
            f.location = location.to_string();
            assert_eq!(builder.add(f), Ok(()), "location {location:?}");
        }
    }

    #[test]
    fn rejects_malformed_locations() {
        let bad = [
            "src/Vault.sol",
            "src/Vault.sol:0",
            ":42",
            "src/Vault.sol:abc",
            "src/Vault.sol:25-10",
            "src/Vault.sol:+5",
            "src/Vault.sol:10-",
            "src/Vault.sol:-10",
            "src/ Vault.sol:3",
            "src/Vault.sol:1-2-3",
            "src/Vault.sol:99999999999",
            "src/Vault.sol: 3",
        ];
        for location in bad {
            let error = rejects(high("H-01"), |f| f.location = location.to_string());
            assert_eq!(error, FindingError::BadLocation, "location {location:?}");
        }
    }

    #[test]
    fn empty_text_fields_and_error_priority() {
        let blank_description = rejects(high("H-01"), |f| f.description = " \n ".to_string());
        assert_eq!(blank_description, FindingError::EmptyDescription);
        let blank_fix = rejects(high("H-01"), |f| f.recommendation = String::new());
        assert_eq!(blank_fix, FindingError::EmptyRecommendation);
        // Several faults at once: the first check in the statement's order wins.
        let all_wrong = rejects(high("H-01"), |f| {
            f.id = "bad".to_string();
            f.title = String::new();
            f.location = String::new();
            f.description = String::new();
            f.recommendation = String::new();
        });
        assert_eq!(all_wrong, FindingError::BadId);
        let location_first = rejects(high("H-01"), |f| {
            f.location = "nowhere".to_string();
            f.description = String::new();
        });
        assert_eq!(location_first, FindingError::BadLocation);
    }

    #[test]
    fn duplicate_ids_are_rejected_after_every_other_check() {
        let mut builder = ReportBuilder::new("Vault");
        builder.add(high("H-01")).unwrap();
        assert_eq!(builder.add(high("H-01")), Err(FindingError::DuplicateId));
        let mut broken = high("H-01");
        broken.recommendation = String::new();
        assert_eq!(builder.add(broken), Err(FindingError::EmptyRecommendation));
    }

    #[test]
    fn a_rejected_finding_leaves_the_builder_unchanged() {
        let mut builder = ReportBuilder::new("Vault");
        builder.add(high("H-01")).unwrap();
        let before = builder.render();
        let mut bad = high("H-02");
        bad.location = "oops".to_string();
        assert_eq!(builder.add(bad), Err(FindingError::BadLocation));
        assert_eq!(builder.render(), before);
        assert_eq!(builder.add(high("H-02")), Ok(()));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** split `add` into small checks that each return the error they own, in the order of
the statement. `render` sorts references to the findings and formats each block.

**Rust concepts:**
- Slice patterns with `@` bindings and or-patterns match a fixed byte layout without indexing.
- `str::rsplit_once(':')` splits at the last colon, `split_once('-')` at the first dash.
- `chars().count()` counts characters; `len()` counts UTF-8 bytes.
- `sort_by` with `Ordering::then_with` chains a descending key and an ascending key.
- `Result<(), E>` and the `?` operator let every check return early with its own error.

```rust
use crate::solutions::p1341_severity_matrix_classifier::Severity;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub id: String,
    pub title: String,
    pub severity: Severity,
    pub location: String,
    pub description: String,
    pub recommendation: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindingError {
    BadId,
    IdSeverityMismatch,
    BadTitle,
    BadLocation,
    EmptyDescription,
    EmptyRecommendation,
    DuplicateId,
}

pub struct ReportBuilder {
    project: String,
    findings: Vec<Finding>,
}

fn id_letter(id: &str) -> Option<u8> {
    match id.as_bytes() {
        [
            letter @ (b'H' | b'M' | b'L'),
            b'-',
            d1 @ b'0'..=b'9',
            d2 @ b'0'..=b'9',
        ] if (*d1, *d2) != (b'0', b'0') => Some(*letter),
        _ => None,
    }
}

fn severity_letter(severity: Severity) -> u8 {
    match severity {
        Severity::High => b'H',
        Severity::Medium => b'M',
        Severity::Low => b'L',
    }
}

fn line_number(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse::<u32>().ok().filter(|&n| n >= 1)
}

fn valid_location(location: &str) -> bool {
    let Some((path, lines)) = location.rsplit_once(':') else {
        return false;
    };
    if path.is_empty() || path.chars().any(char::is_whitespace) {
        return false;
    }
    match lines.split_once('-') {
        None => line_number(lines).is_some(),
        Some((start, end)) => match (line_number(start), line_number(end)) {
            (Some(start), Some(end)) => start <= end,
            _ => false,
        },
    }
}

fn valid_title(title: &str) -> bool {
    !title.trim().is_empty() && title.chars().count() <= 80 && !title.contains(['\n', '\r'])
}

impl ReportBuilder {
    pub fn new(project: &str) -> Self {
        ReportBuilder {
            project: project.to_string(),
            findings: Vec::new(),
        }
    }

    pub fn add(&mut self, finding: Finding) -> Result<(), FindingError> {
        let letter = id_letter(&finding.id).ok_or(FindingError::BadId)?;
        if letter != severity_letter(finding.severity) {
            return Err(FindingError::IdSeverityMismatch);
        }
        if !valid_title(&finding.title) {
            return Err(FindingError::BadTitle);
        }
        if !valid_location(&finding.location) {
            return Err(FindingError::BadLocation);
        }
        if finding.description.trim().is_empty() {
            return Err(FindingError::EmptyDescription);
        }
        if finding.recommendation.trim().is_empty() {
            return Err(FindingError::EmptyRecommendation);
        }
        if self.findings.iter().any(|f| f.id == finding.id) {
            return Err(FindingError::DuplicateId);
        }
        self.findings.push(finding);
        Ok(())
    }

    pub fn render(&self) -> String {
        let count = |severity| {
            self.findings
                .iter()
                .filter(|f| f.severity == severity)
                .count()
        };
        let mut out = format!(
            "# Audit report: {}\n\nFindings: {} (High: {}, Medium: {}, Low: {})\n",
            self.project,
            self.findings.len(),
            count(Severity::High),
            count(Severity::Medium),
            count(Severity::Low),
        );
        let mut sorted: Vec<&Finding> = self.findings.iter().collect();
        sorted.sort_by(|a, b| b.severity.cmp(&a.severity).then_with(|| a.id.cmp(&b.id)));
        for f in sorted {
            out.push_str(&format!(
                "\n## [{}] {}\n\n- Severity: {:?}\n- Location: `{}`\n\n{}\n\n**Recommendation:** {}\n",
                f.id,
                f.title,
                f.severity,
                f.location,
                f.description.trim(),
                f.recommendation.trim(),
            ));
        }
        out
    }
}
```

Full tested solution: [`src/solutions/p1342_finding_report_builder.rs`](../src/solutions/p1342_finding_report_builder.rs)

</details>
