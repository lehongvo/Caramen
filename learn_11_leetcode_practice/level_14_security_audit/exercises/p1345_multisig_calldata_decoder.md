# Problem 1345: Decode a Multisig execTransaction Call

- **Difficulty:** Hard
- **Topics:** ABI decoding of dynamic `bytes`, offsets and bounds checks, `checked_add`, `split_first_chunk`, `as_chunks`, enums with `Ord`
- **Source:** Original · [Solidity ABI specification](https://docs.soliditylang.org/en/latest/abi-spec.html), [Safe.sol `execTransaction`](https://github.com/safe-global/safe-smart-account/blob/v1.4.1/contracts/Safe.sol), [`slice::split_first_chunk`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first_chunk)

## Real-world context

**From job descriptions:** BNY's smart contract security role asks for "Strong proficiency in Solidity and the EVM, including storage, delegatecall, proxies, signatures, gas behavior, and transaction lifecycle." ([BNY: Blockchain Security Engineer (Smart Contract)](https://web3.career/blockchain-security-engineer-smart-contract-bny/156461)).

Before an owner signs a Safe transaction, a reviewer decodes the `execTransaction` call the
transaction will become and checks the target, the value, the operation and the inner calldata.
A `delegatecall` or a call to an ownership, upgrade or approval function gets a second pair of
eyes.

## Problem

A Safe multisig executes `execTransaction` once enough owners have signed. Implement a strict
decoder for its calldata, and a function that lists the risks of the decoded call. The types
are written for you:

```text
pub type Address = [u8; 20];
pub enum Operation { Call, DelegateCall }
pub struct ExecTransaction {
    pub to: Address,
    pub value: u128,            // wei
    pub data: Vec<u8>,          // the inner calldata
    pub operation: Operation,
    pub signatures: Vec<u8>,
}
pub enum DecodeError { WrongSelector, Truncated, DirtyAddress, ValueTooLarge, BadOperation, OutOfBounds }
pub enum Risk { DelegateCall, OwnershipChange, ProxyUpgrade, TokenApproval, ModuleOrGuardChange }

pub fn decode(calldata: &[u8]) -> Result<ExecTransaction, DecodeError>
pub fn risks(tx: &ExecTransaction) -> Vec<Risk>
```

The function is
`execTransaction(address to, uint256 value, bytes data, uint8 operation, uint256 safeTxGas,
uint256 baseGas, uint256 gasPrice, address gasToken, address refundReceiver, bytes signatures)`
with the 4-byte selector `0x6a761202`. After the selector come ten 32-byte head words, in the
parameter order (words 0 to 9). The `bytes` parameters `data` (word 2) and `signatures` (word 9)
are dynamic: their head word is an **offset**, counted in bytes from the start of the arguments
(the byte after the selector). At that offset sits a 32-byte big-endian **length**, followed by
that many bytes. Words 4 to 8 are not interpreted and not validated.

**`decode` checks, in this order, and returns the first error:**

1. `WrongSelector`: the calldata is shorter than 4 bytes or does not start with `0x6a761202`.
2. `Truncated`: fewer than 320 bytes follow the selector (the ten head words are not all there).
3. `DirtyAddress`: the first 12 bytes of word 0 are not all zero.
4. `ValueTooLarge`: word 1 does not fit in a `u128` (the total supply of ETH in wei is far
   below `2^128`, so a larger value cannot be sent).
5. `BadOperation`: word 3 is not `0` (`Call`) or `1` (`DelegateCall`); the real contract
   rejects any other value.
6. `OutOfBounds`: the `data` bytes, then the `signatures` bytes, do not fit inside the calldata.
   A `bytes` value fits when `offset + 32 <= args.len()` and
   `offset + 32 + length <= args.len()`, where `args` is everything after the selector. An
   offset or length that does not fit in a `usize`, or whose sum overflows, is out of bounds.

Nothing else is checked. Like the real contract, the decoder accepts a non-zero or missing
padding after the last byte of a `bytes` value, extra bytes after the encoding, offsets that are
not multiples of 32, and two byte arrays that overlap (all of this was checked against a
Solidity 0.8.33 contract with the same signature).

**`risks`** returns, sorted by the declaration order of `Risk` and without repeats:

- `Risk::DelegateCall` if the operation is `DelegateCall`, whatever the inner calldata is;
- one more risk if `data` has at least 4 bytes and its first four bytes (the inner selector) are
  in the table below. Shorter `data` has no selector.

```text
OwnershipChange      transferOwnership(address)  renounceOwnership()  addOwnerWithThreshold(address,uint256)
                     removeOwner(address,address,uint256)  swapOwner(address,address,address)  changeThreshold(uint256)
ProxyUpgrade         upgradeTo(address)  upgradeToAndCall(address,bytes)
TokenApproval        approve(address,uint256)  setApprovalForAll(address,bool)
ModuleOrGuardChange  enableModule(address)  setGuard(address)  setFallbackHandler(address)
```

The table is already in the code as `DANGEROUS_SELECTORS`.

## Examples

```text
calldata = 0x6a761202 | to=0xdede..de | value=0 | offset 0x140 | operation 1 | 5 zero words
           | signatures offset 0x1c0 | len 0x44, a9059cbb 000..eeee..ee 000..0 | len 0x41, 65 bytes
  decode -> Ok(ExecTransaction { to: [0xde; 20], value: 0, data: a9059cbb.. (68 bytes),
                                 operation: DelegateCall, signatures: <65 bytes> })
  risks  -> [DelegateCall]       (`transfer` is not in the table, the operation is the risk)

first 4 bytes are 0xa9059cbb            -> Err(WrongSelector)
operation word is 2                     -> Err(BadOperation)
data offset word is 0x100000            -> Err(OutOfBounds)
data starts with 0x3659cfe6, Call       -> risks [ProxyUpgrade]
data starts with 0x3659cfe6, DelegateCall -> risks [DelegateCall, ProxyUpgrade]
```

## Constraints

- `calldata` can be any byte string, including an empty one: `decode` must never panic and
  never allocate more than the calldata length.
- Use checked arithmetic for every offset and length.

## Hints

1. `args.as_chunks::<32>().0` splits the arguments into head words. Check that there are at
   least ten before you index them.
2. Write one helper that turns a 32-byte word into `Option<usize>` (or `Option<u128>`) by
   checking that the high bytes are zero.
3. Write one helper `read_bytes(args, offset_word)` and call it for `data` and `signatures`.

## Starter code

Write your code in [`src/practice/p1345_multisig_calldata_decoder.rs`](../src/practice/p1345_multisig_calldata_decoder.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p1345
```

```rust
pub type Address = [u8; 20];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Call,
    DelegateCall,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecTransaction {
    pub to: Address,
    pub value: u128,
    pub data: Vec<u8>,
    pub operation: Operation,
    pub signatures: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    WrongSelector,
    Truncated,
    DirtyAddress,
    ValueTooLarge,
    BadOperation,
    OutOfBounds,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Risk {
    DelegateCall,
    OwnershipChange,
    ProxyUpgrade,
    TokenApproval,
    ModuleOrGuardChange,
}

/// `execTransaction(address,uint256,bytes,uint8,uint256,uint256,uint256,address,address,bytes)`.
const EXEC_TRANSACTION: [u8; 4] = [0x6a, 0x76, 0x12, 0x02];

/// Inner selectors a reviewer must look at, with the risk each one stands for.
const DANGEROUS_SELECTORS: [([u8; 4], Risk); 13] = [
    ([0xf2, 0xfd, 0xe3, 0x8b], Risk::OwnershipChange), // transferOwnership(address)
    ([0x71, 0x50, 0x18, 0xa6], Risk::OwnershipChange), // renounceOwnership()
    ([0x0d, 0x58, 0x2f, 0x13], Risk::OwnershipChange), // addOwnerWithThreshold(address,uint256)
    ([0xf8, 0xdc, 0x5d, 0xd9], Risk::OwnershipChange), // removeOwner(address,address,uint256)
    ([0xe3, 0x18, 0xb5, 0x2b], Risk::OwnershipChange), // swapOwner(address,address,address)
    ([0x69, 0x4e, 0x80, 0xc3], Risk::OwnershipChange), // changeThreshold(uint256)
    ([0x36, 0x59, 0xcf, 0xe6], Risk::ProxyUpgrade),    // upgradeTo(address)
    ([0x4f, 0x1e, 0xf2, 0x86], Risk::ProxyUpgrade),    // upgradeToAndCall(address,bytes)
    ([0x09, 0x5e, 0xa7, 0xb3], Risk::TokenApproval),   // approve(address,uint256)
    ([0xa2, 0x2c, 0xb4, 0x65], Risk::TokenApproval),   // setApprovalForAll(address,bool)
    ([0x61, 0x0b, 0x59, 0x25], Risk::ModuleOrGuardChange), // enableModule(address)
    ([0xe1, 0x9a, 0x9d, 0xd9], Risk::ModuleOrGuardChange), // setGuard(address)
    ([0xf0, 0x8a, 0x03, 0x23], Risk::ModuleOrGuardChange), // setFallbackHandler(address)
];

pub fn decode(calldata: &[u8]) -> Result<ExecTransaction, DecodeError> {
    todo!("Write your solution here")
}

pub fn risks(tx: &ExecTransaction) -> Vec<Risk> {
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

    /// Output of `cast calldata "execTransaction(...)"` for the example of the statement.
    const CAST_DELEGATECALL: &str = concat!(
        "6a761202",
        "000000000000000000000000dededededededededededededededededededede",
        "0000000000000000000000000000000000000000000000000000000000000000",
        "0000000000000000000000000000000000000000000000000000000000000140",
        "0000000000000000000000000000000000000000000000000000000000000001",
        "0000000000000000000000000000000000000000000000000000000000000000",
        "0000000000000000000000000000000000000000000000000000000000000000",
        "0000000000000000000000000000000000000000000000000000000000000000",
        "0000000000000000000000000000000000000000000000000000000000000000",
        "0000000000000000000000000000000000000000000000000000000000000000",
        "00000000000000000000000000000000000000000000000000000000000001c0",
        "0000000000000000000000000000000000000000000000000000000000000044",
        "a9059cbb000000000000000000000000eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
        "eeeeeeee00000000000000000000000000000000000000000000000000000000",
        "0000000000000000000000000000000000000000000000000000000000000000",
        "0000000000000000000000000000000000000000000000000000000000000041",
        "1111111111111111111111111111111111111111111111111111111111111111",
        "2222222222222222222222222222222222222222222222222222222222222222",
        "1c00000000000000000000000000000000000000000000000000000000000000",
    );

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect()
    }

    fn word(value: u128) -> [u8; 32] {
        let mut out = [0u8; 32];
        out[16..].copy_from_slice(&value.to_be_bytes());
        out
    }

    fn padded(bytes: &[u8]) -> Vec<u8> {
        let mut out = bytes.to_vec();
        out.resize(bytes.len().div_ceil(32) * 32, 0);
        out
    }

    /// Independent encoder for the tests: head, then `data`, then `signatures`.
    fn encode(to: Address, value: u128, data: &[u8], operation: u8, signatures: &[u8]) -> Vec<u8> {
        let data_offset = 320u128;
        let signatures_offset = data_offset + 32 + padded(data).len() as u128;
        let mut out = EXEC_TRANSACTION.to_vec();
        let mut to_word = [0u8; 32];
        to_word[12..].copy_from_slice(&to);
        out.extend_from_slice(&to_word);
        for head in [value, data_offset, u128::from(operation), 0, 0, 0, 0, 0] {
            out.extend_from_slice(&word(head));
        }
        out.extend_from_slice(&word(signatures_offset));
        out.extend_from_slice(&word(data.len() as u128));
        out.extend_from_slice(&padded(data));
        out.extend_from_slice(&word(signatures.len() as u128));
        out.extend_from_slice(&padded(signatures));
        out
    }

    fn set_word(calldata: &mut [u8], index: usize, value: [u8; 32]) {
        let start = 4 + 32 * index;
        calldata[start..start + 32].copy_from_slice(&value);
    }

    fn signature() -> Vec<u8> {
        [vec![0x11; 32], vec![0x22; 32], vec![0x1c]].concat()
    }

    fn call_with(selector: [u8; 4]) -> ExecTransaction {
        let mut data = selector.to_vec();
        data.extend_from_slice(&[0u8; 32]);
        ExecTransaction {
            to: [0xcc; 20],
            value: 0,
            data,
            operation: Operation::Call,
            signatures: Vec::new(),
        }
    }

    #[test]
    fn decodes_the_delegatecall_produced_by_cast() {
        let calldata = hex(CAST_DELEGATECALL);
        let inner = hex(concat!(
            "a9059cbb000000000000000000000000eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
            "0000000000000000000000000000000000000000000000000000000000000000"
        ));
        assert_eq!(encode([0xde; 20], 0, &inner, 1, &signature()), calldata);
        let tx = decode(&calldata).unwrap();
        assert_eq!(tx.to, [0xde; 20]);
        assert_eq!(tx.value, 0);
        assert_eq!(tx.operation, Operation::DelegateCall);
        assert_eq!(tx.data, inner);
        assert_eq!(tx.signatures, signature());
        assert_eq!(risks(&tx), [Risk::DelegateCall]);
    }

    #[test]
    fn decodes_an_ether_transfer_with_empty_data_and_signatures() {
        let calldata = encode([0xb0; 20], 10u128.pow(18), &[], 0, &[]);
        let tx = decode(&calldata).unwrap();
        assert_eq!(tx.to, [0xb0; 20]);
        assert_eq!(tx.value, 1_000_000_000_000_000_000);
        assert!(tx.data.is_empty() && tx.signatures.is_empty());
        assert_eq!(tx.operation, Operation::Call);
        assert!(risks(&tx).is_empty());
    }

    #[test]
    fn data_that_is_not_a_multiple_of_32_bytes_round_trips() {
        let data: Vec<u8> = (0..100u8).collect();
        let signatures = [signature(), signature()].concat();
        let calldata = encode([0x01; 20], u128::MAX, &data, 0, &signatures);
        let tx = decode(&calldata).unwrap();
        assert_eq!(tx.value, u128::MAX);
        assert_eq!(tx.data, data);
        assert_eq!(tx.signatures, signatures);
    }

    #[test]
    fn rejects_other_selectors_and_short_input() {
        assert_eq!(decode(&[]), Err(DecodeError::WrongSelector));
        assert_eq!(decode(&[0x6a, 0x76, 0x12]), Err(DecodeError::WrongSelector));
        let mut calldata = encode([0x01; 20], 0, &[], 0, &[]);
        calldata[..4].copy_from_slice(&[0xa9, 0x05, 0x9c, 0xbb]);
        assert_eq!(decode(&calldata), Err(DecodeError::WrongSelector));
    }

    #[test]
    fn needs_the_ten_head_words() {
        let full = encode([0x01; 20], 0, &[], 0, &[]);
        assert_eq!(decode(&full[..4]), Err(DecodeError::Truncated));
        assert_eq!(decode(&full[..4 + 319]), Err(DecodeError::Truncated));
        // Ten head words are present but the offsets point past the end.
        assert_eq!(decode(&full[..4 + 320]), Err(DecodeError::OutOfBounds));
    }

    #[test]
    fn head_words_are_validated_in_the_statements_order() {
        let base = encode([0x01; 20], 0, &[], 0, &[]);

        let mut dirty = base.clone();
        dirty[4] = 1;
        assert_eq!(decode(&dirty), Err(DecodeError::DirtyAddress));

        let mut huge = base.clone();
        huge[4 + 32] = 1;
        assert_eq!(decode(&huge), Err(DecodeError::ValueTooLarge));

        let mut op2 = base.clone();
        set_word(&mut op2, 3, word(2));
        assert_eq!(decode(&op2), Err(DecodeError::BadOperation));
        let mut op_big = base.clone();
        op_big[4 + 3 * 32] = 1;
        assert_eq!(decode(&op_big), Err(DecodeError::BadOperation));

        // Several faults: address first, then value, then operation, then bounds.
        let mut all = base.clone();
        all[4] = 1;
        all[4 + 32] = 1;
        set_word(&mut all, 3, word(7));
        set_word(&mut all, 2, word(1 << 40));
        assert_eq!(decode(&all), Err(DecodeError::DirtyAddress));
        all[4] = 0;
        assert_eq!(decode(&all), Err(DecodeError::ValueTooLarge));
        all[4 + 32] = 0;
        assert_eq!(decode(&all), Err(DecodeError::BadOperation));
        set_word(&mut all, 3, word(0));
        assert_eq!(decode(&all), Err(DecodeError::OutOfBounds));
    }

    #[test]
    fn offsets_and_lengths_must_fit_inside_the_calldata() {
        let base = encode([0x01; 20], 0, &[0xaa; 40], 0, &signature());
        let total = base.len() - 4;

        for offset in [total as u128, total as u128 - 31, 1 << 40, u128::MAX] {
            let mut data_offset = base.clone();
            set_word(&mut data_offset, 2, word(offset));
            assert_eq!(
                decode(&data_offset),
                Err(DecodeError::OutOfBounds),
                "data offset {offset}"
            );
            let mut sig_offset = base.clone();
            set_word(&mut sig_offset, 9, word(offset));
            assert_eq!(
                decode(&sig_offset),
                Err(DecodeError::OutOfBounds),
                "signatures offset {offset}"
            );
        }

        // The data length word lives at args offset 320 and the data starts at 352:
        // `total - 352` bytes are left, so one more does not fit.
        let mut fits = base.clone();
        set_word(&mut fits, 10, word(total as u128 - 352));
        assert_eq!(decode(&fits).unwrap().data.len(), total - 352);
        let mut too_long = base.clone();
        set_word(&mut too_long, 10, word(total as u128 - 352 + 1));
        assert_eq!(decode(&too_long), Err(DecodeError::OutOfBounds));
        // offset + length would overflow a usize: no wrap-around to a small number.
        let mut wraps = base.clone();
        set_word(&mut wraps, 10, word(usize::MAX as u128));
        assert_eq!(decode(&wraps), Err(DecodeError::OutOfBounds));
        let mut huge_length = base.clone();
        let mut max_word = [0xffu8; 32];
        max_word[0] = 0;
        set_word(&mut huge_length, 10, max_word);
        assert_eq!(decode(&huge_length), Err(DecodeError::OutOfBounds));
        // A length word above 2^128 is out of bounds too, never a wrapped small number.
        let mut over_u128 = base;
        set_word(&mut over_u128, 10, [0xff; 32]);
        assert_eq!(decode(&over_u128), Err(DecodeError::OutOfBounds));
    }

    #[test]
    fn accepts_what_the_real_contract_accepts() {
        let data = [0xab; 5];
        let calldata = encode([0x01; 20], 0, &data, 0, &signature());

        // Missing padding after the last byte of the signatures (31 bytes), plus 10 junk bytes later.
        let trimmed = &calldata[..calldata.len() - 31];
        assert_eq!(decode(trimmed).unwrap().signatures, signature());
        let mut junk = calldata.clone();
        junk.extend_from_slice(&[0xff; 10]);
        assert_eq!(decode(&junk).unwrap().data, data);

        // Non-zero padding inside the data word.
        let mut dirty_padding = calldata.clone();
        dirty_padding[4 + 320 + 32 + 5] = 0xff;
        assert_eq!(decode(&dirty_padding).unwrap().data, data);

        // Both offsets point at the data: the arrays overlap.
        let mut overlap = calldata;
        set_word(&mut overlap, 9, word(320));
        let tx = decode(&overlap).unwrap();
        assert_eq!(tx.signatures, tx.data);
    }

    #[test]
    fn a_zero_length_value_may_end_exactly_at_the_last_byte() {
        // With empty data the signatures offset is the very last word and its length is zero.
        let mut calldata = encode([0x01; 20], 0, &[], 0, &[]);
        let end = calldata.len() - 4;
        assert_eq!(decode(&calldata).unwrap().signatures, Vec::<u8>::new());
        // One byte later the length word would stick out of the calldata.
        set_word(&mut calldata, 9, word(end as u128 - 31));
        assert_eq!(decode(&calldata), Err(DecodeError::OutOfBounds));
    }

    #[test]
    fn a_delegatecall_is_flagged_whatever_the_inner_selector() {
        let mut tx = call_with([0xa9, 0x05, 0x9c, 0xbb]);
        assert!(risks(&tx).is_empty());
        tx.operation = Operation::DelegateCall;
        assert_eq!(risks(&tx), [Risk::DelegateCall]);
        tx.data.clear();
        assert_eq!(risks(&tx), [Risk::DelegateCall]);
    }

    #[test]
    fn every_dangerous_selector_maps_to_its_risk() {
        let table = [
            ([0xf2, 0xfd, 0xe3, 0x8b], Risk::OwnershipChange),
            ([0x71, 0x50, 0x18, 0xa6], Risk::OwnershipChange),
            ([0x0d, 0x58, 0x2f, 0x13], Risk::OwnershipChange),
            ([0xf8, 0xdc, 0x5d, 0xd9], Risk::OwnershipChange),
            ([0xe3, 0x18, 0xb5, 0x2b], Risk::OwnershipChange),
            ([0x69, 0x4e, 0x80, 0xc3], Risk::OwnershipChange),
            ([0x36, 0x59, 0xcf, 0xe6], Risk::ProxyUpgrade),
            ([0x4f, 0x1e, 0xf2, 0x86], Risk::ProxyUpgrade),
            ([0x09, 0x5e, 0xa7, 0xb3], Risk::TokenApproval),
            ([0xa2, 0x2c, 0xb4, 0x65], Risk::TokenApproval),
            ([0x61, 0x0b, 0x59, 0x25], Risk::ModuleOrGuardChange),
            ([0xe1, 0x9a, 0x9d, 0xd9], Risk::ModuleOrGuardChange),
            ([0xf0, 0x8a, 0x03, 0x23], Risk::ModuleOrGuardChange),
        ];
        for (selector, risk) in table {
            assert_eq!(
                risks(&call_with(selector)),
                [risk],
                "selector {selector:02x?}"
            );
        }
    }

    #[test]
    fn risks_are_sorted_and_short_data_has_no_selector() {
        let mut upgrade = call_with([0x36, 0x59, 0xcf, 0xe6]);
        upgrade.operation = Operation::DelegateCall;
        assert_eq!(risks(&upgrade), [Risk::DelegateCall, Risk::ProxyUpgrade]);

        let mut short = call_with([0; 4]);
        short.data = vec![0x36, 0x59, 0xcf];
        assert!(risks(&short).is_empty());
        short.operation = Operation::DelegateCall;
        assert_eq!(risks(&short), [Risk::DelegateCall]);

        // The selector must be the FIRST four bytes of the data, not found anywhere in it.
        let mut buried = call_with([0x00, 0x00, 0x00, 0x00]);
        buried.data.extend_from_slice(&[0x36, 0x59, 0xcf, 0xe6]);
        assert!(risks(&buried).is_empty());
    }

    #[test]
    fn decode_then_risks_on_an_ownership_change() {
        let mut data = vec![0x0d, 0x58, 0x2f, 0x13];
        data.extend_from_slice(&[0u8; 12]);
        data.extend_from_slice(&[0x99; 20]);
        data.extend_from_slice(&word(2));
        let tx = decode(&encode([0xaa; 20], 0, &data, 0, &signature())).unwrap();
        assert_eq!(tx.data, data);
        assert_eq!(risks(&tx), [Risk::OwnershipChange]);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** split off the selector, view the arguments as 32-byte words, validate the head words
in the order of the statement, then read the two dynamic `bytes` values with one bounds-checked
helper. `risks` is the operation check plus one table lookup on the first four data bytes.

**Rust concepts:**
- `split_first_chunk::<4>()` splits a slice into a `&[u8; 4]` and the rest, or returns `None`.
- `as_chunks::<32>()` gives `&[[u8; 32]]` plus the remainder without any index arithmetic.
- `checked_add` and `Option::filter` turn "does this range fit" into a chain that cannot
  overflow, and `ok_or` converts the `None` into the right `DecodeError`.
- A word that may be too big for a `u128` is converted with a zero-prefix check and `fold`.
- `Vec::sort` with a derived `Ord` on a fieldless enum gives the order of the declarations.

```rust
pub type Address = [u8; 20];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Call,
    DelegateCall,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecTransaction {
    pub to: Address,
    pub value: u128,
    pub data: Vec<u8>,
    pub operation: Operation,
    pub signatures: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    WrongSelector,
    Truncated,
    DirtyAddress,
    ValueTooLarge,
    BadOperation,
    OutOfBounds,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Risk {
    DelegateCall,
    OwnershipChange,
    ProxyUpgrade,
    TokenApproval,
    ModuleOrGuardChange,
}

/// `execTransaction(address,uint256,bytes,uint8,uint256,uint256,uint256,address,address,bytes)`.
const EXEC_TRANSACTION: [u8; 4] = [0x6a, 0x76, 0x12, 0x02];

/// Inner selectors a reviewer must look at, with the risk each one stands for.
const DANGEROUS_SELECTORS: [([u8; 4], Risk); 13] = [
    ([0xf2, 0xfd, 0xe3, 0x8b], Risk::OwnershipChange), // transferOwnership(address)
    ([0x71, 0x50, 0x18, 0xa6], Risk::OwnershipChange), // renounceOwnership()
    ([0x0d, 0x58, 0x2f, 0x13], Risk::OwnershipChange), // addOwnerWithThreshold(address,uint256)
    ([0xf8, 0xdc, 0x5d, 0xd9], Risk::OwnershipChange), // removeOwner(address,address,uint256)
    ([0xe3, 0x18, 0xb5, 0x2b], Risk::OwnershipChange), // swapOwner(address,address,address)
    ([0x69, 0x4e, 0x80, 0xc3], Risk::OwnershipChange), // changeThreshold(uint256)
    ([0x36, 0x59, 0xcf, 0xe6], Risk::ProxyUpgrade),    // upgradeTo(address)
    ([0x4f, 0x1e, 0xf2, 0x86], Risk::ProxyUpgrade),    // upgradeToAndCall(address,bytes)
    ([0x09, 0x5e, 0xa7, 0xb3], Risk::TokenApproval),   // approve(address,uint256)
    ([0xa2, 0x2c, 0xb4, 0x65], Risk::TokenApproval),   // setApprovalForAll(address,bool)
    ([0x61, 0x0b, 0x59, 0x25], Risk::ModuleOrGuardChange), // enableModule(address)
    ([0xe1, 0x9a, 0x9d, 0xd9], Risk::ModuleOrGuardChange), // setGuard(address)
    ([0xf0, 0x8a, 0x03, 0x23], Risk::ModuleOrGuardChange), // setFallbackHandler(address)
];

const HEAD_WORDS: usize = 10;

/// The word as a number, or `None` when it does not fit in 128 bits.
fn word_to_u128(word: &[u8; 32]) -> Option<u128> {
    let (high, low) = word.split_at(16);
    high.iter()
        .all(|&b| b == 0)
        .then(|| low.iter().fold(0u128, |n, &b| (n << 8) | u128::from(b)))
}

/// Reads the `bytes` value whose offset is in `offset_word`.
fn read_bytes(args: &[u8], offset_word: &[u8; 32]) -> Result<Vec<u8>, DecodeError> {
    let offset = word_to_u128(offset_word)
        .and_then(|n| usize::try_from(n).ok())
        .ok_or(DecodeError::OutOfBounds)?;
    let length_end = offset
        .checked_add(32)
        .filter(|&end| end <= args.len())
        .ok_or(DecodeError::OutOfBounds)?;
    let (length_word, _) = args[offset..length_end].as_chunks::<32>();
    let length = length_word
        .first()
        .and_then(word_to_u128)
        .and_then(|n| usize::try_from(n).ok())
        .ok_or(DecodeError::OutOfBounds)?;
    let end = length_end
        .checked_add(length)
        .filter(|&end| end <= args.len())
        .ok_or(DecodeError::OutOfBounds)?;
    Ok(args[length_end..end].to_vec())
}

pub fn decode(calldata: &[u8]) -> Result<ExecTransaction, DecodeError> {
    let Some((selector, args)) = calldata.split_first_chunk::<4>() else {
        return Err(DecodeError::WrongSelector);
    };
    if *selector != EXEC_TRANSACTION {
        return Err(DecodeError::WrongSelector);
    }
    let (words, _) = args.as_chunks::<32>();
    if words.len() < HEAD_WORDS {
        return Err(DecodeError::Truncated);
    }

    let (padding, address) = words[0].split_at(12);
    if padding.iter().any(|&b| b != 0) {
        return Err(DecodeError::DirtyAddress);
    }
    let mut to = [0u8; 20];
    to.copy_from_slice(address);
    let value = word_to_u128(&words[1]).ok_or(DecodeError::ValueTooLarge)?;
    let operation = match word_to_u128(&words[3]) {
        Some(0) => Operation::Call,
        Some(1) => Operation::DelegateCall,
        _ => return Err(DecodeError::BadOperation),
    };
    let data = read_bytes(args, &words[2])?;
    let signatures = read_bytes(args, &words[9])?;
    Ok(ExecTransaction {
        to,
        value,
        data,
        operation,
        signatures,
    })
}

pub fn risks(tx: &ExecTransaction) -> Vec<Risk> {
    let mut found = Vec::new();
    if tx.operation == Operation::DelegateCall {
        found.push(Risk::DelegateCall);
    }
    if let Some((selector, _)) = tx.data.split_first_chunk::<4>()
        && let Some((_, risk)) = DANGEROUS_SELECTORS.iter().find(|(s, _)| s == selector)
    {
        found.push(*risk);
    }
    found.sort();
    found
}
```

Full tested solution: [`src/solutions/p1345_multisig_calldata_decoder.rs`](../src/solutions/p1345_multisig_calldata_decoder.rs)

</details>
