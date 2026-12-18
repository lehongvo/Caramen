# Problem 0534: Read a Value from an RPC Response by Path

- **Difficulty:** Medium
- **Topics:** `serde_json::Value`, borrowed lookups, parsing a tiny path syntax, error enums, `let ... else`
- **Source:** Original · [`serde_json::Value`](https://docs.rs/serde_json/latest/serde_json/enum.Value.html), [Solana RPC `getAccountInfo`](https://solana.com/docs/rpc/http/getaccountinfo)

## Real-world context

**From job descriptions:** a Solana protocol role that lists "RPCs, Parsing, Indexing and code generation" among its tasks ([Solana Foundation: Solana Rust Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/49622807-solana-rust-engineer)).

A JSON-RPC `getAccountInfo` answer nests the interesting bytes under `result.value.data[0]`.
Indexers and test helpers read such a field many times a day and need a precise error when
the node answers with an error object, a `null` account or a different shape.

## Problem

Implement two functions over `serde_json::Value`:

```text
pub fn json_path_get<'a>(root: &'a Value, path: &str) -> Result<&'a Value, PathError>
pub fn account_data_parts(response: &Value) -> Result<(&str, &str), PathError>
```

**Path syntax.** A path is a sequence of steps. A step is either a key (`name`) or an index
(`[3]`).

- The first step is written as is. Every later key step is preceded by a single `.`. Index
  steps are not preceded by a dot and may follow each other (`rows[0][1]`) or start the path
  (`[0].result`).
- A key is one or more characters other than `.`, `[` and `]`.
- An index is `[`, one or more ASCII digits, `]`. A sign, a space or a value that does not fit
  in a `usize` is not allowed.

**Errors.**

```text
pub enum PathError {
    Syntax,
    Missing(String),
    WrongType(String),
}
```

- `Syntax`: the path text breaks the rules above. This includes the empty path. The whole path
  is checked **before** the value is touched, so a bad path is `Syntax` even if an earlier
  step would already be missing.
- `Missing(p)`: the object has no such key, or the array is too short. `p` is the path up to
  and including the step that failed.
- `WrongType(p)`: a key step meets something that is not an object, or an index step meets
  something that is not an array. `p` is the path of the value that has the wrong type, i.e.
  the steps taken before the failing one (an empty string for the root).

The paths inside `Missing` and `WrongType` are written in normal form: keys joined with `.`,
indexes as `[n]`, no leading dot.

`account_data_parts` reads `result.value.data[0]` (the payload) and `result.value.data[1]`
(the encoding name, for example `"base64"`) and returns both as strings. Errors from the
lookups pass through unchanged. If a value exists but is not a JSON string, return
`WrongType` with the normal-form path of that value (`result.value.data[0]` or
`result.value.data[1]`). The payload is checked before the encoding.

## Examples

```text
response = {"jsonrpc":"2.0","result":{"context":{"slot":312},
            "value":{"data":["AQID","base64"],"lamports":911760}},"id":1}

json_path_get(response, "result.value.data[0]")     ->  Ok("AQID")
json_path_get(response, "result.context.slot")      ->  Ok(312)
json_path_get(response, "result.value.owner")       ->  Err(Missing("result.value.owner"))
json_path_get(response, "result.value.data[2]")     ->  Err(Missing("result.value.data[2]"))
json_path_get(response, "result.value.lamports.x")  ->  Err(WrongType("result.value.lamports"))
json_path_get(response, "result.value.data[")       ->  Err(Syntax)

account_data_parts(response)                         ->  Ok(("AQID", "base64"))
account_data_parts({"result":{"value":null}})        ->  Err(WrongType("result.value"))
```

## Constraints

- Never panic, whatever the path or the JSON looks like.
- Do not clone any part of the JSON: the returned reference points into `root`.
- An object key such as `"0"` is a key, not an index: the path `0` looks up the key `"0"`.

## Hints

1. Turn the path into a `Vec` of steps (`Key(&str)` or `Index(usize)`) first. Then walking the
   JSON cannot hit a syntax problem halfway.
2. `str::strip_prefix`, `str::split_once(']')` and `str::find` are enough to cut a path into
   steps. Check that an index consists only of ASCII digits yourself: `"+1".parse::<usize>()`
   succeeds.
3. While walking, keep a `String` with the path taken so far and append `.key` (without the dot
   for the first step) or `[n]` to it.

## Starter code

Write your code in [`src/practice/p0534_json_path_get.rs`](../src/practice/p0534_json_path_get.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0534
```

```rust
use serde_json::Value;

#[derive(Debug, PartialEq)]
pub enum PathError {
    Syntax,
    Missing(String),
    WrongType(String),
}

pub fn json_path_get<'a>(root: &'a Value, path: &str) -> Result<&'a Value, PathError> {
    todo!("Write your solution here")
}

pub fn account_data_parts(response: &Value) -> Result<(&str, &str), PathError> {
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
    use serde_json::json;

    fn account_response() -> Value {
        json!({
            "jsonrpc": "2.0",
            "result": {
                "context": { "slot": 312 },
                "value": {
                    "data": ["AQID", "base64"],
                    "executable": false,
                    "lamports": 911760,
                    "owner": "11111111111111111111111111111111",
                    "space": 3
                }
            },
            "id": 1
        })
    }

    #[test]
    fn example_reads_the_account_payload() {
        let response = account_response();
        assert_eq!(
            json_path_get(&response, "result.value.data[0]"),
            Ok(&json!("AQID"))
        );
    }

    #[test]
    fn reads_nested_keys_and_numbers() {
        let response = account_response();
        assert_eq!(
            json_path_get(&response, "result.context.slot"),
            Ok(&json!(312))
        );
        assert_eq!(json_path_get(&response, "id"), Ok(&json!(1)));
        assert_eq!(
            json_path_get(&response, "result.value.executable"),
            Ok(&json!(false))
        );
    }

    #[test]
    fn index_steps_can_start_the_path_and_follow_each_other() {
        let batch = json!([
            { "id": 1, "result": { "rows": [[10, 11], [20, 21]] } },
            { "id": 2, "error": { "code": -32602 } }
        ]);
        assert_eq!(
            json_path_get(&batch, "[0].result.rows[1][0]"),
            Ok(&json!(20))
        );
        assert_eq!(json_path_get(&batch, "[1].error.code"), Ok(&json!(-32602)));
        assert_eq!(
            json_path_get(&batch, "[0][0]"),
            Err(PathError::WrongType("[0]".into()))
        );
    }

    #[test]
    fn a_numeric_looking_key_is_a_key() {
        let doc = json!({ "0": "zero", "list": ["a"] });
        assert_eq!(json_path_get(&doc, "0"), Ok(&json!("zero")));
        assert_eq!(
            json_path_get(&doc, "list.0"),
            Err(PathError::WrongType("list".into()))
        );
    }

    #[test]
    fn missing_key_and_short_array_report_the_failing_path() {
        let response = account_response();
        assert_eq!(
            json_path_get(&response, "result.value.owner2"),
            Err(PathError::Missing("result.value.owner2".into()))
        );
        assert_eq!(
            json_path_get(&response, "result.value.data[2]"),
            Err(PathError::Missing("result.value.data[2]".into()))
        );
        assert_eq!(
            json_path_get(&response, "nope.deeper"),
            Err(PathError::Missing("nope".into()))
        );
    }

    #[test]
    fn wrong_container_type_reports_the_value_that_was_entered() {
        let response = account_response();
        assert_eq!(
            json_path_get(&response, "result.value.lamports.x"),
            Err(PathError::WrongType("result.value.lamports".into()))
        );
        assert_eq!(
            json_path_get(&response, "result.context[0]"),
            Err(PathError::WrongType("result.context".into()))
        );
        assert_eq!(
            json_path_get(&response, "result.value.data[0][0]"),
            Err(PathError::WrongType("result.value.data[0]".into()))
        );
        assert_eq!(
            json_path_get(&json!(5), "a"),
            Err(PathError::WrongType(String::new()))
        );
    }

    #[test]
    fn malformed_paths_are_syntax_errors() {
        let response = account_response();
        for path in [
            "",
            ".result",
            "result.",
            "result..value",
            "result.value.data[",
            "result.value.data[]",
            "result.value.data[x]",
            "result.value.data[+0]",
            "result.value.data[-1]",
            "result.value.data[ 0]",
            "result.value.data[0",
            "result.value.data]0",
            "result.value.data[0]value",
            "result.[0]",
            "result.value.data[99999999999999999999999]",
        ] {
            assert_eq!(
                json_path_get(&response, path),
                Err(PathError::Syntax),
                "path {path:?}"
            );
        }
    }

    #[test]
    fn syntax_is_checked_before_the_lookup() {
        let response = account_response();
        assert_eq!(json_path_get(&response, "nope.["), Err(PathError::Syntax));
    }

    #[test]
    fn account_data_parts_reads_payload_and_encoding() {
        let response = account_response();
        assert_eq!(account_data_parts(&response), Ok(("AQID", "base64")));
    }

    #[test]
    fn account_data_parts_handles_rpc_errors_and_unknown_accounts() {
        let rpc_error = json!({
            "jsonrpc": "2.0",
            "error": { "code": -32602, "message": "Invalid param" },
            "id": 1
        });
        assert_eq!(
            account_data_parts(&rpc_error),
            Err(PathError::Missing("result".into()))
        );

        let unknown_account = json!({
            "jsonrpc": "2.0",
            "result": { "context": { "slot": 9 }, "value": null },
            "id": 1
        });
        assert_eq!(
            account_data_parts(&unknown_account),
            Err(PathError::WrongType("result.value".into()))
        );
    }

    #[test]
    fn account_data_parts_requires_strings() {
        let payload_not_text = json!({ "result": { "value": { "data": [7, "base64"] } } });
        assert_eq!(
            account_data_parts(&payload_not_text),
            Err(PathError::WrongType("result.value.data[0]".into()))
        );
        let encoding_not_text = json!({ "result": { "value": { "data": ["AQID", null] } } });
        assert_eq!(
            account_data_parts(&encoding_not_text),
            Err(PathError::WrongType("result.value.data[1]".into()))
        );
        let parsed_form = json!({ "result": { "value": { "data": ["AQID"] } } });
        assert_eq!(
            account_data_parts(&parsed_form),
            Err(PathError::Missing("result.value.data[1]".into()))
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** parse the path into steps, then walk the JSON one step at a time while building the
normal-form prefix for the error messages.

**Rust concepts:**
- `fn json_path_get<'a>(root: &'a Value, ...) -> Result<&'a Value, _>` ties the result to
  `root` only. The `path: &str` argument may be dropped right after the call
  ([lifetime syntax](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)).
- `let Value::Object(map) = current else { ... };` is a refutable pattern with an early exit
  ([`let` statements](https://doc.rust-lang.org/reference/statements.html)).
- `Option::ok_or_else` turns a missing key into an error without building the `String` on the
  happy path ([`Option::ok_or_else`](https://doc.rust-lang.org/std/option/enum.Option.html#method.ok_or_else)).
- `str::split_once` and `str::strip_prefix` slice the path without allocating
  ([`str::split_once`](https://doc.rust-lang.org/std/primitive.str.html#method.split_once)).

```rust
use serde_json::Value;

#[derive(Debug, PartialEq)]
pub enum PathError {
    Syntax,
    Missing(String),
    WrongType(String),
}

enum Step<'a> {
    Key(&'a str),
    Index(usize),
}

fn parse_path(path: &str) -> Result<Vec<Step<'_>>, PathError> {
    let mut steps = Vec::new();
    let mut rest = path;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix('[') {
            let (digits, tail) = after.split_once(']').ok_or(PathError::Syntax)?;
            if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return Err(PathError::Syntax);
            }
            steps.push(Step::Index(digits.parse().map_err(|_| PathError::Syntax)?));
            rest = tail;
        } else {
            // Only the very first step may be a key without a leading dot.
            let body = if steps.is_empty() {
                rest
            } else {
                rest.strip_prefix('.').ok_or(PathError::Syntax)?
            };
            let end = body.find(['.', '[', ']']).unwrap_or(body.len());
            if end == 0 {
                return Err(PathError::Syntax);
            }
            steps.push(Step::Key(&body[..end]));
            rest = &body[end..];
        }
    }
    if steps.is_empty() {
        return Err(PathError::Syntax);
    }
    Ok(steps)
}

fn string_at<'a>(root: &'a Value, path: &str) -> Result<&'a str, PathError> {
    json_path_get(root, path)?
        .as_str()
        .ok_or_else(|| PathError::WrongType(path.to_string()))
}

pub fn json_path_get<'a>(root: &'a Value, path: &str) -> Result<&'a Value, PathError> {
    let steps = parse_path(path)?;
    let mut current = root;
    let mut walked = String::new();
    for step in steps {
        match step {
            Step::Key(key) => {
                let Value::Object(map) = current else {
                    return Err(PathError::WrongType(walked));
                };
                if !walked.is_empty() {
                    walked.push('.');
                }
                walked.push_str(key);
                current = map
                    .get(key)
                    .ok_or_else(|| PathError::Missing(walked.clone()))?;
            }
            Step::Index(index) => {
                let Value::Array(items) = current else {
                    return Err(PathError::WrongType(walked));
                };
                walked.push_str(&format!("[{index}]"));
                current = items
                    .get(index)
                    .ok_or_else(|| PathError::Missing(walked.clone()))?;
            }
        }
    }
    Ok(current)
}

pub fn account_data_parts(response: &Value) -> Result<(&str, &str), PathError> {
    let payload = string_at(response, "result.value.data[0]")?;
    let encoding = string_at(response, "result.value.data[1]")?;
    Ok((payload, encoding))
}
```

Full tested solution: [`src/solutions/p0534_json_path_get.rs`](../src/solutions/p0534_json_path_get.rs)

</details>
