# Problem 0929: Parse FIX Tag=Value Messages

- **Difficulty:** Medium
- **Topics:** `split_once`, `rsplit_once`, borrowed fields, `collect::<Result<Vec<_>, _>>`, error priority
- **Source:** Original · [`str::split_once`](https://doc.rust-lang.org/std/primitive.str.html#method.split_once), [`Iterator::collect`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.collect)

## Real-world context

**From job descriptions:** a low-latency trading role that pairs concurrent systems work with FIX and WebSocket connectivity and market data ([Keyrock: Senior Rust Engineer, Low-Latency Trading](https://freehire.me/jobs/senior-rust-engineer-low-latency-trading-remote-keyrock-lssx5ukd)).

Order gateways, drop-copy tools and log searchers read FIX messages such as `NewOrderSingle` (`35=D`) as flat tag=value text and then look fields up by tag number. This is the first layer of every FIX engine.

## Problem

A FIX message is a flat list of `tag=value` fields. Every field, including the last one, ends
with a delimiter. Real FIX uses the control byte SOH (`'\u{1}'`); logs usually show it as `|`,
so the delimiter is a parameter. Implement:

```text
pub fn parse(msg: &str, delimiter: char) -> Result<FixMessage<'_>, FixError>
impl<'a> FixMessage<'a> {
    pub fn get(&self, tag: u32) -> Option<&'a str>
    pub fn get_all(&self, tag: u32) -> Vec<&'a str>
}
```

`FixMessage { pub fields: Vec<(u32, &'a str)> }` holds the fields **in message order** and
borrows every value from `msg` (no `String` is allocated).

Parsing rules:

- An empty `msg` is `Err(FixError::Empty)`.
- A field is the text between delimiters. Its tag is everything before the **first** `=`, its
  value is everything after it. The value keeps any further `=` signs and spaces untouched.
- Per field, check in this order: no `=` gives `MissingEquals(i)`; a tag that is not a
  positive integer written with ASCII digits only (so `""`, `"x"`, `"+8"`, `"0"` and numbers
  that overflow `u32` are all bad) gives `BadTag(i)`; an empty value gives `EmptyValue(i)`.
  `i` is the 0-based index of the field.
- Fields are checked left to right and the first error wins. Text after the last delimiter
  (a final field without its delimiter, or a message with no delimiter at all) is
  `Err(FixError::MissingTerminator)`, but it is reported only when every terminated field is
  valid.
- `get` returns the value of the first field with that tag. `get_all` returns the values of
  every field with that tag in message order, which is how repeating groups are read.

## Examples

```text
parse("8=FIX.4.4|35=D|55=BTC-USD|", '|')
    ->  Ok(fields: [(8, "FIX.4.4"), (35, "D"), (55, "BTC-USD")])

parse("58=a=b c|", '|')            ->  Ok(fields: [(58, "a=b c")])
parse("448=ALICE|448=BOB|", '|')   ->  get(448) = Some("ALICE"), get_all(448) = ["ALICE", "BOB"]

parse("", '|')                     ->  Err(Empty)
parse("8=FIX.4.4|oops|", '|')      ->  Err(MissingEquals(1))
parse("x=1|", '|')                 ->  Err(BadTag(0))
parse("35=|", '|')                 ->  Err(EmptyValue(0))
parse("8=FIX.4.4|35=D", '|')       ->  Err(MissingTerminator)
```

## Constraints

- `msg` may be any `&str`; the parser must never panic.
- Tags are `u32`. Values are not interpreted: `38=100` stays the text `"100"`.

## Hints

1. `msg.rsplit_once(delimiter)` separates the terminated fields from whatever follows the last
   delimiter.
2. `body.split(delimiter).enumerate()` gives each field with its index. Mapping every field
   through a function that returns `Result` and collecting into `Result<Vec<_>, _>` stops at
   the first error.
3. `"+8".parse::<u32>()` succeeds, so check that the tag is all ASCII digits before parsing.

## Starter code

Write your code in [`src/practice/p0929_fix_tag_value_parse.rs`](../src/practice/p0929_fix_tag_value_parse.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0929
```

```rust
#[derive(Debug, PartialEq, Eq)]
pub struct FixMessage<'a> {
    pub fields: Vec<(u32, &'a str)>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum FixError {
    Empty,
    MissingEquals(usize),
    BadTag(usize),
    EmptyValue(usize),
    MissingTerminator,
}

pub fn parse(msg: &str, delimiter: char) -> Result<FixMessage<'_>, FixError> {
    todo!("Write your solution here")
}

impl<'a> FixMessage<'a> {
    pub fn get(&self, tag: u32) -> Option<&'a str> {
        todo!("Write your solution here")
    }

    pub fn get_all(&self, tag: u32) -> Vec<&'a str> {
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

    const NEW_ORDER: &str = "8=FIX.4.4|9=108|35=D|49=BUYER|56=EXCH|34=2|52=20260102-09:30:00.000|11=ord-1001|55=BTC-USD|54=1|38=100|40=2|44=64250.5|59=0|10=236|";

    #[test]
    fn parses_a_new_order_single_in_message_order() {
        let msg = parse(NEW_ORDER, '|').unwrap();
        assert_eq!(msg.fields.len(), 15);
        assert_eq!(msg.fields[0], (8, "FIX.4.4"));
        assert_eq!(msg.fields[2], (35, "D"));
        assert_eq!(msg.fields[14], (10, "236"));
        assert_eq!(msg.get(55), Some("BTC-USD"));
        assert_eq!(msg.get(44), Some("64250.5"));
        assert_eq!(msg.get(52), Some("20260102-09:30:00.000"));
        assert_eq!(msg.get(999), None);
    }

    #[test]
    fn small_example_matches_the_statement() {
        let msg = parse("8=FIX.4.4|35=D|55=BTC-USD|", '|').unwrap();
        assert_eq!(msg.fields, vec![(8, "FIX.4.4"), (35, "D"), (55, "BTC-USD")]);
    }

    #[test]
    fn works_with_the_real_soh_delimiter() {
        let wire = NEW_ORDER.replace('|', "\u{1}");
        let msg = parse(&wire, '\u{1}').unwrap();
        assert_eq!(msg.get(35), Some("D"));
        assert_eq!(msg.get(10), Some("236"));
        // with the wrong delimiter nothing is terminated
        assert_eq!(parse(&wire, '|'), Err(FixError::MissingTerminator));
    }

    #[test]
    fn values_keep_equals_signs_and_spaces() {
        let msg = parse("58=a=b c|", '|').unwrap();
        assert_eq!(msg.fields, vec![(58, "a=b c")]);
    }

    #[test]
    fn repeating_tags_are_all_kept_in_order() {
        let msg = parse("453=2|448=ALICE|447=D|452=1|448=BOB|447=D|452=3|", '|').unwrap();
        assert_eq!(msg.get(448), Some("ALICE"));
        assert_eq!(msg.get_all(448), vec!["ALICE", "BOB"]);
        assert_eq!(msg.get_all(452), vec!["1", "3"]);
        assert!(msg.get_all(1).is_empty());
    }

    #[test]
    fn bad_fields_report_their_index() {
        assert_eq!(parse("", '|'), Err(FixError::Empty));
        assert_eq!(
            parse("8=FIX.4.4|oops|", '|'),
            Err(FixError::MissingEquals(1))
        );
        assert_eq!(parse("35=D||55=X|", '|'), Err(FixError::MissingEquals(1)));
        assert_eq!(parse("|", '|'), Err(FixError::MissingEquals(0)));
        assert_eq!(parse("35=|", '|'), Err(FixError::EmptyValue(0)));
        assert_eq!(parse("8=FIX.4.4|35=|", '|'), Err(FixError::EmptyValue(1)));
    }

    #[test]
    fn tags_are_positive_decimal_integers() {
        for bad in [
            "x=1|",
            "+8=FIX.4.4|",
            "-1=1|",
            "0=1|",
            "=5|",
            "99999999999=1|",
        ] {
            assert_eq!(parse(bad, '|'), Err(FixError::BadTag(0)), "{bad}");
        }
        assert_eq!(
            parse("4294967295=1|", '|').unwrap().fields,
            [(u32::MAX, "1")]
        );
    }

    #[test]
    fn the_first_error_wins_and_bad_tag_beats_empty_value() {
        assert_eq!(parse("x=|", '|'), Err(FixError::BadTag(0)));
        assert_eq!(parse("8=A|x|y=|", '|'), Err(FixError::MissingEquals(1)));
        assert_eq!(parse("8=A|35=|x|", '|'), Err(FixError::EmptyValue(1)));
    }

    #[test]
    fn an_unterminated_tail_is_reported_last() {
        assert_eq!(
            parse("8=FIX.4.4|35=D", '|'),
            Err(FixError::MissingTerminator)
        );
        assert_eq!(parse("35=D", '|'), Err(FixError::MissingTerminator));
        assert_eq!(
            parse("8=FIX.4.4|bad", '|'),
            Err(FixError::MissingTerminator)
        );
        // an invalid terminated field is reported before the missing terminator
        assert_eq!(parse("x=1|35=D", '|'), Err(FixError::BadTag(0)));
    }

    #[test]
    fn values_borrow_from_the_input() {
        let msg = parse(NEW_ORDER, '|').unwrap();
        let start = NEW_ORDER.find("BTC-USD").unwrap();
        assert_eq!(msg.get(55).unwrap().as_ptr(), NEW_ORDER[start..].as_ptr());
    }

    #[test]
    fn a_value_can_outlive_the_message_struct() {
        let side = {
            let msg = parse(NEW_ORDER, '|').unwrap();
            msg.get(54)
        };
        assert_eq!(side, Some("1"));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** split off the unterminated tail with `rsplit_once`, parse the terminated fields one by
one with a helper that returns `Result`, and collect. Check the tail only after the fields, which
gives the required error priority.

**Rust concepts:**
- [`split_once`](https://doc.rust-lang.org/std/primitive.str.html#method.split_once) splits at
  the first match only, so a value may contain `=`.
- `FixMessage<'a>` and `get -> Option<&'a str>` return slices of the input, not of the message
  struct, so values can outlive the `FixMessage`.
- `collect::<Result<Vec<_>, _>>()` turns an iterator of `Result`s into one `Result` and stops at
  the first `Err`.
- `u32::from_str` accepts a leading `+`. Real parsers validate the characters first.

```rust
#[derive(Debug, PartialEq, Eq)]
pub struct FixMessage<'a> {
    pub fields: Vec<(u32, &'a str)>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum FixError {
    Empty,
    MissingEquals(usize),
    BadTag(usize),
    EmptyValue(usize),
    MissingTerminator,
}

fn parse_field(index: usize, field: &str) -> Result<(u32, &str), FixError> {
    let (tag, value) = field
        .split_once('=')
        .ok_or(FixError::MissingEquals(index))?;
    let tag = Some(tag)
        .filter(|tag| tag.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|tag| tag.parse::<u32>().ok())
        .filter(|&tag| tag > 0)
        .ok_or(FixError::BadTag(index))?;
    if value.is_empty() {
        return Err(FixError::EmptyValue(index));
    }
    Ok((tag, value))
}

pub fn parse(msg: &str, delimiter: char) -> Result<FixMessage<'_>, FixError> {
    if msg.is_empty() {
        return Err(FixError::Empty);
    }
    let Some((body, tail)) = msg.rsplit_once(delimiter) else {
        return Err(FixError::MissingTerminator);
    };
    let fields = body
        .split(delimiter)
        .enumerate()
        .map(|(index, field)| parse_field(index, field))
        .collect::<Result<Vec<_>, _>>()?;
    if !tail.is_empty() {
        return Err(FixError::MissingTerminator);
    }
    Ok(FixMessage { fields })
}

impl<'a> FixMessage<'a> {
    pub fn get(&self, tag: u32) -> Option<&'a str> {
        self.fields
            .iter()
            .find(|(t, _)| *t == tag)
            .map(|&(_, value)| value)
    }

    pub fn get_all(&self, tag: u32) -> Vec<&'a str> {
        self.fields
            .iter()
            .filter(|(t, _)| *t == tag)
            .map(|&(_, value)| value)
            .collect()
    }
}
```

Full tested solution: [`src/solutions/p0929_fix_tag_value_parse.rs`](../src/solutions/p0929_fix_tag_value_parse.rs)

</details>
