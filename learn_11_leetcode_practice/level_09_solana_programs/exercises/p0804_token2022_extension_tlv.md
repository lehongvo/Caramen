# Problem 0804: Token-2022 Extension TLV

- **Difficulty:** Medium
- **Topics:** zero-copy parsing, TLV encoding, memory layout, lifetimes, iterators, untrusted lengths, Token-2022 extensions
- **Source:** Original · [`spl_token_2022::extension::ExtensionType`](https://docs.rs/spl-token-2022/8.0.1/spl_token_2022/extension/enum.ExtensionType.html) · [Token-2022 extensions guide](https://www.solana-program.com/docs/token-2022/extensions)

## Real-world context

**From job descriptions:** a stablecoin-infrastructure role asks for a Solana engineer "with a focus on Token-2022 extensions"
([M0: Senior Solana Engineer](https://venturecareers.galaxy.com/companies/m0/jobs/80052100-senior-solana-engineer)).

A Token-2022 mint keeps its transfer fee, its default account state and its close authority in
the same account as the supply and the decimals, and a token account keeps its extension state
after the owner and the amount. An indexer, a fuzz harness or a Pinocchio program (a lightweight
Solana program framework) that wants one of those values has to find it inside the raw account
bytes, without copying the account and without trusting a single length field in it.

## Problem

SPL Token stores a mint in 82 bytes and a token account in 165 bytes. Token-2022 keeps both base
layouts and appends optional **extensions** after them, as a list of type-length-value (TLV)
entries. All integers are little-endian.

```text
plain mint (82 bytes) or plain token account (165 bytes): the base layout and nothing else

extended mint or token account:
  0..82    base layout of a mint  (an account: 0..165)
  82..165  zero padding           (mints only: a mint is padded to the size of a token account)
  165      account type: 1 = Mint, 2 = Account  (0 = uninitialized)
  166..    TLV entries, back to back

one TLV entry:
  0..2     extension type  (u16)
  2..4     value length    (u16)
  4..      value           (length bytes)
```

The padding gives both kinds of account their type byte at offset 165. A buffer of exactly 355
bytes is never an extended mint or account: that is the size of a multisig account, so the
program allocates 357 bytes instead whenever the entries would make an account 355 bytes long.

The base layouts, for the accessors you write:

```text
mint (82):       0..36 mint_authority (COption<Pubkey>)   36..44 supply (u64)   44 decimals
                 45 is_initialized (0 = no)               46..82 freeze_authority (COption<Pubkey>)
account (165):   0..32 mint   32..64 owner   64..72 amount (u64)   72..108 delegate (COption<Pubkey>)
                 108 state (0 uninitialized, 1 initialized, 2 frozen)
                 109..121 is_native (COption<u64>)   121..129 delegated_amount (u64)
                 129..165 close_authority (COption<Pubkey>)
```

This problem does not decode the `COption` fields (problem 0836 reads them) and does not
validate their tags. The five extensions you decode:

```text
type  name                 lives on   value
1     TransferFeeConfig    mint       108 bytes: transfer_fee_config_authority (32),
                                      withdraw_withheld_authority (32), withheld_amount (u64),
                                      older_transfer_fee (18), newer_transfer_fee (18)
                                      a transfer fee is epoch (u64), maximum_fee (u64),
                                      transfer_fee_basis_points (u16)
2     TransferFeeAmount    account    8 bytes: withheld_amount (u64)
3     MintCloseAuthority   mint       32 bytes: close_authority
6     DefaultAccountState  mint       1 byte: 0 uninitialized, 1 initialized, 2 frozen
7     ImmutableOwner       account    0 bytes (the entry itself is the flag)
```

An optional key (an authority) is 32 bytes, and 32 zero bytes mean "none".

The given code declares the constants, `ParseError`, `AccountState`, `TlvEntry`, the decoded
extension types and the type definitions of `MintView`, `TokenAccountView` and `TlvIter` (their
private fields are hidden in the starter). Implement:

1. `MintView::parse` and `TokenAccountView::parse`. They check, in this order:
   - the length: shorter than the base layout, or exactly 355 bytes, is `Err(BadLength)`;
   - the base state, or `Err(Uninitialized)`: a mint is initialized when `is_initialized` is not
     0; an account is initialized when `state` is 1 or 2 (like the program, which reads these
     bytes without decoding them);
   - a buffer with exactly the base length is valid and has no extensions;
   - otherwise the buffer must be at least 167 bytes long (the type byte and at least one byte of
     entries), or it is `Err(BadLength)`;
   - the padding bytes between the base layout and offset 165 must all be zero, or
     `Err(NonZeroPadding)`;
   - the byte at offset 165 must be 1 for a mint and 2 for an account, or
     `Err(WrongAccountType(found))`.

   `parse` does **not** walk the entries: a corrupt entry is reported when something reads it.
   `tlv_data()` returns the bytes after offset 165 (empty for a plain account). The base
   accessors `supply`, `decimals` (mint) and `mint`, `owner`, `amount`, `state` (account) read
   the base layout; `mint` and `owner` return references with the lifetime `'a` of the input.
2. `TlvIter::new` and its `Iterator` impl. Each item is `Result<TlvEntry, ParseError>` with
   the type and a sub-slice of the input as the value. The walk follows `get_tlv_data_info` of
   the program:
   - fewer than 2 bytes left (including none): the end;
   - an entry type of 0 (`Uninitialized`) is the end of the used entries, and whatever follows it
     is ignored (an account is often allocated with room for entries that are not written yet);
   - any other type with fewer than 4 bytes left, or with a length that runs past the end of the
     buffer: `Err(TruncatedTlv)`. After an error the iterator ends.

   Entry types are not checked against a list: a type this reader does not decode (such as 18,
   `MetadataPointer`, or 19, `TokenMetadata`, whose value can be longer than 255 bytes) is
   returned as an ordinary entry and skipped by its length.
3. `find_extension(tlv, extension_type)`: the value of the **first** entry with that type, or
   `Ok(None)`. It stops at the first match, so a corrupt entry after it is never read; an error
   before the match is returned. The program never writes one type twice; if a buffer has it
   twice, the first one wins.
4. `TransferFeeConfig::from_bytes`, `MintCloseAuthority::from_bytes`,
   `DefaultAccountState::from_bytes`, `TransferFeeAmount::from_bytes` and
   `ImmutableOwner::from_bytes`. A value of the wrong length is `Err(BadValueLength)`; a default
   state byte above 2 is `Err(InvalidValue)`. Decoded keys are references into the value.

This reader differs from the program in three places, on purpose. The program rejects an
entry type that its own list of extensions does not contain (as of version 8.0.1 that is any
number above 27); a reader that must keep working when a newer Token-2022 adds an extension skips
it instead. `find_extension` returns `Ok(None)` for a missing extension where the program returns
an error. And this reader does not check that each extension fits the account type.

## Examples

```text
A mint with TransferFeeConfig, DefaultAccountState (Frozen) and MintCloseAuthority,
as the program writes it (319 bytes):

  0..82      base mint            (supply 1_000_000, 6 decimals)
  82..165    83 zero bytes
  165        01                   account type = Mint
  166..170   01 00 6c 00          type 1, length 108
  170..278   transfer fee config
  278..282   06 00 01 00          type 6, length 1
  282        02                   Frozen
  283..287   03 00 20 00          type 3, length 32
  287..319   close authority

  entry types in order           -> [1, 6, 3]
  find_extension(tlv, 6)         -> Ok(Some(&[2]))

A token account with TransferFeeAmount (42) and ImmutableOwner (182 bytes):

  165        02                   account type = Account
  166..178   02 00 08 00  2a 00 00 00 00 00 00 00
  178..182   07 00 00 00          type 7, length 0: the entry has no value

  entry types in order           -> [2, 7]

Errors:

  the mint above with byte 165 set to 2       -> Err(WrongAccountType(2))
  the mint above with byte 100 set to 1       -> Err(NonZeroPadding)
  the mint above cut to 150 bytes             -> Err(BadLength)
  the mint above, last byte removed           -> parse is Ok, walking the entries
                                                 ends with Err(TruncatedTlv)
  the mint above with 40 zero bytes appended  -> entry types are still [1, 6, 3]
```

## Constraints

- Every input is an arbitrary byte slice, possibly empty or hostile: no function may panic, and
  none may allocate memory proportional to a length read from the input.
- Nothing is copied: values and keys are references into the input, and they stay valid after
  the view that produced them is dropped.
- `find_extension` runs in time linear in the number of entries before the match.

## Hints

1. Both `parse` functions share everything after the base-state check: write one helper that takes
   the base length and the expected type byte and returns the TLV bytes. A plain account is the
   case `data.len() == base_len`.
2. Keep the unread part of the TLV bytes in `TlvIter` as a `&'a [u8]` and slice it with
   `get(..)`, never with `[..]`, so that a hostile length becomes `Err(TruncatedTlv)`. The value
   you return borrows the input (`'a`), not the iterator.
3. `u16::from_le_bytes([a, b])` reads the type and the length. `<&[u8; 32]>::try_from(&bytes[a..b])`
   turns a sub-slice into a key reference without copying.

## Starter code

Write your code in [`src/practice/p0804_token2022_extension_tlv.rs`](../src/practice/p0804_token2022_extension_tlv.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0804
```

```rust
pub type Pubkey = [u8; 32];

/// Size of a plain mint.
pub const MINT_LEN: usize = 82;
/// Size of a plain token account, and of a mint padded to carry extensions.
pub const ACCOUNT_LEN: usize = 165;
/// Size of a multisig account; an extended mint or account is never exactly this long.
pub const MULTISIG_LEN: usize = 355;
/// Offset of the account-type byte in an extended mint or token account.
pub const ACCOUNT_TYPE_OFFSET: usize = ACCOUNT_LEN;
/// Offset of the first TLV entry.
pub const TLV_OFFSET: usize = ACCOUNT_LEN + 1;
pub const ACCOUNT_TYPE_MINT: u8 = 1;
pub const ACCOUNT_TYPE_ACCOUNT: u8 = 2;

pub const TRANSFER_FEE_CONFIG: u16 = 1;
pub const TRANSFER_FEE_AMOUNT: u16 = 2;
pub const MINT_CLOSE_AUTHORITY: u16 = 3;
pub const DEFAULT_ACCOUNT_STATE: u16 = 6;
pub const IMMUTABLE_OWNER: u16 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// Too short, exactly the size of a multisig, or longer than the base but too short to hold
    /// the type byte and an entry.
    BadLength,
    /// The base layout says the mint or account is not initialized.
    Uninitialized,
    NonZeroPadding,
    /// The account-type byte is not the one expected for this view; it carries the byte found.
    WrongAccountType(u8),
    /// An entry header or value runs past the end of the buffer.
    TruncatedTlv,
    /// An extension value has the wrong length for its type.
    BadValueLength,
    /// An extension value has the right length but a value it cannot have.
    InvalidValue,
}

/// The state of a token account, as stored in the account and in `DefaultAccountState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountState {
    Uninitialized,
    Initialized,
    Frozen,
}

impl AccountState {
    pub fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Uninitialized),
            1 => Some(Self::Initialized),
            2 => Some(Self::Frozen),
            _ => None,
        }
    }
}

/// One TLV entry: its type number and its value, borrowed from the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TlvEntry<'a> {
    pub extension_type: u16,
    pub value: &'a [u8],
}

/// A fee that applies from `epoch` on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferFee {
    pub epoch: u64,
    pub maximum_fee: u64,
    pub transfer_fee_basis_points: u16,
}

/// Extension 1, on a mint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferFeeConfig<'a> {
    pub transfer_fee_config_authority: Option<&'a Pubkey>,
    pub withdraw_withheld_authority: Option<&'a Pubkey>,
    pub withheld_amount: u64,
    pub older_transfer_fee: TransferFee,
    pub newer_transfer_fee: TransferFee,
}

/// Extension 2, on a token account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferFeeAmount {
    pub withheld_amount: u64,
}

/// Extension 3, on a mint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MintCloseAuthority<'a> {
    pub close_authority: Option<&'a Pubkey>,
}

/// Extension 6, on a mint: the state every new token account of the mint starts in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefaultAccountState {
    pub state: AccountState,
}

/// Extension 7, on a token account: it has no value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImmutableOwner;

/// A mint (82 bytes, or extended) viewed in place.
#[derive(Debug, Clone, Copy)]
pub struct MintView<'a> {
    _marker: std::marker::PhantomData<&'a [u8]>,
}

/// A token account (165 bytes, or extended) viewed in place.
#[derive(Debug, Clone, Copy)]
pub struct TokenAccountView<'a> {
    _marker: std::marker::PhantomData<&'a [u8]>,
}

/// Walks the TLV entries of an account.
#[derive(Debug, Clone)]
pub struct TlvIter<'a> {
    _marker: std::marker::PhantomData<&'a [u8]>,
}

impl<'a> MintView<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self, ParseError> {
        todo!("Write your solution here")
    }

    /// The bytes after the account-type byte; empty for a plain mint.
    pub fn tlv_data(&self) -> &'a [u8] {
        todo!("Write your solution here")
    }

    pub fn supply(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn decimals(&self) -> u8 {
        todo!("Write your solution here")
    }
}

impl<'a> TokenAccountView<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self, ParseError> {
        todo!("Write your solution here")
    }

    /// The bytes after the account-type byte; empty for a plain token account.
    pub fn tlv_data(&self) -> &'a [u8] {
        todo!("Write your solution here")
    }

    pub fn mint(&self) -> &'a Pubkey {
        todo!("Write your solution here")
    }

    pub fn owner(&self) -> &'a Pubkey {
        todo!("Write your solution here")
    }

    pub fn amount(&self) -> u64 {
        todo!("Write your solution here")
    }

    pub fn state(&self) -> AccountState {
        todo!("Write your solution here")
    }
}

impl<'a> TlvIter<'a> {
    pub fn new(tlv: &'a [u8]) -> Self {
        todo!("Write your solution here")
    }
}

impl<'a> Iterator for TlvIter<'a> {
    type Item = Result<TlvEntry<'a>, ParseError>;

    fn next(&mut self) -> Option<Self::Item> {
        todo!("Write your solution here")
    }
}

/// The value of the first entry of the given type.
pub fn find_extension(tlv: &[u8], extension_type: u16) -> Result<Option<&[u8]>, ParseError> {
    todo!("Write your solution here")
}

impl<'a> TransferFeeConfig<'a> {
    pub fn from_bytes(value: &'a [u8]) -> Result<Self, ParseError> {
        todo!("Write your solution here")
    }
}

impl TransferFeeAmount {
    pub fn from_bytes(value: &[u8]) -> Result<Self, ParseError> {
        todo!("Write your solution here")
    }
}

impl<'a> MintCloseAuthority<'a> {
    pub fn from_bytes(value: &'a [u8]) -> Result<Self, ParseError> {
        todo!("Write your solution here")
    }
}

impl DefaultAccountState {
    pub fn from_bytes(value: &[u8]) -> Result<Self, ParseError> {
        todo!("Write your solution here")
    }
}

impl ImmutableOwner {
    pub fn from_bytes(value: &[u8]) -> Result<Self, ParseError> {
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

    // The golden buffers below are the bytes written by spl-token-2022 8.0.1 (the program's own
    // `init_extension` and `pack_base` calls, in the order of the examples), not built by hand.

    /// Concatenates hex segments into bytes.
    fn hex(parts: &[&str]) -> Vec<u8> {
        let joined = parts.concat();
        assert!(joined.len().is_multiple_of(2), "odd number of hex digits");
        (0..joined.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&joined[i..i + 2], 16).expect("hex digit"))
            .collect()
    }

    /// `n` copies of one byte, as hex.
    fn rep(byte: u8, n: usize) -> String {
        format!("{byte:02x}").repeat(n)
    }

    /// One TLV entry.
    fn entry(extension_type: u16, value: &[u8]) -> Vec<u8> {
        let mut bytes = extension_type.to_le_bytes().to_vec();
        bytes.extend((value.len() as u16).to_le_bytes());
        bytes.extend(value);
        bytes
    }

    /// A base layout padded to 165 bytes, the account-type byte, then the entries.
    fn extended(base: &[u8], account_type: u8, entries: &[Vec<u8>]) -> Vec<u8> {
        let mut bytes = base.to_vec();
        bytes.resize(ACCOUNT_LEN, 0);
        bytes.push(account_type);
        bytes.extend(entries.concat());
        bytes
    }

    /// Offset of `part` inside `whole` (both must be the same allocation).
    fn offset_in(whole: &[u8], part: &[u8]) -> usize {
        (part.as_ptr() as usize)
            .checked_sub(whole.as_ptr() as usize)
            .expect("part lies inside whole")
    }

    /// Entry types of a TLV region, in order.
    fn types(tlv: &[u8]) -> Vec<u16> {
        TlvIter::new(tlv)
            .map(|entry| entry.expect("valid entry").extension_type)
            .collect()
    }

    /// Plain mint: authority [0x11; 32], supply 1_000_000, 6 decimals, freeze authority [0x22; 32].
    fn mint_base() -> Vec<u8> {
        hex(&[
            "01000000",
            &rep(0x11, 32),
            "40420f0000000000",
            "06",
            "01",
            "01000000",
            &rep(0x22, 32),
        ])
    }

    /// Plain token account: mint [0xaa; 32], owner [0xbb; 32], 777 tokens, initialized.
    fn account_base() -> Vec<u8> {
        hex(&[
            &rep(0xaa, 32),
            &rep(0xbb, 32),
            "0903000000000000",
            &rep(0x00, 36), // no delegate
            "01",           // state: initialized
            &rep(0x00, 56), // is_native, delegated_amount, close_authority: all none or zero
        ])
    }

    /// The first extension of the example mint: TransferFeeConfig (value only).
    fn transfer_fee_config_value() -> Vec<u8> {
        hex(&[
            &rep(0x33, 32),     // transfer_fee_config_authority
            &rep(0x44, 32),     // withdraw_withheld_authority
            "0500000000000000", // withheld_amount = 5
            "0000000000000000", // older: epoch 0
            "e803000000000000", //        maximum_fee 1_000
            "1900",             //        25 basis points
            "bc02000000000000", // newer: epoch 700
            "2823000000000000", //        maximum_fee 9_000
            "6400",             //        100 basis points
        ])
    }

    /// Mint with TransferFeeConfig, DefaultAccountState (Frozen), MintCloseAuthority: 319 bytes.
    fn example_mint() -> Vec<u8> {
        let data = hex(&[
            &hex_of(&mint_base()),
            &rep(0x00, 83),
            "01", // account type: Mint
            "01006c00",
            &hex_of(&transfer_fee_config_value()),
            "0600010002",
            "03002000",
            &rep(0x55, 32),
        ]);
        assert_eq!(data.len(), 319);
        data
    }

    fn hex_of(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    /// Token account with TransferFeeAmount (42) and ImmutableOwner, frozen: 182 bytes.
    fn example_account() -> Vec<u8> {
        let mut base = account_base();
        base[108] = 2;
        let data = hex(&[
            &hex_of(&base),
            "02", // account type: Account
            "02000800",
            "2a00000000000000",
            "07000000",
        ]);
        assert_eq!(data.len(), 182);
        data
    }

    /// Mint whose entries are MetadataPointer (18), TokenMetadata (19, 397 bytes: longer than 255)
    /// and then TransferFeeConfig (1) with a single fee.
    fn metadata_mint() -> Vec<u8> {
        let uri_tail = "61".repeat(260);
        hex(&[
            &hex_of(&mint_base()),
            &rep(0x00, 83),
            "01",
            "12004000",
            &rep(0x88, 32), // authority
            &rep(0x99, 32), // metadata address
            "13008d01",
            &rep(0x66, 32), // update authority
            &rep(0x77, 32), // mint
            "0e000000",
            "436172616d656c20446f6c6c6172", // name "Caramel Dollar"
            "04000000",
            "43415241", // symbol "CARA"
            "18010000",
            "68747470733a2f2f6578616d706c652e636f6d2f", // uri: "https://example.com/" + 260 'a'
            &uri_tail,
            "01000000", // one additional metadata pair
            "03000000",
            "6b7963", // "kyc"
            "08000000",
            "7265717569726564", // "required"
            "01006c00",
            &rep(0x33, 32),     // transfer_fee_config_authority
            &rep(0x00, 32),     // withdraw_withheld_authority: none
            "0000000000000000", // withheld_amount
            "0000000000000000", // older: epoch 0
            "f401000000000000", //        maximum_fee 500
            "3200",             //        50 basis points
            "0000000000000000", // newer: the same fee
            "f401000000000000",
            "3200",
        ])
    }

    #[test]
    fn plain_mint_has_no_extensions() {
        let data = mint_base();
        assert_eq!(data.len(), MINT_LEN);
        let mint = MintView::parse(&data).expect("valid mint");
        assert_eq!(mint.supply(), 1_000_000);
        assert_eq!(mint.decimals(), 6);
        assert!(mint.tlv_data().is_empty());
        assert_eq!(TlvIter::new(mint.tlv_data()).count(), 0);
    }

    #[test]
    fn plain_token_account_has_no_extensions() {
        let data = account_base();
        assert_eq!(data.len(), ACCOUNT_LEN);
        let account = TokenAccountView::parse(&data).expect("valid account");
        assert_eq!(account.mint(), &[0xaa; 32]);
        assert_eq!(account.owner(), &[0xbb; 32]);
        assert_eq!(account.amount(), 777);
        assert_eq!(account.state(), AccountState::Initialized);
        assert!(account.tlv_data().is_empty());
    }

    #[test]
    fn mint_with_three_extensions_lists_them_in_order() {
        let data = example_mint();
        let mint = MintView::parse(&data).expect("valid mint");
        assert_eq!(mint.supply(), 1_000_000);
        assert_eq!(mint.tlv_data().len(), 319 - TLV_OFFSET);
        let entries: Vec<TlvEntry> = TlvIter::new(mint.tlv_data())
            .collect::<Result<_, _>>()
            .expect("valid entries");
        let seen: Vec<(u16, usize)> = entries
            .iter()
            .map(|entry| (entry.extension_type, entry.value.len()))
            .collect();
        assert_eq!(
            seen,
            [
                (TRANSFER_FEE_CONFIG, 108),
                (DEFAULT_ACCOUNT_STATE, 1),
                (MINT_CLOSE_AUTHORITY, 32)
            ]
        );
    }

    #[test]
    fn transfer_fee_config_fields_are_decoded() {
        let data = example_mint();
        let mint = MintView::parse(&data).expect("valid mint");
        let value = find_extension(mint.tlv_data(), TRANSFER_FEE_CONFIG)
            .expect("valid entries")
            .expect("present");
        let config = TransferFeeConfig::from_bytes(value).expect("108 bytes");
        assert_eq!(config.transfer_fee_config_authority, Some(&[0x33; 32]));
        assert_eq!(config.withdraw_withheld_authority, Some(&[0x44; 32]));
        assert_eq!(config.withheld_amount, 5);
        assert_eq!(
            config.older_transfer_fee,
            TransferFee {
                epoch: 0,
                maximum_fee: 1_000,
                transfer_fee_basis_points: 25
            }
        );
        assert_eq!(
            config.newer_transfer_fee,
            TransferFee {
                epoch: 700,
                maximum_fee: 9_000,
                transfer_fee_basis_points: 100
            }
        );
    }

    #[test]
    fn default_account_state_and_close_authority_are_decoded() {
        let data = example_mint();
        let mint = MintView::parse(&data).expect("valid mint");
        let tlv = mint.tlv_data();

        let state = find_extension(tlv, DEFAULT_ACCOUNT_STATE)
            .expect("valid entries")
            .expect("present");
        assert_eq!(state, &[2]);
        assert_eq!(
            DefaultAccountState::from_bytes(state),
            Ok(DefaultAccountState {
                state: AccountState::Frozen
            })
        );

        let value = find_extension(tlv, MINT_CLOSE_AUTHORITY)
            .expect("valid entries")
            .expect("present");
        assert_eq!(
            MintCloseAuthority::from_bytes(value).expect("32 bytes"),
            MintCloseAuthority {
                close_authority: Some(&[0x55; 32])
            }
        );
        // 32 zero bytes mean that the mint has no close authority.
        assert_eq!(
            MintCloseAuthority::from_bytes(&[0; 32]),
            Ok(MintCloseAuthority {
                close_authority: None
            })
        );
        assert_eq!(
            find_extension(tlv, IMMUTABLE_OWNER),
            Ok(None),
            "a mint has no ImmutableOwner entry"
        );
    }

    #[test]
    fn token_account_extensions_are_decoded() {
        let data = example_account();
        let account = TokenAccountView::parse(&data).expect("valid account");
        assert_eq!(account.amount(), 777);
        assert_eq!(account.state(), AccountState::Frozen);
        assert_eq!(
            types(account.tlv_data()),
            [TRANSFER_FEE_AMOUNT, IMMUTABLE_OWNER]
        );

        let amount = find_extension(account.tlv_data(), TRANSFER_FEE_AMOUNT)
            .expect("valid entries")
            .expect("present");
        assert_eq!(
            TransferFeeAmount::from_bytes(amount),
            Ok(TransferFeeAmount {
                withheld_amount: 42
            })
        );

        // An entry with a zero length is still an entry: its presence is the whole flag.
        let flag = find_extension(account.tlv_data(), IMMUTABLE_OWNER).expect("valid entries");
        assert_eq!(flag, Some(&[][..]));
        assert_eq!(ImmutableOwner::from_bytes(&[]), Ok(ImmutableOwner));
    }

    #[test]
    fn unknown_extensions_are_skipped_by_their_length() {
        let data = metadata_mint();
        let mint = MintView::parse(&data).expect("valid mint");
        let entries: Vec<TlvEntry> = TlvIter::new(mint.tlv_data())
            .collect::<Result<_, _>>()
            .expect("valid entries");
        let seen: Vec<(u16, usize)> = entries
            .iter()
            .map(|entry| (entry.extension_type, entry.value.len()))
            .collect();
        assert_eq!(seen, [(18, 64), (19, 397), (TRANSFER_FEE_CONFIG, 108)]);

        let value = find_extension(mint.tlv_data(), TRANSFER_FEE_CONFIG)
            .expect("valid entries")
            .expect("present behind a 397-byte entry");
        let config = TransferFeeConfig::from_bytes(value).expect("108 bytes");
        assert_eq!(config.transfer_fee_config_authority, Some(&[0x33; 32]));
        assert_eq!(config.withdraw_withheld_authority, None);
        assert_eq!(config.older_transfer_fee.maximum_fee, 500);
        assert_eq!(config.older_transfer_fee, config.newer_transfer_fee);

        // A type number that no Token-2022 version defines is skipped the same way.
        let tlv = [
            entry(0x7777, &[1, 2, 3]),
            entry(MINT_CLOSE_AUTHORITY, &[9; 32]),
        ]
        .concat();
        let data = extended(&mint_base(), ACCOUNT_TYPE_MINT, &[tlv]);
        let mint = MintView::parse(&data).expect("valid mint");
        assert_eq!(types(mint.tlv_data()), [0x7777, MINT_CLOSE_AUTHORITY]);
        assert_eq!(
            find_extension(mint.tlv_data(), MINT_CLOSE_AUTHORITY),
            Ok(Some(&[9u8; 32][..]))
        );
    }

    #[test]
    fn values_and_keys_point_into_the_input() {
        let data = example_mint();
        // The references outlive the view and the iterator that produced them.
        let (state, authority) = {
            let mint = MintView::parse(&data).expect("valid mint");
            let state = find_extension(mint.tlv_data(), DEFAULT_ACCOUNT_STATE)
                .expect("valid entries")
                .expect("present");
            let value = find_extension(mint.tlv_data(), MINT_CLOSE_AUTHORITY)
                .expect("valid entries")
                .expect("present");
            let authority = MintCloseAuthority::from_bytes(value)
                .expect("32 bytes")
                .close_authority
                .expect("set");
            (state, authority)
        };
        assert_eq!(offset_in(&data, state), 282);
        assert_eq!(offset_in(&data, authority), 287);

        let account_data = example_account();
        let account = TokenAccountView::parse(&account_data).expect("valid account");
        assert_eq!(offset_in(&account_data, account.mint()), 0);
        assert_eq!(offset_in(&account_data, account.owner()), 32);
        assert_eq!(offset_in(&account_data, account.tlv_data()), 166);
    }

    #[test]
    fn a_zero_type_ends_the_entries() {
        let mut data = example_mint();
        data.extend([0; 40]); // room that was allocated for entries that are not written yet
        let mint = MintView::parse(&data).expect("valid mint");
        assert_eq!(
            types(mint.tlv_data()),
            [
                TRANSFER_FEE_CONFIG,
                DEFAULT_ACCOUNT_STATE,
                MINT_CLOSE_AUTHORITY
            ]
        );

        // Nothing after the first zero type is looked at, even if it looks like an entry.
        let mut data = example_mint();
        data.extend([0, 0, 0, 0, 7, 0, 0, 0]);
        let mint = MintView::parse(&data).expect("valid mint");
        assert_eq!(
            types(mint.tlv_data()),
            [
                TRANSFER_FEE_CONFIG,
                DEFAULT_ACCOUNT_STATE,
                MINT_CLOSE_AUTHORITY
            ]
        );
        assert_eq!(find_extension(mint.tlv_data(), IMMUTABLE_OWNER), Ok(None));
    }

    #[test]
    fn exactly_355_bytes_is_a_multisig_not_a_mint() {
        let mut data = example_mint();
        data.resize(MULTISIG_LEN, 0);
        assert_eq!(MintView::parse(&data).unwrap_err(), ParseError::BadLength);

        // The program allocates 357 bytes instead; the two extra zero bytes are not an entry.
        data.resize(MULTISIG_LEN + 2, 0);
        let mint = MintView::parse(&data).expect("valid mint");
        assert_eq!(
            types(mint.tlv_data()),
            [
                TRANSFER_FEE_CONFIG,
                DEFAULT_ACCOUNT_STATE,
                MINT_CLOSE_AUTHORITY
            ]
        );

        let mut data = example_account();
        data.resize(MULTISIG_LEN, 0);
        assert_eq!(
            TokenAccountView::parse(&data).unwrap_err(),
            ParseError::BadLength
        );
    }

    #[test]
    fn stray_bytes_after_the_last_entry() {
        let collect = |tail: &[u8]| -> Result<Vec<u16>, ParseError> {
            let mut data = example_mint();
            data.extend(tail);
            let mint = MintView::parse(&data).expect("valid mint");
            TlvIter::new(mint.tlv_data())
                .map(|entry| entry.map(|entry| entry.extension_type))
                .collect()
        };
        let three = vec![
            TRANSFER_FEE_CONFIG,
            DEFAULT_ACCOUNT_STATE,
            MINT_CLOSE_AUTHORITY,
        ];

        // One byte cannot hold a type: the end. Two zero bytes are a zero type: the end.
        assert_eq!(collect(&[5]), Ok(three.clone()));
        assert_eq!(collect(&[0, 0]), Ok(three.clone()));
        // A real type with an incomplete header is corrupt.
        assert_eq!(collect(&[5, 0]), Err(ParseError::TruncatedTlv));
        assert_eq!(collect(&[5, 0, 0]), Err(ParseError::TruncatedTlv));
        // A header with length 0 is a complete entry.
        let mut four = three;
        four.push(5);
        assert_eq!(collect(&[5, 0, 0, 0]), Ok(four));
    }

    #[test]
    fn a_truncated_entry_is_reported_when_it_is_read() {
        let mut data = example_mint();
        data.pop(); // the close authority loses its last byte
        let mint = MintView::parse(&data).expect("the base layout is intact");

        let mut walk = TlvIter::new(mint.tlv_data());
        assert_eq!(
            walk.next().expect("entry").expect("valid").extension_type,
            1
        );
        assert_eq!(
            walk.next().expect("entry").expect("valid").extension_type,
            6
        );
        assert_eq!(walk.next(), Some(Err(ParseError::TruncatedTlv)));
        assert_eq!(walk.next(), None, "the iterator ends after an error");

        // `find_extension` stops at the first match, so an entry before the damage is readable.
        assert!(
            find_extension(mint.tlv_data(), TRANSFER_FEE_CONFIG)
                .expect("found before the damage")
                .is_some()
        );
        assert_eq!(
            find_extension(mint.tlv_data(), MINT_CLOSE_AUTHORITY),
            Err(ParseError::TruncatedTlv)
        );
        assert_eq!(
            find_extension(mint.tlv_data(), IMMUTABLE_OWNER),
            Err(ParseError::TruncatedTlv)
        );

        // The largest possible length field on a short buffer is just another truncation.
        let tlv = [0x05, 0x00, 0xff, 0xff, 1, 2, 3];
        assert_eq!(
            TlvIter::new(&tlv).next(),
            Some(Err(ParseError::TruncatedTlv))
        );
    }

    #[test]
    fn a_duplicate_extension_returns_the_first_entry() {
        let tlv = [
            entry(MINT_CLOSE_AUTHORITY, &[1; 32]),
            entry(DEFAULT_ACCOUNT_STATE, &[2]),
            entry(MINT_CLOSE_AUTHORITY, &[2; 32]),
        ]
        .concat();
        let data = extended(&mint_base(), ACCOUNT_TYPE_MINT, &[tlv]);
        let mint = MintView::parse(&data).expect("valid mint");
        assert_eq!(
            types(mint.tlv_data()),
            [
                MINT_CLOSE_AUTHORITY,
                DEFAULT_ACCOUNT_STATE,
                MINT_CLOSE_AUTHORITY
            ]
        );
        assert_eq!(
            find_extension(mint.tlv_data(), MINT_CLOSE_AUTHORITY),
            Ok(Some(&[1u8; 32][..]))
        );
    }

    #[test]
    fn the_account_type_byte_must_match_the_view() {
        let mut data = example_mint();
        for found in [0, 2, 3, 0xff] {
            data[ACCOUNT_TYPE_OFFSET] = found;
            assert_eq!(
                MintView::parse(&data).unwrap_err(),
                ParseError::WrongAccountType(found)
            );
        }
        let mut data = example_account();
        for found in [0, 1, 3, 0xff] {
            data[ACCOUNT_TYPE_OFFSET] = found;
            assert_eq!(
                TokenAccountView::parse(&data).unwrap_err(),
                ParseError::WrongAccountType(found)
            );
        }
    }

    #[test]
    fn mint_padding_must_be_zero() {
        for at in [MINT_LEN, 100, ACCOUNT_LEN - 1] {
            let mut data = example_mint();
            data[at] = 1;
            assert_eq!(
                MintView::parse(&data).unwrap_err(),
                ParseError::NonZeroPadding,
                "byte {at}"
            );
        }
    }

    #[test]
    fn lengths_between_the_base_and_the_first_entry_are_rejected() {
        let mint = example_mint();
        assert_eq!(
            MintView::parse(&mint[..MINT_LEN - 1]).unwrap_err(),
            ParseError::BadLength
        );
        assert!(MintView::parse(&mint[..MINT_LEN]).is_ok());
        for len in MINT_LEN + 1..=TLV_OFFSET {
            assert_eq!(
                MintView::parse(&mint[..len]).unwrap_err(),
                ParseError::BadLength,
                "mint of {len} bytes"
            );
        }
        // 167 bytes: the type byte and one byte of entries, which is too little for a type.
        let short = MintView::parse(&mint[..TLV_OFFSET + 1]).expect("valid mint");
        assert_eq!(short.tlv_data().len(), 1);
        assert_eq!(TlvIter::new(short.tlv_data()).count(), 0);

        let account = example_account();
        assert_eq!(
            TokenAccountView::parse(&account[..ACCOUNT_LEN - 1]).unwrap_err(),
            ParseError::BadLength
        );
        assert!(TokenAccountView::parse(&account[..ACCOUNT_LEN]).is_ok());
        assert_eq!(
            TokenAccountView::parse(&account[..TLV_OFFSET]).unwrap_err(),
            ParseError::BadLength
        );
        assert!(TokenAccountView::parse(&account[..TLV_OFFSET + 1]).is_ok());
        assert_eq!(MintView::parse(&[]).unwrap_err(), ParseError::BadLength);
    }

    #[test]
    fn base_state_must_be_initialized() {
        let mut data = mint_base();
        data[45] = 0;
        assert_eq!(
            MintView::parse(&data).unwrap_err(),
            ParseError::Uninitialized
        );
        // Any other value counts as initialized, as in the program.
        data[45] = 0xff;
        assert!(MintView::parse(&data).is_ok());

        let mut data = account_base();
        data[108] = 0;
        assert_eq!(
            TokenAccountView::parse(&data).unwrap_err(),
            ParseError::Uninitialized
        );
        data[108] = 3;
        assert_eq!(
            TokenAccountView::parse(&data).unwrap_err(),
            ParseError::Uninitialized
        );
        data[108] = 2;
        assert_eq!(
            TokenAccountView::parse(&data).expect("frozen").state(),
            AccountState::Frozen
        );
    }

    #[test]
    fn values_of_the_wrong_length_are_rejected() {
        assert_eq!(
            TransferFeeConfig::from_bytes(&[0; 107]).unwrap_err(),
            ParseError::BadValueLength
        );
        assert_eq!(
            TransferFeeConfig::from_bytes(&[0; 109]).unwrap_err(),
            ParseError::BadValueLength
        );
        assert_eq!(
            MintCloseAuthority::from_bytes(&[0; 31]).unwrap_err(),
            ParseError::BadValueLength
        );
        assert_eq!(
            TransferFeeAmount::from_bytes(&[0; 7]).unwrap_err(),
            ParseError::BadValueLength
        );
        assert_eq!(
            ImmutableOwner::from_bytes(&[0]).unwrap_err(),
            ParseError::BadValueLength
        );
        assert_eq!(
            DefaultAccountState::from_bytes(&[]).unwrap_err(),
            ParseError::BadValueLength
        );
        assert_eq!(
            DefaultAccountState::from_bytes(&[1, 1]).unwrap_err(),
            ParseError::BadValueLength
        );
        assert_eq!(
            DefaultAccountState::from_bytes(&[3]).unwrap_err(),
            ParseError::InvalidValue
        );
        assert_eq!(
            DefaultAccountState::from_bytes(&[1]),
            Ok(DefaultAccountState {
                state: AccountState::Initialized
            })
        );
    }

    #[test]
    fn hostile_buffers_never_panic() {
        // Every prefix and every single-byte change of the golden buffers.
        let mut inputs = Vec::new();
        for golden in [example_mint(), example_account(), metadata_mint()] {
            for len in 0..=golden.len() {
                inputs.push(golden[..len].to_vec());
            }
            for at in 0..golden.len() {
                for byte in [0x00, 0x01, 0x02, 0x7f, 0xff] {
                    let mut data = golden.clone();
                    data[at] = byte;
                    inputs.push(data);
                }
            }
        }
        let mut parsed = 0;
        for data in &inputs {
            if let Ok(mint) = MintView::parse(data) {
                parsed += 1;
                let _ = (mint.supply(), mint.decimals());
                for entry in TlvIter::new(mint.tlv_data()).flatten() {
                    let _ = TransferFeeConfig::from_bytes(entry.value);
                    let _ = MintCloseAuthority::from_bytes(entry.value);
                    let _ = DefaultAccountState::from_bytes(entry.value);
                }
                let _ = find_extension(mint.tlv_data(), DEFAULT_ACCOUNT_STATE);
            }
            if let Ok(account) = TokenAccountView::parse(data) {
                parsed += 1;
                let _ = (
                    account.mint(),
                    account.owner(),
                    account.amount(),
                    account.state(),
                );
                for entry in TlvIter::new(account.tlv_data()).flatten() {
                    let _ = TransferFeeAmount::from_bytes(entry.value);
                    let _ = ImmutableOwner::from_bytes(entry.value);
                }
                let _ = find_extension(account.tlv_data(), IMMUTABLE_OWNER);
            }
        }
        assert!(parsed > 1_000, "only {parsed} inputs parsed");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the base state decides the length rules, and one shared helper turns "the buffer is
longer than the base" into the slice of entries after the type byte. The entries are a linked
list in disguise: the iterator keeps the unread tail as a `&'a [u8]`, reads the 4-byte header
with `get`, cuts the value off the front and moves on. `find_extension` is a first-match scan
over that iterator. Each decoder checks the exact length once and then indexes freely.

**Complexity:** `parse` is `O(1)` (it scans at most 83 padding bytes), each iterator step is
`O(1)`, `find_extension` is `O(k)` for `k` entries before the match, and the decoders are `O(1)`.

**Rust concepts:**
- [Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html): `TlvIter<'a>` stores
  a `&'a [u8]`, which is `Copy`, so `next` can hand out sub-slices with the lifetime `'a` of the
  input and not the lifetime of `&mut self`. That is why the values outlive the iterator and the
  views.
- [`slice::get`](https://doc.rust-lang.org/std/primitive.slice.html#method.get) with a range
  returns `None` instead of panicking, which turns a length field of 65535 on a short buffer
  into an ordinary error.
- `TryFrom<&[T]> for &[T; N]` (see [arrays](https://doc.rust-lang.org/std/primitive.array.html))
  checks a length and gives an array reference without copying; it replaces most manual length
  checks in the decoders.
- The [`Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html) trait with
  `Item = Result<..>` lets `collect::<Result<Vec<_>, _>>()` stop at the first corrupt entry.
- Token-2022 itself reads the same bytes with `bytemuck` casts of `#[repr(C)]` structs made of
  byte-aligned integers; here every field is read at a fixed offset with `from_le_bytes`.

```rust
pub type Pubkey = [u8; 32];

/// Size of a plain mint.
pub const MINT_LEN: usize = 82;
/// Size of a plain token account, and of a mint padded to carry extensions.
pub const ACCOUNT_LEN: usize = 165;
/// Size of a multisig account; an extended mint or account is never exactly this long.
pub const MULTISIG_LEN: usize = 355;
/// Offset of the account-type byte in an extended mint or token account.
pub const ACCOUNT_TYPE_OFFSET: usize = ACCOUNT_LEN;
/// Offset of the first TLV entry.
pub const TLV_OFFSET: usize = ACCOUNT_LEN + 1;
pub const ACCOUNT_TYPE_MINT: u8 = 1;
pub const ACCOUNT_TYPE_ACCOUNT: u8 = 2;

pub const TRANSFER_FEE_CONFIG: u16 = 1;
pub const TRANSFER_FEE_AMOUNT: u16 = 2;
pub const MINT_CLOSE_AUTHORITY: u16 = 3;
pub const DEFAULT_ACCOUNT_STATE: u16 = 6;
pub const IMMUTABLE_OWNER: u16 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// Too short, exactly the size of a multisig, or longer than the base but too short to hold
    /// the type byte and an entry.
    BadLength,
    /// The base layout says the mint or account is not initialized.
    Uninitialized,
    NonZeroPadding,
    /// The account-type byte is not the one expected for this view; it carries the byte found.
    WrongAccountType(u8),
    /// An entry header or value runs past the end of the buffer.
    TruncatedTlv,
    /// An extension value has the wrong length for its type.
    BadValueLength,
    /// An extension value has the right length but a value it cannot have.
    InvalidValue,
}

/// The state of a token account, as stored in the account and in `DefaultAccountState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountState {
    Uninitialized,
    Initialized,
    Frozen,
}

impl AccountState {
    pub fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Uninitialized),
            1 => Some(Self::Initialized),
            2 => Some(Self::Frozen),
            _ => None,
        }
    }
}

/// One TLV entry: its type number and its value, borrowed from the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TlvEntry<'a> {
    pub extension_type: u16,
    pub value: &'a [u8],
}

/// A fee that applies from `epoch` on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferFee {
    pub epoch: u64,
    pub maximum_fee: u64,
    pub transfer_fee_basis_points: u16,
}

/// Extension 1, on a mint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferFeeConfig<'a> {
    pub transfer_fee_config_authority: Option<&'a Pubkey>,
    pub withdraw_withheld_authority: Option<&'a Pubkey>,
    pub withheld_amount: u64,
    pub older_transfer_fee: TransferFee,
    pub newer_transfer_fee: TransferFee,
}

/// Extension 2, on a token account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferFeeAmount {
    pub withheld_amount: u64,
}

/// Extension 3, on a mint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MintCloseAuthority<'a> {
    pub close_authority: Option<&'a Pubkey>,
}

/// Extension 6, on a mint: the state every new token account of the mint starts in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefaultAccountState {
    pub state: AccountState,
}

/// Extension 7, on a token account: it has no value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImmutableOwner;

/// A mint (82 bytes, or extended) viewed in place.
#[derive(Debug, Clone, Copy)]
pub struct MintView<'a> {
    data: &'a [u8],
    tlv: &'a [u8],
}

/// A token account (165 bytes, or extended) viewed in place.
#[derive(Debug, Clone, Copy)]
pub struct TokenAccountView<'a> {
    data: &'a [u8],
    tlv: &'a [u8],
}

/// Walks the TLV entries of an account.
#[derive(Debug, Clone)]
pub struct TlvIter<'a> {
    rest: &'a [u8],
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    // Callers pass offsets inside a buffer whose length they have checked.
    u16::from_le_bytes(bytes[at..at + 2].try_into().expect("2 bytes"))
}

fn u64_at(bytes: &[u8], at: usize) -> u64 {
    // Callers pass offsets inside a buffer whose length they have checked.
    u64::from_le_bytes(bytes[at..at + 8].try_into().expect("8 bytes"))
}

fn key_at(bytes: &[u8], at: usize) -> &Pubkey {
    // Callers pass offsets inside a buffer whose length they have checked.
    bytes[at..at + 32].try_into().expect("32 bytes")
}

/// An optional key is stored as 32 bytes, all zero meaning none.
fn optional_key_at(bytes: &[u8], at: usize) -> Option<&Pubkey> {
    let key = key_at(bytes, at);
    if key.iter().all(|&byte| byte == 0) {
        None
    } else {
        Some(key)
    }
}

fn fee_at(bytes: &[u8], at: usize) -> TransferFee {
    TransferFee {
        epoch: u64_at(bytes, at),
        maximum_fee: u64_at(bytes, at + 8),
        transfer_fee_basis_points: u16_at(bytes, at + 16),
    }
}

/// Checks the length rules shared by mints and accounts and returns the entries after the type
/// byte. The base state has been checked by the caller.
fn tlv_region(data: &[u8], base_len: usize, expected_type: u8) -> Result<&[u8], ParseError> {
    if data.len() == base_len {
        return Ok(&[]);
    }
    if data.len() <= TLV_OFFSET {
        return Err(ParseError::BadLength);
    }
    if data[base_len..ACCOUNT_TYPE_OFFSET]
        .iter()
        .any(|&byte| byte != 0)
    {
        return Err(ParseError::NonZeroPadding);
    }
    match data[ACCOUNT_TYPE_OFFSET] {
        found if found == expected_type => Ok(&data[TLV_OFFSET..]),
        found => Err(ParseError::WrongAccountType(found)),
    }
}

impl<'a> MintView<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self, ParseError> {
        if data.len() < MINT_LEN || data.len() == MULTISIG_LEN {
            return Err(ParseError::BadLength);
        }
        if data[45] == 0 {
            return Err(ParseError::Uninitialized);
        }
        let tlv = tlv_region(data, MINT_LEN, ACCOUNT_TYPE_MINT)?;
        Ok(Self { data, tlv })
    }

    /// The bytes after the account-type byte; empty for a plain mint.
    pub fn tlv_data(&self) -> &'a [u8] {
        self.tlv
    }

    pub fn supply(&self) -> u64 {
        u64_at(self.data, 36)
    }

    pub fn decimals(&self) -> u8 {
        self.data[44]
    }
}

impl<'a> TokenAccountView<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self, ParseError> {
        if data.len() < ACCOUNT_LEN || data.len() == MULTISIG_LEN {
            return Err(ParseError::BadLength);
        }
        if !matches!(
            AccountState::from_byte(data[108]),
            Some(AccountState::Initialized | AccountState::Frozen)
        ) {
            return Err(ParseError::Uninitialized);
        }
        let tlv = tlv_region(data, ACCOUNT_LEN, ACCOUNT_TYPE_ACCOUNT)?;
        Ok(Self { data, tlv })
    }

    /// The bytes after the account-type byte; empty for a plain token account.
    pub fn tlv_data(&self) -> &'a [u8] {
        self.tlv
    }

    pub fn mint(&self) -> &'a Pubkey {
        key_at(self.data, 0)
    }

    pub fn owner(&self) -> &'a Pubkey {
        key_at(self.data, 32)
    }

    pub fn amount(&self) -> u64 {
        u64_at(self.data, 64)
    }

    pub fn state(&self) -> AccountState {
        AccountState::from_byte(self.data[108]).expect("checked by parse")
    }
}

impl<'a> TlvIter<'a> {
    pub fn new(tlv: &'a [u8]) -> Self {
        Self { rest: tlv }
    }
}

impl<'a> Iterator for TlvIter<'a> {
    type Item = Result<TlvEntry<'a>, ParseError>;

    fn next(&mut self) -> Option<Self::Item> {
        let rest = self.rest;
        // Fewer than two bytes cannot hold a type: this is the end, not an error.
        let extension_type = u16::from_le_bytes(rest.get(..2)?.try_into().ok()?);
        if extension_type == 0 {
            self.rest = &[];
            return None;
        }
        let entry = rest.get(..4).and_then(|header| {
            let len = usize::from(u16::from_le_bytes([header[2], header[3]]));
            rest.get(4..4 + len).map(|value| (value, 4 + len))
        });
        match entry {
            Some((value, used)) => {
                self.rest = &rest[used..];
                Some(Ok(TlvEntry {
                    extension_type,
                    value,
                }))
            }
            None => {
                self.rest = &[];
                Some(Err(ParseError::TruncatedTlv))
            }
        }
    }
}

/// The value of the first entry of the given type.
pub fn find_extension(tlv: &[u8], extension_type: u16) -> Result<Option<&[u8]>, ParseError> {
    for entry in TlvIter::new(tlv) {
        let entry = entry?;
        if entry.extension_type == extension_type {
            return Ok(Some(entry.value));
        }
    }
    Ok(None)
}

impl<'a> TransferFeeConfig<'a> {
    pub fn from_bytes(value: &'a [u8]) -> Result<Self, ParseError> {
        if value.len() != 108 {
            return Err(ParseError::BadValueLength);
        }
        Ok(Self {
            transfer_fee_config_authority: optional_key_at(value, 0),
            withdraw_withheld_authority: optional_key_at(value, 32),
            withheld_amount: u64_at(value, 64),
            older_transfer_fee: fee_at(value, 72),
            newer_transfer_fee: fee_at(value, 90),
        })
    }
}

impl TransferFeeAmount {
    pub fn from_bytes(value: &[u8]) -> Result<Self, ParseError> {
        let bytes: [u8; 8] = value.try_into().map_err(|_| ParseError::BadValueLength)?;
        Ok(Self {
            withheld_amount: u64::from_le_bytes(bytes),
        })
    }
}

impl<'a> MintCloseAuthority<'a> {
    pub fn from_bytes(value: &'a [u8]) -> Result<Self, ParseError> {
        if value.len() != 32 {
            return Err(ParseError::BadValueLength);
        }
        Ok(Self {
            close_authority: optional_key_at(value, 0),
        })
    }
}

impl DefaultAccountState {
    pub fn from_bytes(value: &[u8]) -> Result<Self, ParseError> {
        let [byte] = value else {
            return Err(ParseError::BadValueLength);
        };
        let state = AccountState::from_byte(*byte).ok_or(ParseError::InvalidValue)?;
        Ok(Self { state })
    }
}

impl ImmutableOwner {
    pub fn from_bytes(value: &[u8]) -> Result<Self, ParseError> {
        if value.is_empty() {
            Ok(Self)
        } else {
            Err(ParseError::BadValueLength)
        }
    }
}
```

Full tested solution: [`src/solutions/p0804_token2022_extension_tlv.rs`](../src/solutions/p0804_token2022_extension_tlv.rs)

</details>
