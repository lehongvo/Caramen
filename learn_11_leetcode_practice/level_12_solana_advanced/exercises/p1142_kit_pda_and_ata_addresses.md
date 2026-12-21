# Problem 1142: Derive PDAs, Bumps and Associated Token Accounts in TypeScript

- **Difficulty:** Medium
- **Topics:** program derived addresses, seeds, canonical bump, associated token accounts, `@solana/kit` address codecs, Web Crypto SHA-256, LiteSVM
- **Source:** Original · [@solana/kit](https://github.com/anza-xyz/kit), [Anchor: PDAs](https://www.anchor-lang.com/docs/basics/pda), [Associated Token Account program](https://github.com/solana-program/associated-token-account)

## Real-world context

**From job descriptions:** a Solana and Rust blockchain developer posting that lists PDAs next to CPI, authority and signer patterns, account validation and ownership checks
([Djinni: Blockchain Developer Solana/Rust (FuturiX)](https://djinni.co/jobs/829985-blockchain-developer-solana-rust/)).

A wallet, a bot or an indexer written in TypeScript must compute the very same addresses as the program, or its
transactions fail with seed errors and its reads miss the account. A program that accepted any valid bump would accept
several addresses for the same seeds, so client and program must agree on the canonical one.

## Problem

Write the address helpers of a payment stream client. The tests check them against fixed vectors computed with an
independent implementation, and against LiteSVM, where the Associated Token program and the payment stream program of
problem 1134 reject an address that does not match the seeds.

Build `anchor/solutions/p1134_payment_stream_program` first (run `cargo build-sbf --manifest-path
solutions/p1134_payment_stream_program/Cargo.toml` inside `anchor/`); the tests load
`anchor/target/deploy/p1134_payment_stream_program.so`.

- `findAssociatedTokenAddress(owner, mint, tokenProgram)` returns the associated token account of a wallet, as
  Kit's `[address, bump]` tuple: the PDA of the Associated Token program (`ASSOCIATED_TOKEN_PROGRAM_ADDRESS`)
  whose seeds are the three 32-byte addresses `owner`, `tokenProgram`, `mint`, in that order. Use
  `getProgramDerivedAddress`, not `findAssociatedTokenPda`.
- `findStreamAddress(sender, id)` returns the Stream PDA of the payment stream program: seeds are the UTF-8 text
  `stream`, the 32 bytes of `sender` and `id` as 8 little-endian bytes (`id` is a `bigint`).
- `findVaultAddress(stream)` returns the vault PDA of a stream: seeds are the UTF-8 text `vault` and the 32 bytes of
  `stream`.
- `createProgramAddress(programAddress, seeds, bump)` is what the runtime does for one bump. It throws
  `InvalidSeeds` when a seed is longer than 32 bytes or when `seeds.length` is 16 or more (the bump is one more
  seed and a PDA has at most 16). Otherwise it hashes, in this order, the seeds, the single bump byte, the 32 bytes of
  `programAddress` and the ASCII text `ProgramDerivedAddress` with SHA-256. The 32 hash bytes are an address; if
  that address is on the Ed25519 curve it is not a PDA, so return `null`, else return it.
- `isCanonicalBump(programAddress, seeds, bump)` is `true` when `createProgramAddress` gives a PDA for `bump` and
  gives `null` for every larger bump up to 255. The canonical bump is the first one found when counting down from 255,
  and it is the only one a program should accept.

`InvalidSeeds` and the program ids are given.

## Examples

```text
WALLET = 9fYLFVoVqwH37C3dyPi6cpeobfbQ2jtLpN5HgAYDDdkm, USDC = EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v
findAssociatedTokenAddress(WALLET, USDC, Tokenkeg..)  -> ["5DMGH4bkaN4ZYBHrF7DVaNo3bkp5QagP1tfVUjPu7UAY", 255]
the same wallet and mint under the Token-2022 program  -> ["6niM1u9GwNKLrcR2ZWiSMfk9KB2La6UkscrvF4bax7LX", 255]
findStreamAddress(WALLET, 1n)  -> ["H7irCAahetaPsC76czQofBkLAYyvB8e7mqufid7D3x8D", 251]
findVaultAddress("H7irCAahetaPsC76czQofBkLAYyvB8e7mqufid7D3x8D") -> ["4hpE8LmiKMSQj2S61xBHg8SbmdiJmTSG3rzwbzD2479v", 252]
createProgramAddress(program, streamSeeds, 251) -> "H7irCAahetaPsC76czQofBkLAYyvB8e7mqufid7D3x8D"
createProgramAddress(program, streamSeeds, 252) -> null  (the hash is on the curve: not a PDA)
createProgramAddress(program, streamSeeds, 249) -> "DwuXEBWheHDd1vGzpX8zhfS3TqJ63TxbDLBabeCt2WH2"  (valid, but not canonical)
isCanonicalBump(program, streamSeeds, 251) -> true;  isCanonicalBump(program, streamSeeds, 249) -> false
```

## Constraints

- Addresses are Kit `Address` strings, ids are `bigint`; bumps are integers from 0 to 255.
- Hash with `crypto.subtle.digest("SHA-256", ...)` (global in Node and in browsers), no extra packages.

## Hints

1. `getProgramDerivedAddress({ programAddress, seeds })` takes strings as UTF-8 seeds and `Uint8Array`s as raw seeds;
   `getAddressEncoder()` turns an address into its 32 bytes and `getU64Encoder()` turns a `bigint` into 8 little-endian bytes.
2. For `createProgramAddress`, build one `Uint8Array` with `mergeBytes([...])`, hash it, turn the hash into an
   address with `getAddressDecoder().decode(hash)` and test it with `isOffCurveAddress` (off the curve means PDA).
3. `isCanonicalBump` needs at most 255 calls; return early on the first larger bump that is a valid PDA.

## Starter code

Write your code in [`ts/src/practice/p1142_kit_pda_and_ata_addresses.ts`](../ts/src/practice/p1142_kit_pda_and_ata_addresses.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1142_kit_pda_and_ata_addresses.ts
```

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { LiteSVM, TransactionMetadata, FailedTransactionMetadata } from "litesvm";
import {
  AccountRole,
  appendTransactionMessageInstructions,
  createTransactionMessage,
  generateKeyPairSigner,
  getAddressDecoder,
  getAddressEncoder,
  getProgramDerivedAddress,
  getU64Encoder,
  isOffCurveAddress,
  lamports,
  mergeBytes,
  pipe,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signTransactionMessageWithSigners,
  type Address,
  type Instruction,
  type InstructionWithSigners,
  type ProgramDerivedAddress,
  type TransactionSigner,
} from "@solana/kit";
import { getCreateAccountInstruction, SYSTEM_PROGRAM_ADDRESS } from "@solana-program/system";
import {
  ASSOCIATED_TOKEN_PROGRAM_ADDRESS,
  findAssociatedTokenPda,
  getCreateAssociatedTokenInstruction,
  getInitializeMint2Instruction,
  getMintSize,
  getMintToInstruction,
  TOKEN_PROGRAM_ADDRESS,
} from "@solana-program/token";

export const STREAM_PROGRAM_ADDRESS = "BQt1Kw6LEKogfebsciAKybTJzikDWSPcjGuTaF9KbURM" as Address;
export const TOKEN_2022_PROGRAM_ADDRESS = "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb" as Address;

export class InvalidSeeds extends Error {
  constructor(reason: string) {
    super(`invalid seeds: ${reason}`);
  }
}

export async function findAssociatedTokenAddress(owner: Address, mint: Address, tokenProgram: Address): Promise<ProgramDerivedAddress> {
  throw new Error("Write your solution here");
}

export async function findStreamAddress(sender: Address, id: bigint): Promise<ProgramDerivedAddress> {
  throw new Error("Write your solution here");
}

export async function findVaultAddress(stream: Address): Promise<ProgramDerivedAddress> {
  throw new Error("Write your solution here");
}

export async function createProgramAddress(programAddress: Address, seeds: readonly Uint8Array[], bump: number): Promise<Address | null> {
  throw new Error("Write your solution here");
}

export async function isCanonicalBump(programAddress: Address, seeds: readonly Uint8Array[], bump: number): Promise<boolean> {
  throw new Error("Write your solution here");
}

const WALLET = "9fYLFVoVqwH37C3dyPi6cpeobfbQ2jtLpN5HgAYDDdkm" as Address;
const USDC_MINT = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v" as Address;
// The first 8 bytes of sha256("global:create_stream"), the instruction tag of problem 1134.
const CREATE_STREAM_TAG = Uint8Array.of(71, 188, 111, 127, 108, 40, 229, 158);
const STREAM_BUMP_OFFSET = 145;
const TOKEN_AMOUNT_OFFSET = 64;

function streamSeeds(sender: Address, id: bigint): Uint8Array[] {
  return [new TextEncoder().encode("stream"), new Uint8Array(getAddressEncoder().encode(sender)), new Uint8Array(getU64Encoder().encode(id))];
}

async function send(svm: LiteSVM, payer: TransactionSigner, instructions: (Instruction & InstructionWithSigners)[]): Promise<TransactionMetadata | FailedTransactionMetadata> {
  const message = pipe(
    createTransactionMessage({ version: 0 }),
    (m) => setTransactionMessageFeePayerSigner(payer, m),
    (m) => setTransactionMessageLifetimeUsingBlockhash({ blockhash: svm.latestBlockhash(), lastValidBlockHeight: 0n }, m),
    (m) => appendTransactionMessageInstructions(instructions, m),
  );
  const result = svm.sendTransaction(await signTransactionMessageWithSigners(message));
  svm.expireBlockhash();
  return result;
}

async function setup() {
  const svm = new LiteSVM();
  svm.addProgramFromFile(STREAM_PROGRAM_ADDRESS, new URL("../../../anchor/target/deploy/p1134_payment_stream_program.so", import.meta.url).pathname);
  const payer = await generateKeyPairSigner();
  svm.airdrop(payer.address, lamports(10_000_000_000n));
  return { svm, payer };
}

async function createMint(svm: LiteSVM, payer: TransactionSigner, tokenProgram: Address): Promise<Address> {
  const mint = await generateKeyPairSigner();
  const space = BigInt(getMintSize());
  const result = await send(svm, payer, [
    getCreateAccountInstruction({ payer, newAccount: mint, lamports: svm.minimumBalanceForRentExemption(space), space, programAddress: tokenProgram }),
    getInitializeMint2Instruction({ mint: mint.address, decimals: 6, mintAuthority: payer.address }, { programAddress: tokenProgram }),
  ]);
  assert.ok(result instanceof TransactionMetadata, "mint creation failed");
  return mint.address;
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("findAssociatedTokenAddress follows the seed order owner, token program, mint", async () => {
  assert.deepEqual(await findAssociatedTokenAddress(WALLET, USDC_MINT, TOKEN_PROGRAM_ADDRESS), ["5DMGH4bkaN4ZYBHrF7DVaNo3bkp5QagP1tfVUjPu7UAY", 255]);
  assert.deepEqual(await findAssociatedTokenAddress(WALLET, USDC_MINT, TOKEN_2022_PROGRAM_ADDRESS), ["6niM1u9GwNKLrcR2ZWiSMfk9KB2La6UkscrvF4bax7LX", 255]);
  const [reference] = await findAssociatedTokenPda({ owner: WALLET, mint: USDC_MINT, tokenProgram: TOKEN_PROGRAM_ADDRESS });
  assert.equal((await findAssociatedTokenAddress(WALLET, USDC_MINT, TOKEN_PROGRAM_ADDRESS))[0], reference);
  const [swapped] = await findAssociatedTokenAddress(WALLET, TOKEN_PROGRAM_ADDRESS, USDC_MINT);
  assert.equal(swapped, "6S6H7EPjjhiSjxeXxZWXyfmX7EGqvNJ7qUcyFEmKF9Qf", "arguments are (owner, mint, tokenProgram) but the seeds are (owner, tokenProgram, mint)");
});

test("the Associated Token program accepts the derived address and rejects another one", async () => {
  const { svm, payer } = await setup();
  const owner = (await generateKeyPairSigner()).address;
  for (const [tokenProgram, size] of [
    [TOKEN_PROGRAM_ADDRESS, 165],
    [TOKEN_2022_PROGRAM_ADDRESS, 170],
  ] as const) {
    const mint = await createMint(svm, payer, tokenProgram);
    const [ata] = await findAssociatedTokenAddress(owner, mint, tokenProgram);
    const result = await send(svm, payer, [getCreateAssociatedTokenInstruction({ payer, ata, owner, mint, tokenProgram })]);
    assert.ok(result instanceof TransactionMetadata, `creating the account of ${tokenProgram} failed`);
    const account = svm.getAccount(ata);
    assert.ok(account.exists);
    assert.equal(account.programAddress, tokenProgram);
    assert.equal(account.data.length, size, "Token-2022 accounts carry the immutable-owner extension");
  }
  const mint = await createMint(svm, payer, TOKEN_PROGRAM_ADDRESS);
  const [wrong] = await findAssociatedTokenAddress(owner, mint, TOKEN_2022_PROGRAM_ADDRESS);
  const rejected = await send(svm, payer, [getCreateAssociatedTokenInstruction({ payer, ata: wrong, owner, mint, tokenProgram: TOKEN_PROGRAM_ADDRESS })]);
  assert.ok(rejected instanceof FailedTransactionMetadata);
  assert.match(String(rejected.err()), /InvalidSeeds/);
  assert.equal(svm.getAccount(wrong).exists, false);
});

test("stream and vault addresses match the fixed vectors, and the id is little-endian", async () => {
  const expected: [bigint, string, number, string, number][] = [
    [0n, "CHZCEVEoSZDg8s5eDeHGKZdewWe9seBCNdtyqzmWpNhz", 255, "CHZFVkBky1DiSN7ZUrD5YBmppmc22BjT5DR2wS4VegK1", 255],
    [1n, "H7irCAahetaPsC76czQofBkLAYyvB8e7mqufid7D3x8D", 251, "4hpE8LmiKMSQj2S61xBHg8SbmdiJmTSG3rzwbzD2479v", 252],
    [2n, "i1XdbBydUKVqbjBGRGaxcoduBJzmNX6UHJwjbgtD17J", 253, "22hxGLGbH9gTJUpF4rovdPDQX5ZhuR8qeRN7qLpqmVML", 255],
    [256n, "9ZJZuirGc2ZS3u3qPaaQbXQJvjGG5Pbc9wezmRYxAp7", 255, "6H2w8JeZQZyS47ubwK1Sj27gNHiNVFVSju5mKSkQJeQP", 255],
    [18446744073709551615n, "3HjSHaKneLNyXoDs2jfjnY8aDMiZTqnMNKPfCRT5BaD2", 255, "DZbvxcY2EHfiGwDCje412s3ZBUoEqsjJJVLX6Dk6dA8X", 254],
  ];
  for (const [id, stream, streamBump, vault, vaultBump] of expected) {
    const found = await findStreamAddress(WALLET, id);
    assert.deepEqual(found, [stream, streamBump], `stream ${id}`);
    assert.deepEqual(await findVaultAddress(found[0]), [vault, vaultBump], `vault of stream ${id}`);
  }
});

test("the payment stream program accepts the derived addresses and stored the same bump", async () => {
  const { svm, payer } = await setup();
  const recipient = (await generateKeyPairSigner()).address;
  const mint = await createMint(svm, payer, TOKEN_PROGRAM_ADDRESS);
  const [senderToken] = await findAssociatedTokenPda({ owner: payer.address, mint, tokenProgram: TOKEN_PROGRAM_ADDRESS });
  const funded = await send(svm, payer, [
    getCreateAssociatedTokenInstruction({ payer, ata: senderToken, owner: payer.address, mint }),
    getMintToInstruction({ mint, token: senderToken, mintAuthority: payer, amount: 5_000_000n }),
  ]);
  assert.ok(funded instanceof TransactionMetadata);

  const id = 7n;
  const [stream, streamBump] = await findStreamAddress(payer.address, id);
  const [vault] = await findVaultAddress(stream);
  const data = Buffer.alloc(8 + 4 * 8);
  data.set(CREATE_STREAM_TAG);
  data.writeBigUInt64LE(id, 8);
  data.writeBigUInt64LE(1_000_000n, 16);
  data.writeBigInt64LE(1_000n, 24);
  data.writeBigInt64LE(2_000n, 32);
  const accounts: NonNullable<InstructionWithSigners["accounts"]> = [
    { address: payer.address, role: AccountRole.WRITABLE_SIGNER, signer: payer },
    { address: recipient, role: AccountRole.READONLY },
    { address: mint, role: AccountRole.READONLY },
    { address: senderToken, role: AccountRole.WRITABLE },
    { address: stream, role: AccountRole.WRITABLE },
    { address: vault, role: AccountRole.WRITABLE },
    { address: TOKEN_PROGRAM_ADDRESS, role: AccountRole.READONLY },
    { address: SYSTEM_PROGRAM_ADDRESS, role: AccountRole.READONLY },
  ];
  const result = await send(svm, payer, [{ programAddress: STREAM_PROGRAM_ADDRESS, accounts, data }]);
  assert.ok(result instanceof TransactionMetadata, "the program rejected the derived addresses");

  const streamAccount = svm.getAccount(stream);
  assert.ok(streamAccount.exists);
  assert.equal(streamAccount.programAddress, STREAM_PROGRAM_ADDRESS);
  assert.equal(streamAccount.data[STREAM_BUMP_OFFSET], streamBump, "the program stored the canonical bump");
  const vaultAccount = svm.getAccount(vault);
  assert.ok(vaultAccount.exists);
  assert.equal(vaultAccount.programAddress, TOKEN_PROGRAM_ADDRESS);
  assert.equal(new DataView(vaultAccount.data.buffer, vaultAccount.data.byteOffset).getBigUint64(TOKEN_AMOUNT_OFFSET, true), 1_000_000n);
});

test("createProgramAddress finds the canonical bump and shows the other valid bumps", async () => {
  const seeds = streamSeeds(WALLET, 1n);
  assert.equal(await createProgramAddress(STREAM_PROGRAM_ADDRESS, seeds, 251), "H7irCAahetaPsC76czQofBkLAYyvB8e7mqufid7D3x8D");
  for (const larger of [252, 253, 254, 255]) {
    assert.equal(await createProgramAddress(STREAM_PROGRAM_ADDRESS, seeds, larger), null, `bump ${larger} is on the curve`);
  }
  const other = await createProgramAddress(STREAM_PROGRAM_ADDRESS, seeds, 249);
  assert.equal(other, "DwuXEBWheHDd1vGzpX8zhfS3TqJ63TxbDLBabeCt2WH2", "a lower bump can give a second valid address for the same seeds");
  assert.notEqual(other, (await findStreamAddress(WALLET, 1n))[0]);
  assert.equal(await createProgramAddress(STREAM_PROGRAM_ADDRESS, seeds, 250), null);
});

test("createProgramAddress agrees with Kit's getProgramDerivedAddress", async () => {
  const encoder = getAddressEncoder();
  const cases: Uint8Array[][] = [
    [new Uint8Array(encoder.encode(WALLET)), new Uint8Array(encoder.encode(TOKEN_PROGRAM_ADDRESS)), new Uint8Array(encoder.encode(USDC_MINT))],
    [new TextEncoder().encode("vault"), new Uint8Array(32).fill(7)],
    [new Uint8Array(0)],
    [],
  ];
  for (const seeds of cases) {
    const [expected, bump] = await getProgramDerivedAddress({ programAddress: ASSOCIATED_TOKEN_PROGRAM_ADDRESS, seeds });
    assert.equal(await createProgramAddress(ASSOCIATED_TOKEN_PROGRAM_ADDRESS, seeds, bump), expected);
  }
});

test("createProgramAddress rejects seeds the runtime would reject", async () => {
  const program = STREAM_PROGRAM_ADDRESS;
  await assert.rejects(createProgramAddress(program, [new Uint8Array(33)], 255), InvalidSeeds);
  await assert.rejects(createProgramAddress(program, Array.from({ length: 16 }, () => new Uint8Array([1])), 255), InvalidSeeds);
  await assert.doesNotReject(createProgramAddress(program, [new Uint8Array(32)], 255), "a seed of exactly 32 bytes is allowed");
  await assert.doesNotReject(createProgramAddress(program, Array.from({ length: 15 }, () => new Uint8Array([1])), 255));
});

test("isCanonicalBump accepts only the first valid bump counting down from 255", async () => {
  const seeds = streamSeeds(WALLET, 1n);
  assert.equal(await isCanonicalBump(STREAM_PROGRAM_ADDRESS, seeds, 251), true);
  assert.equal(await isCanonicalBump(STREAM_PROGRAM_ADDRESS, seeds, 249), false, "valid address but a larger bump also works");
  assert.equal(await isCanonicalBump(STREAM_PROGRAM_ADDRESS, seeds, 255), false, "on the curve: not a PDA at all");
  const [, bump] = await findStreamAddress(WALLET, 2n);
  assert.equal(await isCanonicalBump(STREAM_PROGRAM_ADDRESS, streamSeeds(WALLET, 2n), bump), true);
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a PDA is a hash that happens to fall off the Ed25519 curve, so nobody holds a private key for it. The runtime
tries bump 255, then 254, and so on, and keeps the first hash that is off the curve; that is the canonical bump.
Roughly every second bump is valid, so a program that accepts any bump would accept several addresses for the same
seeds. Clients derive with the same function, store or read the canonical bump, and an associated token account is just
a PDA of the Associated Token program whose seeds are the wallet, the token program and the mint (so the same wallet and
mint give different accounts under Token and Token-2022).

**TypeScript concepts:**

- Seeds are bytes, not strings: `getAddressEncoder()` and `getU64Encoder()` from
  [@solana/kit](https://github.com/anza-xyz/kit) give the exact layout the program uses
  ([Anchor: PDAs](https://www.anchor-lang.com/docs/basics/pda)).
- `Promise` and `async`/`await` for Web Crypto, which hashes asynchronously.
- Tuples (`readonly [Address, bump]`) as return types, and `null` as an explicit "not valid" result.

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { LiteSVM, TransactionMetadata, FailedTransactionMetadata } from "litesvm";
import {
  AccountRole,
  appendTransactionMessageInstructions,
  createTransactionMessage,
  generateKeyPairSigner,
  getAddressDecoder,
  getAddressEncoder,
  getProgramDerivedAddress,
  getU64Encoder,
  isOffCurveAddress,
  lamports,
  mergeBytes,
  pipe,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signTransactionMessageWithSigners,
  type Address,
  type Instruction,
  type InstructionWithSigners,
  type ProgramDerivedAddress,
  type TransactionSigner,
} from "@solana/kit";
import { getCreateAccountInstruction, SYSTEM_PROGRAM_ADDRESS } from "@solana-program/system";
import {
  ASSOCIATED_TOKEN_PROGRAM_ADDRESS,
  findAssociatedTokenPda,
  getCreateAssociatedTokenInstruction,
  getInitializeMint2Instruction,
  getMintSize,
  getMintToInstruction,
  TOKEN_PROGRAM_ADDRESS,
} from "@solana-program/token";

export const STREAM_PROGRAM_ADDRESS = "BQt1Kw6LEKogfebsciAKybTJzikDWSPcjGuTaF9KbURM" as Address;
export const TOKEN_2022_PROGRAM_ADDRESS = "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb" as Address;

export class InvalidSeeds extends Error {
  constructor(reason: string) {
    super(`invalid seeds: ${reason}`);
  }
}

export async function findAssociatedTokenAddress(owner: Address, mint: Address, tokenProgram: Address): Promise<ProgramDerivedAddress> {
  const encoder = getAddressEncoder();
  return await getProgramDerivedAddress({
    programAddress: ASSOCIATED_TOKEN_PROGRAM_ADDRESS,
    seeds: [encoder.encode(owner), encoder.encode(tokenProgram), encoder.encode(mint)],
  });
}

export async function findStreamAddress(sender: Address, id: bigint): Promise<ProgramDerivedAddress> {
  return await getProgramDerivedAddress({
    programAddress: STREAM_PROGRAM_ADDRESS,
    seeds: ["stream", getAddressEncoder().encode(sender), getU64Encoder().encode(id)],
  });
}

export async function findVaultAddress(stream: Address): Promise<ProgramDerivedAddress> {
  return await getProgramDerivedAddress({
    programAddress: STREAM_PROGRAM_ADDRESS,
    seeds: ["vault", getAddressEncoder().encode(stream)],
  });
}

export async function createProgramAddress(programAddress: Address, seeds: readonly Uint8Array[], bump: number): Promise<Address | null> {
  if (seeds.length >= 16) {
    throw new InvalidSeeds(`${seeds.length} seeds and the bump exceed the limit of 16`);
  }
  if (seeds.some((seed) => seed.length > 32)) {
    throw new InvalidSeeds("a seed is longer than 32 bytes");
  }
  const preimage = mergeBytes([
    ...seeds.map((seed) => new Uint8Array(seed)),
    Uint8Array.of(bump),
    new Uint8Array(getAddressEncoder().encode(programAddress)),
    new TextEncoder().encode("ProgramDerivedAddress"),
  ]);
  const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", new Uint8Array(preimage)));
  const address = getAddressDecoder().decode(hash);
  return isOffCurveAddress(address) ? address : null;
}

export async function isCanonicalBump(programAddress: Address, seeds: readonly Uint8Array[], bump: number): Promise<boolean> {
  if ((await createProgramAddress(programAddress, seeds, bump)) === null) {
    return false;
  }
  for (let larger = bump + 1; larger <= 255; larger++) {
    if ((await createProgramAddress(programAddress, seeds, larger)) !== null) {
      return false;
    }
  }
  return true;
}

const WALLET = "9fYLFVoVqwH37C3dyPi6cpeobfbQ2jtLpN5HgAYDDdkm" as Address;
const USDC_MINT = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v" as Address;
// The first 8 bytes of sha256("global:create_stream"), the instruction tag of problem 1134.
const CREATE_STREAM_TAG = Uint8Array.of(71, 188, 111, 127, 108, 40, 229, 158);
const STREAM_BUMP_OFFSET = 145;
const TOKEN_AMOUNT_OFFSET = 64;

function streamSeeds(sender: Address, id: bigint): Uint8Array[] {
  return [new TextEncoder().encode("stream"), new Uint8Array(getAddressEncoder().encode(sender)), new Uint8Array(getU64Encoder().encode(id))];
}

async function send(svm: LiteSVM, payer: TransactionSigner, instructions: (Instruction & InstructionWithSigners)[]): Promise<TransactionMetadata | FailedTransactionMetadata> {
  const message = pipe(
    createTransactionMessage({ version: 0 }),
    (m) => setTransactionMessageFeePayerSigner(payer, m),
    (m) => setTransactionMessageLifetimeUsingBlockhash({ blockhash: svm.latestBlockhash(), lastValidBlockHeight: 0n }, m),
    (m) => appendTransactionMessageInstructions(instructions, m),
  );
  const result = svm.sendTransaction(await signTransactionMessageWithSigners(message));
  svm.expireBlockhash();
  return result;
}

async function setup() {
  const svm = new LiteSVM();
  svm.addProgramFromFile(STREAM_PROGRAM_ADDRESS, new URL("../../../anchor/target/deploy/p1134_payment_stream_program.so", import.meta.url).pathname);
  const payer = await generateKeyPairSigner();
  svm.airdrop(payer.address, lamports(10_000_000_000n));
  return { svm, payer };
}

async function createMint(svm: LiteSVM, payer: TransactionSigner, tokenProgram: Address): Promise<Address> {
  const mint = await generateKeyPairSigner();
  const space = BigInt(getMintSize());
  const result = await send(svm, payer, [
    getCreateAccountInstruction({ payer, newAccount: mint, lamports: svm.minimumBalanceForRentExemption(space), space, programAddress: tokenProgram }),
    getInitializeMint2Instruction({ mint: mint.address, decimals: 6, mintAuthority: payer.address }, { programAddress: tokenProgram }),
  ]);
  assert.ok(result instanceof TransactionMetadata, "mint creation failed");
  return mint.address;
}
```

Full tested solution: [`ts/src/solutions/p1142_kit_pda_and_ata_addresses.ts`](../ts/src/solutions/p1142_kit_pda_and_ata_addresses.ts)

</details>
