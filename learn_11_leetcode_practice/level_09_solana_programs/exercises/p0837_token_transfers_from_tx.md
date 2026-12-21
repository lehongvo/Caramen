# Problem 0837: Token Transfers from a Transaction

- **Difficulty:** Hard
- **Topics:** transaction decoding, inner instructions (CPI), address lookup tables, SPL Token and System instruction layouts, little-endian integers, error priority
- **Source:** Original · [Solana docs: Transactions](https://solana.com/docs/core/transactions) · [`spl_token::instruction::TokenInstruction`](https://docs.rs/spl-token/latest/spl_token/instruction/enum.TokenInstruction.html) · [`SystemInstruction`](https://docs.rs/solana-system-interface/latest/solana_system_interface/instruction/enum.SystemInstruction.html)

## Real-world context

**From job descriptions:** the Keel DeFi data engineer role is to "Parse and transform Solana transaction and account data from Geyser gRPC feeds"
([Keel: DeFi Data Engineer](https://jobs.solana.com/companies/keel-2-223619e8-bc7d-4566-961e-25fbf15295e3/jobs/60575554-defi-data-engineer)).

An indexer turns every confirmed transaction into rows of a transfers table. The same decoding
runs in Geyser plugins, in wallet history screens and in tax tools. Transfers hide inside inner
(CPI) instructions of swap programs, and the account keys of a versioned transaction come from
two places.

## Problem

The given code declares a decoded transaction the way an RPC node returns it (`getTransaction`)
and the output row:

- `Transaction { slot, succeeded, static_keys, loaded_writable, loaded_readonly, instructions,
  inner_instructions, token_balances }`. `succeeded` is `meta.err == null`. The three key lists
  are the message's account keys and the two lists the runtime loaded from address lookup
  tables (`meta.loadedAddresses`). `token_balances` merges `meta.preTokenBalances` and
  `meta.postTokenBalances` and keeps `TokenBalance { account_index, mint }` of each entry.
- `Instruction { program_id_index, accounts, data }`: indexes into the **full key list** and raw
  instruction bytes. `InnerInstructions { index, instructions }` holds the instructions that
  the top-level instruction number `index` called through CPI, in call order.
- `Transfer { slot, instruction, inner, asset, source, destination, amount }` with
  `asset: Asset` (`Asset::Sol` or `Asset::Token(mint)`), `instruction` the top-level
  instruction index and `inner: Option<usize>` the position inside its inner group (`None` for
  a top-level instruction). `source` and `destination` are the accounts the amount moved
  between: wallets for SOL, token accounts for tokens.

Implement `extract_transfers(tx: &Transaction) -> Result<Vec<Transfer>, ExtractError>`.

**Key list.** The full list is `static_keys`, then `loaded_writable`, then `loaded_readonly`,
in this order. Every index in an instruction points into it.

**Order.** If `tx.succeeded` is `false` the answer is `Ok(vec![])` (a failed transaction moved
nothing, whatever it contains). Otherwise go through the top-level instructions in order. For
instruction `i`, first its own transfer (if it is one), then the transfers of every inner
instruction of each `InnerInstructions` group whose `index == i`, in order, numbered from 0
within the group. Groups whose `index` matches no top-level instruction are ignored.

**What is a transfer.** Look at the program of each instruction, `keys[program_id_index]`:

- **System program** (`SYSTEM_PROGRAM_ID`, all zero bytes): data starts with a `u32` tag (little
  endian). Tag `2` is `Transfer`: data is exactly 12 bytes (tag + `u64` lamports), the
  accounts start with `[from, to, ...]`. The transfer is `Asset::Sol` from `from` to `to`.
  Data shorter than 4 bytes or any other tag is **not** a transfer (this includes
  `CreateAccount` and `TransferWithSeed`, which a production indexer would also handle).
- **Token program or Token-2022** (`TOKEN_PROGRAM_ID`, `TOKEN_2022_PROGRAM_ID`): data starts
  with a one-byte tag. Empty data or any tag except 3 and 12 is **not** a transfer.
  - Tag `3` (`Transfer`): data is exactly 9 bytes (tag + `u64` amount), accounts start with
    `[source, destination, authority, ...]`. The mint is not in the instruction: take it
    from `token_balances`, from the entry whose `account_index` equals the **source** index;
    if there is none, from the entry that equals the **destination** index; if there is
    neither, `Err(ExtractError::UnknownMint)`.
  - Tag `12` (`TransferChecked`): data is exactly 10 bytes (tag + `u64` amount + `u8`
    decimals), accounts start with `[source, mint, destination, authority, ...]`. The mint
    is `keys[accounts[1]]`; the decimals are ignored.

  The result is `Asset::Token(mint)` from `source` to `destination`. Only the source,
  destination and (for tag 12) mint accounts are looked up; the authority index is never read.
- Any other program: not a transfer.

**Errors**, in the order the checks happen for one instruction: `program_id_index` must be a
valid index for every instruction, also for the ones that are not transfers
(`Err(ExtractError::AccountIndexOutOfRange)`); for a transfer, wrong data length or too few
accounts is `Err(ExtractError::MalformedInstruction)`; then an index out of range
(`AccountIndexOutOfRange`); then `UnknownMint`. The first error in execution order is
returned. "Too few accounts" means fewer than the lists above show: 2 for the System
`Transfer`, 3 for the token `Transfer` and 4 for `TransferChecked`. The authority must be
listed even though its index is never read.

The given code also reuses the token program ids from problem 0834 and `pubkey` from 0823.
The three transactions in the tests are real: they were sent to a local
`solana-test-validator` with the Solana and `spl-token` command line tools and read back with
`getTransaction`.

## Examples

```text
Transaction 1 (slot 776), `spl-token transfer ... --fund-recipient`:
  instruction 0: ATA program creates bob's token account (inner: GetAccountDataSize,
                 System CreateAccount, InitializeImmutableOwner, InitializeAccount3)
  instruction 1: Token TransferChecked, accounts [source, mint, destination, authority],
                 data 0c 00e40b5402000000 09  (tag 12, 10_000_000_000, 9 decimals)
  instruction 2: ComputeBudget SetComputeUnitLimit
Output: [Transfer { slot: 776, instruction: 1, inner: None, asset: Token(7HX2Bt...),
                    source: 5abyBB..., destination: 9KfxHf..., amount: 10_000_000_000 }]

Transaction 2: Token Transfer (tag 3) with data 03 807c814a00000000 (1_250_000_000); the mint
comes from the token balance of account index 1.

Transaction 3: System Transfer with data 02000000 0065cd1d00000000 (500_000_000 lamports):
Output: [Transfer { ..., asset: Sol, source: payer, destination: bob, amount: 500_000_000 }]
```

## Constraints

- Up to a few hundred instructions per transaction and up to 256 keys (indexes are `u8`).
- Amounts are `u64`; they are copied as they are (no decimals, no summing).

## Hints

1. Build the full key list once with `[a, b, c].concat()`. Write a helper that decodes **one**
   instruction into `Result<Option<Transfer>, ExtractError>`; the main function only walks
   the instructions and the inner groups in order and extends the result.
2. `data.split_first()` gives the tag byte and the rest; `<[u8; 8]>::try_from(rest)` turns a
   slice of exactly 8 bytes into an array and fails for any other length. Slice patterns such as
   `let [from, to, ..] = ix.accounts[..] else { ... }` check the number of accounts.
3. `keys.get(usize::from(index))` is `None` for an index that is out of range; turn it into the
   error with `ok_or`.

## Starter code

Write your code in [`src/practice/p0837_token_transfers_from_tx.rs`](../src/practice/p0837_token_transfers_from_tx.rs) (replace every `todo!(...)`, keep the tests unchanged), then run:

```bash
cargo test practice::p0837
```

```rust
use crate::solutions::p0823_find_program_address::{Pubkey, pubkey};
use crate::solutions::p0834_associated_token_address::{TOKEN_2022_PROGRAM_ID, TOKEN_PROGRAM_ID};

/// The System program id (32 zero bytes, `11111111111111111111111111111111` in base58).
pub const SYSTEM_PROGRAM_ID: Pubkey = pubkey("11111111111111111111111111111111");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    /// Index of the program id in the full key list.
    pub program_id_index: u8,
    /// Indexes of the accounts in the full key list.
    pub accounts: Vec<u8>,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InnerInstructions {
    /// Index of the top-level instruction that made these CPI calls.
    pub index: u8,
    pub instructions: Vec<Instruction>,
}

/// One entry of `meta.preTokenBalances` or `meta.postTokenBalances`, reduced to what is needed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenBalance {
    /// Index of the token account in the full key list.
    pub account_index: u8,
    pub mint: Pubkey,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub slot: u64,
    /// `true` when `meta.err` is null.
    pub succeeded: bool,
    pub static_keys: Vec<Pubkey>,
    pub loaded_writable: Vec<Pubkey>,
    pub loaded_readonly: Vec<Pubkey>,
    pub instructions: Vec<Instruction>,
    pub inner_instructions: Vec<InnerInstructions>,
    pub token_balances: Vec<TokenBalance>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asset {
    Sol,
    Token(Pubkey),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transfer {
    pub slot: u64,
    /// Index of the top-level instruction.
    pub instruction: usize,
    /// Position inside the inner group, `None` for a top-level instruction.
    pub inner: Option<usize>,
    pub asset: Asset,
    pub source: Pubkey,
    pub destination: Pubkey,
    pub amount: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtractError {
    AccountIndexOutOfRange,
    MalformedInstruction,
    UnknownMint,
}

pub fn extract_transfers(tx: &Transaction) -> Result<Vec<Transfer>, ExtractError> {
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
    use crate::solutions::p0834_associated_token_address::ASSOCIATED_TOKEN_PROGRAM_ID;

    const PAYER: Pubkey = pubkey("CD2VPznxSBTzArfJNLGjJhUb1KsMVFPxyUAwL8KXSnSz");
    const PAYER_TOKEN_ACCOUNT: Pubkey = pubkey("5abyBBaUtyvNhHfTXLyDoTSHss7BXW8RTE9MMa7S72CS");
    const BOB: Pubkey = pubkey("BTR6PPzqcsxpDBbF6qw1onnuNjZxu2gzaXiLusQ6Qd79");
    const BOB_TOKEN_ACCOUNT: Pubkey = pubkey("9KfxHfhpMnDeoducRDm1N9ALHFKXgoPrqGyeD53QSg1q");
    const MINT: Pubkey = pubkey("7HX2BtBJCaJGKAyPQn63AmMcdMfSsXfb96u8uV6CAzsa");
    const COMPUTE_BUDGET: Pubkey = pubkey("ComputeBudget111111111111111111111111111111");
    const SWAP_PROGRAM: Pubkey = pubkey("6jMZNgu8q4AzrNJFqAgD19EVqAE4Jqz81U1KbCdjBih1");

    fn from_hex(hex: &str) -> Vec<u8> {
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
    }

    fn ix(program_id_index: u8, accounts: &[u8], data: Vec<u8>) -> Instruction {
        Instruction {
            program_id_index,
            accounts: accounts.to_vec(),
            data,
        }
    }

    fn token_transfer_data(amount: u64) -> Vec<u8> {
        [&[3u8][..], &amount.to_le_bytes()].concat()
    }

    fn checked_transfer_data(amount: u64, decimals: u8) -> Vec<u8> {
        [&[12u8][..], &amount.to_le_bytes(), &[decimals]].concat()
    }

    fn sol_transfer_data(lamports: u64) -> Vec<u8> {
        [&2u32.to_le_bytes()[..], &lamports.to_le_bytes()].concat()
    }

    fn balance(account_index: u8, mint: Pubkey) -> TokenBalance {
        TokenBalance {
            account_index,
            mint,
        }
    }

    fn simple_tx(keys: Vec<Pubkey>, instructions: Vec<Instruction>) -> Transaction {
        Transaction {
            slot: 100,
            succeeded: true,
            static_keys: keys,
            loaded_writable: vec![],
            loaded_readonly: vec![],
            instructions,
            inner_instructions: vec![],
            token_balances: vec![],
        }
    }

    // Real transaction: create bob's token account, then TransferChecked, then a compute budget.
    fn real_transfer_checked_tx() -> Transaction {
        Transaction {
            slot: 776,
            succeeded: true,
            static_keys: vec![
                PAYER,
                PAYER_TOKEN_ACCOUNT,
                BOB_TOKEN_ACCOUNT,
                SYSTEM_PROGRAM_ID,
                COMPUTE_BUDGET,
                TOKEN_PROGRAM_ID,
                MINT,
                ASSOCIATED_TOKEN_PROGRAM_ID,
                BOB,
            ],
            loaded_writable: vec![],
            loaded_readonly: vec![],
            instructions: vec![
                ix(7, &[0, 2, 8, 6, 3, 5], vec![1]),
                ix(5, &[1, 6, 2, 0], from_hex("0c00e40b540200000009")),
                ix(4, &[], from_hex("024e6f0000")),
            ],
            inner_instructions: vec![InnerInstructions {
                index: 0,
                instructions: vec![
                    ix(5, &[6], from_hex("150700")),
                    ix(
                        3,
                        &[0, 2],
                        from_hex(concat!(
                            "00000000f01d1f0000000000a50000000000000006ddf6e1d765a193d9cbe146ce",
                            "eb79ac1cb485ed5f5b37913a8cf5857eff00a9"
                        )),
                    ),
                    ix(5, &[2], from_hex("16")),
                    ix(
                        5,
                        &[2, 6],
                        from_hex(
                            "129b593651f953d765b52440dce063a8d3f89f918d73700611e1875dd15521ae3c",
                        ),
                    ),
                ],
            }],
            token_balances: vec![balance(1, MINT), balance(2, MINT)],
        }
    }

    // Real transaction: an unchecked Token Transfer; the mint is only in the token balances.
    fn real_unchecked_transfer_tx() -> Transaction {
        Transaction {
            slot: 843,
            succeeded: true,
            static_keys: vec![
                PAYER,
                PAYER_TOKEN_ACCOUNT,
                BOB_TOKEN_ACCOUNT,
                COMPUTE_BUDGET,
                TOKEN_PROGRAM_ID,
            ],
            loaded_writable: vec![],
            loaded_readonly: vec![],
            instructions: vec![
                ix(4, &[1, 2, 0], from_hex("03807c814a00000000")),
                ix(3, &[], from_hex("0216130000")),
            ],
            inner_instructions: vec![],
            token_balances: vec![balance(1, MINT), balance(2, MINT)],
        }
    }

    // Real transaction: a System transfer of 0.5 SOL.
    fn real_sol_transfer_tx() -> Transaction {
        let mut tx = simple_tx(
            vec![PAYER, BOB, SYSTEM_PROGRAM_ID],
            vec![ix(2, &[0, 1], from_hex("020000000065cd1d00000000"))],
        );
        tx.slot = 831;
        tx
    }

    #[test]
    fn real_transfer_checked_after_an_ata_creation() {
        let expected = Transfer {
            slot: 776,
            instruction: 1,
            inner: None,
            asset: Asset::Token(MINT),
            source: PAYER_TOKEN_ACCOUNT,
            destination: BOB_TOKEN_ACCOUNT,
            amount: 10_000_000_000,
        };
        // The inner CreateAccount of instruction 0 moves lamports but is not a Transfer.
        assert_eq!(
            extract_transfers(&real_transfer_checked_tx()),
            Ok(vec![expected])
        );
    }

    #[test]
    fn real_unchecked_transfer_takes_the_mint_from_the_balances() {
        let expected = Transfer {
            slot: 843,
            instruction: 0,
            inner: None,
            asset: Asset::Token(MINT),
            source: PAYER_TOKEN_ACCOUNT,
            destination: BOB_TOKEN_ACCOUNT,
            amount: 1_250_000_000,
        };
        assert_eq!(
            extract_transfers(&real_unchecked_transfer_tx()),
            Ok(vec![expected])
        );
    }

    #[test]
    fn real_sol_transfer() {
        let expected = Transfer {
            slot: 831,
            instruction: 0,
            inner: None,
            asset: Asset::Sol,
            source: PAYER,
            destination: BOB,
            amount: 500_000_000,
        };
        assert_eq!(
            extract_transfers(&real_sol_transfer_tx()),
            Ok(vec![expected])
        );
    }

    #[test]
    fn failed_transactions_have_no_transfers() {
        let mut tx = real_sol_transfer_tx();
        tx.succeeded = false;
        assert_eq!(extract_transfers(&tx), Ok(vec![]));
        // Even if the instructions would be rejected: a failed transaction is not looked at.
        tx.instructions.push(ix(200, &[], vec![]));
        assert_eq!(extract_transfers(&tx), Ok(vec![]));
    }

    #[test]
    fn inner_transfers_follow_their_parent_in_execution_order() {
        // A swap: top-level SOL transfer, then a swap program whose CPIs move two tokens and
        // some SOL, then a plain token transfer.
        let (maker, taker, pool_a, pool_b, user_a, user_b) =
            ([1; 32], [2; 32], [3; 32], [4; 32], [5; 32], [6; 32]);
        let (mint_a, mint_b) = ([7; 32], [8; 32]);
        let keys = vec![
            maker,
            taker,
            pool_a,
            pool_b,
            user_a,
            user_b,
            SYSTEM_PROGRAM_ID,
            TOKEN_PROGRAM_ID,
            SWAP_PROGRAM,
            mint_a,
            mint_b,
        ];
        let mut tx = simple_tx(
            keys,
            vec![
                ix(6, &[0, 1], sol_transfer_data(5)),
                ix(8, &[0, 4, 5], vec![9]),
                ix(7, &[4, 2, 0], token_transfer_data(42)),
            ],
        );
        tx.inner_instructions = vec![InnerInstructions {
            index: 1,
            instructions: vec![
                ix(7, &[4, 9, 2, 0], checked_transfer_data(100, 6)),
                ix(6, &[1, 0], sol_transfer_data(7)),
                ix(7, &[3, 10, 5, 8], checked_transfer_data(250, 9)),
            ],
        }];
        tx.token_balances = vec![balance(4, mint_a), balance(2, mint_a)];
        let at = |instruction, inner, asset, source, destination, amount| Transfer {
            slot: 100,
            instruction,
            inner,
            asset,
            source,
            destination,
            amount,
        };
        assert_eq!(
            extract_transfers(&tx),
            Ok(vec![
                at(0, None, Asset::Sol, maker, taker, 5),
                at(1, Some(0), Asset::Token(mint_a), user_a, pool_a, 100),
                at(1, Some(1), Asset::Sol, taker, maker, 7),
                at(1, Some(2), Asset::Token(mint_b), pool_b, user_b, 250),
                at(2, None, Asset::Token(mint_a), user_a, pool_a, 42),
            ])
        );
    }

    #[test]
    fn inner_groups_are_matched_by_index_not_by_position() {
        let keys = vec![[1; 32], [2; 32], SYSTEM_PROGRAM_ID, SWAP_PROGRAM];
        let mut tx = simple_tx(keys, vec![ix(3, &[], vec![]), ix(3, &[], vec![])]);
        tx.inner_instructions = vec![
            InnerInstructions {
                index: 1,
                instructions: vec![ix(2, &[0, 1], sol_transfer_data(1))],
            },
            InnerInstructions {
                index: 0,
                instructions: vec![ix(2, &[1, 0], sol_transfer_data(2))],
            },
            InnerInstructions {
                index: 9,
                instructions: vec![ix(2, &[1, 0], sol_transfer_data(3))],
            },
        ];
        let result = extract_transfers(&tx).unwrap();
        let summary: Vec<(usize, Option<usize>, u64)> = result
            .iter()
            .map(|t| (t.instruction, t.inner, t.amount))
            .collect();
        assert_eq!(summary, [(0, Some(0), 2), (1, Some(0), 1)]);
    }

    #[test]
    fn loaded_addresses_extend_the_key_list_writable_first() {
        // Static keys: payer, token program, system program. Lookup table: two writable keys
        // (indexes 3, 4) and two readonly keys (indexes 5, 6).
        let (w0, w1, r0, r1) = ([10; 32], [11; 32], [12; 32], [13; 32]);
        let mut tx = simple_tx(
            vec![PAYER, TOKEN_PROGRAM_ID, SYSTEM_PROGRAM_ID],
            vec![
                // source = loaded writable 1, mint = loaded readonly 1, destination = writable 0
                ix(1, &[4, 6, 3, 0], checked_transfer_data(77, 6)),
                // System transfer from the payer to the first readonly key
                ix(2, &[0, 5], sol_transfer_data(9)),
            ],
        );
        tx.loaded_writable = vec![w0, w1];
        tx.loaded_readonly = vec![r0, r1];
        let result = extract_transfers(&tx).unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!(
            (result[0].asset, result[0].source, result[0].destination),
            (Asset::Token(r1), w1, w0)
        );
        assert_eq!(
            (result[1].asset, result[1].source, result[1].destination),
            (Asset::Sol, PAYER, r0)
        );
    }

    #[test]
    fn token_2022_transfers_are_decoded_like_token_transfers() {
        let (source, destination, mint) = ([1; 32], [2; 32], [3; 32]);
        let mut tx = simple_tx(
            vec![source, destination, mint, TOKEN_2022_PROGRAM_ID, PAYER],
            vec![
                ix(3, &[0, 2, 1, 4], checked_transfer_data(5, 2)),
                ix(3, &[0, 1, 4], token_transfer_data(6)),
            ],
        );
        tx.token_balances = vec![balance(1, mint)];
        let amounts: Vec<(Asset, u64)> = extract_transfers(&tx)
            .unwrap()
            .iter()
            .map(|t| (t.asset, t.amount))
            .collect();
        assert_eq!(amounts, [(Asset::Token(mint), 5), (Asset::Token(mint), 6)]);
    }

    #[test]
    fn unchecked_transfer_needs_a_mint_from_the_source_or_the_destination() {
        let keys = vec![[1; 32], [2; 32], [3; 32], TOKEN_PROGRAM_ID];
        let mut tx = simple_tx(keys, vec![ix(3, &[0, 1, 2], token_transfer_data(1))]);
        assert_eq!(extract_transfers(&tx), Err(ExtractError::UnknownMint));
        // An unrelated balance does not help.
        tx.token_balances = vec![balance(2, [9; 32])];
        assert_eq!(extract_transfers(&tx), Err(ExtractError::UnknownMint));
        // Only the destination is listed.
        tx.token_balances = vec![balance(2, [9; 32]), balance(1, [8; 32])];
        assert_eq!(
            extract_transfers(&tx).unwrap()[0].asset,
            Asset::Token([8; 32])
        );
        // The source wins over the destination.
        tx.token_balances = vec![balance(1, [8; 32]), balance(0, [7; 32])];
        assert_eq!(
            extract_transfers(&tx).unwrap()[0].asset,
            Asset::Token([7; 32])
        );
    }

    #[test]
    fn malformed_transfer_instructions_are_errors() {
        let keys = vec![
            [1; 32],
            [2; 32],
            [3; 32],
            [4; 32],
            SYSTEM_PROGRAM_ID,
            TOKEN_PROGRAM_ID,
        ];
        let malformed = |program: u8, accounts: &[u8], data: Vec<u8>| {
            let mut tx = simple_tx(keys.clone(), vec![ix(program, accounts, data)]);
            tx.token_balances = vec![balance(0, [9; 32])];
            extract_transfers(&tx)
        };
        let err = Err(ExtractError::MalformedInstruction);
        // System transfer: 11 and 13 bytes, and one account.
        assert_eq!(
            malformed(4, &[0, 1], sol_transfer_data(1)[..11].to_vec()),
            err
        );
        assert_eq!(
            malformed(4, &[0, 1], [sol_transfer_data(1), vec![0]].concat()),
            err
        );
        assert_eq!(malformed(4, &[0], sol_transfer_data(1)), err);
        // Token transfer: 8 and 10 bytes, two accounts.
        assert_eq!(
            malformed(5, &[0, 1, 2], token_transfer_data(1)[..8].to_vec()),
            err
        );
        assert_eq!(
            malformed(5, &[0, 1, 2], [token_transfer_data(1), vec![0]].concat()),
            err
        );
        assert_eq!(malformed(5, &[0, 1], token_transfer_data(1)), err);
        // TransferChecked: 9 and 11 bytes, three accounts.
        assert_eq!(
            malformed(5, &[0, 3, 1, 2], checked_transfer_data(1, 6)[..9].to_vec()),
            err
        );
        assert_eq!(
            malformed(
                5,
                &[0, 3, 1, 2],
                [checked_transfer_data(1, 6), vec![0]].concat()
            ),
            err
        );
        assert_eq!(malformed(5, &[0, 3, 1], checked_transfer_data(1, 6)), err);
        // The well-formed versions are fine.
        assert_eq!(
            malformed(4, &[0, 1], sol_transfer_data(1)).unwrap().len(),
            1
        );
        assert_eq!(
            malformed(5, &[0, 1, 2], token_transfer_data(1))
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            malformed(5, &[0, 3, 1, 2], checked_transfer_data(1, 6))
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn index_errors_and_their_priority() {
        let keys = vec![
            [1; 32],
            [2; 32],
            SYSTEM_PROGRAM_ID,
            TOKEN_PROGRAM_ID,
            SWAP_PROGRAM,
        ];
        let run = |instructions: Vec<Instruction>| {
            extract_transfers(&simple_tx(keys.clone(), instructions))
        };
        let out_of_range = Err(ExtractError::AccountIndexOutOfRange);
        // The program index is checked for every instruction, even one that is not a transfer.
        assert_eq!(run(vec![ix(5, &[], vec![])]), out_of_range);
        assert_eq!(run(vec![ix(255, &[0], vec![1, 2, 3])]), out_of_range);
        // An account index of a transfer that is not in the key list.
        assert_eq!(
            run(vec![ix(2, &[0, 5], sol_transfer_data(1))]),
            out_of_range
        );
        assert_eq!(
            run(vec![ix(3, &[0, 1, 9, 0], checked_transfer_data(1, 0))]),
            out_of_range
        );
        // The authority index of a Token Transfer is never looked up.
        let mut tx = simple_tx(
            keys.clone(),
            vec![ix(3, &[0, 1, 200], token_transfer_data(1))],
        );
        tx.token_balances = vec![balance(0, [9; 32])];
        assert_eq!(extract_transfers(&tx).unwrap().len(), 1);
        // Malformed data wins over an out-of-range index in the same instruction.
        assert_eq!(
            run(vec![ix(2, &[0, 77], vec![2, 0, 0, 0, 1])]),
            Err(ExtractError::MalformedInstruction)
        );
        // An out-of-range index wins over an unknown mint.
        assert_eq!(
            run(vec![ix(3, &[0, 77, 1], token_transfer_data(1))]),
            out_of_range
        );
        // Errors surface in execution order: a bad inner instruction after a good top-level one.
        let mut tx = simple_tx(
            keys.clone(),
            vec![ix(2, &[0, 1], sol_transfer_data(1)), ix(4, &[], vec![])],
        );
        tx.inner_instructions = vec![InnerInstructions {
            index: 1,
            instructions: vec![ix(2, &[0], sol_transfer_data(1))],
        }];
        assert_eq!(
            extract_transfers(&tx),
            Err(ExtractError::MalformedInstruction)
        );
    }

    #[test]
    fn other_instructions_are_not_transfers() {
        let keys = vec![
            [1; 32],
            [2; 32],
            SYSTEM_PROGRAM_ID,
            TOKEN_PROGRAM_ID,
            SWAP_PROGRAM,
        ];
        let instructions = vec![
            // System CreateAccount (tag 0) and TransferWithSeed (tag 11), and 3 stray bytes.
            ix(2, &[0, 1], vec![0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]),
            ix(2, &[0, 1, 1], vec![11, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]),
            ix(2, &[0, 1], vec![2, 0, 0]),
            ix(2, &[], vec![]),
            // Token MintTo (7), Burn (8), InitializeAccount3 (18) and an empty instruction.
            ix(
                3,
                &[0, 1, 0],
                [vec![7], 5u64.to_le_bytes().to_vec()].concat(),
            ),
            ix(
                3,
                &[0, 1, 0],
                [vec![8], 5u64.to_le_bytes().to_vec()].concat(),
            ),
            ix(3, &[0, 1], vec![18; 33]),
            ix(3, &[], vec![]),
            // A program that is not the System or a token program, with transfer-shaped data.
            ix(4, &[0, 1], sol_transfer_data(1)),
            ix(4, &[0, 1, 0], token_transfer_data(1)),
        ];
        let tx = simple_tx(keys, instructions);
        assert_eq!(extract_transfers(&tx), Ok(vec![]));
    }

    #[test]
    fn empty_transaction() {
        let tx = simple_tx(vec![], vec![]);
        assert_eq!(extract_transfers(&tx), Ok(vec![]));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** resolve every instruction against one concatenated key list and decode only the three
layouts that move funds. The walker visits each top-level instruction and then its inner
group, which gives the execution order the indexer wants. Errors are produced by the checks in
the order the statement lists them, so `?` keeps the priority.

**Complexity:** `O(k + n * g)` time for `k` keys, `n` instructions and a scan of the inner
groups per top-level instruction (`g` groups, at most `n`). The mint lookup scans
`token_balances` once per unchecked transfer.

**Rust concepts:**
- [`slice::split_first`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_first)
  and `<[u8; N]>::try_from(&[u8])` (see [arrays](https://doc.rust-lang.org/std/primitive.array.html))
  turn raw bytes into a tag and fixed-size integers without indexing panics.
- `Result<Option<T>, E>` separates "not a transfer" (`Ok(None)`) from "broken input" (`Err`).
  [`Vec::extend`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.extend) accepts an
  `Option` because `Option` implements `IntoIterator`.
- [`Iterator::filter`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.filter) and
  `enumerate` pick the inner groups of one instruction and number the instructions in them.
- Versioned transactions: lookup-table addresses are appended after the static keys, writable
  ones first. Reading only `static_keys` is the most common bug in transfer indexers.

```rust
use crate::solutions::p0823_find_program_address::{Pubkey, pubkey};
use crate::solutions::p0834_associated_token_address::{TOKEN_2022_PROGRAM_ID, TOKEN_PROGRAM_ID};

/// The System program id (32 zero bytes, `11111111111111111111111111111111` in base58).
pub const SYSTEM_PROGRAM_ID: Pubkey = pubkey("11111111111111111111111111111111");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    /// Index of the program id in the full key list.
    pub program_id_index: u8,
    /// Indexes of the accounts in the full key list.
    pub accounts: Vec<u8>,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InnerInstructions {
    /// Index of the top-level instruction that made these CPI calls.
    pub index: u8,
    pub instructions: Vec<Instruction>,
}

/// One entry of `meta.preTokenBalances` or `meta.postTokenBalances`, reduced to what is needed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenBalance {
    /// Index of the token account in the full key list.
    pub account_index: u8,
    pub mint: Pubkey,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub slot: u64,
    /// `true` when `meta.err` is null.
    pub succeeded: bool,
    pub static_keys: Vec<Pubkey>,
    pub loaded_writable: Vec<Pubkey>,
    pub loaded_readonly: Vec<Pubkey>,
    pub instructions: Vec<Instruction>,
    pub inner_instructions: Vec<InnerInstructions>,
    pub token_balances: Vec<TokenBalance>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asset {
    Sol,
    Token(Pubkey),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transfer {
    pub slot: u64,
    /// Index of the top-level instruction.
    pub instruction: usize,
    /// Position inside the inner group, `None` for a top-level instruction.
    pub inner: Option<usize>,
    pub asset: Asset,
    pub source: Pubkey,
    pub destination: Pubkey,
    pub amount: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtractError {
    AccountIndexOutOfRange,
    MalformedInstruction,
    UnknownMint,
}

/// Decodes one instruction. `Ok(None)` means "not a transfer".
fn decode(
    tx: &Transaction,
    keys: &[Pubkey],
    ix: &Instruction,
    position: (usize, Option<usize>),
) -> Result<Option<Transfer>, ExtractError> {
    let key = |index: u8| {
        keys.get(usize::from(index))
            .copied()
            .ok_or(ExtractError::AccountIndexOutOfRange)
    };
    let program = key(ix.program_id_index)?;
    let (instruction, inner) = position;
    let transfer = |asset, source, destination, amount| {
        Ok(Some(Transfer {
            slot: tx.slot,
            instruction,
            inner,
            asset,
            source,
            destination,
            amount,
        }))
    };
    if program == SYSTEM_PROGRAM_ID {
        let Some((tag, rest)) = ix.data.split_first_chunk::<4>() else {
            return Ok(None);
        };
        if u32::from_le_bytes(*tag) != 2 {
            return Ok(None);
        }
        let amount = <[u8; 8]>::try_from(rest).map_err(|_| ExtractError::MalformedInstruction)?;
        let [from, to, ..] = ix.accounts[..] else {
            return Err(ExtractError::MalformedInstruction);
        };
        return transfer(Asset::Sol, key(from)?, key(to)?, u64::from_le_bytes(amount));
    }
    if program != TOKEN_PROGRAM_ID && program != TOKEN_2022_PROGRAM_ID {
        return Ok(None);
    }
    match ix.data.split_first() {
        Some((3, rest)) => {
            let amount =
                <[u8; 8]>::try_from(rest).map_err(|_| ExtractError::MalformedInstruction)?;
            let [source, destination, _authority, ..] = ix.accounts[..] else {
                return Err(ExtractError::MalformedInstruction);
            };
            let (source_key, destination_key) = (key(source)?, key(destination)?);
            let mint = [source, destination]
                .iter()
                .find_map(|&index| tx.token_balances.iter().find(|b| b.account_index == index))
                .ok_or(ExtractError::UnknownMint)?
                .mint;
            transfer(
                Asset::Token(mint),
                source_key,
                destination_key,
                u64::from_le_bytes(amount),
            )
        }
        Some((12, rest)) => {
            let [amount @ .., _decimals] =
                <[u8; 9]>::try_from(rest).map_err(|_| ExtractError::MalformedInstruction)?;
            let [source, mint, destination, _authority, ..] = ix.accounts[..] else {
                return Err(ExtractError::MalformedInstruction);
            };
            transfer(
                Asset::Token(key(mint)?),
                key(source)?,
                key(destination)?,
                u64::from_le_bytes(amount),
            )
        }
        _ => Ok(None),
    }
}

pub fn extract_transfers(tx: &Transaction) -> Result<Vec<Transfer>, ExtractError> {
    if !tx.succeeded {
        return Ok(Vec::new());
    }
    let keys = [
        tx.static_keys.as_slice(),
        tx.loaded_writable.as_slice(),
        tx.loaded_readonly.as_slice(),
    ]
    .concat();
    let mut transfers = Vec::new();
    for (i, ix) in tx.instructions.iter().enumerate() {
        transfers.extend(decode(tx, &keys, ix, (i, None))?);
        let groups = tx
            .inner_instructions
            .iter()
            .filter(|group| usize::from(group.index) == i);
        for group in groups {
            for (j, inner) in group.instructions.iter().enumerate() {
                transfers.extend(decode(tx, &keys, inner, (i, Some(j)))?);
            }
        }
    }
    Ok(transfers)
}
```

Full tested solution: [`src/solutions/p0837_token_transfers_from_tx.rs`](../src/solutions/p0837_token_transfers_from_tx.rs)

</details>
