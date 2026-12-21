# Problem 0810: v0 Messages and Address Lookup Tables

- **Difficulty:** Medium
- **Topics:** binary parsing, versioned wire formats, address lookup tables, account ordering, packet-size limits, `HashMap`, `HashSet`
- **Source:** Original · [Anza proposal: Versioned Transactions](https://docs.anza.xyz/proposals/versioned-transactions) · [`solana_message::v0::Message`](https://docs.rs/solana-message/2.4.0/solana_message/v0/struct.Message.html)

## Real-world context

**From job descriptions:** a stablecoin infrastructure role asks to "Optimize programs for compute unit usage, account size, and transaction packing."
([M0: Senior Solana Engineer](https://venturecareers.galaxy.com/companies/m0/jobs/80052100-senior-solana-engineer)).

Swap routes and DeFi transactions name far more accounts than 32 bytes each allow in one packet,
so they use v0 messages with address lookup tables. A bot that builds such a transaction must
know how many bytes it takes, and an indexer that decodes one must rebuild the full account list
before an instruction's account indexes mean anything.

## Problem

A transaction is `compact-u16 n`, then `n` signatures of 64 bytes, then a **message**. A
**legacy** message starts directly with its 3-byte header, so its first byte
(`num_required_signatures`) has the top bit clear. A **versioned** message starts with a
**prefix byte whose top bit is set**: `0x80` is version 0 (v0). v0 adds one list at the end of
the message, the **address table lookups**. All lengths below are `compact-u16` (the helper
`read_compact_u16` is given; problem 0807 builds it).

```text
legacy message                       v0 message
  header            3 bytes            0x80              version prefix
  account_keys      k, k * 32 bytes    header            3 bytes
  recent_blockhash  32 bytes           account_keys      k, k * 32 bytes ("static" keys)
  instructions      m, m * instr.      recent_blockhash  32 bytes
                                       instructions      m, m * instr.
                                       address_table_lookups   l, l * lookup

header      = num_required_signatures, num_readonly_signed_accounts,
              num_readonly_unsigned_accounts           (3 x u8)
instruction = program_id_index (u8) | a, a account indexes (u8 each) | d, d data bytes
lookup      = table address (32 bytes) | w, w writable_indexes (u8 each) | r, r readonly_indexes
```

**The full account list.** Account indexes in instructions count into one list: the static keys
first, then every key loaded as writable, then every key loaded as readonly. A lookup picks keys
out of an on-chain address lookup table (a list of up to 256 keys) by index. The loaded
writable keys of **all** lookups, lookups in order and indexes in order, come before the loaded
readonly keys of **all** lookups, in the same order.

```text
index        0 .. k          static keys (the header decides signer / writable)
next W       loaded writable   lookup 0 writable_indexes, lookup 1 writable_indexes, ...
next R       loaded readonly   lookup 0 readonly_indexes, lookup 1 readonly_indexes, ...
```

For a static key at index `i` in a message with `k` static keys and header `(s, ro_s, ro_u)`:
it is a signer iff `i < s`; it is writable iff `i < s - ro_s` (signers come first, writable
ones before readonly ones) or `s <= i < k - ro_u` (non-signers, readonly ones last). A loaded
key is never a signer; it is writable iff it came from `writable_indexes`.
(These flags are what the message declares. The runtime can still make some writable accounts
readonly, for example programs and sysvars; ignore that here.)

**The packet limit.** A transaction must fit in one UDP/QUIC packet: at most
`PACKET_DATA_SIZE = 1232` bytes in total (the IPv6 minimum MTU of 1280 minus the IPv6 and
fragment headers). That is why lookups exist: a key in a table costs 1 byte in the message
instead of 32.

The given code declares the types, the error enums, the constants and `read_compact_u16`.
Implement:

1. `parse_transaction(bytes: &[u8]) -> Result<VersionedTransaction, ParseError>`. In this order:
   - more than `PACKET_DATA_SIZE` bytes is `Err(PacketTooLarge)`, before anything is read;
   - read the signatures. Then look at the first byte of the message: top bit clear means a
     legacy message (that byte belongs to the header: do not consume it); `0x80` means v0
     (consume it); any other value with the top bit set is `Err(UnsupportedVersion(byte & 0x7F))`;
   - read header, keys, blockhash and instructions, and for v0 the lookups. A legacy message
     gets `address_table_lookups: vec![]`;
   - anything missing is `Err(Truncated)`; a bad `compact-u16` (what `read_compact_u16`
     returns) is `Err(InvalidLength)`; bytes left after the message are `Err(TrailingBytes)`.

   Lengths are untrusted: do not allocate from a length before the bytes behind it are known to
   exist.
2. `resolve_accounts(message, tables) -> Result<Vec<ResolvedAccount>, ResolveError>`, where
   `tables` maps a table address to the keys stored in that table. It returns the full account
   list in the order above, with `is_signer` and `is_writable` for every entry. Checks, in this
   order, each returning the first problem it finds:
   - `InvalidHeader` if `num_readonly_signed_accounts >= num_required_signatures` (the fee payer
     must be a writable signer; this also rejects zero signers) or
     `num_required_signatures + num_readonly_unsigned_accounts` is larger than the number of
     static keys;
   - `TooManyAccounts` if static keys plus all loaded indexes exceed `MAX_ACCOUNTS = 256` (an
     instruction can only address 256 accounts with a `u8` index);
   - for each lookup in order: `UnknownTable(address)` if the table is missing, then
     `IndexOutOfRange { table, index }` for the first index (writable ones first) that is not
     smaller than the table length;
   - `DuplicateAccount(key)`: a transaction may not load one account twice, whether it is static
     or loaded. Scan the final list in order and report the first key that was already seen.
3. `serialized_len(tx: &VersionedTransaction) -> usize`: the exact number of bytes
   `parse_transaction` would read for `tx` (for a legacy message the lookups are not on the
   wire, so they do not count). It does not check the limit; callers compare the result with
   `PACKET_DATA_SIZE`.

## Examples

```text
header (2, 1, 1), static keys [P, S, W, PROG]
lookup 0: table T1, writable_indexes [2, 0], readonly_indexes [1]
lookup 1: table T2, writable_indexes [5],    readonly_indexes [0, 3]
T1 = [0x10, 0x11, 0x12, 0x13], T2 = [0x20, 0x21, ... 0x26]   (a key is 32 copies of the byte)

resolve_accounts -> index  key         signer  writable
                     0     P           yes     yes
                     1     S           yes     no
                     2     W           no      yes
                     3     PROG        no      no
                     4     T1[2]=0x12  no      yes      (lookup 0 writable)
                     5     T1[0]=0x10  no      yes
                     6     T2[5]=0x25  no      yes      (lookup 1 writable)
                     7     T1[1]=0x11  no      no       (lookup 0 readonly)
                     8     T2[0]=0x20  no      no       (lookup 1 readonly)
                     9     T2[3]=0x23  no      no

The transaction of this message (2 signatures, 2 instructions) is 391 bytes long:
  1 + 128 signatures, 1 prefix, 3 header, 1 + 128 keys, 32 blockhash,
  1 + 16 + 5 instructions, 1 + 37 + 37 lookups.

1233 bytes of anything            -> Err(PacketTooLarge)
first message byte 0x81           -> Err(UnsupportedVersion(1))
a lookup naming an unknown table  -> Err(UnknownTable(address))
```

## Constraints

- `bytes` can be any slice, including an empty one (then `Err(Truncated)`).
- Each `compact-u16` is at most 65 535, but a valid transaction is at most 1232 bytes.
- Tables hold at most 256 keys in real life; `resolve_accounts` does not need to enforce that.

## Hints

1. Write a small cursor (`bytes` and an `offset`) with `take(n)` that returns
   `bytes.get(offset..offset + n)` using `checked_add`, plus helpers for one byte, an array of
   `N` bytes and a `compact-u16` length. Every field of the format is then one or two calls.
2. The version byte is the only place where you look at a byte before deciding whether to
   consume it: a legacy message needs that same byte as `num_required_signatures`.
3. For the account list, build three `Vec`s (static, writable, readonly) in one pass over the
   lookups, then concatenate them. A `HashSet` finds the duplicates at the end.

## Starter code

Write your code in [`src/practice/p0810_v0_message_lookup_tables.rs`](../src/practice/p0810_v0_message_lookup_tables.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0810
```

```rust
use std::collections::{HashMap, HashSet};

pub type Pubkey = [u8; 32];
pub type Signature = [u8; 64];

/// Maximum size of a serialized transaction (1280 - 40 - 8).
pub const PACKET_DATA_SIZE: usize = 1232;
/// Top bit of the first message byte: set means a versioned message.
pub const MESSAGE_VERSION_PREFIX: u8 = 0x80;
/// Number of accounts a `u8` index can address.
pub const MAX_ACCOUNTS: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageVersion {
    Legacy,
    V0,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageHeader {
    pub num_required_signatures: u8,
    pub num_readonly_signed_accounts: u8,
    pub num_readonly_unsigned_accounts: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledInstruction {
    pub program_id_index: u8,
    pub accounts: Vec<u8>,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddressTableLookup {
    pub account_key: Pubkey,
    pub writable_indexes: Vec<u8>,
    pub readonly_indexes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionedMessage {
    pub version: MessageVersion,
    pub header: MessageHeader,
    pub account_keys: Vec<Pubkey>,
    pub recent_blockhash: [u8; 32],
    pub instructions: Vec<CompiledInstruction>,
    /// Always empty for a legacy message.
    pub address_table_lookups: Vec<AddressTableLookup>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionedTransaction {
    pub signatures: Vec<Signature>,
    pub message: VersionedMessage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    PacketTooLarge,
    Truncated,
    InvalidLength,
    UnsupportedVersion(u8),
    TrailingBytes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
    InvalidHeader,
    TooManyAccounts,
    UnknownTable(Pubkey),
    IndexOutOfRange { table: Pubkey, index: u8 },
    DuplicateAccount(Pubkey),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedAccount {
    pub key: Pubkey,
    pub is_signer: bool,
    pub is_writable: bool,
}

/// Reads a `compact-u16` at `*offset` and advances the offset.
///
/// Errors: `Truncated` if the bytes end first; `InvalidLength` for an encoding that is not the
/// shortest one (a zero byte after the first), a third byte with the continue bit set, or a value
/// above `u16::MAX`.
pub fn read_compact_u16(bytes: &[u8], offset: &mut usize) -> Result<u16, ParseError> {
    let mut value: u32 = 0;
    for position in 0..3 {
        let byte = *bytes.get(*offset).ok_or(ParseError::Truncated)?;
        *offset += 1;
        if byte == 0 && position != 0 {
            return Err(ParseError::InvalidLength);
        }
        if position == 2 && byte & 0x80 != 0 {
            return Err(ParseError::InvalidLength);
        }
        value |= u32::from(byte & 0x7F) << (7 * position);
        if byte & 0x80 == 0 {
            return u16::try_from(value).map_err(|_| ParseError::InvalidLength);
        }
    }
    Err(ParseError::InvalidLength)
}

pub fn parse_transaction(bytes: &[u8]) -> Result<VersionedTransaction, ParseError> {
    todo!("Write your solution here")
}

pub fn resolve_accounts(
    message: &VersionedMessage,
    tables: &HashMap<Pubkey, Vec<Pubkey>>,
) -> Result<Vec<ResolvedAccount>, ResolveError> {
    todo!("Write your solution here")
}

pub fn serialized_len(tx: &VersionedTransaction) -> usize {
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

    fn key(byte: u8) -> Pubkey {
        [byte; 32]
    }

    fn hex(parts: &[&str]) -> Vec<u8> {
        let all: String = parts.concat();
        (0..all.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&all[i..i + 2], 16).expect("hex digit"))
            .collect()
    }

    fn push_len(out: &mut Vec<u8>, mut value: usize) {
        loop {
            let low = (value & 0x7F) as u8;
            value >>= 7;
            if value == 0 {
                out.push(low);
                return;
            }
            out.push(low | 0x80);
        }
    }

    /// Serializes a transaction (test-side encoder; the transactions below are checked against
    /// real bytes produced by the `solana-message` crate).
    fn encode(tx: &VersionedTransaction) -> Vec<u8> {
        let m = &tx.message;
        let mut out = Vec::new();
        push_len(&mut out, tx.signatures.len());
        tx.signatures.iter().for_each(|s| out.extend(s));
        if m.version == MessageVersion::V0 {
            out.push(MESSAGE_VERSION_PREFIX);
        }
        out.extend([
            m.header.num_required_signatures,
            m.header.num_readonly_signed_accounts,
            m.header.num_readonly_unsigned_accounts,
        ]);
        push_len(&mut out, m.account_keys.len());
        m.account_keys.iter().for_each(|k| out.extend(k));
        out.extend(m.recent_blockhash);
        push_len(&mut out, m.instructions.len());
        for ix in &m.instructions {
            out.push(ix.program_id_index);
            push_len(&mut out, ix.accounts.len());
            out.extend(&ix.accounts);
            push_len(&mut out, ix.data.len());
            out.extend(&ix.data);
        }
        if m.version == MessageVersion::V0 {
            push_len(&mut out, m.address_table_lookups.len());
            for lookup in &m.address_table_lookups {
                out.extend(lookup.account_key);
                push_len(&mut out, lookup.writable_indexes.len());
                out.extend(&lookup.writable_indexes);
                push_len(&mut out, lookup.readonly_indexes.len());
                out.extend(&lookup.readonly_indexes);
            }
        }
        out
    }

    fn header(signers: u8, readonly_signed: u8, readonly_unsigned: u8) -> MessageHeader {
        MessageHeader {
            num_required_signatures: signers,
            num_readonly_signed_accounts: readonly_signed,
            num_readonly_unsigned_accounts: readonly_unsigned,
        }
    }

    fn lookup(table: u8, writable: &[u8], readonly: &[u8]) -> AddressTableLookup {
        AddressTableLookup {
            account_key: key(table),
            writable_indexes: writable.to_vec(),
            readonly_indexes: readonly.to_vec(),
        }
    }

    fn v0_message(
        header: MessageHeader,
        static_keys: &[u8],
        lookups: Vec<AddressTableLookup>,
    ) -> VersionedMessage {
        VersionedMessage {
            version: MessageVersion::V0,
            header,
            account_keys: static_keys.iter().map(|&b| key(b)).collect(),
            recent_blockhash: key(0xEE),
            instructions: vec![],
            address_table_lookups: lookups,
        }
    }

    /// A table whose entry `i` is `[first + i; 32]`.
    fn table(address: u8, first: u8, len: u8) -> (Pubkey, Vec<Pubkey>) {
        (key(address), (0..len).map(|i| key(first + i)).collect())
    }

    fn tables(entries: &[(Pubkey, Vec<Pubkey>)]) -> HashMap<Pubkey, Vec<Pubkey>> {
        entries.iter().cloned().collect()
    }

    fn flags(accounts: &[ResolvedAccount]) -> Vec<(u8, bool, bool)> {
        accounts
            .iter()
            .map(|a| (a.key[0], a.is_signer, a.is_writable))
            .collect()
    }

    // Real transactions: serialized by `bincode::serialize(&VersionedTransaction)` of the
    // `solana-transaction` / `solana-message` 2.x crates (signatures are placeholder bytes).

    /// Two signatures, two instructions, two lookups (the example of the statement). 391 bytes.
    fn real_two_table_tx() -> Vec<u8> {
        hex(&[
            "02",
            &"5a".repeat(64),
            &"5b".repeat(64),
            "80",
            "020101",
            "04",
            &"01".repeat(32),
            &"02".repeat(32),
            &"03".repeat(32),
            &"50".repeat(32),
            &"ee".repeat(32),
            "02",
            "03",
            "09",
            "000402050607080901",
            "04",
            "ab010203",
            "03",
            "01",
            "04",
            "01",
            "07",
            "02",
            &"a1".repeat(32),
            "02",
            "0200",
            "01",
            "01",
            &"a2".repeat(32),
            "01",
            "05",
            "02",
            "0003",
        ])
    }

    /// Produced by `v0::Message::try_compile` with one lookup table (address 0xA3..A3).
    fn real_compiled_tx() -> Vec<u8> {
        hex(&[
            "01",
            &"5c".repeat(64),
            "80",
            "010002",
            "03",
            &"01".repeat(32),
            &"50".repeat(32),
            &"77".repeat(32),
            &"ee".repeat(32),
            "01",
            "01",
            "06",
            "000305040602",
            "03",
            "090807",
            "01",
            &"a3".repeat(32),
            "02",
            "030a",
            "02",
            "010c",
        ])
    }

    /// A legacy System Program transfer of 1_000_000 lamports.
    fn real_legacy_tx() -> Vec<u8> {
        hex(&[
            "01",
            &"5d".repeat(64),
            "010001",
            "03",
            &"01".repeat(32),
            &"04".repeat(32),
            &"00".repeat(32),
            &"ee".repeat(32),
            "01",
            "02",
            "02",
            "0001",
            "0c",
            "0200000040420f0000000000",
        ])
    }

    fn two_table_tables() -> HashMap<Pubkey, Vec<Pubkey>> {
        tables(&[table(0xA1, 0x10, 4), table(0xA2, 0x20, 7)])
    }

    #[test]
    fn example_real_two_table_transaction_parses() {
        let bytes = real_two_table_tx();
        assert_eq!(bytes.len(), 391);
        let tx = parse_transaction(&bytes).expect("valid transaction");
        assert_eq!(tx.signatures, vec![[0x5A; 64], [0x5B; 64]]);
        let m = &tx.message;
        assert_eq!(m.version, MessageVersion::V0);
        assert_eq!(m.header, header(2, 1, 1));
        assert_eq!(m.account_keys, vec![key(1), key(2), key(3), key(0x50)]);
        assert_eq!(m.recent_blockhash, key(0xEE));
        assert_eq!(
            m.instructions,
            vec![
                CompiledInstruction {
                    program_id_index: 3,
                    accounts: vec![0, 4, 2, 5, 6, 7, 8, 9, 1],
                    data: vec![0xAB, 1, 2, 3],
                },
                CompiledInstruction {
                    program_id_index: 3,
                    accounts: vec![4],
                    data: vec![7],
                },
            ]
        );
        assert_eq!(
            m.address_table_lookups,
            vec![lookup(0xA1, &[2, 0], &[1]), lookup(0xA2, &[5], &[0, 3])]
        );
        assert_eq!(serialized_len(&tx), 391);
        assert_eq!(encode(&tx), bytes);
    }

    #[test]
    fn example_real_two_table_transaction_resolves() {
        let tx = parse_transaction(&real_two_table_tx()).expect("valid transaction");
        let accounts = resolve_accounts(&tx.message, &two_table_tables()).expect("resolves");
        assert_eq!(
            flags(&accounts),
            vec![
                (0x01, true, true),
                (0x02, true, false),
                (0x03, false, true),
                (0x50, false, false),
                (0x12, false, true),
                (0x10, false, true),
                (0x25, false, true),
                (0x11, false, false),
                (0x20, false, false),
                (0x23, false, false),
            ]
        );
        assert!(accounts.iter().all(|a| a.key == [a.key[0]; 32]));
    }

    #[test]
    fn real_compiled_transaction_indexes_make_sense_after_resolution() {
        let bytes = real_compiled_tx();
        assert_eq!(bytes.len(), 250);
        let tx = parse_transaction(&bytes).expect("valid transaction");
        assert_eq!(tx.message.header, header(1, 0, 2));
        assert_eq!(tx.message.account_keys, vec![key(1), key(0x50), key(0x77)]);
        assert_eq!(
            tx.message.address_table_lookups,
            vec![lookup(0xA3, &[3, 10], &[1, 12])]
        );
        assert_eq!(serialized_len(&tx), 250);

        let lookup_tables = tables(&[table(0xA3, 0x30, 16)]);
        let accounts = resolve_accounts(&tx.message, &lookup_tables).expect("resolves");
        assert_eq!(
            flags(&accounts),
            vec![
                (0x01, true, true),
                (0x50, false, false),
                (0x77, false, false),
                (0x33, false, true),
                (0x3A, false, true),
                (0x31, false, false),
                (0x3C, false, false),
            ]
        );
        // The instruction was compiled from the metas [payer, 0x33, 0x31, 0x3A, 0x3C, 0x77].
        let ix = &tx.message.instructions[0];
        let keys: Vec<u8> = ix
            .accounts
            .iter()
            .map(|&i| accounts[usize::from(i)].key[0])
            .collect();
        assert_eq!(keys, vec![0x01, 0x33, 0x31, 0x3A, 0x3C, 0x77]);
        assert_eq!(accounts[usize::from(ix.program_id_index)].key, key(0x50));
    }

    #[test]
    fn real_legacy_transaction_has_no_prefix_and_no_lookups() {
        let bytes = real_legacy_tx();
        assert_eq!(bytes.len(), 215);
        let tx = parse_transaction(&bytes).expect("valid transaction");
        let m = &tx.message;
        assert_eq!(m.version, MessageVersion::Legacy);
        assert_eq!(m.header, header(1, 0, 1));
        assert_eq!(m.account_keys, vec![key(1), key(4), key(0)]);
        assert!(m.address_table_lookups.is_empty());
        assert_eq!(m.instructions[0].data.len(), 12);
        assert_eq!(serialized_len(&tx), 215);

        let accounts = resolve_accounts(m, &HashMap::new()).expect("resolves");
        assert_eq!(
            flags(&accounts),
            vec![(1, true, true), (4, false, true), (0, false, false)]
        );
    }

    #[test]
    fn static_flags_follow_the_header() {
        // 3 signers (the last one readonly), then 5 non-signers (the last two readonly).
        let message = v0_message(header(3, 1, 2), &[1, 2, 3, 4, 5, 6, 7, 8], vec![]);
        let accounts = resolve_accounts(&message, &HashMap::new()).expect("resolves");
        assert_eq!(
            flags(&accounts),
            vec![
                (1, true, true),
                (2, true, true),
                (3, true, false),
                (4, false, true),
                (5, false, true),
                (6, false, true),
                (7, false, false),
                (8, false, false),
            ]
        );
        // One signer, nothing readonly: every static key is writable.
        let all_writable = v0_message(header(1, 0, 0), &[1, 2], vec![]);
        let accounts = resolve_accounts(&all_writable, &HashMap::new()).expect("resolves");
        assert_eq!(flags(&accounts), vec![(1, true, true), (2, false, true)]);
    }

    #[test]
    fn all_writable_keys_come_before_all_readonly_keys() {
        let message = v0_message(
            header(1, 0, 0),
            &[1],
            vec![
                lookup(0xA1, &[1], &[0]),
                lookup(0xA2, &[], &[2]),
                lookup(0xA3, &[0, 1], &[3]),
            ],
        );
        let lookup_tables = tables(&[
            table(0xA1, 0x10, 2),
            table(0xA2, 0x20, 3),
            table(0xA3, 0x30, 4),
        ]);
        let accounts = resolve_accounts(&message, &lookup_tables).expect("resolves");
        assert_eq!(
            flags(&accounts),
            vec![
                (0x01, true, true),
                (0x11, false, true),
                (0x30, false, true),
                (0x31, false, true),
                (0x10, false, false),
                (0x22, false, false),
                (0x33, false, false),
            ]
        );
    }

    #[test]
    fn resolve_reports_lookup_and_duplicate_errors() {
        let lookup_tables = tables(&[table(0xA1, 0x10, 4), table(0xA2, 0x20, 4)]);
        let base = header(1, 0, 0);

        let unknown = v0_message(
            base,
            &[1],
            vec![lookup(0xA1, &[0], &[]), lookup(0xB9, &[], &[0])],
        );
        assert_eq!(
            resolve_accounts(&unknown, &lookup_tables),
            Err(ResolveError::UnknownTable(key(0xB9)))
        );

        // Index 4 is one past the end of a 4-entry table; the writable list is checked first.
        let out_of_range = v0_message(base, &[1], vec![lookup(0xA1, &[3, 4], &[9])]);
        assert_eq!(
            resolve_accounts(&out_of_range, &lookup_tables),
            Err(ResolveError::IndexOutOfRange {
                table: key(0xA1),
                index: 4
            })
        );
        let readonly_out = v0_message(base, &[1], vec![lookup(0xA2, &[], &[0, 255])]);
        assert_eq!(
            resolve_accounts(&readonly_out, &lookup_tables),
            Err(ResolveError::IndexOutOfRange {
                table: key(0xA2),
                index: 255
            })
        );

        // The same account twice: static + static, static + loaded, loaded + loaded.
        let static_twice = v0_message(base, &[1, 2, 2], vec![]);
        assert_eq!(
            resolve_accounts(&static_twice, &lookup_tables),
            Err(ResolveError::DuplicateAccount(key(2)))
        );
        let static_and_loaded = v0_message(base, &[1, 0x12], vec![lookup(0xA1, &[], &[2])]);
        assert_eq!(
            resolve_accounts(&static_and_loaded, &lookup_tables),
            Err(ResolveError::DuplicateAccount(key(0x12)))
        );
        let loaded_twice = v0_message(
            base,
            &[1],
            vec![lookup(0xA1, &[0], &[1]), lookup(0xA1, &[], &[1, 0])],
        );
        assert_eq!(
            resolve_accounts(&loaded_twice, &lookup_tables),
            Err(ResolveError::DuplicateAccount(key(0x11)))
        );
    }

    #[test]
    fn resolve_rejects_bad_headers_and_too_many_accounts() {
        let none = HashMap::new();
        for bad in [
            header(0, 0, 0),
            header(1, 1, 0),
            header(2, 2, 0),
            header(2, 1, 3),
        ] {
            let message = v0_message(bad, &[1, 2, 3, 4], vec![]);
            assert_eq!(
                resolve_accounts(&message, &none),
                Err(ResolveError::InvalidHeader),
                "{bad:?}"
            );
        }
        // Signers and readonly keys exactly fill the static keys: fine.
        let message = v0_message(header(2, 1, 2), &[1, 2, 3, 4], vec![]);
        assert!(resolve_accounts(&message, &none).is_ok());

        // 250 static keys plus 6 loaded ones is exactly 256 accounts; one more is too many.
        let static_keys: Vec<u8> = (1..=250).collect();
        let loaded_keys = (1..=10u8).map(|i| {
            let mut loaded = [0u8; 32];
            loaded[31] = i;
            loaded
        });
        let big = tables(&[(key(0xA1), loaded_keys.collect())]);
        let fits = v0_message(
            header(1, 0, 0),
            &static_keys,
            vec![lookup(0xA1, &[0, 1, 2], &[3, 4, 5])],
        );
        assert_eq!(resolve_accounts(&fits, &big).map(|a| a.len()), Ok(256));
        let too_many = v0_message(
            header(1, 0, 0),
            &static_keys,
            vec![lookup(0xA1, &[0, 1, 2], &[3, 4, 5, 6])],
        );
        assert_eq!(
            resolve_accounts(&too_many, &big),
            Err(ResolveError::TooManyAccounts)
        );
    }

    #[test]
    fn resolve_checks_in_the_documented_order() {
        let none = HashMap::new();
        // Bad header beats an unknown table; too many accounts beats an unknown table;
        // an unknown table beats a duplicate among the static keys.
        let bad_header = v0_message(header(0, 0, 0), &[1], vec![lookup(0xB9, &[0], &[])]);
        assert_eq!(
            resolve_accounts(&bad_header, &none),
            Err(ResolveError::InvalidHeader)
        );

        let many: Vec<u8> = (1..=255).collect();
        let too_many = v0_message(header(1, 0, 0), &many, vec![lookup(0xB9, &[0, 1], &[])]);
        assert_eq!(
            resolve_accounts(&too_many, &none),
            Err(ResolveError::TooManyAccounts)
        );

        let dup_and_unknown = v0_message(header(1, 0, 0), &[1, 1], vec![lookup(0xB9, &[0], &[])]);
        assert_eq!(
            resolve_accounts(&dup_and_unknown, &none),
            Err(ResolveError::UnknownTable(key(0xB9)))
        );
    }

    #[test]
    fn parse_rejects_oversized_malformed_and_unsupported_input() {
        // Too large wins over everything else, even over garbage.
        assert_eq!(
            parse_transaction(&[0xFF; 1233]),
            Err(ParseError::PacketTooLarge)
        );
        // Exactly 1232 bytes is not "too large" (here: a legacy shape with a long tail).
        assert_eq!(
            parse_transaction(&[0; 1232]),
            Err(ParseError::TrailingBytes)
        );

        // Message version prefixes other than 0x80.
        let mut bytes = real_two_table_tx();
        let prefix_at = 1 + 128;
        assert_eq!(bytes[prefix_at], 0x80);
        for (prefix, version) in [(0x81, 1), (0xFF, 127), (0x90, 16)] {
            bytes[prefix_at] = prefix;
            assert_eq!(
                parse_transaction(&bytes),
                Err(ParseError::UnsupportedVersion(version))
            );
        }

        // Bytes after the message.
        let mut bytes = real_two_table_tx();
        bytes.push(0);
        assert_eq!(parse_transaction(&bytes), Err(ParseError::TrailingBytes));

        // Bad compact-u16 lengths: a zero second byte, and a value above u16::MAX.
        assert_eq!(
            parse_transaction(&[0x80, 0x00]),
            Err(ParseError::InvalidLength)
        );
        assert_eq!(
            parse_transaction(&[0xFF, 0xFF, 0x04]),
            Err(ParseError::InvalidLength)
        );
        // 65_535 signatures announced, but no bytes behind them.
        assert_eq!(
            parse_transaction(&[0xFF, 0xFF, 0x03]),
            Err(ParseError::Truncated)
        );
    }

    #[test]
    fn every_proper_prefix_of_a_v0_transaction_is_truncated() {
        for bytes in [real_two_table_tx(), real_compiled_tx()] {
            assert!(parse_transaction(&bytes).is_ok());
            for cut in 0..bytes.len() {
                assert_eq!(
                    parse_transaction(&bytes[..cut]),
                    Err(ParseError::Truncated),
                    "prefix of {cut} bytes"
                );
            }
        }
    }

    #[test]
    fn serialized_len_counts_every_length_prefix() {
        for data_len in [0usize, 1, 127, 128, 16_383, 16_384] {
            let mut message =
                v0_message(header(1, 0, 1), &[1, 0x50], vec![lookup(0xA1, &[0], &[1])]);
            message.instructions = vec![CompiledInstruction {
                program_id_index: 1,
                accounts: vec![0, 2],
                data: vec![7; data_len],
            }];
            let tx = VersionedTransaction {
                signatures: vec![[9; 64]],
                message,
            };
            assert_eq!(
                serialized_len(&tx),
                encode(&tx).len(),
                "data of {data_len} bytes"
            );
        }

        // 128 writable and 128 readonly indexes need two-byte lengths each.
        let wide = lookup(0xA1, &[1; 128], &[2; 130]);
        let mut message = v0_message(header(1, 0, 0), &[1], vec![wide]);
        message.address_table_lookups.push(lookup(0xA2, &[], &[0]));
        let tx = VersionedTransaction {
            signatures: vec![[9; 64]],
            message,
        };
        assert_eq!(serialized_len(&tx), encode(&tx).len());

        // No signatures at all, and a legacy message (its lookups are not on the wire).
        let mut legacy = v0_message(header(1, 0, 0), &[1], vec![lookup(0xA1, &[0], &[])]);
        legacy.version = MessageVersion::Legacy;
        let tx = VersionedTransaction {
            signatures: vec![],
            message: legacy,
        };
        assert_eq!(serialized_len(&tx), 1 + 3 + 1 + 32 + 32 + 1);
    }

    /// One instruction that uses `accounts` account indexes and 8 data bytes.
    fn swap_instruction(program_id_index: u8, accounts: u8) -> CompiledInstruction {
        CompiledInstruction {
            program_id_index,
            accounts: (0..accounts).collect(),
            data: vec![3; 8],
        }
    }

    #[test]
    fn lookup_tables_make_a_large_transaction_fit() {
        // 40 accounts as static keys: 1432 bytes, more than one packet.
        let mut legacy = v0_message(header(1, 0, 1), &(1..=39).collect::<Vec<u8>>(), vec![]);
        legacy.version = MessageVersion::Legacy;
        legacy.account_keys.push(key(0x50));
        legacy.instructions = vec![swap_instruction(39, 39)];
        let legacy_tx = VersionedTransaction {
            signatures: vec![[1; 64]],
            message: legacy,
        };
        assert_eq!(serialized_len(&legacy_tx), 1432);
        assert_eq!(
            parse_transaction(&encode(&legacy_tx)),
            Err(ParseError::PacketTooLarge)
        );

        // The same accounts: payer and program static, the other 38 loaded from one table.
        let mut v0 = v0_message(
            header(1, 0, 1),
            &[1, 0x50],
            vec![lookup(0xA1, &[], &(0..38).collect::<Vec<u8>>())],
        );
        v0.instructions = vec![swap_instruction(1, 39)];
        let v0_tx = VersionedTransaction {
            signatures: vec![[1; 64]],
            message: v0,
        };
        assert_eq!(serialized_len(&v0_tx), 290);
        assert_eq!(parse_transaction(&encode(&v0_tx)), Ok(v0_tx.clone()));
        let lookup_tables = tables(&[table(0xA1, 0x80, 100)]);
        let accounts = resolve_accounts(&v0_tx.message, &lookup_tables).expect("resolves");
        assert_eq!(accounts.len(), 40);
        assert!(accounts[2..].iter().all(|a| !a.is_writable && !a.is_signer));
    }

    #[test]
    fn exactly_one_packet_is_allowed_and_one_byte_more_is_not() {
        let mut message = v0_message(header(1, 0, 1), &[1, 0x50], vec![lookup(0xA1, &[0], &[1])]);
        message.instructions = vec![CompiledInstruction {
            program_id_index: 1,
            accounts: vec![0, 2, 3],
            data: vec![0; 200],
        }];
        let mut tx = VersionedTransaction {
            signatures: vec![[1; 64]],
            message,
        };
        while encode(&tx).len() < PACKET_DATA_SIZE {
            tx.message.instructions[0].data.push(0xAA);
        }
        assert_eq!(serialized_len(&tx), PACKET_DATA_SIZE);
        assert_eq!(parse_transaction(&encode(&tx)), Ok(tx.clone()));

        tx.message.instructions[0].data.push(0xAA);
        assert_eq!(serialized_len(&tx), PACKET_DATA_SIZE + 1);
        assert_eq!(
            parse_transaction(&encode(&tx)),
            Err(ParseError::PacketTooLarge)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `parse_transaction` walks the bytes once with a bounds-checked cursor; the only
decision is the version byte. `resolve_accounts` validates the header, counts the loaded keys,
looks every index up in its table (two lists, so that all writable keys end up before all
readonly keys) and finally checks for duplicates. `serialized_len` adds up the size of every
field, where each list costs its `compact-u16` length prefix plus its items.

**Complexity:** `O(n)` for `parse_transaction` and `serialized_len` in the number of bytes /
fields; `O(a)` expected for `resolve_accounts` in the number `a` of accounts (hash lookups).

**Rust concepts:**
- A cursor struct with `fn take(&mut self, n: usize) -> Result<&'a [u8], ParseError>` returns
  slices that live as long as the *input* (`'a`), not as long as the cursor borrow, so parsed
  pieces can be copied out freely. See [`slice::get`](https://doc.rust-lang.org/std/primitive.slice.html#method.get)
  and [`checked_add`](https://doc.rust-lang.org/std/primitive.usize.html#method.checked_add).
- A const generic helper `fn array<const N: usize>(&mut self) -> Result<[u8; N], _>` reads
  signatures (`N = 64`) and keys (`N = 32`) with one function; see
  [`TryFrom<&[T]> for [T; N]`](https://doc.rust-lang.org/std/primitive.array.html).
- [`HashSet::insert`](https://doc.rust-lang.org/std/collections/struct.HashSet.html#method.insert)
  returns `false` when the value was already there, which is the whole duplicate check.
- Not trusting a length before the bytes exist (no `Vec::with_capacity(n)` from the input) is
  the same discipline as in the legacy message parser of problem 0808.

```rust
use std::collections::{HashMap, HashSet};

pub type Pubkey = [u8; 32];
pub type Signature = [u8; 64];

/// Maximum size of a serialized transaction (1280 - 40 - 8).
pub const PACKET_DATA_SIZE: usize = 1232;
/// Top bit of the first message byte: set means a versioned message.
pub const MESSAGE_VERSION_PREFIX: u8 = 0x80;
/// Number of accounts a `u8` index can address.
pub const MAX_ACCOUNTS: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageVersion {
    Legacy,
    V0,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageHeader {
    pub num_required_signatures: u8,
    pub num_readonly_signed_accounts: u8,
    pub num_readonly_unsigned_accounts: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledInstruction {
    pub program_id_index: u8,
    pub accounts: Vec<u8>,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddressTableLookup {
    pub account_key: Pubkey,
    pub writable_indexes: Vec<u8>,
    pub readonly_indexes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionedMessage {
    pub version: MessageVersion,
    pub header: MessageHeader,
    pub account_keys: Vec<Pubkey>,
    pub recent_blockhash: [u8; 32],
    pub instructions: Vec<CompiledInstruction>,
    /// Always empty for a legacy message.
    pub address_table_lookups: Vec<AddressTableLookup>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionedTransaction {
    pub signatures: Vec<Signature>,
    pub message: VersionedMessage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    PacketTooLarge,
    Truncated,
    InvalidLength,
    UnsupportedVersion(u8),
    TrailingBytes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
    InvalidHeader,
    TooManyAccounts,
    UnknownTable(Pubkey),
    IndexOutOfRange { table: Pubkey, index: u8 },
    DuplicateAccount(Pubkey),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedAccount {
    pub key: Pubkey,
    pub is_signer: bool,
    pub is_writable: bool,
}

/// Reads a `compact-u16` at `*offset` and advances the offset.
///
/// Errors: `Truncated` if the bytes end first; `InvalidLength` for an encoding that is not the
/// shortest one (a zero byte after the first), a third byte with the continue bit set, or a value
/// above `u16::MAX`.
pub fn read_compact_u16(bytes: &[u8], offset: &mut usize) -> Result<u16, ParseError> {
    let mut value: u32 = 0;
    for position in 0..3 {
        let byte = *bytes.get(*offset).ok_or(ParseError::Truncated)?;
        *offset += 1;
        if byte == 0 && position != 0 {
            return Err(ParseError::InvalidLength);
        }
        if position == 2 && byte & 0x80 != 0 {
            return Err(ParseError::InvalidLength);
        }
        value |= u32::from(byte & 0x7F) << (7 * position);
        if byte & 0x80 == 0 {
            return u16::try_from(value).map_err(|_| ParseError::InvalidLength);
        }
    }
    Err(ParseError::InvalidLength)
}

/// A cursor over the transaction bytes; every read is bounds-checked.
struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8], ParseError> {
        let end = self.offset.checked_add(len).ok_or(ParseError::Truncated)?;
        let part = self
            .bytes
            .get(self.offset..end)
            .ok_or(ParseError::Truncated)?;
        self.offset = end;
        Ok(part)
    }

    fn byte(&mut self) -> Result<u8, ParseError> {
        Ok(self.take(1)?[0])
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], ParseError> {
        let part = self.take(N)?;
        // `take(N)` returned exactly N bytes, so the conversion cannot fail.
        Ok(<[u8; N]>::try_from(part).expect("take returned N bytes"))
    }

    fn length(&mut self) -> Result<usize, ParseError> {
        read_compact_u16(self.bytes, &mut self.offset).map(usize::from)
    }

    fn sized_bytes(&mut self) -> Result<Vec<u8>, ParseError> {
        let len = self.length()?;
        Ok(self.take(len)?.to_vec())
    }
}

/// Bytes taken by the `compact-u16` encoding of `value`.
fn compact_len(value: usize) -> usize {
    match value {
        0..=0x7F => 1,
        0x80..=0x3FFF => 2,
        _ => 3,
    }
}

pub fn parse_transaction(bytes: &[u8]) -> Result<VersionedTransaction, ParseError> {
    if bytes.len() > PACKET_DATA_SIZE {
        return Err(ParseError::PacketTooLarge);
    }
    let mut reader = Reader { bytes, offset: 0 };

    let signature_count = reader.length()?;
    let mut signatures = Vec::new();
    for _ in 0..signature_count {
        signatures.push(reader.array::<64>()?);
    }

    let first = *reader
        .bytes
        .get(reader.offset)
        .ok_or(ParseError::Truncated)?;
    let version = if first & MESSAGE_VERSION_PREFIX == 0 {
        MessageVersion::Legacy
    } else if first == MESSAGE_VERSION_PREFIX {
        reader.offset += 1;
        MessageVersion::V0
    } else {
        return Err(ParseError::UnsupportedVersion(
            first & !MESSAGE_VERSION_PREFIX,
        ));
    };

    let header = MessageHeader {
        num_required_signatures: reader.byte()?,
        num_readonly_signed_accounts: reader.byte()?,
        num_readonly_unsigned_accounts: reader.byte()?,
    };
    let key_count = reader.length()?;
    let mut account_keys = Vec::new();
    for _ in 0..key_count {
        account_keys.push(reader.array::<32>()?);
    }
    let recent_blockhash = reader.array::<32>()?;

    let instruction_count = reader.length()?;
    let mut instructions = Vec::new();
    for _ in 0..instruction_count {
        instructions.push(CompiledInstruction {
            program_id_index: reader.byte()?,
            accounts: reader.sized_bytes()?,
            data: reader.sized_bytes()?,
        });
    }

    let mut address_table_lookups = Vec::new();
    if version == MessageVersion::V0 {
        let lookup_count = reader.length()?;
        for _ in 0..lookup_count {
            address_table_lookups.push(AddressTableLookup {
                account_key: reader.array::<32>()?,
                writable_indexes: reader.sized_bytes()?,
                readonly_indexes: reader.sized_bytes()?,
            });
        }
    }

    if reader.offset != bytes.len() {
        return Err(ParseError::TrailingBytes);
    }
    Ok(VersionedTransaction {
        signatures,
        message: VersionedMessage {
            version,
            header,
            account_keys,
            recent_blockhash,
            instructions,
            address_table_lookups,
        },
    })
}

pub fn resolve_accounts(
    message: &VersionedMessage,
    tables: &HashMap<Pubkey, Vec<Pubkey>>,
) -> Result<Vec<ResolvedAccount>, ResolveError> {
    let static_keys = &message.account_keys;
    let signers = usize::from(message.header.num_required_signatures);
    let readonly_signed = usize::from(message.header.num_readonly_signed_accounts);
    let readonly_unsigned = usize::from(message.header.num_readonly_unsigned_accounts);
    if readonly_signed >= signers || signers + readonly_unsigned > static_keys.len() {
        return Err(ResolveError::InvalidHeader);
    }

    let loaded_count: usize = message
        .address_table_lookups
        .iter()
        .map(|lookup| lookup.writable_indexes.len() + lookup.readonly_indexes.len())
        .sum();
    if static_keys.len() + loaded_count > MAX_ACCOUNTS {
        return Err(ResolveError::TooManyAccounts);
    }

    let mut accounts: Vec<ResolvedAccount> = static_keys
        .iter()
        .enumerate()
        .map(|(i, key)| ResolvedAccount {
            key: *key,
            is_signer: i < signers,
            is_writable: if i < signers {
                i < signers - readonly_signed
            } else {
                i < static_keys.len() - readonly_unsigned
            },
        })
        .collect();

    let mut loaded_writable = Vec::new();
    let mut loaded_readonly = Vec::new();
    for lookup in &message.address_table_lookups {
        let table = tables
            .get(&lookup.account_key)
            .ok_or(ResolveError::UnknownTable(lookup.account_key))?;
        let load = |index: u8| {
            table
                .get(usize::from(index))
                .copied()
                .ok_or(ResolveError::IndexOutOfRange {
                    table: lookup.account_key,
                    index,
                })
        };
        for &index in &lookup.writable_indexes {
            loaded_writable.push(load(index)?);
        }
        for &index in &lookup.readonly_indexes {
            loaded_readonly.push(load(index)?);
        }
    }
    accounts.extend(loaded_writable.into_iter().map(|key| ResolvedAccount {
        key,
        is_signer: false,
        is_writable: true,
    }));
    accounts.extend(loaded_readonly.into_iter().map(|key| ResolvedAccount {
        key,
        is_signer: false,
        is_writable: false,
    }));

    let mut seen = HashSet::new();
    for account in &accounts {
        if !seen.insert(account.key) {
            return Err(ResolveError::DuplicateAccount(account.key));
        }
    }
    Ok(accounts)
}

pub fn serialized_len(tx: &VersionedTransaction) -> usize {
    let message = &tx.message;
    let sized = |len: usize, item_len: usize| compact_len(len) + len * item_len;

    let mut len = sized(tx.signatures.len(), 64);
    // The header, the keys, the blockhash and the instruction list.
    len += 3 + sized(message.account_keys.len(), 32) + 32;
    len += compact_len(message.instructions.len());
    for instruction in &message.instructions {
        len += 1 + sized(instruction.accounts.len(), 1) + sized(instruction.data.len(), 1);
    }
    if message.version == MessageVersion::V0 {
        // The version prefix and the lookups.
        len += 1 + compact_len(message.address_table_lookups.len());
        for lookup in &message.address_table_lookups {
            len += 32
                + sized(lookup.writable_indexes.len(), 1)
                + sized(lookup.readonly_indexes.len(), 1);
        }
    }
    len
}
```

Full tested solution: [`src/solutions/p0810_v0_message_lookup_tables.rs`](../src/solutions/p0810_v0_message_lookup_tables.rs)

</details>
