# Problem 1128: Mainnet Fixture Accounts

- **Difficulty:** Medium
- **Topics:** Anchor 1.x, LiteSVM fixtures, SPL Token `Mint` and `Account` byte layout, `COption`, hand-written account decoding, patching a snapshot, `UncheckedAccount`
- **Source:** Original · [`spl_token_interface::state::Account`](https://docs.rs/spl-token-interface/3.0.0/spl_token_interface/state/struct.Account.html) ·
  [`spl_token_interface::state::Mint`](https://docs.rs/spl-token-interface/3.0.0/spl_token_interface/state/struct.Mint.html)

## Real-world context

**From job descriptions:** Ellipsis Labs asks for "Deep understanding of Solana and low-level SVM concepts"
([Senior Smart Contract Engineer (SVM): Ellipsis Labs](https://jobs.ashbyhq.com/ellipsislabs/35aad59f-fa9d-4624-9efd-71c6a4f3fd15)).

A token account is 165 bytes at fixed offsets and a mint is 82. Teams copy real accounts off
mainnet into the test validator (a fixture) so that the program is exercised on bytes it will meet in
production, and reviewers check that it verifies the owner, the length and the state before trusting
any of them.

## Problem

A risk team wants an on-chain record of how much of a token one holder controls. The program stores
an `Attestation { holder, mint, owner, amount, supply, decimals, frozen, share_ppm, bump }` per
token account, in a PDA with seeds `[b"attest", holder]` (`holder` is the token account's address,
`owner` is the wallet that owns it, `share_ppm = amount * 1_000_000 / supply`, rounded down). The
instruction `attest()` receives the token account and its mint as `UncheckedAccount`s and decodes
them by hand. You write the byte-level code and the handler.

**Part 1, the layouts** (all integers little endian). An `Option<Pubkey>` is stored as a 4-byte tag
(`0` = none, `1` = some) followed by 32 bytes, which are zero when the value is none.

```text
Mint, 82 bytes                              Token account, 165 bytes
  0..4    mint_authority tag                  0..32    mint
  4..36   mint_authority                      32..64   owner
  36..44  supply (u64)                        64..72   amount (u64)
  44      decimals (u8)                       72..76   delegate tag
  45      is_initialized (0 or 1)             76..108  delegate
  46..50  freeze_authority tag                108      state (0 uninitialized, 1 initialized, 2 frozen)
  50..82  freeze_authority                    109..113  is_native tag
                                              113..121  is_native (u64, the rent reserve of a wrapped SOL account)
                                              121..129  delegated_amount (u64)
                                              129..133  close_authority tag
                                              133..165  close_authority
```

- `encode_mint` and `encode_token_account` write exactly these bytes (a `Vec<u8>` of the full length;
  a none option is a zero tag and 32 zero bytes).
- `decode_mint` and `decode_token_account` read them back. A slice whose length is not exactly 82 /
  165, a tag other than 0 or 1, an `is_initialized` byte other than 0 or 1 and a `state` byte above 2
  are `BadLayout`. The key bytes behind a zero tag are ignored. Decoding does not judge whether the
  account is initialized: the caller does.

**Part 2, `attest`**: the first rule broken decides the error, in this order.

1. The token account or the mint is not owned by the SPL Token program
   (`anchor_spl::token::ID`): `NotOwnedByTokenProgram`.
2. The token account, then the mint, does not decode: `BadLayout`.
3. The token account's state is uninitialized, or the mint's `is_initialized` is false:
   `Uninitialized`.
4. The token account's `mint` is not the mint account that was passed: `MintMismatch`.
5. The mint's supply is 0: `EmptySupply`.
6. The account's amount is above the supply (two snapshots taken at different times can disagree):
   `InconsistentSupply`.

Then store the attestation. A frozen account is fine: it is recorded with `frozen = true`.

**How the tests use fixtures.** `tests` embeds two accounts copied from mainnet at slot 484_088_302
(21 December 2026) with `getMultipleAccounts`: the USDC mint and the largest USDC token account of the
wallet `5Q54...` (the PDA that Raydium's AMM v4 program `675kPX9M...` derives from the seed
`amm authority`), as hex strings of their `data` (you can take such a snapshot yourself with
`solana account <ADDRESS> --output json-compact -u mainnet-beta`, which prints the data in base64).
`put_account` writes them into LiteSVM at the real addresses, owned by the real Token program, and the
program runs on them unchanged. Other cases **patch** a copy of the real bytes (flip the state byte,
overwrite the owner) so that every other byte stays exactly as it is on mainnet. Build the program
first with `cargo build-sbf --manifest-path solutions/p1128_mainnet_fixture_accounts/Cargo.toml`, then
run `cargo test -p p1128_mainnet_fixture_accounts`.

## Examples

```text
the real USDC mint:  mint_authority = Some(BJE5MMbqXjVwjAF7oxwPYXnTXDyspzZyt4vwenNw5ruG),
                     supply = 8_107_477_991_137_306, decimals = 6, is_initialized = true,
                     freeze_authority = Some(7dGbd2QZcCKcTndnHcTL8q7SMVXAkp688NTQYwrRCrar)
                     (the first 8 bytes of the mint are 01 00 00 00 98 fe 86 e8)
the real vault:      mint = USDC, owner = 5Q544fKrFoe6tsEbD7S8EmxGTJYAKtTVhAW5Q5pge4j1,
                     amount = 4_736_783_560_484, state = Initialized, no delegate, not native
attest on both       -> share_ppm = 4_736_783_560_484 * 1_000_000 / 8_107_477_991_137_306 = 584

the same vault with its state byte (offset 108) set to 2   -> attested, frozen = true
the same vault with its owner set to the System program    -> NotOwnedByTokenProgram (6000)
a token-program-owned account of 164 bytes                 -> BadLayout (6001)
the vault passed with another mint                         -> MintMismatch (6003)
```

## Constraints

- Read the bytes by offset yourself; do not use the `spl-token` crate in the program (the tests use
  it as the reference to compare with).
- Never index past the end of a slice: check the length first (a short account must give `BadLayout`,
  not a panic).
- Do not change the account structs, the instruction signatures or the tests.

Error numbers: `NotOwnedByTokenProgram` 6000, `BadLayout` 6001, `Uninitialized` 6002,
`MintMismatch` 6003, `EmptySupply` 6004, `InconsistentSupply` 6005.

## Hints

1. `u64::from_le_bytes(data[36..44].try_into().unwrap())` is safe once the length is checked
   (`try_into` from a slice to an array of the same length cannot fail); `Pubkey::new_from_array`
   builds a key from `[u8; 32]`.
2. One small helper that reads an `Option<Pubkey>` at an offset (tag, then key) serves four fields.
3. `ctx.accounts.holder.owner` is the account's owner and `ctx.accounts.holder.try_borrow_data()?`
   its data. `u128` makes `amount * 1_000_000` safe; the result is at most 1_000_000, so
   `u32::try_from` succeeds.

## Starter code

Write your code in [`anchor/practice/p1128_mainnet_fixture_accounts/src/lib.rs`](../anchor/practice/p1128_mainnet_fixture_accounts/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1128_mainnet_fixture_accounts/Cargo.toml
cargo test -p p1128_mainnet_fixture_accounts_practice
```

```rust
use anchor_lang::prelude::*;

declare_id!("5WJPRMC52RfTQXoGtsr1dtwczap4UDcg5HaGEGh1xrge");

/// Size of an SPL Token mint account.
pub const MINT_LEN: usize = 82;
/// Size of an SPL Token account (without extensions).
pub const TOKEN_ACCOUNT_LEN: usize = 165;

/// An SPL Token mint, field by field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MintData {
    pub mint_authority: Option<Pubkey>,
    pub supply: u64,
    pub decimals: u8,
    pub is_initialized: bool,
    pub freeze_authority: Option<Pubkey>,
}

/// The byte at offset 108 of a token account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenState {
    Uninitialized,
    Initialized,
    Frozen,
}

/// An SPL Token account, field by field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenAccountData {
    pub mint: Pubkey,
    pub owner: Pubkey,
    pub amount: u64,
    pub delegate: Option<Pubkey>,
    pub state: TokenState,
    pub is_native: Option<u64>,
    pub delegated_amount: u64,
    pub close_authority: Option<Pubkey>,
}

#[program]
pub mod p1128_mainnet_fixture_accounts {
    use super::*;

    pub fn attest(ctx: Context<Attest>) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// The 82 bytes of a mint account.
pub fn encode_mint(mint: &MintData) -> Vec<u8> {
    todo!("Write your solution here")
}

/// Reads the 82 bytes of a mint account.
pub fn decode_mint(data: &[u8]) -> Result<MintData> {
    todo!("Write your solution here")
}

/// The 165 bytes of a token account.
pub fn encode_token_account(account: &TokenAccountData) -> Vec<u8> {
    todo!("Write your solution here")
}

/// Reads the 165 bytes of a token account.
pub fn decode_token_account(data: &[u8]) -> Result<TokenAccountData> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct Attest<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: `attest` checks the owner, the length and the state of the token account.
    pub holder: UncheckedAccount<'info>,
    /// CHECK: `attest` checks the owner, the length and the state of the mint.
    pub mint: UncheckedAccount<'info>,
    #[account(
        init,
        payer = payer,
        space = 8 + Attestation::INIT_SPACE,
        seeds = [b"attest", holder.key().as_ref()],
        bump
    )]
    pub attestation: Account<'info, Attestation>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Attestation {
    /// The token account that was attested.
    pub holder: Pubkey,
    pub mint: Pubkey,
    /// The wallet that owns the token account.
    pub owner: Pubkey,
    pub amount: u64,
    pub supply: u64,
    pub decimals: u8,
    pub frozen: bool,
    /// `amount * 1_000_000 / supply`.
    pub share_ppm: u32,
    pub bump: u8,
}

#[error_code]
pub enum AttestError {
    #[msg("the account is not owned by the SPL Token program")]
    NotOwnedByTokenProgram,
    #[msg("the account data does not have the layout of a token account or mint")]
    BadLayout,
    #[msg("the token account or the mint is not initialized")]
    Uninitialized,
    #[msg("the token account belongs to another mint")]
    MintMismatch,
    #[msg("the mint has no supply")]
    EmptySupply,
    #[msg("the account holds more than the whole supply")]
    InconsistentSupply,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::solana_program::program_option::COption;
    use anchor_lang::solana_program::program_pack::Pack;
    use anchor_lang::{AccountDeserialize, InstructionData, ToAccountMetas};
    use test_utils::token::spl_token::state::{
        Account as SplAccount, AccountState, Mint as SplMint,
    };
    use test_utils::*;

    const SYSTEM: Pubkey = anchor_lang::system_program::ID;
    const TOKEN_PROGRAM: Pubkey = anchor_spl::token::ID;

    /// Addresses of the two mainnet accounts below.
    const USDC_MINT: Pubkey = pubkey!("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v");
    const RAYDIUM_USDC_VAULT: Pubkey = pubkey!("HLmqeL62xR1QoZ1HKKbXRrdN1p3phKpxRMb2VVopvBBz");
    const RAYDIUM_AUTHORITY: Pubkey = pubkey!("5Q544fKrFoe6tsEbD7S8EmxGTJYAKtTVhAW5Q5pge4j1");
    const USDC_MINT_AUTHORITY: Pubkey = pubkey!("BJE5MMbqXjVwjAF7oxwPYXnTXDyspzZyt4vwenNw5ruG");
    const USDC_FREEZE_AUTHORITY: Pubkey = pubkey!("7dGbd2QZcCKcTndnHcTL8q7SMVXAkp688NTQYwrRCrar");

    /// The `data` of the USDC mint on mainnet-beta at slot 484_088_302, field by field (see the layout table).
    const USDC_MINT_HEX: [&str; 7] = [
        "01000000", // mint_authority tag: some
        "98fe86e88d9be2ea8bc1cca4878b2988c240f52b8424bfb40ed1a2ddcb5e199b", // mint_authority
        "1aa0af51b5cd1c00", // supply
        "06",       // decimals
        "01",       // is_initialized
        "01000000", // freeze_authority tag: some
        "6270aa8a59c59405b45286c86772e6cd126e9b8a5d3a38536d37f7b414e8b667", // freeze_authority
    ];

    /// The `data` of the largest USDC token account of the Raydium AMM v4 authority at the same slot.
    const VAULT_HEX: [&str; 11] = [
        "c6fa7af3bedbad3a3d65f36aabc97431b1bbe4c2d2f6e0e47ca60203452f5d61", // mint
        "4157b0580f31c5fce44a62582dbcf9d78ee75943a084a393b350368d22899308", // owner
        "242f4dde4e040000",                                                 // amount
        "00000000",                                                         // delegate tag: none
        "0000000000000000000000000000000000000000000000000000000000000000", // delegate
        "01",                                                               // state: initialized
        "00000000",                                                         // is_native tag: none
        "0000000000000000",                                                 // is_native
        "0000000000000000",                                                 // delegated_amount
        "00000000", // close_authority tag: none
        "0000000000000000000000000000000000000000000000000000000000000000", // close_authority
    ];

    const STATE_OFFSET: usize = 108;
    const OWNER_OFFSET: usize = 32;

    fn hex(parts: &[&str]) -> Vec<u8> {
        let text: String = parts.concat();
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).expect("hex"))
            .collect()
    }

    fn usdc_mint_bytes() -> Vec<u8> {
        hex(&USDC_MINT_HEX)
    }

    fn vault_bytes() -> Vec<u8> {
        hex(&VAULT_HEX)
    }

    /// A LiteSVM with the program, the real USDC mint and the real vault loaded as fixtures.
    fn world() -> (LiteSVM, Keypair) {
        let (mut svm, payer) = test_utils::setup!(ID);
        put_account(&mut svm, USDC_MINT, TOKEN_PROGRAM, usdc_mint_bytes());
        put_account(&mut svm, RAYDIUM_USDC_VAULT, TOKEN_PROGRAM, vault_bytes());
        (svm, payer)
    }

    fn attest(
        svm: &mut LiteSVM,
        payer: &Keypair,
        holder: Pubkey,
        mint: Pubkey,
    ) -> TransactionResult {
        let attestation = Pubkey::find_program_address(&[b"attest", holder.as_ref()], &ID).0;
        let ix = Instruction {
            program_id: ID,
            accounts: accounts::Attest {
                payer: payer.pubkey(),
                holder,
                mint,
                attestation,
                system_program: SYSTEM,
            }
            .to_account_metas(None),
            data: instruction::Attest {}.data(),
        };
        send(svm, payer, &[ix], &[])
    }

    fn attestation(svm: &LiteSVM, holder: Pubkey) -> Attestation {
        let address = Pubkey::find_program_address(&[b"attest", holder.as_ref()], &ID).0;
        let account = svm.get_account(&address).expect("attestation exists");
        Attestation::try_deserialize(&mut account.data.as_slice()).expect("an Attestation")
    }

    fn code(e: AttestError) -> Option<u32> {
        Some(u32::from(e))
    }

    /// Another token account that holds `amount` of the USDC mint, with the given owner program.
    fn plant(svm: &mut LiteSVM, owner_program: Pubkey, data: Vec<u8>) -> Pubkey {
        let address = Pubkey::new_unique();
        put_account(svm, address, owner_program, data);
        address
    }

    #[test]
    fn layouts_match_the_spl_token_program_byte_for_byte() {
        let key_a = Pubkey::new_unique();
        let key_b = Pubkey::new_unique();
        for (mint_authority, freeze_authority, supply, is_initialized) in [
            (Some(key_a), Some(key_b), 8_107_477_991_137_306, true),
            (None, None, 0, false),
            (Some(key_a), None, u64::MAX, true),
            (None, Some(key_b), 1, true),
        ] {
            let mint = MintData {
                mint_authority,
                supply,
                decimals: 9,
                is_initialized,
                freeze_authority,
            };
            let mut reference = vec![0u8; MINT_LEN];
            SplMint::pack(
                SplMint {
                    mint_authority: mint_authority.into(),
                    supply,
                    decimals: 9,
                    is_initialized,
                    freeze_authority: freeze_authority.into(),
                },
                &mut reference,
            )
            .expect("pack");
            assert_eq!(encode_mint(&mint), reference, "encode {mint:?}");
            assert_eq!(decode_mint(&reference).expect("decode"), mint);
        }
        for (state, spl_state) in [
            (TokenState::Uninitialized, AccountState::Uninitialized),
            (TokenState::Initialized, AccountState::Initialized),
            (TokenState::Frozen, AccountState::Frozen),
        ] {
            for (delegate, is_native, close_authority) in [
                (None, None, None),
                (Some(key_a), Some(2_039_280), Some(key_b)),
                (Some(key_b), None, None),
                (None, Some(u64::MAX), Some(key_a)),
            ] {
                let account = TokenAccountData {
                    mint: key_a,
                    owner: key_b,
                    amount: 123_456_789,
                    delegate,
                    state,
                    is_native,
                    delegated_amount: 77,
                    close_authority,
                };
                let mut reference = vec![0u8; TOKEN_ACCOUNT_LEN];
                SplAccount::pack(
                    SplAccount {
                        mint: key_a,
                        owner: key_b,
                        amount: 123_456_789,
                        delegate: delegate.into(),
                        state: spl_state,
                        is_native: is_native.map_or(COption::None, COption::Some),
                        delegated_amount: 77,
                        close_authority: close_authority.into(),
                    },
                    &mut reference,
                )
                .expect("pack");
                assert_eq!(
                    encode_token_account(&account),
                    reference,
                    "encode {account:?}"
                );
                assert_eq!(decode_token_account(&reference).expect("decode"), account);
            }
        }
    }

    #[test]
    fn reads_the_real_usdc_mint_and_round_trips_it() {
        let bytes = usdc_mint_bytes();
        assert_eq!(bytes.len(), MINT_LEN);
        let mint = decode_mint(&bytes).expect("the real mint decodes");
        assert_eq!(mint.mint_authority, Some(USDC_MINT_AUTHORITY));
        assert_eq!(mint.freeze_authority, Some(USDC_FREEZE_AUTHORITY));
        assert_eq!(mint.supply, 8_107_477_991_137_306);
        assert_eq!(mint.decimals, 6);
        assert!(mint.is_initialized);
        assert_eq!(
            encode_mint(&mint),
            bytes,
            "no byte of the real mint is lost"
        );
    }

    #[test]
    fn reads_the_real_vault_and_round_trips_it() {
        let bytes = vault_bytes();
        assert_eq!(bytes.len(), TOKEN_ACCOUNT_LEN);
        let account = decode_token_account(&bytes).expect("the real vault decodes");
        assert_eq!(account.mint, USDC_MINT);
        assert_eq!(account.owner, RAYDIUM_AUTHORITY);
        assert_eq!(account.amount, 4_736_783_560_484);
        assert_eq!(account.state, TokenState::Initialized);
        assert_eq!(account.delegate, None);
        assert_eq!(account.is_native, None);
        assert_eq!(account.delegated_amount, 0);
        assert_eq!(account.close_authority, None);
        assert_eq!(encode_token_account(&account), bytes);
    }

    #[test]
    fn rejects_wrong_lengths_and_impossible_values() {
        let mint = usdc_mint_bytes();
        let vault = vault_bytes();
        for len in [0, 81, 83, 165] {
            let mut data = mint.clone();
            data.resize(len, 0);
            assert!(decode_mint(&data).is_err(), "a mint of {len} bytes");
        }
        for len in [0, 82, 164, 166, 170] {
            let mut data = vault.clone();
            data.resize(len, 0);
            assert!(
                decode_token_account(&data).is_err(),
                "a token account of {len} bytes"
            );
        }
        let mut bad_tag = mint.clone();
        bad_tag[0] = 2;
        let mut bad_bool = mint.clone();
        bad_bool[45] = 2;
        for data in [bad_tag, bad_bool] {
            let err = decode_mint(&data).expect_err("a bad mint");
            assert_eq!(err, error!(AttestError::BadLayout));
        }
        let mut bad_state = vault.clone();
        bad_state[STATE_OFFSET] = 3;
        let mut bad_delegate = vault.clone();
        bad_delegate[72] = 7;
        let mut bad_native = vault.clone();
        bad_native[109] = 2;
        let mut bad_close = vault;
        bad_close[129] = 9;
        for data in [bad_state, bad_delegate, bad_native, bad_close] {
            let err = decode_token_account(&data).expect_err("a bad account");
            assert_eq!(err, error!(AttestError::BadLayout));
        }
    }

    #[test]
    fn attests_the_real_mainnet_accounts() {
        let (mut svm, payer) = world();
        attest(&mut svm, &payer, RAYDIUM_USDC_VAULT, USDC_MINT).expect("attest");
        let a = attestation(&svm, RAYDIUM_USDC_VAULT);
        assert_eq!(a.holder, RAYDIUM_USDC_VAULT);
        assert_eq!(a.mint, USDC_MINT);
        assert_eq!(a.owner, RAYDIUM_AUTHORITY);
        assert_eq!(a.amount, 4_736_783_560_484);
        assert_eq!(a.supply, 8_107_477_991_137_306);
        assert_eq!(a.decimals, 6);
        assert!(!a.frozen);
        assert_eq!(a.share_ppm, 584);
    }

    #[test]
    fn a_patched_copy_of_the_real_vault_can_be_frozen() {
        let (mut svm, payer) = world();
        let mut data = vault_bytes();
        data[STATE_OFFSET] = 2;
        let holder = plant(&mut svm, TOKEN_PROGRAM, data);
        attest(&mut svm, &payer, holder, USDC_MINT).expect("a frozen account is recorded");
        let a = attestation(&svm, holder);
        assert!(a.frozen);
        assert_eq!(a.amount, 4_736_783_560_484);
        assert_eq!(a.share_ppm, 584);
    }

    #[test]
    fn rejects_accounts_that_the_token_program_does_not_own() {
        let (mut svm, payer) = world();
        // Right bytes, wrong owner: a look-alike anyone could create.
        let fake_vault = plant(&mut svm, SYSTEM, vault_bytes());
        let result = attest(&mut svm, &payer, fake_vault, USDC_MINT);
        assert_eq!(
            custom_error(&result),
            code(AttestError::NotOwnedByTokenProgram)
        );
        let fake_mint = plant(&mut svm, SYSTEM, usdc_mint_bytes());
        let result = attest(&mut svm, &payer, RAYDIUM_USDC_VAULT, fake_mint);
        assert_eq!(
            custom_error(&result),
            code(AttestError::NotOwnedByTokenProgram)
        );
    }

    #[test]
    fn rejects_accounts_with_the_wrong_length_even_when_the_token_program_owns_them() {
        let (mut svm, payer) = world();
        let mut short = vault_bytes();
        short.pop();
        let holder = plant(&mut svm, TOKEN_PROGRAM, short);
        let result = attest(&mut svm, &payer, holder, USDC_MINT);
        assert_eq!(custom_error(&result), code(AttestError::BadLayout));
        let empty = plant(&mut svm, TOKEN_PROGRAM, Vec::new());
        let result = attest(&mut svm, &payer, RAYDIUM_USDC_VAULT, empty);
        assert_eq!(custom_error(&result), code(AttestError::BadLayout));
    }

    #[test]
    fn rejects_uninitialized_accounts_and_mints() {
        let (mut svm, payer) = world();
        let mut data = vault_bytes();
        data[STATE_OFFSET] = 0;
        let holder = plant(&mut svm, TOKEN_PROGRAM, data);
        let result = attest(&mut svm, &payer, holder, USDC_MINT);
        assert_eq!(custom_error(&result), code(AttestError::Uninitialized));
        let mut data = usdc_mint_bytes();
        data[45] = 0;
        let mint = plant(&mut svm, TOKEN_PROGRAM, data);
        let result = attest(&mut svm, &payer, RAYDIUM_USDC_VAULT, mint);
        assert_eq!(custom_error(&result), code(AttestError::Uninitialized));
    }

    #[test]
    fn rejects_a_token_account_of_another_mint() {
        let (mut svm, payer) = world();
        // The real vault is a USDC account: pair it with a mint that has another address.
        let other_mint = plant(&mut svm, TOKEN_PROGRAM, usdc_mint_bytes());
        let result = attest(&mut svm, &payer, RAYDIUM_USDC_VAULT, other_mint);
        assert_eq!(custom_error(&result), code(AttestError::MintMismatch));
    }

    #[test]
    fn rejects_snapshots_that_cannot_both_be_true() {
        let (mut svm, payer) = world();
        let mut no_supply = usdc_mint_bytes();
        no_supply[36..44].copy_from_slice(&0u64.to_le_bytes());
        // `plant` gives the mint a random address, so the vault must name it as its mint.
        let mint = plant(&mut svm, TOKEN_PROGRAM, no_supply);
        let mut vault = vault_bytes();
        vault[..32].copy_from_slice(mint.as_ref());
        let holder = plant(&mut svm, TOKEN_PROGRAM, vault.clone());
        let result = attest(&mut svm, &payer, holder, mint);
        assert_eq!(custom_error(&result), code(AttestError::EmptySupply));

        let mut small_supply = usdc_mint_bytes();
        small_supply[36..44].copy_from_slice(&4_736_783_560_483u64.to_le_bytes());
        let mint = plant(&mut svm, TOKEN_PROGRAM, small_supply);
        vault[..32].copy_from_slice(mint.as_ref());
        let holder = plant(&mut svm, TOKEN_PROGRAM, vault);
        let result = attest(&mut svm, &payer, holder, mint);
        assert_eq!(custom_error(&result), code(AttestError::InconsistentSupply));
    }

    #[test]
    fn the_owner_wallet_is_taken_from_the_account_not_from_the_caller() {
        let (mut svm, payer) = world();
        let wallet = Pubkey::new_unique();
        let mut data = vault_bytes();
        data[OWNER_OFFSET..OWNER_OFFSET + 32].copy_from_slice(wallet.as_ref());
        let holder = plant(&mut svm, TOKEN_PROGRAM, data);
        attest(&mut svm, &payer, holder, USDC_MINT).expect("attest");
        assert_eq!(attestation(&svm, holder).owner, wallet);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** A token account is a fixed record, so decoding it is a handful of slice reads after one
length check. The two COption fields per record share one helper. The handler trusts no byte before
it has checked who owns the account (only the Token program can have written valid state into it),
that the length and the tags are right, and that the two accounts belong together (the account's
`mint` field equals the mint's address). `share_ppm` uses `u128` so that `amount * 1_000_000` cannot
overflow.

The tests compare `encode_*` with the bytes of `spl_token_interface::state::{Mint, Account}::pack`
(the reference implementation) for many values, decode the two real mainnet accounts, and check that
`encode(decode(bytes)) == bytes`, which proves that no byte of the real layout is forgotten.

**Rust concepts:** slices and `try_into` to fixed arrays, `from_le_bytes`/`to_le_bytes`, `Option`
and a tag byte as an optional value, `Vec::extend_from_slice`, `require!`/`require_keys_eq!`,
`UncheckedAccount` and `try_borrow_data`.

```rust
use anchor_lang::prelude::*;

declare_id!("5WJPRMC52RfTQXoGtsr1dtwczap4UDcg5HaGEGh1xrge");

/// Size of an SPL Token mint account.
pub const MINT_LEN: usize = 82;
/// Size of an SPL Token account (without extensions).
pub const TOKEN_ACCOUNT_LEN: usize = 165;

/// An SPL Token mint, field by field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MintData {
    pub mint_authority: Option<Pubkey>,
    pub supply: u64,
    pub decimals: u8,
    pub is_initialized: bool,
    pub freeze_authority: Option<Pubkey>,
}

/// The byte at offset 108 of a token account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenState {
    Uninitialized,
    Initialized,
    Frozen,
}

/// An SPL Token account, field by field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenAccountData {
    pub mint: Pubkey,
    pub owner: Pubkey,
    pub amount: u64,
    pub delegate: Option<Pubkey>,
    pub state: TokenState,
    pub is_native: Option<u64>,
    pub delegated_amount: u64,
    pub close_authority: Option<Pubkey>,
}

#[program]
pub mod p1128_mainnet_fixture_accounts {
    use super::*;

    pub fn attest(ctx: Context<Attest>) -> Result<()> {
        let holder_info = &ctx.accounts.holder;
        let mint_info = &ctx.accounts.mint;
        require!(
            *holder_info.owner == anchor_spl::token::ID
                && *mint_info.owner == anchor_spl::token::ID,
            AttestError::NotOwnedByTokenProgram
        );
        let holder = decode_token_account(&holder_info.try_borrow_data()?)?;
        let mint = decode_mint(&mint_info.try_borrow_data()?)?;
        require!(
            holder.state != TokenState::Uninitialized && mint.is_initialized,
            AttestError::Uninitialized
        );
        require_keys_eq!(holder.mint, mint_info.key(), AttestError::MintMismatch);
        require!(mint.supply > 0, AttestError::EmptySupply);
        require!(
            holder.amount <= mint.supply,
            AttestError::InconsistentSupply
        );
        let share_ppm = u128::from(holder.amount) * 1_000_000 / u128::from(mint.supply);
        ctx.accounts.attestation.set_inner(Attestation {
            holder: holder_info.key(),
            mint: mint_info.key(),
            owner: holder.owner,
            amount: holder.amount,
            supply: mint.supply,
            decimals: mint.decimals,
            frozen: holder.state == TokenState::Frozen,
            // At most 1_000_000, because `amount <= supply`.
            share_ppm: u32::try_from(share_ppm)
                .map_err(|_| error!(AttestError::InconsistentSupply))?,
            bump: ctx.bumps.attestation,
        });
        Ok(())
    }
}

/// The 82 bytes of a mint account.
pub fn encode_mint(mint: &MintData) -> Vec<u8> {
    let mut data = Vec::with_capacity(MINT_LEN);
    encode_key(&mut data, mint.mint_authority.as_ref());
    data.extend_from_slice(&mint.supply.to_le_bytes());
    data.push(mint.decimals);
    data.push(u8::from(mint.is_initialized));
    encode_key(&mut data, mint.freeze_authority.as_ref());
    data
}

/// Reads the 82 bytes of a mint account.
pub fn decode_mint(data: &[u8]) -> Result<MintData> {
    require!(data.len() == MINT_LEN, AttestError::BadLayout);
    Ok(MintData {
        mint_authority: decode_key(data, 0)?,
        supply: u64_at(data, 36),
        decimals: data[44],
        is_initialized: decode_bool(data[45])?,
        freeze_authority: decode_key(data, 46)?,
    })
}

/// The 165 bytes of a token account.
pub fn encode_token_account(account: &TokenAccountData) -> Vec<u8> {
    let mut data = Vec::with_capacity(TOKEN_ACCOUNT_LEN);
    data.extend_from_slice(account.mint.as_ref());
    data.extend_from_slice(account.owner.as_ref());
    data.extend_from_slice(&account.amount.to_le_bytes());
    encode_key(&mut data, account.delegate.as_ref());
    data.push(match account.state {
        TokenState::Uninitialized => 0,
        TokenState::Initialized => 1,
        TokenState::Frozen => 2,
    });
    match account.is_native {
        Some(reserve) => {
            data.extend_from_slice(&1u32.to_le_bytes());
            data.extend_from_slice(&reserve.to_le_bytes());
        }
        None => data.extend_from_slice(&[0; 12]),
    }
    data.extend_from_slice(&account.delegated_amount.to_le_bytes());
    encode_key(&mut data, account.close_authority.as_ref());
    data
}

/// Reads the 165 bytes of a token account.
pub fn decode_token_account(data: &[u8]) -> Result<TokenAccountData> {
    require!(data.len() == TOKEN_ACCOUNT_LEN, AttestError::BadLayout);
    let state = match data[108] {
        0 => TokenState::Uninitialized,
        1 => TokenState::Initialized,
        2 => TokenState::Frozen,
        _ => return Err(error!(AttestError::BadLayout)),
    };
    Ok(TokenAccountData {
        mint: key_at(data, 0),
        owner: key_at(data, 32),
        amount: u64_at(data, 64),
        delegate: decode_key(data, 72)?,
        state,
        is_native: tag_at(data, 109)?.then(|| u64_at(data, 113)),
        delegated_amount: u64_at(data, 121),
        close_authority: decode_key(data, 129)?,
    })
}

fn encode_key(data: &mut Vec<u8>, key: Option<&Pubkey>) {
    match key {
        Some(key) => {
            data.extend_from_slice(&1u32.to_le_bytes());
            data.extend_from_slice(key.as_ref());
        }
        None => data.extend_from_slice(&[0; 36]),
    }
}

/// An optional key: a 4-byte tag at `at`, then 32 key bytes. The caller checked the length.
fn decode_key(data: &[u8], at: usize) -> Result<Option<Pubkey>> {
    Ok(tag_at(data, at)?.then(|| key_at(data, at + 4)))
}

fn tag_at(data: &[u8], at: usize) -> Result<bool> {
    match u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]) {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(error!(AttestError::BadLayout)),
    }
}

fn decode_bool(byte: u8) -> Result<bool> {
    match byte {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(error!(AttestError::BadLayout)),
    }
}

fn u64_at(data: &[u8], at: usize) -> u64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&data[at..at + 8]);
    u64::from_le_bytes(bytes)
}

fn key_at(data: &[u8], at: usize) -> Pubkey {
    let mut bytes = [0u8; 32];
    bytes.copy_from_slice(&data[at..at + 32]);
    Pubkey::new_from_array(bytes)
}

#[derive(Accounts)]
pub struct Attest<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: `attest` checks the owner, the length and the state of the token account.
    pub holder: UncheckedAccount<'info>,
    /// CHECK: `attest` checks the owner, the length and the state of the mint.
    pub mint: UncheckedAccount<'info>,
    #[account(
        init,
        payer = payer,
        space = 8 + Attestation::INIT_SPACE,
        seeds = [b"attest", holder.key().as_ref()],
        bump
    )]
    pub attestation: Account<'info, Attestation>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Attestation {
    /// The token account that was attested.
    pub holder: Pubkey,
    pub mint: Pubkey,
    /// The wallet that owns the token account.
    pub owner: Pubkey,
    pub amount: u64,
    pub supply: u64,
    pub decimals: u8,
    pub frozen: bool,
    /// `amount * 1_000_000 / supply`.
    pub share_ppm: u32,
    pub bump: u8,
}

#[error_code]
pub enum AttestError {
    #[msg("the account is not owned by the SPL Token program")]
    NotOwnedByTokenProgram,
    #[msg("the account data does not have the layout of a token account or mint")]
    BadLayout,
    #[msg("the token account or the mint is not initialized")]
    Uninitialized,
    #[msg("the token account belongs to another mint")]
    MintMismatch,
    #[msg("the mint has no supply")]
    EmptySupply,
    #[msg("the account holds more than the whole supply")]
    InconsistentSupply,
}
```

Full tested solution: [`anchor/solutions/p1128_mainnet_fixture_accounts/src/lib.rs`](../anchor/solutions/p1128_mainnet_fixture_accounts/src/lib.rs)

</details>
