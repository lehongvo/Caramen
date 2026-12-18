# Problem 0121: Build a CSV Line

- **Difficulty:** Easy
- **Topics:** `String::with_capacity`, `push`, `push_str`, CSV quoting, `std::fmt::Write`
- **Source:** Original · [`String::with_capacity`](https://doc.rust-lang.org/std/string/struct.String.html#method.with_capacity), [`std::fmt::Write`](https://doc.rust-lang.org/std/fmt/trait.Write.html)

## Real-world context

**From job descriptions:** a "real-time settlement engine reconciling on-chain and off-chain"
([Senior Backend Engineer, Rust, stablecoin platform](https://arc.dev/remote-jobs/j/the-crypto-recruiters-senior-backend-engineer-rust-stablecoin-platform-mwyx6bpvrx)).

Reconciliation and accounting exports write millions of CSV lines. They preallocate the `String`
and must quote fields correctly, or the finance team's import breaks.

## Problem

Implement `csv_line(fields: &[&str]) -> String`. It joins the fields of one ledger row with `,`.

- A field that contains `,`, `"`, a newline (`\n`) or a carriage return (`\r`) is wrapped in
  double quotes, and every `"` inside it is doubled (`"` becomes `""`).
- Any other field is written as it is, including an empty field.
- No trailing comma and no trailing newline.
- Preallocate the result with `String::with_capacity`, so building the line does not have to
  grow the string again and again.

## Examples

```text
Input:  ["deposit", "1", "", "1.5"]
Output: deposit,1,,1.5

Input:  ["x,y", "z"]
Output: "x,y",z

Input:  ["say \"hi\""]        (the field is: say "hi")
Output: "say ""hi"""
```

## Constraints

- `fields` may be empty: the result is the empty string.
- Fields may be empty strings.
- Fields may contain any UTF-8 text.

## Hints

1. `str::contains` accepts an array of chars, for example `field.contains([',', '"'])`.
2. When you copy a quoted field, copy it char by char and push an extra `"` before every `"`.
3. A good capacity guess is the sum of the field lengths plus room for commas and quotes.

## Starter code

Write your code in [`src/practice/p0121_build_csv_line_with_capacity.rs`](../src/practice/p0121_build_csv_line_with_capacity.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0121
```

```rust
pub fn csv_line(fields: &[&str]) -> String {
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

    #[test]
    fn plain_fields_and_no_fields() {
        assert_eq!(csv_line(&["a", "b"]), "a,b");
        assert_eq!(csv_line(&[]), "");
    }

    #[test]
    fn comma_and_quote_are_quoted() {
        assert_eq!(csv_line(&["x,y", "z"]), "\"x,y\",z");
        assert_eq!(csv_line(&["say \"hi\""]), "\"say \"\"hi\"\"\"");
    }

    #[test]
    fn empty_fields_stay_empty_and_newline_is_quoted() {
        assert_eq!(csv_line(&["deposit", "1", "", "1.5"]), "deposit,1,,1.5");
        assert_eq!(csv_line(&["two\nlines"]), "\"two\nlines\"");
    }

    #[test]
    fn carriage_return_is_quoted() {
        assert_eq!(csv_line(&["a\rb", "c"]), "\"a\rb\",c");
    }

    #[test]
    fn only_a_quote_character() {
        assert_eq!(csv_line(&["\""]), "\"\"\"\"");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** reserve a capacity estimate up front, then walk the fields: add a comma between them,
and either copy a field as is or copy it between quotes with every `"` doubled.

**Rust concepts:**
- `String::with_capacity(n)` allocates once. The estimate (`len + 3` per field: the comma and
  two quotes) is only a hint, so the string still grows correctly if the estimate is too small.
- `push` appends a `char` and `push_str` appends a `&str`. `std::fmt::Write` would let you use
  `write!(line, ...)` to append formatted text without a temporary `String`, but plain pushes
  are enough here.
- Copying char by char (and not with `replace`) avoids allocating a temporary `String` for
  every quoted field.

```rust
pub fn csv_line(fields: &[&str]) -> String {
    let capacity = fields.iter().map(|f| f.len() + 3).sum();
    let mut line = String::with_capacity(capacity);
    for (i, field) in fields.iter().enumerate() {
        if i > 0 {
            line.push(',');
        }
        if field.contains([',', '"', '\n', '\r']) {
            line.push('"');
            for c in field.chars() {
                if c == '"' {
                    line.push('"');
                }
                line.push(c);
            }
            line.push('"');
        } else {
            line.push_str(field);
        }
    }
    line
}
```

Full tested solution: [`src/solutions/p0121_build_csv_line_with_capacity.rs`](../src/solutions/p0121_build_csv_line_with_capacity.rs)

</details>
