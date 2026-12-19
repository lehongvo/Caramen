# Level 3: Types, Traits & Domain Modeling (problems 0201-0250)

> Focus: newtypes, enums, state machines, typestate and builders, `Display`, `FromStr`, `From`/`TryFrom`,
> `Ord`/`Hash`, traits, generics, `dyn Trait`, associated types, operators, `PhantomData`, error enums,
> and 2027 domains as types: cross-chain intents, permissioned (RWA) transfers, stablecoin issuer roles.

Types are how Rust code says what a program may and may not do. Job descriptions put it in the
same terms: a core-protocol role asks you to "make invalid states unrepresentable" ([Matter Labs](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)),
and an exchange role is about an "on-chain order book and matching engine in Rust" ([Startale](https://startale.com/en/career/4922565008?gh_jid=4922565008)),
a domain made of order sides, order states, price orderings and risk rules. Interview guides also
list `impl Trait` against `dyn Trait` and `Result` with `?` ([techinterview.org](https://www.techinterview.org/post/3233474457/rust-interview-questions-2025-ownership-borrowing-lifetimes-traits-async-await-error-handling-smart-pointers-concurrency/)).
All 50 problems are original and use data from real systems: lamports and token amounts, pubkeys,
order books, instructions and account tags, fee schedules and risk rules, cross-chain intents,
permissioned tokens and stablecoin issuance. Each problem's
**Real-world context** section names the job requirement it trains.

## Prerequisites

- Level 2, or chapters 1-5 of [The Rust Book](https://doc.rust-lang.org/book/).
- Read [Book chapter 6](https://doc.rust-lang.org/book/ch06-00-enums.html) before problem 0205,
  [10.2](https://doc.rust-lang.org/book/ch10-02-traits.html) before 0217,
  [18.2](https://doc.rust-lang.org/book/ch18-02-trait-objects.html) before 0221,
  [chapter 9](https://doc.rust-lang.org/book/ch09-00-error-handling.html) before 0227 and
  [chapter 19](https://doc.rust-lang.org/book/ch19-00-patterns.html) before 0234.

## What you will practice

- Newtypes with checked arithmetic and checked conversions (`From`, `TryFrom`):
  [Book 20.3](https://doc.rust-lang.org/book/ch20-03-advanced-types.html),
  [`u64::checked_add`](https://doc.rust-lang.org/std/primitive.u64.html#method.checked_add),
  [`TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html).
- Deriving and implementing the standard traits (`Display`, `FromStr`, `Ord`, `Hash`, `Default`):
  [derivable traits](https://doc.rust-lang.org/book/appendix-03-derivable-traits.html),
  [`FromStr`](https://doc.rust-lang.org/std/str/trait.FromStr.html),
  [`Ord`](https://doc.rust-lang.org/std/cmp/trait.Ord.html).
- Enums that carry data, exhaustive `match`, guards, nested patterns and `let ... else`:
  [Book chapter 6](https://doc.rust-lang.org/book/ch06-00-enums.html),
  [Book 19.3](https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html),
  [Book 6.3](https://doc.rust-lang.org/book/ch06-03-if-let.html).
- State machines, the builder pattern and typestate, so that illegal transitions do not compile or
  return an error: [Rust Design Patterns: builder](https://rust-unofficial.github.io/patterns/patterns/creational/builder.html),
  [typestate programming](https://docs.rust-embedded.org/book/static-guarantees/typestate-programming.html).
- Traits and generics: bounds, default methods, `impl Trait`, trait objects and the strategy and
  visitor patterns: [Book 10.2](https://doc.rust-lang.org/book/ch10-02-traits.html),
  [Book 18.2](https://doc.rust-lang.org/book/ch18-02-trait-objects.html),
  [Reference: `impl Trait`](https://doc.rust-lang.org/reference/types/impl-trait.html).
- Associated types and consts, operator overloading and `PhantomData` marker types:
  [Book 20.2](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html),
  [`std::ops`](https://doc.rust-lang.org/std/ops/index.html),
  [`PhantomData`](https://doc.rust-lang.org/std/marker/struct.PhantomData.html).
- Error enums and the conversion traits that make `?` work, and `IntoIterator`:
  [`std::error::Error`](https://doc.rust-lang.org/std/error/trait.Error.html),
  [`IntoIterator`](https://doc.rust-lang.org/std/iter/trait.IntoIterator.html).
- Protocol rules as types: an ERC-7683 cross-chain order, ERC-3643 transfer compliance, stablecoin
  minter allowances, pause and blocklist:
  [ERC-7683](https://eips.ethereum.org/EIPS/eip-7683),
  [ERC-3643](https://eips.ethereum.org/EIPS/eip-3643).

## Roadmap

| Problems | Theme |
| -------- | ----- |
| 0201-0204 | Newtypes and derives: `Lamports`, token amounts with decimals, `Pubkey`, the right `derive`s |
| 0205-0210 | Enums and state: order side and status, order state machine, typestate and plain builders, instruction enum |
| 0211-0216 | Standard traits: `Option` combinators, `Display`, `FromStr`, `From`/`TryFrom`, `Ord` for price levels and integer ticks |
| 0217-0226 | Traits and generics: fee policies, default methods, `Page<T>`, trait objects, `impl Trait`, associated types and consts, operators, `PhantomData` |
| 0227-0233 | Errors, iterators and protocol types: error enums, ledger iterators, `IntoIterator`, cross-chain intents (ERC-7683), permissioned transfers (ERC-3643), `Default`, stablecoin issuer roles |
| 0234-0241 | Patterns and domain types: match guards, destructuring, `let ... else`, versioned state, account tags, bit flags, expiring values, unit conversion |
| 0242-0250 | Design patterns and capstones: repository and clock injection, strategy, visitor, escrow, vesting, two-step authority, composable risk rules, error-to-status mapping |

## How to work on a problem

```bash
cd learn_11_leetcode_practice/level_03_types_traits_modeling

cargo test practice::p0201      # run the tests for the problem you are solving
cargo test solutions::p0201     # run the tests against the reference solution
```

1. Read the statement in `exercises/` (click a problem in the table below).
2. Write your code in the file with the same name in `src/practice/`: replace each `todo!(...)`. **Do not edit the tests.**
3. Run `cargo test practice::pNNNN` until every test passes.
4. Open the **Answer** section at the bottom of the Markdown file to compare.

## Problems

<!-- PROBLEM_TABLE:START -->

| # | Problem | Difficulty | Topics | Source |
| --- | ------- | ---------- | ------ | ------ |
| 0201 | [Lamports Newtype](exercises/p0201_lamports_newtype.md) | Easy | newtype pattern, `checked_add`, `checked_sub`, `checked_mul`, `Option::ok_or`, `?`, error enums | Original |
| 0202 | [Token Amount With Decimals](exercises/p0202_token_amount_with_decimals.md) | Medium | fixed-point amounts, decimals, `str::split_once`, `try_fold`, `checked_mul`, strict parsing, error enums | Original |
| 0203 | [Pubkey Newtype With Display and FromStr](exercises/p0203_pubkey_newtype_display.md) | Medium | newtype over `[u8; 32]`, `Display`, `FromStr`, base58, base conversion, `Vec` to array | Original |
| 0204 | [Derive the Right Traits](exercises/p0204_derive_the_right_traits.md) | Easy | `derive`, `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`, field order | Original |
| 0205 | [Order Side Enum](exercises/p0205_order_side_enum.md) | Easy | `enum`, exhaustive `match`, `Copy`, methods on enums, `Option` combinators, prices in ticks | Original |
| 0206 | [Transaction Status Enum](exercises/p0206_transaction_status_enum.md) | Easy | enums with data, struct variants, exhaustive `match`, moving fields out, `filter_map` | Original |
| 0207 | [Order State Machine](exercises/p0207_order_state_machine.md) | Medium | state machine, enums with data, `&mut self` transitions, `Result`, error priority, early `return` in `match` | Original |
| 0208 | [Typestate Transaction Builder](exercises/p0208_typestate_transaction_builder.md) | Medium | typestate pattern, generics, separate `impl` blocks per type argument, consuming builders, `Into<String>` | Original |
| 0209 | [Request Builder With Defaults](exercises/p0209_request_builder_with_defaults.md) | Medium | builder pattern, consuming `self` setters, `Option::unwrap_or`, `#[derive(Default)]`, `impl Into<String>`, validation in `build` | Original |
| 0210 | [Execute Token Instructions](exercises/p0210_instruction_enum_execute.md) | Medium | enums with data, exhaustive `match`, or-patterns, `Result` errors, `checked_add`, all-or-nothing batches | Original |
| 0211 | [Option Combinators for Node Settings](exercises/p0211_option_combinators_config.md) | Easy | `Option` combinators (`and_then`, `map`, `filter`, `or_else`, `unwrap_or`), `str::parse`, no `unwrap` | Original |
| 0212 | [Display for a Receipt](exercises/p0212_display_for_receipt.md) | Easy | `impl Display`, `fmt::Formatter`, `write!`, `Formatter::pad`, integer fixed-point formatting | Original |
| 0213 | [FromStr for an Order Side](exercises/p0213_fromstr_for_side.md) | Easy | `FromStr`, `str::parse`, custom error enum, `collect::<Result<Vec<_>, _>>()` | Original |
| 0214 | [From and TryFrom for Lamports](exercises/p0214_from_and_tryfrom_conversions.md) | Easy | `From`, `TryFrom`, `Into` and `TryInto`, checked integer conversion, custom error enum | Original |
| 0215 | [Ord for Bids and Asks](exercises/p0215_ord_for_price_levels.md) | Medium | `Ord` and `PartialOrd`, `Ordering::then`, `BTreeMap` iteration order, price-time priority, price levels | Original |
| 0216 | [A Total Order with Integer Price Ticks](exercises/p0216_total_order_with_price_ticks.md) | Medium | `f64` is not `Ord`, integer ticks, derived `Ord`, `checked_mul`, checked float-to-int conversion, `BTreeMap` | Original |
| 0217 | [A Fee Policy Trait](exercises/p0217_fee_policy_trait.md) | Medium | traits, static dispatch (generics) vs dynamic dispatch (`dyn`), basis points, round-up division in `u128`, `try_fold` with `checked_add` | Original |
| 0218 | [Validator With Default Methods](exercises/p0218_trait_default_methods.md) | Easy | traits, required vs default methods, `&dyn Trait`, `Result`, iterator adapters | Original |
| 0219 | [Generic Max By Key](exercises/p0219_generic_max_by_key.md) | Easy | generics, trait bounds, `where` clauses, `Fn` closures, `Ord`, `Reverse`, stable sort | Original |
| 0220 | [A Generic Page Type](exercises/p0220_generic_page_type.md) | Medium | generic structs, `impl<T>` blocks, bounds on single methods, closures as parameters, pagination | Original |
| 0221 | [Risk Rules as Trait Objects](exercises/p0221_risk_rules_as_trait_objects.md) | Medium | trait objects, `Vec<Box<dyn Trait>>`, `impl Trait + 'static`, dispatch order, pre-trade risk checks | Original |
| 0222 | [Return `impl Fn` and `impl Iterator`](exercises/p0222_impl_trait_returns.md) | Medium | `impl Trait` in return position, closures, `move`, `Iterator::scan`, `Box<dyn Fn>`, checked arithmetic | Original |
| 0223 | [A Store With Associated Types](exercises/p0223_associated_types_store.md) | Medium | associated types, `Self::Key`, `where` clauses on associated types, `Store<Value = u64>`, `HashMap`, `BTreeMap` | Original |
| 0224 | [Associated Const for Account Size](exercises/p0224_associated_const_account_size.md) | Medium | associated consts, trait default methods, generic functions without values, account space, rent | Original |
| 0225 | [Money Operators That Refuse Mixed Currencies](exercises/p0225_money_operator_overloading.md) | Medium | operator overloading, `Add`/`Sub`/`Mul`, `type Output = Result<..>`, `PartialOrd` returning `None`, checked arithmetic, `?` chains | Original |
| 0226 | [Phantom Currency Types](exercises/p0226_phantom_currency_types.md) | Medium | `PhantomData`, marker types, traits with associated consts, generic `impl` blocks, `checked_*` arithmetic, `Display` | Original |
| 0227 | [A Domain Error Enum](exercises/p0227_domain_error_enum.md) | Medium | error enums, `Display`, `std::error::Error`, `source()`, `From` and `?`, `Box<dyn Error>`, `downcast_ref` | Original |
| 0228 | [A Ledger Cursor Iterator](exercises/p0228_ledger_iterator.md) | Medium | `impl Iterator`, `size_hint`, `ExactSizeIterator`, `DoubleEndedIterator`, slice cursors, `partition_point`, iterator adapters | Original |
| 0229 | [`IntoIterator` for a Book Side](exercises/p0229_into_iterator_for_book_side.md) | Medium | `IntoIterator for &T`, associated types, `Box<dyn Iterator>`, `BTreeMap` iteration and `rev`, `flatten`, price-time priority | Original |
| 0230 | [Intent Order Model](exercises/p0230_intent_order_model.md) | Medium | `TryFrom`, validated constructors, typestate, `From` for error conversion, domain modeling | Original |
| 0231 | [Permissioned Transfer Rules](exercises/p0231_permissioned_transfer_rules.md) | Medium | traits, generics vs trait objects, `Vec<Box<dyn Rule>>`, dispatch order, domain errors, ERC-3643 | Original |
| 0232 | [`Default` and Struct Update Syntax](exercises/p0232_default_and_struct_update.md) | Easy | `Default` (derive and manual), `#[default]` on enums, struct update syntax `..Default::default()`, partial moves, `Option::unwrap_or`, `Iterator::fold` | Original |
| 0233 | [Stablecoin Issuer Roles](exercises/p0233_stablecoin_issuer_roles.md) | Medium | role-based access, enums with data, `Result` and early returns, `HashMap`/`HashSet` state, check order, invariants | Original |
| 0234 | [Classify Transactions with Match Guards](exercises/p0234_match_guards_classify_tx.md) | Easy | `match`, match guards (`if`), bindings in patterns, arm order, `Copy` enums | Original |
| 0235 | [Destructure Nested Instruction Data](exercises/p0235_nested_destructuring.md) | Medium | nested enum and struct patterns, `..`, `@` bindings, or-patterns, slice patterns, borrowed results | Original |
| 0236 | [Validate a Request with `let ... else`](exercises/p0236_let_else_validation.md) | Medium | `let ... else`, early returns, refutable patterns, error enums, validating untrusted input without panics | Original |
| 0237 | [Versioned Account State](exercises/p0237_versioned_account_state.md) | Medium | versioned enums, exhaustive `match` without a wildcard arm, lazy migration, checked arithmetic, `Copy` state | Original |
| 0238 | [Reject Accounts with the Wrong Type Tag](exercises/p0238_tagged_account_types.md) | Medium | type cosplay, tag (discriminator) check, associated consts, generic functions with trait bounds, error priority | Original |
| 0239 | [Role Flags as a Newtype over `u8`](exercises/p0239_role_bitflags.md) | Medium | newtype, bit flags, operator traits (`BitOr`, `BitAnd`, `Not`, `BitOrAssign`), `Display`, validating constructors | Original |
| 0240 | [A Value That Knows When It Expires](exercises/p0240_ttl_value_type.md) | Medium | generic struct, invariants through private fields, `Option` and `Result` returns, checked and saturating arithmetic, injected time | Original |
| 0241 | [A `ToLamports` Trait for SOL Amounts](exercises/p0241_unit_conversion_trait.md) | Medium | traits implemented for foreign types, checked arithmetic, exact decimal parsing, safe `f64` to integer conversion, generic functions with trait bounds | Original |
| 0242 | [A Generic `Repository<T>` with an In-Memory Implementation](exercises/p0242_generic_repository_trait.md) | Hard | generic traits, associated types, default trait methods, `BTreeMap`, trait bounds in `where` clauses, static dispatch over fakes | Original |
| 0243 | [Inject a Clock](exercises/p0243_clock_trait_injection.md) | Medium | traits, generics, dependency injection, blanket impl for `&C`, `Cell`, `VecDeque`, model-based testing | Original |
| 0244 | [Slippage Strategies](exercises/p0244_slippage_strategies.md) | Medium | strategy pattern, traits, `Box<dyn Trait>`, widening arithmetic (`u128`), ceiling division, fail-closed rounding | Original |
| 0245 | [A Visitor over an Instruction Tree](exercises/p0245_visitor_over_instructions.md) | Medium | visitor pattern, trait default methods, generics with `?Sized`, `&mut dyn Trait`, recursive enums, `BTreeSet` | Original |
| 0246 | [An Escrow State Machine](exercises/p0246_escrow_state_machine.md) | Medium | state machine, enums with data, `let ... else`, `&mut self` transitions, error priority | Original |
| 0247 | [A Vesting Schedule with a Cliff](exercises/p0247_vesting_schedule.md) | Medium | DeFi vesting, widening arithmetic (`u128`), checked narrowing, floor rounding, `checked_sub`, validated constructors | Original |
| 0248 | [Two-Step Authority Transfer](exercises/p0248_two_step_authority_transfer.md) | Medium | state machine, enums with data, `let ... else`, `&mut self` transitions, access control | Original |
| 0249 | [Composable Risk Rules](exercises/p0249_composable_risk_rules.md) | Hard | traits, generic combinators, static vs dynamic dispatch, blanket impl for `Box<R>`, `Box<dyn Trait>`, `AtomicBool`, `u128`/`i128` arithmetic | Original |
| 0250 | [Map Domain Errors to API Status Codes](exercises/p0250_errors_to_status_codes.md) | Medium | error design, `From` and the `?` operator, exhaustive `match`, HTTP and gRPC status codes, not leaking internals, `checked_sub`, `div_ceil` | Original |

<!-- PROBLEM_TABLE:END -->
