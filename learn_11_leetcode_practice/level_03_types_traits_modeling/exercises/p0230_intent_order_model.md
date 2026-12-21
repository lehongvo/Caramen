# Problem 0230: Intent Order Model

- **Difficulty:** Medium
- **Topics:** `TryFrom`, validated constructors, typestate, `From` for error conversion, domain modeling
- **Source:** Original · [ERC-7683: Cross Chain Intents](https://eips.ethereum.org/EIPS/eip-7683), [Rust Book 18.3](https://doc.rust-lang.org/book/ch18-03-oo-design-patterns.html), [ERC-7683, revision of 2025-01-08](https://github.com/ethereum/ERCs/blob/563555549226f2222de2ec3b405945c8f5d6c2b2/ERCS/erc-7683.md)

## Real-world context

**From job descriptions:** a core-protocol node role lists designing types so that invalid states cannot be represented
among its engineering topics ([Matter Labs: Software Engineer, Node](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)).

A cross-chain solver service watches a settlement contract for new orders and commits capital
to the ones it can fill. The record it keeps for an order has to refuse malformed input at the
door, and each stage of the order (open, filled, settled) should only offer the actions that are
legal in that stage.

## Problem

ERC-7683 describes cross-chain intents: a user locks funds on an **origin chain**, a **filler**
(solver) sends the promised tokens on one or more **destination chains**, and settlement later
pays the filler on the origin chain. The wire types below follow the revision of the ERC from
January 2025 (the one that defines `ResolvedCrossChainOrder`, `Output` and `FillInstruction`;
the live page now describes a newer resolver-based design and lists this one under "Previous
Draft"). Amounts and chain ids are `uint256` in Solidity; here they are `u128` and `u64`.
Deadlines are `uint32`. Tokens, recipients and settlers are `bytes32` in the ERC so that non-EVM
addresses fit; the user is a 20-byte `address`.

```text
pub type Address = [u8; 20];   pub type Bytes32 = [u8; 32];   pub type ChainId = u64;

pub struct Output { token: Bytes32, amount: u128, recipient: Bytes32, chain_id: ChainId }
pub struct FillInstruction { destination_chain_id: ChainId, destination_settler: Bytes32, origin_data: Vec<u8> }
pub struct ResolvedCrossChainOrder {
    user: Address, origin_chain_id: ChainId, open_deadline: u32, fill_deadline: u32, order_id: Bytes32,
    max_spent: Vec<Output>, min_received: Vec<Output>, fill_instructions: Vec<FillInstruction>,
}
```

`max_spent` is a cap on what the filler must send (on destination chains). `min_received` is a
floor on what the filler gets at settlement; a zero `recipient` there means "the filler is not
known yet". Each `FillInstruction` parameterizes one **leg** of the fill, a part that can be
executed on its own chain independently of the others.

Your job is a typed model of such an order. The types `Payment`, `DestinationLeg`,
`OrderTerms`, the error types and the helper `address_to_bytes32` are given (see the code).

**Part 1: `TryFrom<ResolvedCrossChainOrder> for OrderTerms`.** Turn the wire order into
`OrderTerms`: a `Payment` is an `Output` without its chain (the chain is implied by where the
payment lives), `min_received` become the origin-side payments, and every fill instruction
becomes one `DestinationLeg` that owns the `max_spent` outputs of its chain. Legs follow the
order of `fill_instructions`; payments keep their input order. Reject the order with the
**first** rule below that it breaks (rules of this exercise; the ERC leaves them to each
settlement system):

| # | Error | When |
| --- | --- | --- |
| 1 | `NoFillInstructions` | `fill_instructions` is empty |
| 2 | `ZeroAmount` | any output in `max_spent` or `min_received` has `amount == 0` |
| 3 | `ReceiveOnWrongChain { chain_id }` | a `min_received` output is not on `origin_chain_id`; report the first offender's chain |
| 4 | `DuplicateLeg { chain_id }` | two instructions share a `destination_chain_id`; report the chain of the first instruction (in input order) whose chain an earlier instruction already used |
| 5 | `OutputWithoutInstruction { chain_id }` | a `max_spent` output (first offender in input order) is on a chain that has no instruction |
| 6 | `InstructionWithoutOutput { chain_id }` | an instruction (first offender in input order) targets a chain with no `max_spent` output |

**Part 2: the lifecycle.** An order moves through three types. Each type has private fields, so
the only way to get an `OpenOrder` is `OpenOrder::open`. The three structs are empty in the
starter: declare their fields yourself.

```text
OpenOrder::open(order: ResolvedCrossChainOrder, now: u32) -> Result<OpenOrder, OpenError>
OpenOrder::fill(self, filler: Address, now: u32) -> Result<FilledOrder, FillDeadlinePassed>
FilledOrder::settle(self) -> SettledOrder
```

- `open` validates the order exactly as in Part 1 (an invalid order gives
  `OpenError::Invalid(error)`), then rejects it with `OpenError::OpenDeadlinePassed { open_deadline, now }`
  when `now > open_deadline`. Opening exactly at the deadline is allowed.
- `fill` consumes the open order. It fails with `FillDeadlinePassed { fill_deadline, now }` when
  `now > fill_deadline`; filling exactly at the deadline is allowed. On success it records the
  filler and `filled_at = now`.
- `settle` consumes the filled order and returns a `SettledOrder`. Its `payouts` are the
  `min_received` payments in the same order; every payment whose `recipient` is all zeros is
  paid to the filler instead (use `address_to_bytes32`). Other recipients are kept.

Accessors: `OpenOrder::terms`, `FilledOrder::{terms, filler, filled_at}`,
`SettledOrder::{order_id, filler, payouts}`.

## Examples

```text
(0x..C1 means 32 bytes that end in C1; amounts use 6 decimals)
origin_chain_id 1, open_deadline 1000, fill_deadline 1600
max_spent         [ C1 400_000_000 -> B1 on 8453,  C2 599_000_000 -> B1 on 42161,  C3 1_000_000 -> B1 on 8453 ]
min_received      [ D1 1_000_000_000 -> 0x..00 on 1 ]
fill_instructions [ chain 42161 settler 5A, chain 8453 settler 5B ]

try_from -> legs = [
    leg 42161 { max_spent: [C2 599_000_000 -> B1] },
    leg 8453  { max_spent: [C1 400_000_000 -> B1, C3 1_000_000 -> B1] },
]                                     (instruction order; payments keep input order)

Same order but fill_instructions = []                      -> Err(NoFillInstructions)
Same order but min_received on chain 10                    -> Err(ReceiveOnWrongChain { chain_id: 10 })
Same order but a third instruction for chain 8453          -> Err(DuplicateLeg { chain_id: 8453 })

open(order, 1000) -> Ok;  open(order, 1001) -> Err(OpenDeadlinePassed { open_deadline: 1000, now: 1001 })
fill(filler, 1600) -> Ok;  fill(filler, 1601) -> Err(FillDeadlinePassed { fill_deadline: 1600, now: 1601 })
settle: the min_received payment with the zero recipient is paid to the filler, left-padded to 32 bytes
```

## Constraints

- `max_spent` and `min_received` may be empty (`min_received` empty is a valid order that pays the filler nothing);
  an order with an empty `max_spent` and a non-empty `fill_instructions` breaks rule 6.
- Chain ids and deadlines are plain integers; no clock is read, `now` is always a parameter.
- No special limit on the number of outputs or instructions.

## Hints

1. Write the six rules as early `return Err(..)` checks in the order of the table. A
   `HashSet<ChainId>` of the instruction chains answers rule 5, and a second set of the
   `max_spent` chains answers rule 6.
2. Build the legs by iterating `fill_instructions`; for each one, collect the `max_spent`
   outputs whose `chain_id` matches. `?` works in `open` because `From<OrderError> for OpenError`
   is already given.
3. `fill(self, ..)` takes ownership, so an `OpenOrder` cannot be used after it was filled. Try
   calling `.settle()` on an `OpenOrder` and read the compiler error (E0599), then delete the line.

## Starter code

Write your code in [`src/practice/p0230_intent_order_model.rs`](../src/practice/p0230_intent_order_model.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0230
```

```rust
use std::collections::HashSet;

pub type Address = [u8; 20];
pub type Bytes32 = [u8; 32];
pub type ChainId = u64;

/// The `recipient` of a `min_received` output when the filler is not known yet.
pub const NO_RECIPIENT: Bytes32 = [0; 32];

/// Left-pads a 20-byte EVM address with 12 zero bytes.
pub fn address_to_bytes32(address: &Address) -> Bytes32 {
    let mut padded = [0u8; 32];
    padded[12..].copy_from_slice(address);
    padded
}

/// ERC-7683 `Output`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub token: Bytes32,
    pub amount: u128,
    pub recipient: Bytes32,
    pub chain_id: ChainId,
}

/// ERC-7683 `FillInstruction`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FillInstruction {
    pub destination_chain_id: ChainId,
    pub destination_settler: Bytes32,
    pub origin_data: Vec<u8>,
}

/// ERC-7683 `ResolvedCrossChainOrder`, as read from the `Open` event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedCrossChainOrder {
    pub user: Address,
    pub origin_chain_id: ChainId,
    pub open_deadline: u32,
    pub fill_deadline: u32,
    pub order_id: Bytes32,
    pub max_spent: Vec<Output>,
    pub min_received: Vec<Output>,
    pub fill_instructions: Vec<FillInstruction>,
}

/// An `Output` without its chain: the chain is implied by the leg (or by the origin chain).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payment {
    pub token: Bytes32,
    pub amount: u128,
    pub recipient: Bytes32,
}

/// One independent part of the fill: one destination chain, its settler and its outputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DestinationLeg {
    pub chain_id: ChainId,
    pub settler: Bytes32,
    pub origin_data: Vec<u8>,
    pub max_spent: Vec<Payment>,
}

/// A validated order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderTerms {
    pub order_id: Bytes32,
    pub user: Address,
    pub origin_chain_id: ChainId,
    pub open_deadline: u32,
    pub fill_deadline: u32,
    pub min_received: Vec<Payment>,
    pub legs: Vec<DestinationLeg>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderError {
    NoFillInstructions,
    ZeroAmount,
    ReceiveOnWrongChain { chain_id: ChainId },
    DuplicateLeg { chain_id: ChainId },
    OutputWithoutInstruction { chain_id: ChainId },
    InstructionWithoutOutput { chain_id: ChainId },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
    Invalid(OrderError),
    OpenDeadlinePassed { open_deadline: u32, now: u32 },
}

impl From<OrderError> for OpenError {
    fn from(error: OrderError) -> Self {
        OpenError::Invalid(error)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FillDeadlinePassed {
    pub fill_deadline: u32,
    pub now: u32,
}

impl TryFrom<ResolvedCrossChainOrder> for OrderTerms {
    type Error = OrderError;

    fn try_from(order: ResolvedCrossChainOrder) -> Result<Self, Self::Error> {
        todo!("Write your solution here")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenOrder {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilledOrder {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettledOrder {}

impl OpenOrder {
    pub fn open(order: ResolvedCrossChainOrder, now: u32) -> Result<OpenOrder, OpenError> {
        todo!("Write your solution here")
    }

    pub fn terms(&self) -> &OrderTerms {
        todo!("Write your solution here")
    }

    pub fn fill(self, filler: Address, now: u32) -> Result<FilledOrder, FillDeadlinePassed> {
        todo!("Write your solution here")
    }
}

impl FilledOrder {
    pub fn terms(&self) -> &OrderTerms {
        todo!("Write your solution here")
    }

    pub fn filler(&self) -> Address {
        todo!("Write your solution here")
    }

    pub fn filled_at(&self) -> u32 {
        todo!("Write your solution here")
    }

    pub fn settle(self) -> SettledOrder {
        todo!("Write your solution here")
    }
}

impl SettledOrder {
    pub fn order_id(&self) -> Bytes32 {
        todo!("Write your solution here")
    }

    pub fn filler(&self) -> Address {
        todo!("Write your solution here")
    }

    pub fn payouts(&self) -> &[Payment] {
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

    const ORIGIN: ChainId = 1;
    const BASE: ChainId = 8453;
    const ARBITRUM: ChainId = 42161;

    fn b32(last: u8) -> Bytes32 {
        let mut word = [0u8; 32];
        word[31] = last;
        word
    }

    fn addr(last: u8) -> Address {
        [last; 20]
    }

    fn output(token: u8, amount: u128, recipient: Bytes32, chain_id: ChainId) -> Output {
        Output {
            token: b32(token),
            amount,
            recipient,
            chain_id,
        }
    }

    fn payment(token: u8, amount: u128, recipient: Bytes32) -> Payment {
        Payment {
            token: b32(token),
            amount,
            recipient,
        }
    }

    fn instruction(chain: ChainId, settler: u8, data: &[u8]) -> FillInstruction {
        FillInstruction {
            destination_chain_id: chain,
            destination_settler: b32(settler),
            origin_data: data.to_vec(),
        }
    }

    /// The order of the statement's example.
    fn order() -> ResolvedCrossChainOrder {
        ResolvedCrossChainOrder {
            user: addr(0x11),
            origin_chain_id: ORIGIN,
            open_deadline: 1_000,
            fill_deadline: 1_600,
            order_id: b32(0xAA),
            max_spent: vec![
                output(0xC1, 400_000_000, b32(0xB1), BASE),
                output(0xC2, 599_000_000, b32(0xB1), ARBITRUM),
                output(0xC3, 1_000_000, b32(0xB1), BASE),
            ],
            min_received: vec![output(0xD1, 1_000_000_000, NO_RECIPIENT, ORIGIN)],
            fill_instructions: vec![
                instruction(ARBITRUM, 0x5A, &[1, 2, 3]),
                instruction(BASE, 0x5B, &[]),
            ],
        }
    }

    fn error_of(order: ResolvedCrossChainOrder) -> OrderError {
        OrderTerms::try_from(order).unwrap_err()
    }

    #[test]
    fn valid_order_becomes_one_leg_per_instruction_in_instruction_order() {
        let terms = OrderTerms::try_from(order()).unwrap();
        assert_eq!(terms.order_id, b32(0xAA));
        assert_eq!(terms.user, addr(0x11));
        assert_eq!(terms.origin_chain_id, ORIGIN);
        assert_eq!((terms.open_deadline, terms.fill_deadline), (1_000, 1_600));
        assert_eq!(
            terms.min_received,
            vec![payment(0xD1, 1_000_000_000, NO_RECIPIENT)]
        );
        assert_eq!(
            terms.legs,
            vec![
                DestinationLeg {
                    chain_id: ARBITRUM,
                    settler: b32(0x5A),
                    origin_data: vec![1, 2, 3],
                    max_spent: vec![payment(0xC2, 599_000_000, b32(0xB1))],
                },
                DestinationLeg {
                    chain_id: BASE,
                    settler: b32(0x5B),
                    origin_data: vec![],
                    max_spent: vec![
                        payment(0xC1, 400_000_000, b32(0xB1)),
                        payment(0xC3, 1_000_000, b32(0xB1)),
                    ],
                },
            ]
        );
    }

    #[test]
    fn order_without_min_received_is_valid() {
        let mut o = order();
        o.min_received.clear();
        let terms = OrderTerms::try_from(o).unwrap();
        assert!(terms.min_received.is_empty());
        assert_eq!(terms.legs.len(), 2);
    }

    #[test]
    fn empty_fill_instructions_are_rejected_first() {
        let mut o = order();
        o.fill_instructions.clear();
        o.max_spent[0].amount = 0;
        assert_eq!(error_of(o), OrderError::NoFillInstructions);
    }

    #[test]
    fn zero_amount_is_rejected_in_max_spent_and_in_min_received() {
        let mut o = order();
        o.max_spent[1].amount = 0;
        assert_eq!(error_of(o), OrderError::ZeroAmount);
        let mut o = order();
        o.min_received[0].amount = 0;
        assert_eq!(error_of(o), OrderError::ZeroAmount);
    }

    #[test]
    fn min_received_must_be_on_the_origin_chain() {
        let mut o = order();
        o.min_received.push(output(0xD2, 5, NO_RECIPIENT, 10));
        o.min_received.push(output(0xD3, 5, NO_RECIPIENT, 137));
        assert_eq!(
            error_of(o),
            OrderError::ReceiveOnWrongChain { chain_id: 10 }
        );
    }

    #[test]
    fn two_instructions_for_one_chain_are_a_duplicate_leg() {
        let mut o = order();
        o.fill_instructions.push(instruction(BASE, 0x5C, &[9]));
        assert_eq!(error_of(o), OrderError::DuplicateLeg { chain_id: BASE });
    }

    #[test]
    fn output_on_a_chain_without_instruction_is_rejected() {
        let mut o = order();
        o.max_spent.push(output(0xC4, 7, b32(0xB1), 10));
        o.max_spent.push(output(0xC5, 7, b32(0xB1), 137));
        assert_eq!(
            error_of(o),
            OrderError::OutputWithoutInstruction { chain_id: 10 }
        );
    }

    #[test]
    fn instruction_on_a_chain_without_output_is_rejected() {
        let mut o = order();
        o.fill_instructions.push(instruction(10, 0x5D, &[]));
        o.fill_instructions.push(instruction(137, 0x5E, &[]));
        assert_eq!(
            error_of(o),
            OrderError::InstructionWithoutOutput { chain_id: 10 }
        );
        let mut o = order();
        o.max_spent.clear();
        assert_eq!(
            error_of(o),
            OrderError::InstructionWithoutOutput { chain_id: ARBITRUM }
        );
    }

    #[test]
    fn rules_are_checked_in_the_documented_order() {
        // Breaks rules 3, 4 and 5 at once: the lowest rule number is reported.
        let mut o = order();
        o.min_received[0].chain_id = 10;
        o.fill_instructions.push(instruction(BASE, 0x5C, &[]));
        o.max_spent.push(output(0xC4, 7, b32(0xB1), 137));
        assert_eq!(
            error_of(o.clone()),
            OrderError::ReceiveOnWrongChain { chain_id: 10 }
        );
        o.min_received[0].chain_id = ORIGIN;
        assert_eq!(
            error_of(o.clone()),
            OrderError::DuplicateLeg { chain_id: BASE }
        );
        o.fill_instructions.pop();
        assert_eq!(
            error_of(o),
            OrderError::OutputWithoutInstruction { chain_id: 137 }
        );
    }

    #[test]
    fn open_accepts_the_deadline_itself_and_rejects_later() {
        assert!(OpenOrder::open(order(), 0).is_ok());
        assert!(OpenOrder::open(order(), 1_000).is_ok());
        assert_eq!(
            OpenOrder::open(order(), 1_001).unwrap_err(),
            OpenError::OpenDeadlinePassed {
                open_deadline: 1_000,
                now: 1_001
            }
        );
    }

    #[test]
    fn open_reports_validation_errors_before_the_deadline() {
        let mut o = order();
        o.fill_instructions.clear();
        assert_eq!(
            OpenOrder::open(o, 5_000).unwrap_err(),
            OpenError::Invalid(OrderError::NoFillInstructions)
        );
    }

    #[test]
    fn fill_accepts_the_deadline_itself_and_rejects_later() {
        let open = OpenOrder::open(order(), 900).unwrap();
        assert_eq!(open.terms().order_id, b32(0xAA));
        let filled = open.clone().fill(addr(0x22), 1_600).unwrap();
        assert_eq!(filled.filler(), addr(0x22));
        assert_eq!(filled.filled_at(), 1_600);
        assert_eq!(filled.terms(), open.terms());
        assert_eq!(
            open.fill(addr(0x22), 1_601).unwrap_err(),
            FillDeadlinePassed {
                fill_deadline: 1_600,
                now: 1_601
            }
        );
    }

    #[test]
    fn settle_pays_the_filler_where_the_recipient_was_unknown() {
        let mut o = order();
        o.min_received = vec![
            output(0xD1, 1_000_000_000, NO_RECIPIENT, ORIGIN),
            output(0xD2, 5_000_000, b32(0xEE), ORIGIN),
            output(0xD3, 7, NO_RECIPIENT, ORIGIN),
        ];
        let settled = OpenOrder::open(o, 10)
            .unwrap()
            .fill(addr(0x22), 20)
            .unwrap()
            .settle();
        let filler_word = address_to_bytes32(&addr(0x22));
        assert_eq!(&filler_word[..12], &[0u8; 12]);
        assert_eq!(&filler_word[12..], &[0x22u8; 20]);
        assert_eq!(settled.order_id(), b32(0xAA));
        assert_eq!(settled.filler(), addr(0x22));
        assert_eq!(
            settled.payouts(),
            &[
                payment(0xD1, 1_000_000_000, filler_word),
                payment(0xD2, 5_000_000, b32(0xEE)),
                payment(0xD3, 7, filler_word),
            ]
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** validate once, in the conversion, and then store the validated `OrderTerms` inside
types that only exist at one stage of the lifecycle. After `try_from` succeeds, every leg has an
instruction and at least one output, so later code never re-checks that.

**Rust concepts:**
- [`TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html) is the standard name for
  a conversion that can fail; the `Error` associated type carries the reason.
- `impl From<OrderError> for OpenError` lets `?` convert the error on the way out of `open`.
- The [typestate pattern](https://doc.rust-lang.org/book/ch18-03-oo-design-patterns.html):
  `OpenOrder`, `FilledOrder` and `SettledOrder` are different types, and methods that consume
  `self` move the value from one stage to the next. Calling `settle` on an open order is a
  compile error, not a runtime check.
- Private fields mean no one outside the module can build a `FilledOrder` by hand and skip the
  deadline check.

```rust
use std::collections::HashSet;

pub type Address = [u8; 20];
pub type Bytes32 = [u8; 32];
pub type ChainId = u64;

/// The `recipient` of a `min_received` output when the filler is not known yet.
pub const NO_RECIPIENT: Bytes32 = [0; 32];

/// Left-pads a 20-byte EVM address with 12 zero bytes.
pub fn address_to_bytes32(address: &Address) -> Bytes32 {
    let mut padded = [0u8; 32];
    padded[12..].copy_from_slice(address);
    padded
}

/// ERC-7683 `Output`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub token: Bytes32,
    pub amount: u128,
    pub recipient: Bytes32,
    pub chain_id: ChainId,
}

/// ERC-7683 `FillInstruction`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FillInstruction {
    pub destination_chain_id: ChainId,
    pub destination_settler: Bytes32,
    pub origin_data: Vec<u8>,
}

/// ERC-7683 `ResolvedCrossChainOrder`, as read from the `Open` event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedCrossChainOrder {
    pub user: Address,
    pub origin_chain_id: ChainId,
    pub open_deadline: u32,
    pub fill_deadline: u32,
    pub order_id: Bytes32,
    pub max_spent: Vec<Output>,
    pub min_received: Vec<Output>,
    pub fill_instructions: Vec<FillInstruction>,
}

/// An `Output` without its chain: the chain is implied by the leg (or by the origin chain).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payment {
    pub token: Bytes32,
    pub amount: u128,
    pub recipient: Bytes32,
}

/// One independent part of the fill: one destination chain, its settler and its outputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DestinationLeg {
    pub chain_id: ChainId,
    pub settler: Bytes32,
    pub origin_data: Vec<u8>,
    pub max_spent: Vec<Payment>,
}

/// A validated order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderTerms {
    pub order_id: Bytes32,
    pub user: Address,
    pub origin_chain_id: ChainId,
    pub open_deadline: u32,
    pub fill_deadline: u32,
    pub min_received: Vec<Payment>,
    pub legs: Vec<DestinationLeg>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderError {
    NoFillInstructions,
    ZeroAmount,
    ReceiveOnWrongChain { chain_id: ChainId },
    DuplicateLeg { chain_id: ChainId },
    OutputWithoutInstruction { chain_id: ChainId },
    InstructionWithoutOutput { chain_id: ChainId },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
    Invalid(OrderError),
    OpenDeadlinePassed { open_deadline: u32, now: u32 },
}

impl From<OrderError> for OpenError {
    fn from(error: OrderError) -> Self {
        OpenError::Invalid(error)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FillDeadlinePassed {
    pub fill_deadline: u32,
    pub now: u32,
}

impl TryFrom<ResolvedCrossChainOrder> for OrderTerms {
    type Error = OrderError;

    fn try_from(order: ResolvedCrossChainOrder) -> Result<Self, Self::Error> {
        if order.fill_instructions.is_empty() {
            return Err(OrderError::NoFillInstructions);
        }
        if order
            .max_spent
            .iter()
            .chain(&order.min_received)
            .any(|output| output.amount == 0)
        {
            return Err(OrderError::ZeroAmount);
        }
        if let Some(wrong) = order
            .min_received
            .iter()
            .find(|output| output.chain_id != order.origin_chain_id)
        {
            return Err(OrderError::ReceiveOnWrongChain {
                chain_id: wrong.chain_id,
            });
        }
        let mut instruction_chains = HashSet::new();
        for instruction in &order.fill_instructions {
            if !instruction_chains.insert(instruction.destination_chain_id) {
                return Err(OrderError::DuplicateLeg {
                    chain_id: instruction.destination_chain_id,
                });
            }
        }
        if let Some(orphan) = order
            .max_spent
            .iter()
            .find(|output| !instruction_chains.contains(&output.chain_id))
        {
            return Err(OrderError::OutputWithoutInstruction {
                chain_id: orphan.chain_id,
            });
        }
        let output_chains: HashSet<ChainId> = order
            .max_spent
            .iter()
            .map(|output| output.chain_id)
            .collect();
        if let Some(idle) = order
            .fill_instructions
            .iter()
            .find(|instruction| !output_chains.contains(&instruction.destination_chain_id))
        {
            return Err(OrderError::InstructionWithoutOutput {
                chain_id: idle.destination_chain_id,
            });
        }
        let to_payment = |output: &Output| Payment {
            token: output.token,
            amount: output.amount,
            recipient: output.recipient,
        };
        let legs = order
            .fill_instructions
            .iter()
            .map(|instruction| DestinationLeg {
                chain_id: instruction.destination_chain_id,
                settler: instruction.destination_settler,
                origin_data: instruction.origin_data.clone(),
                max_spent: order
                    .max_spent
                    .iter()
                    .filter(|output| output.chain_id == instruction.destination_chain_id)
                    .map(to_payment)
                    .collect(),
            })
            .collect();
        Ok(OrderTerms {
            order_id: order.order_id,
            user: order.user,
            origin_chain_id: order.origin_chain_id,
            open_deadline: order.open_deadline,
            fill_deadline: order.fill_deadline,
            min_received: order.min_received.iter().map(to_payment).collect(),
            legs,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenOrder {
    terms: OrderTerms,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilledOrder {
    terms: OrderTerms,
    filler: Address,
    filled_at: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettledOrder {
    order_id: Bytes32,
    filler: Address,
    payouts: Vec<Payment>,
}

impl OpenOrder {
    pub fn open(order: ResolvedCrossChainOrder, now: u32) -> Result<OpenOrder, OpenError> {
        let terms = OrderTerms::try_from(order)?;
        if now > terms.open_deadline {
            return Err(OpenError::OpenDeadlinePassed {
                open_deadline: terms.open_deadline,
                now,
            });
        }
        Ok(OpenOrder { terms })
    }

    pub fn terms(&self) -> &OrderTerms {
        &self.terms
    }

    pub fn fill(self, filler: Address, now: u32) -> Result<FilledOrder, FillDeadlinePassed> {
        if now > self.terms.fill_deadline {
            return Err(FillDeadlinePassed {
                fill_deadline: self.terms.fill_deadline,
                now,
            });
        }
        Ok(FilledOrder {
            terms: self.terms,
            filler,
            filled_at: now,
        })
    }
}

impl FilledOrder {
    pub fn terms(&self) -> &OrderTerms {
        &self.terms
    }

    pub fn filler(&self) -> Address {
        self.filler
    }

    pub fn filled_at(&self) -> u32 {
        self.filled_at
    }

    pub fn settle(self) -> SettledOrder {
        let filler_word = address_to_bytes32(&self.filler);
        let payouts = self
            .terms
            .min_received
            .into_iter()
            .map(|payment| Payment {
                recipient: if payment.recipient == NO_RECIPIENT {
                    filler_word
                } else {
                    payment.recipient
                },
                ..payment
            })
            .collect();
        SettledOrder {
            order_id: self.terms.order_id,
            filler: self.filler,
            payouts,
        }
    }
}

impl SettledOrder {
    pub fn order_id(&self) -> Bytes32 {
        self.order_id
    }

    pub fn filler(&self) -> Address {
        self.filler
    }

    pub fn payouts(&self) -> &[Payment] {
        &self.payouts
    }
}
```

Full tested solution: [`src/solutions/p0230_intent_order_model.rs`](../src/solutions/p0230_intent_order_model.rs)

</details>
