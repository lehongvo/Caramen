# Problem 0233: A Case-Insensitive Symbol with Consistent `Eq`, `Hash` and `Ord`

- **Difficulty:** Medium
- **Topics:** `PartialEq`/`Eq`, `Hash`, `Ord`, the `a == b` implies `hash(a) == hash(b)` contract, `HashMap`, `HashSet`, `BTreeSet`
- **Source:** Original · [`Hash`](https://doc.rust-lang.org/std/hash/trait.Hash.html), [`Eq`](https://doc.rust-lang.org/std/cmp/trait.Eq.html), [`Ord`](https://doc.rust-lang.org/std/cmp/trait.Ord.html)

## Real-world context

**From interviews:** a bank of the Rust idioms that interviewers ask about most often
([interviewing.io: Rust interview questions](https://interviewing.io/rust-interview-questions)).

Order books, price caches and subscription tables are keyed by market symbol, and clients send
`sol/usdc`, `SOL/USDC` or `Sol/Usdc` for the same market. If `Eq` and `Hash` disagree, a
`HashMap` stores one market under two keys or never finds the key again, with no error.

## Problem

`Symbol` wraps the text of a market symbol and keeps the spelling it was created with. Two
symbols are the **same market** when their texts are equal after converting **ASCII** letters
to lower case. Bytes that are not ASCII letters are compared as they are, so the Rust strings
`"caf\u{e9}"` and `"CAF\u{c9}"` (accented `e` and accented `E`) are different symbols. The types
are given:

```text
pub struct Symbol(String);
Symbol::new(text: &str) -> Symbol
Symbol::as_str(&self) -> &str
pub struct PriceBook { prices: HashMap<Symbol, u64> }
```

Implement:

```text
impl PartialEq for Symbol  { fn eq(&self, other: &Self) -> bool }
impl Hash for Symbol       { fn hash<H: Hasher>(&self, state: &mut H) }
impl Ord for Symbol        { fn cmp(&self, other: &Self) -> Ordering }
impl PriceBook { pub fn set(&mut self, symbol: &str, price: u64) -> Option<u64>
                 pub fn get(&self, symbol: &str) -> Option<u64> }
pub fn unique_symbols(symbols: &[&str]) -> Vec<Symbol>
pub fn sorted_unique(symbols: &[&str]) -> Vec<Symbol>
```

`Eq` and `PartialOrd` (which returns `Some(self.cmp(other))`) are given.

- `eq`: the same market, as defined above.
- `hash`: must agree with `eq`. Two symbols that are `==` must feed the hasher exactly the same
  data, whatever their spelling.
- `cmp`: compares the ASCII-lowercased bytes lexicographically (a shorter text that is a prefix
  of a longer one comes first). `a.cmp(b) == Equal` exactly when `a == b`.
- `PriceBook::set` stores the price and returns the previous price for the same market, if any.
  `get` finds a price by any spelling. The book keeps the spelling of the **first** `set` for
  a market as its key.
- `unique_symbols` returns one `Symbol` per market, in order of first appearance, with the
  spelling of the first appearance.
- `sorted_unique` returns one `Symbol` per market, in `Ord` order, with the spelling of the
  first appearance.

## Examples

```text
Symbol::new("sol/usdc") == Symbol::new("SOL/USDC")      ->  true
Symbol::new("caf\u{e9}") == Symbol::new("CAF\u{c9}")  ->  false  (non-ASCII letters are compared exactly)
hash(Symbol::new("Sol/Usdc")) == hash(Symbol::new("SOL/USDC"))  ->  true

book.set("SOL/USDC", 150)  ->  None
book.set("sol/usdc", 151)  ->  Some(150)       book.get("Sol/Usdc")  ->  Some(151)    book.len() == 1

unique_symbols(&["SOL/USDC", "btc/usdc", "sol/usdc", "BTC/usdc", "eth/usdc"])
  ->  ["SOL/USDC", "btc/usdc", "eth/usdc"]

sorted_unique(&["SOL/USDC", "btc/usdc", "sol/usdc", "ETH/USDC", "AB", "a_b"])
  ->  ["a_b", "AB", "btc/usdc", "ETH/USDC", "SOL/USDC"]     ('_' is 0x5f, 'b' is 0x62)
```

## Constraints

- Do not allocate in `eq`, `cmp` or `hash`: no `to_lowercase()` or `to_ascii_lowercase()` on a
  `String` or `&str` there. Work on the bytes.
- Only ASCII letters change case. Other bytes, including UTF-8 sequences, stay as they are.
- `Symbol::new` never changes the text: `as_str` gives back the original spelling.

## Hints

1. `str::eq_ignore_ascii_case` compares without allocating and folds only ASCII letters, the
   same rule as the problem.
2. `Hasher::write_u8` feeds one byte to the hasher. Feed every byte after folding it with
   `u8::to_ascii_lowercase`, then one terminator byte `0xff`: it keeps `("ab", "c")` and
   `("a", "bc")` apart when symbols are hashed as part of a bigger key, as `str` does.
3. `Iterator::cmp` compares two iterators lexicographically, so `cmp` needs two iterators of
   lower-cased bytes (`str::bytes` and `map`).

## Starter code

Write your code in [`src/practice/p0233_case_insensitive_symbol_hash.rs`](../src/practice/p0233_case_insensitive_symbol_hash.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0233
```

```rust
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone)]
pub struct Symbol(String);

impl Symbol {
    pub fn new(text: &str) -> Symbol {
        Symbol(text.to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl PartialEq for Symbol {
    fn eq(&self, other: &Self) -> bool {
        todo!("Write your solution here")
    }
}

impl Eq for Symbol {}

impl Hash for Symbol {
    fn hash<H: Hasher>(&self, state: &mut H) {
        todo!("Write your solution here")
    }
}

impl PartialOrd for Symbol {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Symbol {
    fn cmp(&self, other: &Self) -> Ordering {
        todo!("Write your solution here")
    }
}

#[derive(Debug, Default)]
pub struct PriceBook {
    prices: HashMap<Symbol, u64>,
}

impl PriceBook {
    pub fn len(&self) -> usize {
        self.prices.len()
    }

    pub fn is_empty(&self) -> bool {
        self.prices.is_empty()
    }

    pub fn set(&mut self, symbol: &str, price: u64) -> Option<u64> {
        todo!("Write your solution here")
    }

    pub fn get(&self, symbol: &str) -> Option<u64> {
        todo!("Write your solution here")
    }
}

pub fn unique_symbols(symbols: &[&str]) -> Vec<Symbol> {
    todo!("Write your solution here")
}

pub fn sorted_unique(symbols: &[&str]) -> Vec<Symbol> {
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
    use std::collections::hash_map::DefaultHasher;

    fn sym(text: &str) -> Symbol {
        Symbol::new(text)
    }

    fn hash_of(symbol: &Symbol) -> u64 {
        let mut hasher = DefaultHasher::new();
        symbol.hash(&mut hasher);
        hasher.finish()
    }

    fn texts(symbols: &[Symbol]) -> Vec<&str> {
        symbols.iter().map(Symbol::as_str).collect()
    }

    #[test]
    fn equal_ignoring_ascii_case() {
        assert_eq!(sym("sol/usdc"), sym("SOL/USDC"));
        assert_eq!(sym("Sol/UsDc"), sym("sOL/uSdC"));
        assert_eq!(sym(""), sym(""));
        assert_ne!(sym("SOL/USDC"), sym("SOL/USDT"));
        assert_ne!(sym("SOL"), sym("SOL "));
        // Comparing never rewrites the text: the original spelling is kept.
        assert_eq!(sym("Sol/USDC").as_str(), "Sol/USDC");
    }

    #[test]
    fn non_ascii_letters_are_compared_exactly() {
        assert_ne!(sym("caf\u{e9}"), sym("CAF\u{c9}"));
        assert_eq!(sym("caf\u{e9}"), sym("CAF\u{e9}"));
    }

    #[test]
    fn equal_symbols_have_equal_hashes() {
        let pairs = [
            ("sol/usdc", "SOL/USDC"),
            ("Sol/UsDc", "sOL/uSdC"),
            ("btc-perp", "BTC-PERP"),
            ("", ""),
            ("caf\u{e9}", "CAF\u{e9}"),
            ("a_b", "A_B"),
        ];
        for (a, b) in pairs {
            assert_eq!(sym(a), sym(b), "{a:?} vs {b:?}");
            assert_eq!(hash_of(&sym(a)), hash_of(&sym(b)), "{a:?} vs {b:?}");
        }
    }

    #[test]
    fn a_hash_set_treats_spellings_as_one_key() {
        let set: HashSet<Symbol> = ["sol/usdc", "SOL/USDC", "Sol/Usdc", "btc/usdc"]
            .into_iter()
            .map(sym)
            .collect();
        assert_eq!(set.len(), 2);
        assert!(set.contains(&sym("BTC/USDC")));
        assert!(!set.contains(&sym("ETH/USDC")));
    }

    #[test]
    fn price_book_finds_prices_by_any_spelling() {
        let mut book = PriceBook::default();
        assert!(book.is_empty());
        assert_eq!(book.set("SOL/USDC", 150), None);
        assert_eq!(book.get("sol/usdc"), Some(150));
        assert_eq!(book.get("Sol/Usdc"), Some(150));
        assert_eq!(book.get("SOL/USDT"), None);
        assert_eq!(book.len(), 1);
    }

    #[test]
    fn price_book_set_returns_the_previous_price() {
        let mut book = PriceBook::default();
        book.set("SOL/USDC", 150);
        assert_eq!(book.set("sol/usdc", 151), Some(150));
        assert_eq!(book.set("Sol/USDC", 152), Some(151));
        assert_eq!(book.set("BTC/USDC", 60_000), None);
        assert_eq!(book.len(), 2);
        assert_eq!(book.get("SOL/usdc"), Some(152));
    }

    #[test]
    fn price_book_keeps_the_first_spelling_as_the_key() {
        let mut book = PriceBook::default();
        book.set("SOL/USDC", 150);
        book.set("sol/usdc", 151);
        let keys: Vec<&str> = book.prices.keys().map(Symbol::as_str).collect();
        assert_eq!(keys, ["SOL/USDC"]);
    }

    #[test]
    fn unique_symbols_keeps_first_appearance_order_and_spelling() {
        let got = unique_symbols(&["SOL/USDC", "btc/usdc", "sol/usdc", "BTC/usdc", "eth/usdc"]);
        assert_eq!(texts(&got), ["SOL/USDC", "btc/usdc", "eth/usdc"]);
        assert!(unique_symbols(&[]).is_empty());
    }

    #[test]
    fn ordering_uses_lowercased_bytes() {
        assert_eq!(sym("sol").cmp(&sym("SOL")), Ordering::Equal);
        assert_eq!(sym("btc").cmp(&sym("SOL")), Ordering::Less);
        assert_eq!(sym("SOL").cmp(&sym("sol/usdc")), Ordering::Less);
        // '_' is 0x5f, lower-case 'b' is 0x62: "a_b" < "ab". An upper-case fold would flip this.
        assert_eq!(sym("a_b").cmp(&sym("AB")), Ordering::Less);
        assert!(sym("ETH") > sym("btc"));
        assert_eq!(sym("a").partial_cmp(&sym("A")), Some(Ordering::Equal));
    }

    #[test]
    fn sorted_unique_orders_by_cmp_and_keeps_the_first_spelling() {
        let got = sorted_unique(&["SOL/USDC", "btc/usdc", "sol/usdc", "ETH/USDC", "AB", "a_b"]);
        assert_eq!(
            texts(&got),
            ["a_b", "AB", "btc/usdc", "ETH/USDC", "SOL/USDC"]
        );
        assert!(sorted_unique(&[]).is_empty());
    }

    #[test]
    fn eq_ord_and_hash_agree_on_every_pair() {
        let words = [
            "",
            "a",
            "A",
            "ab",
            "AB",
            "a_b",
            "A_B",
            "sol/usdc",
            "SOL/USDC",
            "sol/usdt",
            "caf\u{e9}",
            "CAF\u{e9}",
            "CAF\u{c9}",
        ];
        for a in words {
            for b in words {
                let (x, y) = (sym(a), sym(b));
                assert_eq!(x == y, x.cmp(&y) == Ordering::Equal, "{a:?} vs {b:?}");
                assert_eq!(x.cmp(&y), y.cmp(&x).reverse(), "{a:?} vs {b:?}");
                if x == y {
                    assert_eq!(hash_of(&x), hash_of(&y), "{a:?} vs {b:?}");
                }
            }
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** define "same market" once, as "equal after ASCII lower-casing", and make all three
traits use that one rule. `eq` and `cmp` fold on the fly, and `hash` feeds the folded bytes.

**Rust concepts:**
- The `Hash` contract: `a == b` must imply `hash(a) == hash(b)`. Equal values that hash
  differently land in different buckets, so `HashMap` and `HashSet` treat them as different
  keys. The compiler cannot check this for a manual `impl`.
- `Ord` must agree with `Eq`: `cmp` returns `Equal` exactly when `eq` is true. `BTreeSet` uses
  only `Ord`, so the order must not disagree with `==`. `PartialOrd` is written as
  `Some(self.cmp(other))`, the form Clippy expects when `Ord` is manual.
- Hashing the lower-cased bytes one at a time (`write_u8`) avoids building a lower-cased
  `String` for every lookup. The `0xff` terminator is the same one `str::hash` adds.
- `HashMap::insert` and `HashSet::insert` (and `BTreeSet::insert`) keep the key that is
  already stored. That is why the first spelling wins in `PriceBook`, `unique_symbols` and
  `sorted_unique`.
- `Iterator::cmp` gives a lexicographic comparison of two byte streams without collecting
  them.
- `PriceBook::get` builds a temporary `Symbol` to look up the key, which allocates once per
  call. Avoiding that needs a borrowed key type with its own `Borrow` impl, which is beyond this
  exercise.

```rust
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone)]
pub struct Symbol(String);

impl Symbol {
    pub fn new(text: &str) -> Symbol {
        Symbol(text.to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl PartialEq for Symbol {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

impl Eq for Symbol {}

impl Hash for Symbol {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for byte in self.0.bytes() {
            state.write_u8(byte.to_ascii_lowercase());
        }
        state.write_u8(0xff);
    }
}

impl PartialOrd for Symbol {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Symbol {
    fn cmp(&self, other: &Self) -> Ordering {
        let lower = |byte: u8| byte.to_ascii_lowercase();
        self.0.bytes().map(lower).cmp(other.0.bytes().map(lower))
    }
}

#[derive(Debug, Default)]
pub struct PriceBook {
    prices: HashMap<Symbol, u64>,
}

impl PriceBook {
    pub fn len(&self) -> usize {
        self.prices.len()
    }

    pub fn is_empty(&self) -> bool {
        self.prices.is_empty()
    }

    pub fn set(&mut self, symbol: &str, price: u64) -> Option<u64> {
        self.prices.insert(Symbol::new(symbol), price)
    }

    pub fn get(&self, symbol: &str) -> Option<u64> {
        self.prices.get(&Symbol::new(symbol)).copied()
    }
}

pub fn unique_symbols(symbols: &[&str]) -> Vec<Symbol> {
    let all: Vec<Symbol> = symbols.iter().map(|text| Symbol::new(text)).collect();
    let mut seen = HashSet::new();
    all.iter()
        .filter(|symbol| seen.insert(*symbol))
        .cloned()
        .collect()
}

pub fn sorted_unique(symbols: &[&str]) -> Vec<Symbol> {
    let mut set = BTreeSet::new();
    for text in symbols {
        set.insert(Symbol::new(text));
    }
    set.into_iter().collect()
}
```

Full tested solution: [`src/solutions/p0233_case_insensitive_symbol_hash.rs`](../src/solutions/p0233_case_insensitive_symbol_hash.rs)

</details>
