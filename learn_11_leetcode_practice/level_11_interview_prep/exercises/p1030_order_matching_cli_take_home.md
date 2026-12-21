# Problem 1030: Order Matching CLI Take-Home

- **Difficulty:** Hard
- **Topics:** limit order book, price-time priority, `BTreeMap` of `VecDeque` levels, partial fills, IOC and GFD, text protocol parsing, exact output format
- **Source:** Original · [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html), [`VecDeque`](https://doc.rust-lang.org/std/collections/struct.VecDeque.html), [`str::split_ascii_whitespace`](https://doc.rust-lang.org/std/primitive.str.html#method.split_ascii_whitespace)

## Real-world context

**From interviews:** an online-assessment take-home from a trading firm asks for an order matching engine that accepts BUY, SELL, MODIFY, CANCEL and PRINT commands, matches by price and then time priority, supports partial fills and runs under a time limit ([PracHub: order matching engine (Akuna)](https://prachub.com/interview-questions/implement-an-order-matching-engine-supporting-buy-sell-modify-cancel-and-print)).

Every central limit order book (an exchange, an on-chain order book program, a market-making simulator) runs this loop. Automated graders compare the output text byte for byte, so one extra space or a wrong line order fails the run; this problem fixes the format below so that you can practise exactly that.

**Time box:** 90 minutes.

## Problem

Build a matching engine driven by text commands, one per line. Tokens are separated by one or
more ASCII spaces or tabs. Command words and the words `BUY`, `SELL`, `GFD`, `IOC` are
upper case.

```text
BUY  <GFD|IOC> <price> <quantity> <order_id>
SELL <GFD|IOC> <price> <quantity> <order_id>
MODIFY <order_id> <BUY|SELL> <new_price> <new_quantity>
CANCEL <order_id>
PRINT
```

`price` and `quantity` are decimal integers from 1 to 1,000,000,000 (prices are in ticks),
written with ASCII digits only: a sign (`+1`, `-1`), a decimal point or a value outside that
range makes the token invalid. `order_id` is any single token. **GFD** (good for day) rests in the book if it is not filled;
**IOC** (immediate or cancel) never rests: whatever it cannot fill at once is dropped.

You write:

```text
pub fn parse_command(line: &str) -> Result<Command, ParseError>
pub struct Engine;                                   // Engine::new()
impl Engine {
    pub fn execute(&mut self, command: Command) -> Vec<String>   // the output lines
    pub fn process_line(&mut self, line: &str) -> Vec<String>    // parse + execute
}
pub fn run(input: &str) -> String                    // whole script in, whole output out
```

**Matching.** A buy at price `p` matches resting sells with price `<= p`; a sell at price `p`
matches resting buys with price `>= p`. The best price goes first (lowest sell, highest buy);
at the same price the order that arrived first goes first (price-time priority). The incoming
order trades with one resting order at a time, for `min(remaining, resting quantity)`, until
it is filled or nothing crosses. A trade happens at the **resting** order's price. Each trade
prints one line:

```text
TRADE <resting_id> <resting_price> <quantity> <incoming_id> <incoming_price> <quantity>
```

(the quantity appears twice, and `incoming_price` is the incoming order's own limit price). The
trade lines of one command appear in the order the trades happened.

**Commands.**

- `BUY` / `SELL`: if `order_id` is already resting in the book, the command is ignored.
  Otherwise match as above; then a GFD order with quantity left rests at the **back** of the
  queue at its price.
- `CANCEL id`: removes the resting order `id`. Unknown id: ignored.
- `MODIFY id side price quantity`: if `id` is resting, it is removed and re-entered as a new
  **GFD** order with the new side, price and quantity (it may switch sides). It goes to the
  back of its queue, losing time priority, even if only the quantity changed, and it can
  trade immediately if its new price crosses; it is then the incoming order of those
  trades. Unknown id (including an id that was an IOC or is fully filled): ignored.
- `PRINT`: prints the book as the line `SELL:`, then one line `<price> <total_quantity>` per
  price level of the sell side **from the highest price to the lowest**, then the line
  `BUY:`, then the same for the buy side (highest price first). A side without orders prints
  only its header line.

**Invalid lines** (unknown command, wrong number of arguments, bad number, bad side or
time-in-force word, blank line) produce no output and change nothing, but `parse_command`
tells them apart with a typed error:

```text
pub enum ParseError {
    Empty,                                        // blank line
    UnknownCommand(String),                       // the first token
    WrongArgumentCount { expected: usize, got: usize },   // arguments after the command word
    InvalidToken { field: &'static str, value: String },  // first bad token, left to right
}
```

The `field` names are `"time in force"`, `"price"`, `"quantity"` and `"side"`. Checks run in
this order: blank line, command word, argument count, then each argument left to right.
`run` joins every output line with a trailing newline (`"\n"` after each line, so no output
at all is the empty string).

## Examples

```text
input                                 output
SELL GFD 1000 10 s1
SELL GFD 1000 5 s2
SELL GFD 1010 20 s3
BUY GFD 995 4 b1
PRINT                                 SELL:
                                      1010 20
                                      1000 15
                                      BUY:
                                      995 4
BUY IOC 1005 12 b2                    TRADE s1 1000 10 b2 1005 10
                                      TRADE s2 1000 2 b2 1005 2
PRINT                                 SELL:
                                      1010 20
                                      1000 3
                                      BUY:
                                      995 4

BUY GFD 100 5 a      BUY GFD 100 5 b      MODIFY a BUY 100 5      SELL IOC 100 5 c
  -> after the MODIFY, order a is behind b: the SELL prints
     TRADE b 100 5 c 100 5
```

## Constraints

- Up to 200,000 commands; each must be fast (about `O(log n)` per price level it touches), so
  `CANCEL` must not scan the whole book: look the order up by id first, then look only at the
  queue at its price.
- Std only. Output goes through return values; the engine never prints.
- Quantities add up to far less than `u64::MAX`.

## What reviewers look for

- **Tests:** every rule above has a case: price priority, time priority, partial fill, IOC
  remainder, sweep over several levels, trade price, `MODIFY` losing priority, `MODIFY` that
  crosses, `CANCEL`, duplicate and unknown ids, malformed lines, `PRINT` aggregation and order.
- **Error handling:** malformed input never panics; `parse_command` returns typed errors and
  the engine decides what to do with them.
- **README trade-offs:** why two `BTreeMap<price, VecDeque<order>>` plus an id index
  (complexities, what would change with a flat array of price levels), how you handle
  integer overflow, and what you would log.

## Follow-ups

1. An order can be reduced in size without losing its place in the queue on real exchanges.
   How would you change `MODIFY` to allow that, and why can the price change never keep priority?
2. Prices are integers (ticks). Why is that the right choice for the book, and where does
   the conversion to a decimal price happen?
3. Add a self-trade-prevention rule: an incoming order must not trade with a resting order
   of the same trader. What are the options (cancel oldest, cancel newest, cancel both)?

## Hints

1. Two maps from price to a queue: `bids: BTreeMap<u64, VecDeque<Resting>>` (best = last key)
   and `asks` (best = first key), and `live: HashMap<String, (Side, u64)>` for cancels.
2. `BTreeMap::first_entry` / `last_entry` give the best level; remove the level when its
   queue empties, so the best-price lookup never sees an empty queue.
3. Make `MODIFY` "cancel, then submit as GFD" and reuse the code of `BUY` / `SELL`.

## Starter code

Write your code in [`src/practice/p1030_order_matching_cli_take_home.rs`](../src/practice/p1030_order_matching_cli_take_home.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1030
```

```rust
use std::collections::{BTreeMap, HashMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeInForce {
    Gfd,
    Ioc,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Order {
        side: Side,
        time_in_force: TimeInForce,
        price: u64,
        quantity: u64,
        id: String,
    },
    Modify {
        id: String,
        side: Side,
        price: u64,
        quantity: u64,
    },
    Cancel {
        id: String,
    },
    Print,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    UnknownCommand(String),
    WrongArgumentCount { expected: usize, got: usize },
    InvalidToken { field: &'static str, value: String },
}

pub fn parse_command(line: &str) -> Result<Command, ParseError> {
    todo!("Write your solution here")
}

#[derive(Default)]
pub struct Engine {}

impl Engine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn execute(&mut self, command: Command) -> Vec<String> {
        todo!("Write your solution here")
    }

    pub fn process_line(&mut self, line: &str) -> Vec<String> {
        todo!("Write your solution here")
    }
}

pub fn run(input: &str) -> String {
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

    fn out(lines: &[&str]) -> String {
        lines.iter().map(|line| format!("{line}\n")).collect()
    }

    fn order(side: Side, tif: TimeInForce, price: u64, quantity: u64, id: &str) -> Command {
        Command::Order {
            side,
            time_in_force: tif,
            price,
            quantity,
            id: id.to_string(),
        }
    }

    #[test]
    fn the_example_of_the_statement() {
        let script = "SELL GFD 1000 10 s1\nSELL GFD 1000 5 s2\nSELL GFD 1010 20 s3\n\
                      BUY GFD 995 4 b1\nPRINT\nBUY IOC 1005 12 b2\nPRINT\n";
        let expected = out(&[
            "SELL:",
            "1010 20",
            "1000 15",
            "BUY:",
            "995 4",
            "TRADE s1 1000 10 b2 1005 10",
            "TRADE s2 1000 2 b2 1005 2",
            "SELL:",
            "1010 20",
            "1000 3",
            "BUY:",
            "995 4",
        ]);
        assert_eq!(run(script), expected);
    }

    #[test]
    fn an_empty_book_prints_only_the_headers_and_no_output_is_the_empty_string() {
        assert_eq!(run("PRINT\n"), out(&["SELL:", "BUY:"]));
        assert_eq!(run(""), "");
        assert_eq!(run("BUY GFD 5 5 a\nCANCEL a\n"), "");
    }

    #[test]
    fn the_best_price_trades_first() {
        let script = "SELL GFD 1000 5 a\nSELL GFD 990 5 b\nSELL GFD 995 5 c\n\
                      BUY IOC 1000 7 x\nPRINT\n";
        assert_eq!(
            run(script),
            out(&[
                "TRADE b 990 5 x 1000 5",
                "TRADE c 995 2 x 1000 2",
                "SELL:",
                "1000 5",
                "995 3",
                "BUY:",
            ])
        );
        let sells_first = "BUY GFD 100 5 a\nBUY GFD 110 5 b\nSELL IOC 90 7 x\n";
        assert_eq!(
            run(sells_first),
            out(&["TRADE b 110 5 x 90 5", "TRADE a 100 2 x 90 2"])
        );
    }

    #[test]
    fn orders_at_the_same_price_trade_in_arrival_order() {
        let script = "SELL GFD 100 3 first\nSELL GFD 100 3 second\nSELL GFD 100 3 third\n\
                      BUY IOC 100 7 x\nPRINT\n";
        assert_eq!(
            run(script),
            out(&[
                "TRADE first 100 3 x 100 3",
                "TRADE second 100 3 x 100 3",
                "TRADE third 100 1 x 100 1",
                "SELL:",
                "100 2",
                "BUY:",
            ])
        );
    }

    #[test]
    fn a_trade_happens_at_the_resting_price() {
        let script = "SELL GFD 1000 5 s\nBUY GFD 1010 5 b\n";
        assert_eq!(run(script), out(&["TRADE s 1000 5 b 1010 5"]));
        let script = "BUY GFD 1010 5 b\nSELL GFD 1000 5 s\n";
        assert_eq!(run(script), out(&["TRADE b 1010 5 s 1000 5"]));
    }

    #[test]
    fn a_gfd_remainder_rests_and_an_ioc_remainder_is_dropped() {
        let gfd = "SELL GFD 100 6 s\nBUY GFD 100 10 b\nPRINT\n";
        assert_eq!(
            run(gfd),
            out(&["TRADE s 100 6 b 100 6", "SELL:", "BUY:", "100 4"])
        );
        let ioc = "SELL GFD 100 6 s\nBUY IOC 100 10 b\nPRINT\n";
        assert_eq!(run(ioc), out(&["TRADE s 100 6 b 100 6", "SELL:", "BUY:"]));
        // An IOC that crosses nothing leaves no trace and does not block its id.
        let none = "BUY IOC 90 5 x\nPRINT\nBUY GFD 90 5 x\nPRINT\n";
        assert_eq!(run(none), out(&["SELL:", "BUY:", "SELL:", "BUY:", "90 5"]));
    }

    #[test]
    fn a_sweep_stops_at_the_limit_price() {
        let script = "SELL GFD 100 2 a\nSELL GFD 101 2 b\nSELL GFD 102 2 c\n\
                      BUY GFD 101 10 x\nPRINT\n";
        assert_eq!(
            run(script),
            out(&[
                "TRADE a 100 2 x 101 2",
                "TRADE b 101 2 x 101 2",
                "SELL:",
                "102 2",
                "BUY:",
                "101 6",
            ])
        );
    }

    #[test]
    fn cancel_removes_only_the_named_order() {
        let script = "BUY GFD 100 5 a\nBUY GFD 100 7 b\nCANCEL a\nCANCEL nobody\nPRINT\n\
                      SELL IOC 100 20 x\nBUY GFD 100 1 a\nPRINT\n";
        assert_eq!(
            run(script),
            out(&[
                "SELL:",
                "BUY:",
                "100 7",
                "TRADE b 100 7 x 100 7",
                "SELL:",
                "BUY:",
                "100 1",
            ])
        );
    }

    #[test]
    fn a_filled_order_id_can_be_used_again_but_a_resting_one_cannot() {
        let script = "SELL GFD 100 5 s\nBUY GFD 100 5 b\nBUY GFD 100 5 s\nPRINT\n";
        // Order s is fully filled by b, so the id is free again.
        assert_eq!(
            run(script),
            out(&["TRADE s 100 5 b 100 5", "SELL:", "BUY:", "100 5"])
        );
        // While `a` rests, a second order with the same id is ignored, whatever its side.
        let duplicate = "BUY GFD 100 5 a\nBUY GFD 200 9 a\nSELL GFD 150 1 a\nPRINT\n";
        assert_eq!(run(duplicate), out(&["SELL:", "BUY:", "100 5"]));
    }

    #[test]
    fn modify_loses_time_priority_even_when_only_the_quantity_changes() {
        let script = "BUY GFD 100 5 a\nBUY GFD 100 5 b\nMODIFY a BUY 100 5\nSELL IOC 100 5 c\n";
        assert_eq!(run(script), out(&["TRADE b 100 5 c 100 5"]));
        let smaller = "BUY GFD 100 5 a\nBUY GFD 100 5 b\nMODIFY a BUY 100 3\nSELL IOC 100 8 c\n";
        assert_eq!(
            run(smaller),
            out(&["TRADE b 100 5 c 100 5", "TRADE a 100 3 c 100 3"])
        );
    }

    #[test]
    fn modify_changes_price_quantity_and_side() {
        let script = "BUY GFD 100 5 a\nMODIFY a BUY 105 8\nPRINT\nMODIFY a SELL 120 2\nPRINT\n";
        assert_eq!(
            run(script),
            out(&["SELL:", "BUY:", "105 8", "SELL:", "120 2", "BUY:"])
        );
    }

    #[test]
    fn a_modify_that_crosses_trades_and_is_the_incoming_order() {
        let script = "SELL GFD 100 4 s\nBUY GFD 90 10 b\nMODIFY b BUY 100 10\nPRINT\n";
        assert_eq!(
            run(script),
            out(&["TRADE s 100 4 b 100 4", "SELL:", "BUY:", "100 6"])
        );
    }

    #[test]
    fn modify_of_an_unknown_ioc_or_filled_order_is_ignored() {
        let script = "BUY IOC 100 5 i\nMODIFY i BUY 100 5\nMODIFY ghost SELL 1 1\n\
                      SELL GFD 100 5 s\nBUY GFD 100 5 f\nMODIFY f BUY 100 9\nPRINT\n";
        assert_eq!(
            run(script),
            out(&["TRADE s 100 5 f 100 5", "SELL:", "BUY:"])
        );
    }

    #[test]
    fn print_aggregates_levels_and_lists_both_sides_from_the_highest_price() {
        let script = "BUY GFD 100 1 a\nBUY GFD 100 2 b\nBUY GFD 90 4 c\nBUY GFD 95 8 d\n\
                      SELL GFD 130 1 e\nSELL GFD 110 2 f\nSELL GFD 110 3 g\nPRINT\n";
        assert_eq!(
            run(script),
            out(&["SELL:", "130 1", "110 5", "BUY:", "100 3", "95 8", "90 4"])
        );
    }

    #[test]
    fn invalid_lines_are_ignored_and_change_nothing() {
        let bad = [
            "",
            "   ",
            "HOLD GFD 1 1 a",
            "buy GFD 1 1 a",
            "BUY GFD 1 1",
            "BUY GFD 1 1 a extra",
            "BUY FOK 1 1 a",
            "BUY GFD 0 1 a",
            "BUY GFD 1 0 a",
            "BUY GFD -1 1 a",
            "BUY GFD +1 1 a",
            "BUY GFD 1.5 1 a",
            "BUY GFD 1000000001 1 a",
            "BUY GFD 99999999999999999999999 1 a",
            "MODIFY a HOLD 1 1",
            "MODIFY a BUY 1",
            "CANCEL",
            "CANCEL a b",
            "PRINT now",
        ];
        let mut engine = Engine::new();
        engine.process_line("BUY GFD 50 5 keep");
        for line in bad {
            assert_eq!(engine.process_line(line), Vec::<String>::new(), "{line:?}");
        }
        assert_eq!(
            engine.process_line("PRINT"),
            out(&["SELL:", "BUY:", "50 5"])
                .lines()
                .map(str::to_string)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn tabs_and_repeated_spaces_separate_tokens() {
        let script = "SELL\tGFD   100  5\ts\nBUY GFD 100 5 b\n";
        assert_eq!(run(script), out(&["TRADE s 100 5 b 100 5"]));
    }

    #[test]
    fn parse_command_returns_typed_commands_and_errors() {
        assert_eq!(
            parse_command("BUY GFD 100 7 a1"),
            Ok(order(Side::Buy, TimeInForce::Gfd, 100, 7, "a1"))
        );
        assert_eq!(
            parse_command("SELL IOC 1000000000 1 z"),
            Ok(order(Side::Sell, TimeInForce::Ioc, 1_000_000_000, 1, "z"))
        );
        assert_eq!(
            parse_command("MODIFY a SELL 5 6"),
            Ok(Command::Modify {
                id: "a".into(),
                side: Side::Sell,
                price: 5,
                quantity: 6
            })
        );
        assert_eq!(
            parse_command("CANCEL a"),
            Ok(Command::Cancel { id: "a".into() })
        );
        assert_eq!(parse_command("  PRINT  "), Ok(Command::Print));

        assert_eq!(parse_command(" \t"), Err(ParseError::Empty));
        assert_eq!(
            parse_command("HOLD"),
            Err(ParseError::UnknownCommand("HOLD".into()))
        );
        assert_eq!(
            parse_command("BUY GFD 1"),
            Err(ParseError::WrongArgumentCount {
                expected: 4,
                got: 2
            })
        );
        assert_eq!(
            parse_command("PRINT x"),
            Err(ParseError::WrongArgumentCount {
                expected: 0,
                got: 1
            })
        );
        let token = |field, value: &str| ParseError::InvalidToken {
            field,
            value: value.into(),
        };
        assert_eq!(
            parse_command("BUY DAY 1 1 a"),
            Err(token("time in force", "DAY"))
        );
        assert_eq!(parse_command("BUY GFD x 1 a"), Err(token("price", "x")));
        assert_eq!(parse_command("BUY GFD 1 0 a"), Err(token("quantity", "0")));
        assert_eq!(
            parse_command("MODIFY a LONG 1 1"),
            Err(token("side", "LONG"))
        );
        // The first bad token wins, left to right.
        assert_eq!(parse_command("BUY GFD 0 0 a"), Err(token("price", "0")));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** each side is a `BTreeMap` from price to a FIFO queue; the best level is the first
(asks) or last (bids) entry. An incoming order loops over the best opposite level while it
crosses, filling the front order of the queue. A `HashMap` from order id to `(side, price)`
makes duplicate checks and cancels cheap. `PRINT` sums each queue.

**Complexity:** `O(log L)` per level touched plus `O(1)` per fill (`L` = price levels);
`CANCEL` is `O(log L + q)` for the queue length `q` at that price.

**Rust concepts:**
- `BTreeMap::first_entry` / `last_entry` return an `OccupiedEntry` that can read the key and
  remove the level without a second lookup
  ([`first_entry`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.first_entry)).
- Destructuring `let Engine { bids, asks, live } = self;` splits the borrow so that one level
  and the id index can be mutated at the same time.
- `str::split_ascii_whitespace` yields tokens without allocating; a typed `ParseError` keeps
  "what went wrong" apart from "what to do about it".

```rust
use std::collections::{BTreeMap, HashMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeInForce {
    Gfd,
    Ioc,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Order {
        side: Side,
        time_in_force: TimeInForce,
        price: u64,
        quantity: u64,
        id: String,
    },
    Modify {
        id: String,
        side: Side,
        price: u64,
        quantity: u64,
    },
    Cancel {
        id: String,
    },
    Print,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    UnknownCommand(String),
    WrongArgumentCount { expected: usize, got: usize },
    InvalidToken { field: &'static str, value: String },
}

pub fn parse_command(line: &str) -> Result<Command, ParseError> {
    let mut tokens = line.split_ascii_whitespace();
    let word = tokens.next().ok_or(ParseError::Empty)?;
    let args: Vec<&str> = tokens.collect();
    let expected = match word {
        "BUY" | "SELL" | "MODIFY" => 4,
        "CANCEL" => 1,
        "PRINT" => 0,
        _ => return Err(ParseError::UnknownCommand(word.to_string())),
    };
    if args.len() != expected {
        return Err(ParseError::WrongArgumentCount {
            expected,
            got: args.len(),
        });
    }
    match word {
        "BUY" | "SELL" => {
            let side = if word == "BUY" { Side::Buy } else { Side::Sell };
            Ok(Command::Order {
                side,
                time_in_force: parse_time_in_force(args[0])?,
                price: parse_number("price", args[1])?,
                quantity: parse_number("quantity", args[2])?,
                id: args[3].to_string(),
            })
        }
        "MODIFY" => Ok(Command::Modify {
            id: args[0].to_string(),
            side: parse_side(args[1])?,
            price: parse_number("price", args[2])?,
            quantity: parse_number("quantity", args[3])?,
        }),
        "CANCEL" => Ok(Command::Cancel {
            id: args[0].to_string(),
        }),
        _ => Ok(Command::Print),
    }
}

fn invalid(field: &'static str, value: &str) -> ParseError {
    ParseError::InvalidToken {
        field,
        value: value.to_string(),
    }
}

fn parse_number(field: &'static str, token: &str) -> Result<u64, ParseError> {
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(invalid(field, token));
    }
    match token.parse::<u64>() {
        Ok(value @ 1..=1_000_000_000) => Ok(value),
        _ => Err(invalid(field, token)),
    }
}

fn parse_side(token: &str) -> Result<Side, ParseError> {
    match token {
        "BUY" => Ok(Side::Buy),
        "SELL" => Ok(Side::Sell),
        _ => Err(invalid("side", token)),
    }
}

fn parse_time_in_force(token: &str) -> Result<TimeInForce, ParseError> {
    match token {
        "GFD" => Ok(TimeInForce::Gfd),
        "IOC" => Ok(TimeInForce::Ioc),
        _ => Err(invalid("time in force", token)),
    }
}

struct Resting {
    id: String,
    quantity: u64,
}

#[derive(Default)]
pub struct Engine {
    bids: BTreeMap<u64, VecDeque<Resting>>,
    asks: BTreeMap<u64, VecDeque<Resting>>,
    /// Resting order id -> (side, price).
    live: HashMap<String, (Side, u64)>,
}

impl Engine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn execute(&mut self, command: Command) -> Vec<String> {
        let mut out = Vec::new();
        match command {
            Command::Order {
                side,
                time_in_force,
                price,
                quantity,
                id,
            } => {
                if !self.live.contains_key(&id) {
                    self.submit(side, time_in_force, price, quantity, id, &mut out);
                }
            }
            Command::Modify {
                id,
                side,
                price,
                quantity,
            } => {
                if self.cancel(&id) {
                    self.submit(side, TimeInForce::Gfd, price, quantity, id, &mut out);
                }
            }
            Command::Cancel { id } => {
                self.cancel(&id);
            }
            Command::Print => {
                out.push("SELL:".to_string());
                print_side(&self.asks, &mut out);
                out.push("BUY:".to_string());
                print_side(&self.bids, &mut out);
            }
        }
        out
    }

    pub fn process_line(&mut self, line: &str) -> Vec<String> {
        match parse_command(line) {
            Ok(command) => self.execute(command),
            Err(_) => Vec::new(),
        }
    }

    /// Removes a resting order. Returns false for an unknown id.
    fn cancel(&mut self, id: &str) -> bool {
        let Some((side, price)) = self.live.remove(id) else {
            return false;
        };
        let book = match side {
            Side::Buy => &mut self.bids,
            Side::Sell => &mut self.asks,
        };
        if let Some(queue) = book.get_mut(&price) {
            queue.retain(|resting| resting.id != id);
            if queue.is_empty() {
                book.remove(&price);
            }
        }
        true
    }

    fn submit(
        &mut self,
        side: Side,
        time_in_force: TimeInForce,
        price: u64,
        mut quantity: u64,
        id: String,
        out: &mut Vec<String>,
    ) {
        let Engine { bids, asks, live } = self;
        let (book, opposite) = match side {
            Side::Buy => (bids, asks),
            Side::Sell => (asks, bids),
        };
        while quantity > 0 {
            let best = match side {
                Side::Buy => opposite.first_entry(),
                Side::Sell => opposite.last_entry(),
            };
            let Some(mut level) = best else { break };
            let level_price = *level.key();
            let crosses = match side {
                Side::Buy => level_price <= price,
                Side::Sell => level_price >= price,
            };
            if !crosses {
                break;
            }
            let queue = level.get_mut();
            while quantity > 0 {
                let Some(resting) = queue.front_mut() else {
                    break;
                };
                let fill = quantity.min(resting.quantity);
                out.push(format!(
                    "TRADE {} {level_price} {fill} {id} {price} {fill}",
                    resting.id
                ));
                resting.quantity -= fill;
                quantity -= fill;
                if resting.quantity == 0
                    && let Some(done) = queue.pop_front()
                {
                    live.remove(&done.id);
                }
            }
            if queue.is_empty() {
                level.remove();
            }
        }
        if quantity > 0 && time_in_force == TimeInForce::Gfd {
            book.entry(price).or_default().push_back(Resting {
                id: id.clone(),
                quantity,
            });
            live.insert(id, (side, price));
        }
    }
}

fn print_side(book: &BTreeMap<u64, VecDeque<Resting>>, out: &mut Vec<String>) {
    for (price, queue) in book.iter().rev() {
        let total: u64 = queue.iter().map(|resting| resting.quantity).sum();
        out.push(format!("{price} {total}"));
    }
}

pub fn run(input: &str) -> String {
    let mut engine = Engine::new();
    let mut output = String::new();
    for line in input.lines() {
        for out_line in engine.process_line(line) {
            output.push_str(&out_line);
            output.push('\n');
        }
    }
    output
}
```

Full tested solution: [`src/solutions/p1030_order_matching_cli_take_home.rs`](../src/solutions/p1030_order_matching_cli_take_home.rs)

</details>
