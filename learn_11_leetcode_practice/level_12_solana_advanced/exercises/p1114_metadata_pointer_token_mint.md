# Problem 1114: Token-2022 Mint with On-Mint Metadata

- **Difficulty:** Medium
- **Topics:** Anchor 1.x, Token-2022, `MetadataPointer`, `TokenMetadata`, account size and rent top-up, `extensions::metadata_pointer` constraints, byte-length limits, LiteSVM
- **Source:** Original · [Anchor: account constraints](https://www.anchor-lang.com/docs/references/account-constraints),
  [`MetadataPointer`](https://docs.rs/spl-token-2022-interface/2.1.0/spl_token_2022_interface/extension/metadata_pointer/struct.MetadataPointer.html)
  and [`token_metadata_initialize`](https://docs.rs/anchor-spl/1.2.2/anchor_spl/token_2022_extensions/token_metadata/fn.token_metadata_initialize.html)

## Real-world context

**From job descriptions:** Zama's Solana Program Engineer posting mentions "compute units, account size, transaction size, versioned transactions"
([Zama: Solana Program Engineer](https://web3.career/solana-program-engineer-zama/156736)).

Metadata stored inside the mint account makes the account size variable: a longer name or URI grows the account,
and the runtime rejects a program-owned account that is not rent-exempt for its new size at the end of the
instruction. Token launch tools get the size, the rent and the update authority right, because wallets and
explorers read exactly this layout.

## Problem

A launchpad creates tokens whose name, symbol and URI live inside the mint account, with two Token-2022
extensions:

- **`MetadataPointer`** stores the address of the account that holds the token's metadata, and the authority that
  may change that address. Here the pointer points at the mint itself.
- **`TokenMetadata`** is the metadata itself (update authority, mint, name, symbol, URI and optional extra
  key-value pairs), stored in the mint account after the other extensions.

Token-2022's `TokenMetadata` instructions resize the mint account to fit the new metadata but move **no
lamports**. At the end of the instruction the runtime requires the mint to be rent-exempt for its new size;
otherwise the transaction fails with `InsufficientFundsForRent`. When a value gets shorter, the account shrinks
and keeps its lamports. You write:

1. In `Create`, the two constraints that give the mint a `MetadataPointer` whose authority is `authority` and
   whose metadata address is the mint itself (they are missing in the starter; the rest of the `init`
   constraint is given).
2. `check_len(field, value)`: this program's own byte limits (they bound the account size) are `NAME_MAX` 32,
   `SYMBOL_MAX` 10 and `URI_MAX` 200. A value longer than its limit fails with `MetaError::NameTooLong`,
   `SymbolTooLong` or `UriTooLong`. The limits count **bytes** (`str::len`), not characters.
3. `top_up_rent(mint, payer, system_program)`: transfer from `payer` to `mint` exactly the lamports the mint
   lacks to be rent-exempt for its current data length, and nothing when it already holds enough.
4. `create(name, symbol, uri)`: check the three values in that order (the first violation is the error),
   initialise the metadata with `token_metadata_initialize` (both the update authority and the mint authority
   are `authority`; the metadata account is the mint itself), then top up the rent from `payer`.
5. `update_field(field, value)`: check the value against its field's limit, change that one field with
   `token_metadata_update_field` (`MetaField::Name`, `Symbol`, `Uri` map to `Field::Name`, `Field::Symbol`,
   `Field::Uri`), then top up the rent from `payer`. Only the update authority may sign for the change: the
   Token-2022 metadata program checks it and returns its own error.

The tests send real transactions to your compiled program in
[LiteSVM](https://docs.rs/litesvm/0.18.4/litesvm/struct.LiteSVM.html); the `payer` account of the instructions is
a separate sponsor, so they can tell exactly who paid how much.

## Examples

```text
create("Caramen Coin", "CRM", "https://example.com/crm.json")
  mint account: 361 bytes = 234 (mint with its pointer) + 127 (the metadata entry); 6 decimals, supply 0
  MetadataPointer { authority: authority, metadata address: the mint }
  TokenMetadata { update authority: authority, mint, the three strings, no additional fields }
  the mint holds exactly the rent-exempt minimum for 361 bytes, and the payer paid all of it

update_field(Name, "Caramen Dollar")   -> only the name changes
update_field(Uri, a 120-byte URI)      -> 361 -> 453 bytes; the payer pays the rent of the 92 extra bytes
update_field(Uri, "x")                 -> the account shrinks; its lamports stay; the payer pays nothing
update_field(...) signed by a stranger -> the metadata program's IncorrectUpdateAuthority (901952960)

create with a 33-byte name             -> MetaError::NameTooLong (6000)
create with 17 characters of 2 bytes   -> NameTooLong: that is 34 bytes (16 of them, 32 bytes, are fine)
symbol of 11 bytes / URI of 201 bytes  -> SymbolTooLong (6001) / UriTooLong (6002)
```

## Constraints

- Do not change the account structs (apart from the two constraints in `Create`), the instruction signatures
  or the tests.
- Never transfer more lamports than the mint lacks, and never underflow when it already has enough.

## Hints

1. Anchor's `init` takes `extensions::metadata_pointer::authority = <account>` and
   `extensions::metadata_pointer::metadata_address = <account>`. The metadata can live in the mint account
   itself, so the metadata address is the `mint` field.
2. The CPI accounts of `token_metadata_initialize` are `program_id` (the Token-2022 program), `metadata` (the
   mint here), `update_authority`, `mint_authority` and `mint`; `token_metadata_update_field` needs
   `program_id`, `metadata` and `update_authority`.
3. After a CPI that resized the mint, `mint.data_len()` is already the new length. The missing lamports are
   `Rent::get()?.minimum_balance(len)` minus `mint.lamports()`, saturating at 0.

## Starter code

Write your code in [`anchor/practice/p1114_metadata_pointer_token_mint/src/lib.rs`](../anchor/practice/p1114_metadata_pointer_token_mint/src/lib.rs) (replace every `todo!(...)`, keep the tests unchanged), then build the program and run its tests:

```bash
cd anchor
cargo build-sbf --manifest-path practice/p1114_metadata_pointer_token_mint/Cargo.toml
cargo test -p p1114_metadata_pointer_token_mint_practice
```

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::spl_token_metadata_interface::state::Field;
use anchor_spl::token_interface::{
    token_metadata_initialize, token_metadata_update_field, Mint, TokenMetadataInitialize,
    TokenMetadataUpdateField,
};

declare_id!("ASY3ZfT7eXiAEkYUohbFs4n23GL7HNmUURBnAKebGiwg");

pub const NAME_MAX: usize = 32;
pub const SYMBOL_MAX: usize = 10;
pub const URI_MAX: usize = 200;

/// The metadata fields `update_field` can change.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaField {
    Name,
    Symbol,
    Uri,
}

#[program]
pub mod p1114_metadata_pointer_token_mint {
    use super::*;

    pub fn create(ctx: Context<Create>, name: String, symbol: String, uri: String) -> Result<()> {
        todo!("Write your solution here")
    }

    pub fn update_field(ctx: Context<UpdateField>, field: MetaField, value: String) -> Result<()> {
        todo!("Write your solution here")
    }
}

/// Fails with the field's length error when `value` is longer than the field's limit in bytes.
pub fn check_len(field: MetaField, value: &str) -> Result<()> {
    todo!("Write your solution here")
}

/// Transfers from `payer` to `mint` exactly the lamports the mint lacks to be rent-exempt for its current size.
pub fn top_up_rent<'info>(
    mint: &AccountInfo<'info>,
    payer: &AccountInfo<'info>,
    system_program: &Program<'info, System>,
) -> Result<()> {
    todo!("Write your solution here")
}

#[derive(Accounts)]
pub struct Create<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// Mint authority, metadata pointer authority and first update authority.
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = payer,
        mint::decimals = 6,
        mint::authority = authority,
        mint::token_program = token_program,
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateField<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub authority: Signer<'info>,
    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[error_code]
pub enum MetaError {
    #[msg("the name is longer than NAME_MAX bytes")]
    NameTooLong,
    #[msg("the symbol is longer than SYMBOL_MAX bytes")]
    SymbolTooLong,
    #[msg("the URI is longer than URI_MAX bytes")]
    UriTooLong,
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use anchor_lang::{InstructionData, ToAccountMetas};
    use anchor_spl::token_2022::spl_token_2022::extension::metadata_pointer::MetadataPointer;
    use anchor_spl::token_2022::spl_token_2022::extension::{
        BaseStateWithExtensions, ExtensionType, StateWithExtensions,
    };
    use anchor_spl::token_2022::spl_token_2022::state::Mint as MintState;
    use anchor_spl::token_2022::ID as TOKEN_2022;
    use anchor_spl::token_interface::spl_token_metadata_interface::error::TokenMetadataError;
    use anchor_spl::token_interface::spl_token_metadata_interface::state::TokenMetadata;
    use test_utils::*;

    const NAME: &str = "Caramen Coin";
    const SYMBOL: &str = "CRM";
    const URI: &str = "https://example.com/crm.json";

    struct World {
        svm: LiteSVM,
        /// Pays the transaction fees.
        payer: Keypair,
        /// The `payer` account of the instructions: it funds the mint's rent.
        sponsor: Keypair,
        /// Mint authority, pointer authority and update authority.
        authority: Keypair,
        mint: Pubkey,
    }

    fn create_ix(
        sponsor: &Pubkey,
        authority: &Pubkey,
        mint: &Pubkey,
        (name, symbol, uri): (&str, &str, &str),
    ) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::Create {
                payer: *sponsor,
                authority: *authority,
                mint: *mint,
                token_program: TOKEN_2022,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
            data: instruction::Create {
                name: name.to_string(),
                symbol: symbol.to_string(),
                uri: uri.to_string(),
            }
            .data(),
        }
    }

    fn update_ix(
        sponsor: &Pubkey,
        authority: &Pubkey,
        mint: &Pubkey,
        field: MetaField,
        value: &str,
    ) -> Instruction {
        Instruction {
            program_id: ID,
            accounts: accounts::UpdateField {
                payer: *sponsor,
                authority: *authority,
                mint: *mint,
                token_program: TOKEN_2022,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
            data: instruction::UpdateField {
                field,
                value: value.to_string(),
            }
            .data(),
        }
    }

    fn funded_world() -> World {
        let (mut svm, payer) = test_utils::setup!(ID);
        let sponsor = funded_keypair(&mut svm, 10_000_000_000);
        let authority = funded_keypair(&mut svm, 1_000_000_000);
        World {
            svm,
            payer,
            sponsor,
            authority,
            mint: Pubkey::default(),
        }
    }

    impl World {
        fn create_with(&mut self, mint: &Keypair, fields: (&str, &str, &str)) -> TransactionResult {
            let ix = create_ix(
                &self.sponsor.pubkey(),
                &self.authority.pubkey(),
                &mint.pubkey(),
                fields,
            );
            send(
                &mut self.svm,
                &self.payer,
                &[ix],
                &[&self.sponsor, &self.authority, mint],
            )
        }

        fn update_by(
            &mut self,
            authority: &Keypair,
            field: MetaField,
            value: &str,
        ) -> TransactionResult {
            let ix = update_ix(
                &self.sponsor.pubkey(),
                &authority.pubkey(),
                &self.mint,
                field,
                value,
            );
            send(
                &mut self.svm,
                &self.payer,
                &[ix],
                &[&self.sponsor, authority],
            )
        }

        fn update(&mut self, field: MetaField, value: &str) -> TransactionResult {
            let authority = self.authority.insecure_clone();
            self.update_by(&authority, field, value)
        }

        fn lamports(&self, address: &Pubkey) -> u64 {
            self.svm.get_account(address).map_or(0, |a| a.lamports)
        }

        fn data_len(&self) -> usize {
            self.svm.get_account(&self.mint).expect("mint").data.len()
        }

        fn metadata(&self) -> TokenMetadata {
            let account = self.svm.get_account(&self.mint).expect("the mint exists");
            StateWithExtensions::<MintState>::unpack(&account.data)
                .expect("a mint")
                .get_variable_len_extension::<TokenMetadata>()
                .expect("the TokenMetadata extension")
        }
    }

    /// A world in which `create(NAME, SYMBOL, URI)` has run.
    fn world() -> World {
        let mut w = funded_world();
        let mint = Keypair::new();
        w.create_with(&mint, (NAME, SYMBOL, URI)).expect("create");
        w.mint = mint.pubkey();
        w
    }

    #[test]
    fn the_mint_points_at_itself_for_its_metadata() {
        let w = world();
        let account = w.svm.get_account(&w.mint).expect("the mint exists");
        assert_eq!(account.owner, TOKEN_2022);
        let mint = StateWithExtensions::<MintState>::unpack(&account.data).expect("a mint");
        let pointer = mint
            .get_extension::<MetadataPointer>()
            .expect("the MetadataPointer extension");
        assert_eq!(
            Option::<Pubkey>::from(pointer.authority),
            Some(w.authority.pubkey())
        );
        assert_eq!(
            Option::<Pubkey>::from(pointer.metadata_address),
            Some(w.mint)
        );
        assert_eq!(mint.base.decimals, 6);
        assert_eq!(mint.base.supply, 0);
        assert_eq!(
            Option::<Pubkey>::from(mint.base.mint_authority),
            Some(w.authority.pubkey())
        );
    }

    #[test]
    fn create_stores_name_symbol_and_uri() {
        let w = world();
        let metadata = w.metadata();
        assert_eq!(metadata.name, NAME);
        assert_eq!(metadata.symbol, SYMBOL);
        assert_eq!(metadata.uri, URI);
        assert_eq!(metadata.mint, w.mint);
        assert_eq!(
            Option::<Pubkey>::from(metadata.update_authority),
            Some(w.authority.pubkey())
        );
        assert!(metadata.additional_metadata.is_empty());
    }

    #[test]
    fn the_sponsor_pays_exactly_the_rent_of_the_final_size() {
        let mut w = funded_world();
        let before = w.lamports(&w.sponsor.pubkey());
        let mint = Keypair::new();
        w.create_with(&mint, (NAME, SYMBOL, URI)).expect("create");
        w.mint = mint.pubkey();
        // 234 bytes for the mint with its pointer, then the metadata entry: a 4-byte TLV header (type and
        // length), the update authority and mint (32 bytes each), three strings and the (empty) list of
        // additional fields, each with a 4-byte length prefix.
        let base = ExtensionType::try_calculate_account_len::<MintState>(&[
            ExtensionType::MetadataPointer,
        ])
        .expect("size");
        assert_eq!(base, 234);
        let entry = 4 + 32 + 32 + (4 + NAME.len()) + (4 + SYMBOL.len()) + (4 + URI.len()) + 4;
        let expected_len = base + entry;
        assert_eq!(w.data_len(), expected_len);
        let rent = w.svm.minimum_balance_for_rent_exemption(expected_len);
        assert_eq!(w.lamports(&w.mint), rent, "rent-exempt, with nothing extra");
        assert_eq!(
            before - w.lamports(&w.sponsor.pubkey()),
            rent,
            "the sponsor paid it all and nothing else"
        );
    }

    #[test]
    fn update_changes_only_the_chosen_field() {
        let mut w = world();
        let original = w.metadata();
        w.update(MetaField::Name, "Caramen Dollar").expect("name");
        let metadata = w.metadata();
        assert_eq!(metadata.name, "Caramen Dollar");
        assert_eq!(
            (&metadata.symbol, &metadata.uri),
            (&original.symbol, &original.uri)
        );

        w.update(MetaField::Symbol, "CRMD").expect("symbol");
        let metadata = w.metadata();
        assert_eq!(metadata.symbol, "CRMD");
        assert_eq!(
            (&metadata.name, &metadata.uri),
            (&"Caramen Dollar".to_string(), &original.uri)
        );

        w.update(MetaField::Uri, "https://example.com/v2.json")
            .expect("uri");
        let metadata = w.metadata();
        assert_eq!(metadata.uri, "https://example.com/v2.json");
        assert_eq!(
            (metadata.name.as_str(), metadata.symbol.as_str()),
            ("Caramen Dollar", "CRMD")
        );
        assert_eq!(metadata.mint, w.mint);
        assert_eq!(
            Option::<Pubkey>::from(metadata.update_authority),
            Some(w.authority.pubkey())
        );
    }

    #[test]
    fn a_longer_value_is_paid_for_by_the_sponsor() {
        let mut w = world();
        let old_len = w.data_len();
        let (sponsor, authority) = (w.sponsor.pubkey(), w.authority.pubkey());
        let (sponsor_before, authority_before) = (w.lamports(&sponsor), w.lamports(&authority));
        let long_uri = format!("https://arweave.net/{}", "x".repeat(100));
        w.update(MetaField::Uri, &long_uri).expect("a longer uri");
        let new_len = w.data_len();
        assert_eq!(new_len, old_len + long_uri.len() - URI.len());
        let rent_before = w.svm.minimum_balance_for_rent_exemption(old_len);
        let rent_after = w.svm.minimum_balance_for_rent_exemption(new_len);
        assert_eq!(w.lamports(&w.mint), rent_after);
        assert_eq!(
            sponsor_before - w.lamports(&sponsor),
            rent_after - rent_before
        );
        assert_eq!(
            w.lamports(&authority),
            authority_before,
            "the authority pays nothing"
        );
        assert_eq!(w.metadata().uri, long_uri);
    }

    #[test]
    fn a_shorter_value_needs_no_top_up() {
        let mut w = world();
        let sponsor = w.sponsor.pubkey();
        let (mint_before, sponsor_before, len_before) =
            (w.lamports(&w.mint), w.lamports(&sponsor), w.data_len());
        w.update(MetaField::Uri, "x").expect("a shorter uri");
        assert_eq!(w.metadata().uri, "x");
        assert!(w.data_len() < len_before, "the account shrinks");
        assert_eq!(
            w.lamports(&w.mint),
            mint_before,
            "Token-2022 refunds nothing"
        );
        assert_eq!(
            w.lamports(&sponsor),
            sponsor_before,
            "and the sponsor pays nothing"
        );
    }

    #[test]
    fn only_the_update_authority_can_change_a_field() {
        let mut w = world();
        let stranger = funded_keypair(&mut w.svm, 1_000_000_000);
        let before = w.metadata();
        let result = w.update_by(&stranger, MetaField::Name, "Evil Coin");
        assert_eq!(
            custom_error(&result),
            Some(TokenMetadataError::IncorrectUpdateAuthority as u32)
        );
        assert_eq!(w.metadata(), before);
    }

    #[test]
    fn field_limits_count_bytes() {
        let mut w = funded_world();
        let long_name = "n".repeat(NAME_MAX + 1);
        let long_symbol = "s".repeat(SYMBOL_MAX + 1);
        let long_uri = "u".repeat(URI_MAX + 1);
        for (fields, error) in [
            ((long_name.as_str(), SYMBOL, URI), MetaError::NameTooLong),
            ((NAME, long_symbol.as_str(), URI), MetaError::SymbolTooLong),
            ((NAME, SYMBOL, long_uri.as_str()), MetaError::UriTooLong),
            // 17 two-byte characters are 34 bytes.
            (
                ("\u{e9}".repeat(17).as_str(), SYMBOL, URI),
                MetaError::NameTooLong,
            ),
            // All three are too long: the name is checked first.
            (
                (long_name.as_str(), long_symbol.as_str(), long_uri.as_str()),
                MetaError::NameTooLong,
            ),
        ] {
            let result = w.create_with(&Keypair::new(), fields);
            assert_eq!(custom_error(&result), Some(u32::from(error)));
        }
        // Exactly at the limits (16 two-byte characters are 32 bytes) it works.
        let mint = Keypair::new();
        let name = "\u{e9}".repeat(16);
        let symbol = "s".repeat(SYMBOL_MAX);
        let uri = "u".repeat(URI_MAX);
        w.create_with(&mint, (&name, &symbol, &uri))
            .expect("at the limits");
        w.mint = mint.pubkey();
        let before = w.metadata();
        for (field, value, error) in [
            (MetaField::Name, long_name, MetaError::NameTooLong),
            (MetaField::Symbol, long_symbol, MetaError::SymbolTooLong),
            (MetaField::Uri, long_uri, MetaError::UriTooLong),
        ] {
            let result = w.update(field, &value);
            assert_eq!(custom_error(&result), Some(u32::from(error)));
        }
        assert_eq!(w.metadata(), before);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Putting the metadata in the mint saves a second account but makes the mint's size depend on the
strings. Token-2022 reallocates the mint inside the CPI and leaves the lamports to the caller, so the program
pays the difference afterwards: the runtime only checks rent exemption at the end of the instruction, which is
why topping up after the CPI is enough. The difference is computed from the live data length, and only when it
is positive, because shrinking a value leaves the mint with more lamports than it needs. Bounding the strings
with byte limits bounds the account size and so the rent a caller can be made to pay, and byte counts (not
characters) are what the account actually stores. The pointer must name the account that really holds the
metadata (here the mint), or wallets will not find it.

**Rust concepts:** Anchor `init` with `extensions::metadata_pointer::...`, CPI wrappers of
`anchor_spl::token_interface`, `AccountInfo::data_len` after a CPI, `Rent::get`, `saturating_sub`,
`str::len` (bytes) and `match` on a small enum. See
[`Rent`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/prelude/struct.Rent.html),
[`system_program::transfer`](https://docs.rs/anchor-lang/1.2.2/anchor_lang/system_program/fn.transfer.html)
and [`u64::saturating_sub`](https://doc.rust-lang.org/std/primitive.u64.html#method.saturating_sub).

```rust
use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::spl_token_metadata_interface::state::Field;
use anchor_spl::token_interface::{
    token_metadata_initialize, token_metadata_update_field, Mint, TokenMetadataInitialize,
    TokenMetadataUpdateField,
};

declare_id!("ASY3ZfT7eXiAEkYUohbFs4n23GL7HNmUURBnAKebGiwg");

pub const NAME_MAX: usize = 32;
pub const SYMBOL_MAX: usize = 10;
pub const URI_MAX: usize = 200;

/// The metadata fields `update_field` can change.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaField {
    Name,
    Symbol,
    Uri,
}

#[program]
pub mod p1114_metadata_pointer_token_mint {
    use super::*;

    pub fn create(ctx: Context<Create>, name: String, symbol: String, uri: String) -> Result<()> {
        check_len(MetaField::Name, &name)?;
        check_len(MetaField::Symbol, &symbol)?;
        check_len(MetaField::Uri, &uri)?;
        let a = ctx.accounts;
        let mint = a.mint.to_account_info();
        let authority = a.authority.to_account_info();
        token_metadata_initialize(
            CpiContext::new(
                a.token_program.key(),
                TokenMetadataInitialize {
                    program_id: a.token_program.to_account_info(),
                    metadata: mint.clone(),
                    update_authority: authority.clone(),
                    mint_authority: authority,
                    mint: mint.clone(),
                },
            ),
            name,
            symbol,
            uri,
        )?;
        top_up_rent(&mint, &a.payer.to_account_info(), &a.system_program)
    }

    pub fn update_field(ctx: Context<UpdateField>, field: MetaField, value: String) -> Result<()> {
        check_len(field, &value)?;
        let a = ctx.accounts;
        let mint = a.mint.to_account_info();
        token_metadata_update_field(
            CpiContext::new(
                a.token_program.key(),
                TokenMetadataUpdateField {
                    program_id: a.token_program.to_account_info(),
                    metadata: mint.clone(),
                    update_authority: a.authority.to_account_info(),
                },
            ),
            match field {
                MetaField::Name => Field::Name,
                MetaField::Symbol => Field::Symbol,
                MetaField::Uri => Field::Uri,
            },
            value,
        )?;
        top_up_rent(&mint, &a.payer.to_account_info(), &a.system_program)
    }
}

/// Fails with the field's length error when `value` is longer than the field's limit in bytes.
pub fn check_len(field: MetaField, value: &str) -> Result<()> {
    let (max, error) = match field {
        MetaField::Name => (NAME_MAX, MetaError::NameTooLong),
        MetaField::Symbol => (SYMBOL_MAX, MetaError::SymbolTooLong),
        MetaField::Uri => (URI_MAX, MetaError::UriTooLong),
    };
    if value.len() > max {
        return Err(error.into());
    }
    Ok(())
}

/// Transfers from `payer` to `mint` exactly the lamports the mint lacks to be rent-exempt for its current size.
pub fn top_up_rent<'info>(
    mint: &AccountInfo<'info>,
    payer: &AccountInfo<'info>,
    system_program: &Program<'info, System>,
) -> Result<()> {
    let missing = Rent::get()?
        .minimum_balance(mint.data_len())
        .saturating_sub(mint.lamports());
    if missing > 0 {
        system_program::transfer(
            CpiContext::new(
                system_program.key(),
                Transfer {
                    from: payer.clone(),
                    to: mint.clone(),
                },
            ),
            missing,
        )?;
    }
    Ok(())
}

#[derive(Accounts)]
pub struct Create<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// Mint authority, metadata pointer authority and first update authority.
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = payer,
        mint::decimals = 6,
        mint::authority = authority,
        mint::token_program = token_program,
        extensions::metadata_pointer::authority = authority,
        extensions::metadata_pointer::metadata_address = mint,
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateField<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub authority: Signer<'info>,
    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[error_code]
pub enum MetaError {
    #[msg("the name is longer than NAME_MAX bytes")]
    NameTooLong,
    #[msg("the symbol is longer than SYMBOL_MAX bytes")]
    SymbolTooLong,
    #[msg("the URI is longer than URI_MAX bytes")]
    UriTooLong,
}
```

Full tested solution: [`anchor/solutions/p1114_metadata_pointer_token_mint/src/lib.rs`](../anchor/solutions/p1114_metadata_pointer_token_mint/src/lib.rs)

</details>
