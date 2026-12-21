# Problem 1144: Decode Program Accounts With Kit Struct Codecs and Filter Them

- **Difficulty:** Medium
- **Topics:** account layout, Anchor account discriminator, `@solana/kit` struct codecs, owner and size checks, `getProgramAccounts` filters (`dataSize`, `memcmp`), base58, LiteSVM
- **Source:** Original · [Anchor: IDL and discriminators](https://www.anchor-lang.com/docs/basics/idl), [@solana/kit codecs](https://github.com/anza-xyz/kit/tree/main/packages/codecs), [Kit: getProgramAccounts types](https://github.com/anza-xyz/kit/blob/main/packages/rpc-api/src/getProgramAccounts.ts)

## Real-world context

**From job descriptions:** the Solana Foundation's program engineer opening lists indexers next to Anchor, PDAs, SPL and oracles
([Solana Program Engineer: Solana Foundation](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

Dashboards, indexers and bots read program accounts straight from an RPC node: they ask for all accounts of one
program that match a size and a few byte patterns, then decode what comes back. The two classic bugs are decoding an
account that another program owns, and decoding an account of a different type that happens to have the same size.

## Problem

The `Stream` account of the payment stream program of problem 1134 is 146 bytes (all integers little-endian, an
`Address` is its 32 raw bytes, `canceled` is one byte that is 0 or 1):

```text
offset  size  field
     0     8  discriminator = [166, 224, 59, 4, 202, 10, 186, 83]   (first 8 bytes of sha256("account:Stream"))
     8    32  sender
    40    32  recipient
    72    32  mint
   104     8  id (u64)
   112     8  deposit (u64)
   120     8  withdrawn (u64)
   128     8  startTime (i64)
   136     8  endTime (i64)
   144     1  canceled (0 or 1)
   145     1  bump (u8)
```

Build `anchor/solutions/p1134_payment_stream_program` first (run `cargo build-sbf --manifest-path
solutions/p1134_payment_stream_program/Cargo.toml` inside `anchor/`); the tests create real streams in LiteSVM with
`anchor/target/deploy/p1134_payment_stream_program.so`. Write:

- `getStreamDecoder()` returns a Kit struct decoder of fixed size 146 whose result has the ten fields after the
  discriminator (`StreamFields`); the 8 discriminator bytes are skipped, not returned.
- `decodeStream(account)` takes a Kit `EncodedAccount` and returns the `Stream` (the fields plus the account's
  `address`). It throws `NotAStream` with `reason` `"owner"` if `account.programAddress` is not
  `STREAM_PROGRAM_ADDRESS`, else `"size"` if the data is not exactly 146 bytes long, else `"discriminator"` if the first
  8 bytes are not `STREAM_DISCRIMINATOR` (checked in this order).
- `selectStreams(accounts, filter)` decodes every account of the list that `decodeStream` accepts and silently skips the
  others. It keeps the streams that match every field present in the `StreamFilter` (`sender`, `recipient`, `mint`,
  `canceled`; a field that is `undefined` is not a condition, `canceled: false` is one), and returns them sorted by
  `id` ascending, ties broken by `address` compared with `<`.
- `streamRpcFilters(filter)` returns the filters of a `getProgramAccounts` call that selects the same streams on the
  node: first `{ dataSize: 146n }`, then one `{ memcmp: { offset, bytes, encoding: "base58" } }` for each field
  present, in the order `sender` (offset 8), `recipient` (40), `mint` (72), `canceled` (144). Offsets are `bigint`; the
  `bytes` of an address filter are the address itself (an `Address` is the base58 text of its 32 bytes) and the `bytes`
  of `canceled` are the base58 text of the single byte 1 or 0. A node accepts at most 4 filters: if more would be
  needed, throw `TooManyFilters`.

The types, the error classes and the constants are given.

## Examples

```text
decodeStream(account of a real stream)            -> { address, sender, recipient, mint, id: 1n, deposit: 1_000_000n,
                                                       withdrawn: 0n, startTime: 1_000n, endTime: 2_000n, canceled: false, bump }
decodeStream(same bytes, owned by the System program) -> NotAStream, reason "owner"
decodeStream(145 bytes)                           -> NotAStream, reason "size"
decodeStream(146 bytes starting with another tag) -> NotAStream, reason "discriminator"
streamRpcFilters({})                              -> [{ dataSize: 146n }]
streamRpcFilters({ recipient: bob, canceled: false })
  -> [{ dataSize: 146n },
      { memcmp: { offset: 40n, bytes: bob, encoding: "base58" } },
      { memcmp: { offset: 144n, bytes: "1", encoding: "base58" } }]
```

## Constraints

- Amounts and timestamps are `bigint`, so a `u64` above 2^53 decodes exactly and an `i64` can be negative.
- `selectStreams` does not mutate its input. Accounts may come from any program; only streams are returned.

## Hints

1. `getStructDecoder([["sender", getAddressDecoder()], ["id", getU64Decoder()], ...])` decodes fields in order;
   `getBooleanDecoder()` reads one byte and `getU8Decoder()` a `number`.
2. `padLeftDecoder(decoder, 8)` skips 8 bytes before decoding, and keeps the decoder fixed-size.
3. `getBase58Decoder().decode(Uint8Array.of(1))` turns bytes into the base58 text that RPC `memcmp` expects.

## Starter code

Write your code in [`ts/src/practice/p1144_kit_decode_program_accounts.ts`](../ts/src/practice/p1144_kit_decode_program_accounts.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1144_kit_decode_program_accounts.ts
```

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { FailedTransactionMetadata, LiteSVM, TransactionMetadata } from "litesvm";
import {
  AccountRole,
  appendTransactionMessageInstructions,
  createTransactionMessage,
  generateKeyPairSigner,
  getAddressDecoder,
  getAddressEncoder,
  getBase58Decoder,
  getBase58Encoder,
  getBooleanDecoder,
  getI64Decoder,
  getProgramDerivedAddress,
  getStructDecoder,
  getU64Decoder,
  getU64Encoder,
  getU8Decoder,
  lamports,
  padLeftDecoder,
  pipe,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signTransactionMessageWithSigners,
  type Address,
  type Base58EncodedBytes,
  type EncodedAccount,
  type FixedSizeDecoder,
  type GetProgramAccountsDatasizeFilter,
  type GetProgramAccountsMemcmpFilter,
  type Instruction,
  type InstructionWithSigners,
  type TransactionSigner,
} from "@solana/kit";
import { getCreateAccountInstruction, SYSTEM_PROGRAM_ADDRESS } from "@solana-program/system";
import {
  findAssociatedTokenPda,
  getCreateAssociatedTokenInstruction,
  getInitializeMint2Instruction,
  getMintSize,
  getMintToInstruction,
  TOKEN_PROGRAM_ADDRESS,
} from "@solana-program/token";

export const STREAM_PROGRAM_ADDRESS = "BQt1Kw6LEKogfebsciAKybTJzikDWSPcjGuTaF9KbURM" as Address;
export const STREAM_ACCOUNT_SIZE = 146;
export const STREAM_DISCRIMINATOR = Uint8Array.of(166, 224, 59, 4, 202, 10, 186, 83);

export type StreamFields = {
  sender: Address;
  recipient: Address;
  mint: Address;
  id: bigint;
  deposit: bigint;
  withdrawn: bigint;
  startTime: bigint;
  endTime: bigint;
  canceled: boolean;
  bump: number;
};
export type Stream = StreamFields & { address: Address };
export type StreamFilter = { sender?: Address; recipient?: Address; mint?: Address; canceled?: boolean };
export type RpcFilter = GetProgramAccountsDatasizeFilter | GetProgramAccountsMemcmpFilter;

export class NotAStream extends Error {
  readonly reason: "owner" | "size" | "discriminator";
  constructor(reason: "owner" | "size" | "discriminator") {
    super(`not a stream account: wrong ${reason}`);
    this.reason = reason;
  }
}

export class TooManyFilters extends Error {
  readonly count: number;
  constructor(count: number) {
    super(`${count} filters were needed, a node accepts at most 4`);
    this.count = count;
  }
}

export function getStreamDecoder(): FixedSizeDecoder<StreamFields> {
  throw new Error("Write your solution here");
}

export function decodeStream(account: EncodedAccount): Stream {
  throw new Error("Write your solution here");
}

export function selectStreams(accounts: readonly EncodedAccount[], filter: StreamFilter = {}): Stream[] {
  throw new Error("Write your solution here");
}

export function streamRpcFilters(filter: StreamFilter): RpcFilter[] {
  throw new Error("Write your solution here");
}

// ---- test support (given) ----

type Signable = Instruction & InstructionWithSigners;
type AccountMetas = NonNullable<InstructionWithSigners["accounts"]>;

const CREATE_STREAM_TAG = Uint8Array.of(71, 188, 111, 127, 108, 40, 229, 158);
const WITHDRAW_TAG = Uint8Array.of(183, 18, 70, 156, 148, 109, 161, 34);
const CANCEL_TAG = Uint8Array.of(232, 219, 223, 41, 219, 236, 220, 190);

async function send(svm: LiteSVM, payer: TransactionSigner, instructions: Signable[]): Promise<TransactionMetadata | FailedTransactionMetadata> {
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

async function mustSend(svm: LiteSVM, payer: TransactionSigner, instructions: Signable[]): Promise<void> {
  const result = await send(svm, payer, instructions);
  assert.ok(result instanceof TransactionMetadata, `transaction failed: ${String(result)}`);
}

function setTime(svm: LiteSVM, unixTimestamp: bigint): void {
  const clock = svm.getClock();
  clock.unixTimestamp = unixTimestamp;
  svm.setClock(clock);
}

async function streamAddress(sender: Address, id: bigint): Promise<Address> {
  const [stream] = await getProgramDerivedAddress({
    programAddress: STREAM_PROGRAM_ADDRESS,
    seeds: ["stream", getAddressEncoder().encode(sender), getU64Encoder().encode(id)],
  });
  return stream;
}

type Wallet = { signer: TransactionSigner; tokens: Map<Address, Address> };

/** Wallets, mints and token accounts of the scenario; `admin` pays for setup and is the authority of both mints. */
async function scenario() {
  const svm = new LiteSVM();
  svm.addProgramFromFile(STREAM_PROGRAM_ADDRESS, new URL("../../../anchor/target/deploy/p1134_payment_stream_program.so", import.meta.url).pathname);
  const admin = await generateKeyPairSigner();
  svm.airdrop(admin.address, lamports(10_000_000_000n));
  const wallet = async (): Promise<Wallet> => {
    const signer = await generateKeyPairSigner();
    svm.airdrop(signer.address, lamports(1_000_000_000n));
    return { signer, tokens: new Map() };
  };
  const [alice, carol, bob, dave] = [await wallet(), await wallet(), await wallet(), await wallet()];
  const mints: Address[] = [];
  const space = BigInt(getMintSize());
  for (let i = 0; i < 2; i++) {
    const mint = await generateKeyPairSigner();
    await mustSend(svm, admin, [
      getCreateAccountInstruction({ payer: admin, newAccount: mint, lamports: svm.minimumBalanceForRentExemption(space), space, programAddress: TOKEN_PROGRAM_ADDRESS }),
      getInitializeMint2Instruction({ mint: mint.address, decimals: 6, mintAuthority: admin.address }),
    ]);
    mints.push(mint.address);
  }
  const [mintA, mintB] = mints;
  for (const [w, mint] of [[alice, mintA], [alice, mintB], [carol, mintB], [bob, mintA], [bob, mintB], [dave, mintA]] as const) {
    const [ata] = await findAssociatedTokenPda({ owner: w.signer.address, mint, tokenProgram: TOKEN_PROGRAM_ADDRESS });
    w.tokens.set(mint, ata);
    await mustSend(svm, admin, [getCreateAssociatedTokenInstruction({ payer: admin, ata, owner: w.signer.address, mint })]);
    await mustSend(svm, admin, [getMintToInstruction({ mint, token: ata, mintAuthority: admin, amount: 10_000_000n })]);
  }
  setTime(svm, 500n);
  return { svm, admin, alice, carol, bob, dave, mintA, mintB };
}
type Scenario = Awaited<ReturnType<typeof scenario>>;

async function createStream(s: Scenario, from: Wallet, to: Wallet, mint: Address, id: bigint, deposit: bigint, startTime: bigint, endTime: bigint): Promise<void> {
  const stream = await streamAddress(from.signer.address, id);
  const [vault] = await getProgramDerivedAddress({ programAddress: STREAM_PROGRAM_ADDRESS, seeds: ["vault", getAddressEncoder().encode(stream)] });
  const data = Buffer.alloc(40);
  data.set(CREATE_STREAM_TAG);
  data.writeBigUInt64LE(id, 8);
  data.writeBigUInt64LE(deposit, 16);
  data.writeBigInt64LE(startTime, 24);
  data.writeBigInt64LE(endTime, 32);
  const accounts: AccountMetas = [
    { address: from.signer.address, role: AccountRole.WRITABLE_SIGNER, signer: from.signer },
    { address: to.signer.address, role: AccountRole.READONLY },
    { address: mint, role: AccountRole.READONLY },
    { address: from.tokens.get(mint)!, role: AccountRole.WRITABLE },
    { address: stream, role: AccountRole.WRITABLE },
    { address: vault, role: AccountRole.WRITABLE },
    { address: TOKEN_PROGRAM_ADDRESS, role: AccountRole.READONLY },
    { address: SYSTEM_PROGRAM_ADDRESS, role: AccountRole.READONLY },
  ];
  await mustSend(s.svm, from.signer, [{ programAddress: STREAM_PROGRAM_ADDRESS, accounts, data }]);
}

async function withdraw(s: Scenario, from: Wallet, to: Wallet, mint: Address, id: bigint, amount: bigint): Promise<void> {
  const stream = await streamAddress(from.signer.address, id);
  const [vault] = await getProgramDerivedAddress({ programAddress: STREAM_PROGRAM_ADDRESS, seeds: ["vault", getAddressEncoder().encode(stream)] });
  const data = Buffer.alloc(16);
  data.set(WITHDRAW_TAG);
  data.writeBigUInt64LE(amount, 8);
  const accounts: AccountMetas = [
    { address: to.signer.address, role: AccountRole.READONLY_SIGNER, signer: to.signer },
    { address: stream, role: AccountRole.WRITABLE },
    { address: mint, role: AccountRole.READONLY },
    { address: vault, role: AccountRole.WRITABLE },
    { address: to.tokens.get(mint)!, role: AccountRole.WRITABLE },
    { address: TOKEN_PROGRAM_ADDRESS, role: AccountRole.READONLY },
  ];
  await mustSend(s.svm, to.signer, [{ programAddress: STREAM_PROGRAM_ADDRESS, accounts, data }]);
}

async function cancel(s: Scenario, from: Wallet, to: Wallet, mint: Address, id: bigint): Promise<void> {
  const stream = await streamAddress(from.signer.address, id);
  const [vault] = await getProgramDerivedAddress({ programAddress: STREAM_PROGRAM_ADDRESS, seeds: ["vault", getAddressEncoder().encode(stream)] });
  const accounts: AccountMetas = [
    { address: from.signer.address, role: AccountRole.READONLY_SIGNER, signer: from.signer },
    { address: stream, role: AccountRole.WRITABLE },
    { address: mint, role: AccountRole.READONLY },
    { address: vault, role: AccountRole.WRITABLE },
    { address: from.tokens.get(mint)!, role: AccountRole.WRITABLE },
    { address: to.tokens.get(mint)!, role: AccountRole.WRITABLE },
    { address: TOKEN_PROGRAM_ADDRESS, role: AccountRole.READONLY },
  ];
  await mustSend(s.svm, from.signer, [{ programAddress: STREAM_PROGRAM_ADDRESS, accounts, data: CANCEL_TAG }]);
}

/**
 * Four real streams: alice -> bob (mint A, id 1), alice -> dave (mint A, id 2, canceled at t = 1_500),
 * carol -> bob (mint B, id 1) and alice -> bob (mint B, id 3). Bob withdrew 100_000 from the first one.
 */
async function populated() {
  const s = await scenario();
  await createStream(s, s.alice, s.bob, s.mintA, 1n, 1_000_000n, 1_000n, 2_000n);
  await createStream(s, s.alice, s.dave, s.mintA, 2n, 2_000_000n, 1_500n, 3_000n);
  await createStream(s, s.carol, s.bob, s.mintB, 1n, 500_000n, 0n, 100n);
  await createStream(s, s.alice, s.bob, s.mintB, 3n, 300_000n, 100n, 200n);
  setTime(s.svm, 1_500n);
  await withdraw(s, s.alice, s.bob, s.mintA, 1n, 100_000n);
  await cancel(s, s.alice, s.dave, s.mintA, 2n);
  return s;
}

function plant(svm: LiteSVM, address: Address, programAddress: Address, data: Uint8Array): EncodedAccount {
  const account: EncodedAccount = { address, data, executable: false, lamports: lamports(svm.minimumBalanceForRentExemption(BigInt(data.length))), programAddress, space: BigInt(data.length) };
  svm.setAccount(account);
  return account;
}

function rawStream(fields: Omit<StreamFields, "sender" | "recipient" | "mint"> & { sender: Uint8Array; recipient: Uint8Array; mint: Uint8Array }): Uint8Array {
  const data = Buffer.alloc(146);
  data.set(STREAM_DISCRIMINATOR, 0);
  data.set(fields.sender, 8);
  data.set(fields.recipient, 40);
  data.set(fields.mint, 72);
  data.writeBigUInt64LE(fields.id, 104);
  data.writeBigUInt64LE(fields.deposit, 112);
  data.writeBigUInt64LE(fields.withdrawn, 120);
  data.writeBigInt64LE(fields.startTime, 128);
  data.writeBigInt64LE(fields.endTime, 136);
  data[144] = fields.canceled ? 1 : 0;
  data[145] = fields.bump;
  return data;
}

/** What a node does with `filters`: every filter must match. */
function matchesRpcFilters(account: EncodedAccount, filters: readonly RpcFilter[]): boolean {
  return filters.every((filter) => {
    if ("dataSize" in filter) {
      return BigInt(account.data.length) === filter.dataSize;
    }
    const expected = getBase58Encoder().encode(filter.memcmp.bytes);
    const offset = Number(filter.memcmp.offset);
    return expected.every((byte, i) => account.data[offset + i] === byte);
  });
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("getStreamDecoder reads the ten fields after the discriminator and keeps u64 exact", () => {
  const decoder = getStreamDecoder();
  assert.equal(decoder.fixedSize, 146);
  const sender = new Uint8Array(32).fill(1);
  const recipient = new Uint8Array(32).fill(2);
  const mint = new Uint8Array(32).fill(3);
  const decoded = decoder.decode(
    rawStream({ sender, recipient, mint, id: 2n ** 64n - 1n, deposit: 2n ** 53n + 1n, withdrawn: 5n, startTime: -86_400n, endTime: 2n ** 62n, canceled: true, bump: 254 }),
  );
  assert.deepEqual(decoded, {
    sender: getAddressDecoder().decode(sender),
    recipient: getAddressDecoder().decode(recipient),
    mint: getAddressDecoder().decode(mint),
    id: 18446744073709551615n,
    deposit: 9007199254740993n,
    withdrawn: 5n,
    startTime: -86400n,
    endTime: 4611686018427387904n,
    canceled: true,
    bump: 254,
  });
});

test("decodeStream reads real accounts created by the program", async () => {
  const s = await populated();
  const first = s.svm.getAccount(await streamAddress(s.alice.signer.address, 1n));
  assert.ok(first.exists);
  const stream = decodeStream(first);
  assert.equal(stream.address, first.address);
  assert.equal(stream.sender, s.alice.signer.address);
  assert.equal(stream.recipient, s.bob.signer.address);
  assert.equal(stream.mint, s.mintA);
  assert.deepEqual([stream.id, stream.deposit, stream.withdrawn, stream.startTime, stream.endTime, stream.canceled], [1n, 1_000_000n, 100_000n, 1_000n, 2_000n, false]);
  const [, bump] = await getProgramDerivedAddress({ programAddress: STREAM_PROGRAM_ADDRESS, seeds: ["stream", getAddressEncoder().encode(s.alice.signer.address), getU64Encoder().encode(1n)] });
  assert.equal(stream.bump, bump);
  const canceled = s.svm.getAccount(await streamAddress(s.alice.signer.address, 2n));
  assert.ok(canceled.exists);
  const receipt = decodeStream(canceled);
  assert.deepEqual([receipt.canceled, receipt.withdrawn, receipt.deposit], [true, 0n, 2_000_000n]);
});

test("decodeStream refuses wrong owner, wrong size and wrong discriminator, in that order", async () => {
  const s = await populated();
  const real = s.svm.getAccount(await streamAddress(s.alice.signer.address, 1n));
  assert.ok(real.exists);
  const reason = (account: EncodedAccount): string | null => {
    try {
      decodeStream(account);
      return null;
    } catch (error) {
      return error instanceof NotAStream ? error.reason : `unexpected ${String(error)}`;
    }
  };
  const elsewhere = (await generateKeyPairSigner()).address;
  assert.equal(reason(real), null);
  assert.equal(reason({ ...real, programAddress: SYSTEM_PROGRAM_ADDRESS }), "owner");
  assert.equal(reason({ ...real, programAddress: TOKEN_PROGRAM_ADDRESS, data: real.data.slice(0, 100) }), "owner", "the owner is checked before anything else");
  assert.equal(reason({ ...real, address: elsewhere, data: real.data.slice(0, 145) }), "size");
  assert.equal(reason({ ...real, data: Uint8Array.of(...real.data, 0) }), "size");
  const other = Uint8Array.from(real.data);
  other.set(Uint8Array.of(1, 2, 3, 4, 5, 6, 7, 8));
  assert.equal(reason({ ...real, data: other }), "discriminator");
  assert.equal(reason({ ...real, programAddress: SYSTEM_PROGRAM_ADDRESS, data: other }), "owner");
});

test("selectStreams skips look-alikes and sorts by id, then address", async () => {
  const s = await populated();
  const fromProgram = s.svm.getProgramAccounts(STREAM_PROGRAM_ADDRESS);
  assert.equal(fromProgram.length, 4);
  const zeros = new Uint8Array(32);
  const good = rawStream({ sender: zeros, recipient: zeros, mint: zeros, id: 9n, deposit: 1n, withdrawn: 0n, startTime: 0n, endTime: 1n, canceled: false, bump: 255 });
  const escrowTag = Uint8Array.from(good);
  escrowTag.set(Uint8Array.of(9, 9, 9, 9, 9, 9, 9, 9));
  const planted = [
    plant(s.svm, (await generateKeyPairSigner()).address, STREAM_PROGRAM_ADDRESS, escrowTag),
    plant(s.svm, (await generateKeyPairSigner()).address, STREAM_PROGRAM_ADDRESS, good.slice(0, 100)),
    plant(s.svm, (await generateKeyPairSigner()).address, SYSTEM_PROGRAM_ADDRESS, good),
    plant(s.svm, (await generateKeyPairSigner()).address, TOKEN_PROGRAM_ADDRESS, good),
  ];
  const input = [...planted, ...fromProgram].reverse();
  const snapshot = input.map((a) => a.address);
  const streams = selectStreams(input, {});
  assert.deepEqual(input.map((a) => a.address), snapshot, "the input is not reordered");
  assert.deepEqual(
    streams.map((x) => x.id),
    [1n, 1n, 2n, 3n],
  );
  const ones = streams.filter((x) => x.id === 1n);
  assert.ok(ones[0].address < ones[1].address, "ties are broken by address");
  assert.deepEqual(selectStreams([], {}), []);
});

test("selectStreams keeps only streams that match every field of the filter", async () => {
  const s = await populated();
  const accounts = s.svm.getProgramAccounts(STREAM_PROGRAM_ADDRESS);
  const ids = (filter: StreamFilter): string[] => selectStreams(accounts, filter).map((x) => `${x.id}`);
  assert.deepEqual(ids({ sender: s.alice.signer.address }), ["1", "2", "3"]);
  assert.deepEqual(ids({ recipient: s.bob.signer.address }), ["1", "1", "3"]);
  assert.deepEqual(ids({ recipient: s.dave.signer.address }), ["2"]);
  assert.deepEqual(ids({ mint: s.mintB }), ["1", "3"]);
  assert.deepEqual(ids({ canceled: true }), ["2"]);
  assert.deepEqual(ids({ canceled: false }), ["1", "1", "3"], "canceled: false is a condition, not 'no condition'");
  assert.deepEqual(ids({ sender: s.alice.signer.address, mint: s.mintA, canceled: false }), ["1"]);
  assert.deepEqual(ids({ sender: s.carol.signer.address, recipient: s.dave.signer.address }), []);
  assert.deepEqual(ids({ recipient: undefined, canceled: undefined }), ["1", "1", "2", "3"], "undefined fields are not conditions");
});

test("streamRpcFilters builds dataSize and memcmp filters at the offsets of the layout", async () => {
  const s = await populated();
  const bob = s.bob.signer.address;
  assert.deepEqual(streamRpcFilters({}), [{ dataSize: 146n }]);
  assert.deepEqual(streamRpcFilters({ recipient: bob, canceled: false }), [
    { dataSize: 146n },
    { memcmp: { offset: 40n, bytes: bob, encoding: "base58" } },
    { memcmp: { offset: 144n, bytes: "1", encoding: "base58" } },
  ]);
  assert.deepEqual(streamRpcFilters({ canceled: true }), [{ dataSize: 146n }, { memcmp: { offset: 144n, bytes: "2", encoding: "base58" } }]);
  assert.deepEqual(streamRpcFilters({ mint: s.mintA, sender: s.alice.signer.address }), [
    { dataSize: 146n },
    { memcmp: { offset: 8n, bytes: s.alice.signer.address, encoding: "base58" } },
    { memcmp: { offset: 72n, bytes: s.mintA, encoding: "base58" } },
  ]);
  const all: StreamFilter = { sender: s.alice.signer.address, recipient: bob, mint: s.mintA, canceled: false };
  assert.throws(() => streamRpcFilters(all), (error: unknown) => error instanceof TooManyFilters && error.count === 5);
  const threeFields: StreamFilter = { sender: s.alice.signer.address, recipient: bob, mint: s.mintA };
  assert.equal(streamRpcFilters(threeFields).length, 4, "dataSize plus three memcmp is the most a node accepts");
});

test("the node-side filters select exactly the streams that selectStreams returns", async () => {
  const s = await populated();
  const accounts = s.svm.getProgramAccounts(STREAM_PROGRAM_ADDRESS);
  const zeros = new Uint8Array(32);
  const decoy = plant(s.svm, (await generateKeyPairSigner()).address, STREAM_PROGRAM_ADDRESS, rawStream({ sender: zeros, recipient: zeros, mint: zeros, id: 1n, deposit: 1n, withdrawn: 0n, startTime: 0n, endTime: 1n, canceled: false, bump: 1 }).slice(0, 145));
  const filters: StreamFilter[] = [
    {},
    { sender: s.alice.signer.address },
    { recipient: s.bob.signer.address },
    { mint: s.mintB },
    { canceled: true },
    { canceled: false },
    { sender: s.alice.signer.address, mint: s.mintA, canceled: false },
    { recipient: s.bob.signer.address, mint: s.mintB, canceled: false },
  ];
  for (const filter of filters) {
    const byNode = [...accounts, decoy].filter((a) => matchesRpcFilters(a, streamRpcFilters(filter))).map((a) => a.address);
    const byClient = selectStreams(accounts, filter).map((x) => x.address);
    assert.deepEqual([...byNode].sort(), [...byClient].sort(), JSON.stringify(filter));
  }
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a program account is only bytes, so a safe reader checks three things before it trusts any field: the owner
(only the program can have written that layout), the length, and the discriminator (two account types of equal size
are told apart only by their first 8 bytes; skipping that check is the type-cosplay bug of the account model). The
same bytes are what the node compares for `getProgramAccounts`: `dataSize` narrows by length and `memcmp` compares
bytes at a fixed offset, so the offsets of the filters must be exactly the offsets of the struct decoder. A program
with several account types of the same size would filter on the discriminator at offset 0 instead of the size.

**TypeScript concepts:**

- Struct codecs list `[name, codec]` pairs in layout order, and `padLeftDecoder` skips bytes
  ([@solana/kit codecs](https://github.com/anza-xyz/kit/tree/main/packages/codecs)).
- A custom `Error` subclass with a typed `reason` (`"owner" | "size" | "discriminator"`) lets callers branch with
  `instanceof` instead of parsing messages.
- Optional fields and `!== undefined`: `canceled: false` is a condition, but `filter.canceled && ...` would skip it.

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { FailedTransactionMetadata, LiteSVM, TransactionMetadata } from "litesvm";
import {
  AccountRole,
  appendTransactionMessageInstructions,
  createTransactionMessage,
  generateKeyPairSigner,
  getAddressDecoder,
  getAddressEncoder,
  getBase58Decoder,
  getBase58Encoder,
  getBooleanDecoder,
  getI64Decoder,
  getProgramDerivedAddress,
  getStructDecoder,
  getU64Decoder,
  getU64Encoder,
  getU8Decoder,
  lamports,
  padLeftDecoder,
  pipe,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signTransactionMessageWithSigners,
  type Address,
  type Base58EncodedBytes,
  type EncodedAccount,
  type FixedSizeDecoder,
  type GetProgramAccountsDatasizeFilter,
  type GetProgramAccountsMemcmpFilter,
  type Instruction,
  type InstructionWithSigners,
  type TransactionSigner,
} from "@solana/kit";
import { getCreateAccountInstruction, SYSTEM_PROGRAM_ADDRESS } from "@solana-program/system";
import {
  findAssociatedTokenPda,
  getCreateAssociatedTokenInstruction,
  getInitializeMint2Instruction,
  getMintSize,
  getMintToInstruction,
  TOKEN_PROGRAM_ADDRESS,
} from "@solana-program/token";

export const STREAM_PROGRAM_ADDRESS = "BQt1Kw6LEKogfebsciAKybTJzikDWSPcjGuTaF9KbURM" as Address;
export const STREAM_ACCOUNT_SIZE = 146;
export const STREAM_DISCRIMINATOR = Uint8Array.of(166, 224, 59, 4, 202, 10, 186, 83);

export type StreamFields = {
  sender: Address;
  recipient: Address;
  mint: Address;
  id: bigint;
  deposit: bigint;
  withdrawn: bigint;
  startTime: bigint;
  endTime: bigint;
  canceled: boolean;
  bump: number;
};
export type Stream = StreamFields & { address: Address };
export type StreamFilter = { sender?: Address; recipient?: Address; mint?: Address; canceled?: boolean };
export type RpcFilter = GetProgramAccountsDatasizeFilter | GetProgramAccountsMemcmpFilter;

export class NotAStream extends Error {
  readonly reason: "owner" | "size" | "discriminator";
  constructor(reason: "owner" | "size" | "discriminator") {
    super(`not a stream account: wrong ${reason}`);
    this.reason = reason;
  }
}

export class TooManyFilters extends Error {
  readonly count: number;
  constructor(count: number) {
    super(`${count} filters were needed, a node accepts at most 4`);
    this.count = count;
  }
}

export function getStreamDecoder(): FixedSizeDecoder<StreamFields> {
  return padLeftDecoder(
    getStructDecoder([
      ["sender", getAddressDecoder()],
      ["recipient", getAddressDecoder()],
      ["mint", getAddressDecoder()],
      ["id", getU64Decoder()],
      ["deposit", getU64Decoder()],
      ["withdrawn", getU64Decoder()],
      ["startTime", getI64Decoder()],
      ["endTime", getI64Decoder()],
      ["canceled", getBooleanDecoder()],
      ["bump", getU8Decoder()],
    ]),
    8,
  );
}

export function decodeStream(account: EncodedAccount): Stream {
  if (account.programAddress !== STREAM_PROGRAM_ADDRESS) {
    throw new NotAStream("owner");
  }
  if (account.data.length !== STREAM_ACCOUNT_SIZE) {
    throw new NotAStream("size");
  }
  if (!STREAM_DISCRIMINATOR.every((byte, i) => account.data[i] === byte)) {
    throw new NotAStream("discriminator");
  }
  return { address: account.address, ...getStreamDecoder().decode(account.data) };
}

export function selectStreams(accounts: readonly EncodedAccount[], filter: StreamFilter = {}): Stream[] {
  const streams: Stream[] = [];
  for (const account of accounts) {
    try {
      streams.push(decodeStream(account));
    } catch (error) {
      if (!(error instanceof NotAStream)) {
        throw error;
      }
    }
  }
  return streams
    .filter(
      (s) =>
        (filter.sender === undefined || s.sender === filter.sender) &&
        (filter.recipient === undefined || s.recipient === filter.recipient) &&
        (filter.mint === undefined || s.mint === filter.mint) &&
        (filter.canceled === undefined || s.canceled === filter.canceled),
    )
    .sort((a, b) => (a.id < b.id ? -1 : a.id > b.id ? 1 : a.address < b.address ? -1 : a.address > b.address ? 1 : 0));
}

export function streamRpcFilters(filter: StreamFilter): RpcFilter[] {
  const filters: RpcFilter[] = [{ dataSize: BigInt(STREAM_ACCOUNT_SIZE) }];
  const memcmp = (offset: number, bytes: string): void => {
    filters.push({ memcmp: { offset: BigInt(offset), bytes: bytes as Base58EncodedBytes, encoding: "base58" } });
  };
  if (filter.sender !== undefined) {
    memcmp(8, filter.sender);
  }
  if (filter.recipient !== undefined) {
    memcmp(40, filter.recipient);
  }
  if (filter.mint !== undefined) {
    memcmp(72, filter.mint);
  }
  if (filter.canceled !== undefined) {
    memcmp(144, getBase58Decoder().decode(Uint8Array.of(filter.canceled ? 1 : 0)));
  }
  if (filters.length > 4) {
    throw new TooManyFilters(filters.length);
  }
  return filters;
}

// ---- test support (given) ----

type Signable = Instruction & InstructionWithSigners;
type AccountMetas = NonNullable<InstructionWithSigners["accounts"]>;

const CREATE_STREAM_TAG = Uint8Array.of(71, 188, 111, 127, 108, 40, 229, 158);
const WITHDRAW_TAG = Uint8Array.of(183, 18, 70, 156, 148, 109, 161, 34);
const CANCEL_TAG = Uint8Array.of(232, 219, 223, 41, 219, 236, 220, 190);

async function send(svm: LiteSVM, payer: TransactionSigner, instructions: Signable[]): Promise<TransactionMetadata | FailedTransactionMetadata> {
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

async function mustSend(svm: LiteSVM, payer: TransactionSigner, instructions: Signable[]): Promise<void> {
  const result = await send(svm, payer, instructions);
  assert.ok(result instanceof TransactionMetadata, `transaction failed: ${String(result)}`);
}

function setTime(svm: LiteSVM, unixTimestamp: bigint): void {
  const clock = svm.getClock();
  clock.unixTimestamp = unixTimestamp;
  svm.setClock(clock);
}

async function streamAddress(sender: Address, id: bigint): Promise<Address> {
  const [stream] = await getProgramDerivedAddress({
    programAddress: STREAM_PROGRAM_ADDRESS,
    seeds: ["stream", getAddressEncoder().encode(sender), getU64Encoder().encode(id)],
  });
  return stream;
}

type Wallet = { signer: TransactionSigner; tokens: Map<Address, Address> };

/** Wallets, mints and token accounts of the scenario; `admin` pays for setup and is the authority of both mints. */
async function scenario() {
  const svm = new LiteSVM();
  svm.addProgramFromFile(STREAM_PROGRAM_ADDRESS, new URL("../../../anchor/target/deploy/p1134_payment_stream_program.so", import.meta.url).pathname);
  const admin = await generateKeyPairSigner();
  svm.airdrop(admin.address, lamports(10_000_000_000n));
  const wallet = async (): Promise<Wallet> => {
    const signer = await generateKeyPairSigner();
    svm.airdrop(signer.address, lamports(1_000_000_000n));
    return { signer, tokens: new Map() };
  };
  const [alice, carol, bob, dave] = [await wallet(), await wallet(), await wallet(), await wallet()];
  const mints: Address[] = [];
  const space = BigInt(getMintSize());
  for (let i = 0; i < 2; i++) {
    const mint = await generateKeyPairSigner();
    await mustSend(svm, admin, [
      getCreateAccountInstruction({ payer: admin, newAccount: mint, lamports: svm.minimumBalanceForRentExemption(space), space, programAddress: TOKEN_PROGRAM_ADDRESS }),
      getInitializeMint2Instruction({ mint: mint.address, decimals: 6, mintAuthority: admin.address }),
    ]);
    mints.push(mint.address);
  }
  const [mintA, mintB] = mints;
  for (const [w, mint] of [[alice, mintA], [alice, mintB], [carol, mintB], [bob, mintA], [bob, mintB], [dave, mintA]] as const) {
    const [ata] = await findAssociatedTokenPda({ owner: w.signer.address, mint, tokenProgram: TOKEN_PROGRAM_ADDRESS });
    w.tokens.set(mint, ata);
    await mustSend(svm, admin, [getCreateAssociatedTokenInstruction({ payer: admin, ata, owner: w.signer.address, mint })]);
    await mustSend(svm, admin, [getMintToInstruction({ mint, token: ata, mintAuthority: admin, amount: 10_000_000n })]);
  }
  setTime(svm, 500n);
  return { svm, admin, alice, carol, bob, dave, mintA, mintB };
}
type Scenario = Awaited<ReturnType<typeof scenario>>;

async function createStream(s: Scenario, from: Wallet, to: Wallet, mint: Address, id: bigint, deposit: bigint, startTime: bigint, endTime: bigint): Promise<void> {
  const stream = await streamAddress(from.signer.address, id);
  const [vault] = await getProgramDerivedAddress({ programAddress: STREAM_PROGRAM_ADDRESS, seeds: ["vault", getAddressEncoder().encode(stream)] });
  const data = Buffer.alloc(40);
  data.set(CREATE_STREAM_TAG);
  data.writeBigUInt64LE(id, 8);
  data.writeBigUInt64LE(deposit, 16);
  data.writeBigInt64LE(startTime, 24);
  data.writeBigInt64LE(endTime, 32);
  const accounts: AccountMetas = [
    { address: from.signer.address, role: AccountRole.WRITABLE_SIGNER, signer: from.signer },
    { address: to.signer.address, role: AccountRole.READONLY },
    { address: mint, role: AccountRole.READONLY },
    { address: from.tokens.get(mint)!, role: AccountRole.WRITABLE },
    { address: stream, role: AccountRole.WRITABLE },
    { address: vault, role: AccountRole.WRITABLE },
    { address: TOKEN_PROGRAM_ADDRESS, role: AccountRole.READONLY },
    { address: SYSTEM_PROGRAM_ADDRESS, role: AccountRole.READONLY },
  ];
  await mustSend(s.svm, from.signer, [{ programAddress: STREAM_PROGRAM_ADDRESS, accounts, data }]);
}

async function withdraw(s: Scenario, from: Wallet, to: Wallet, mint: Address, id: bigint, amount: bigint): Promise<void> {
  const stream = await streamAddress(from.signer.address, id);
  const [vault] = await getProgramDerivedAddress({ programAddress: STREAM_PROGRAM_ADDRESS, seeds: ["vault", getAddressEncoder().encode(stream)] });
  const data = Buffer.alloc(16);
  data.set(WITHDRAW_TAG);
  data.writeBigUInt64LE(amount, 8);
  const accounts: AccountMetas = [
    { address: to.signer.address, role: AccountRole.READONLY_SIGNER, signer: to.signer },
    { address: stream, role: AccountRole.WRITABLE },
    { address: mint, role: AccountRole.READONLY },
    { address: vault, role: AccountRole.WRITABLE },
    { address: to.tokens.get(mint)!, role: AccountRole.WRITABLE },
    { address: TOKEN_PROGRAM_ADDRESS, role: AccountRole.READONLY },
  ];
  await mustSend(s.svm, to.signer, [{ programAddress: STREAM_PROGRAM_ADDRESS, accounts, data }]);
}

async function cancel(s: Scenario, from: Wallet, to: Wallet, mint: Address, id: bigint): Promise<void> {
  const stream = await streamAddress(from.signer.address, id);
  const [vault] = await getProgramDerivedAddress({ programAddress: STREAM_PROGRAM_ADDRESS, seeds: ["vault", getAddressEncoder().encode(stream)] });
  const accounts: AccountMetas = [
    { address: from.signer.address, role: AccountRole.READONLY_SIGNER, signer: from.signer },
    { address: stream, role: AccountRole.WRITABLE },
    { address: mint, role: AccountRole.READONLY },
    { address: vault, role: AccountRole.WRITABLE },
    { address: from.tokens.get(mint)!, role: AccountRole.WRITABLE },
    { address: to.tokens.get(mint)!, role: AccountRole.WRITABLE },
    { address: TOKEN_PROGRAM_ADDRESS, role: AccountRole.READONLY },
  ];
  await mustSend(s.svm, from.signer, [{ programAddress: STREAM_PROGRAM_ADDRESS, accounts, data: CANCEL_TAG }]);
}

/**
 * Four real streams: alice -> bob (mint A, id 1), alice -> dave (mint A, id 2, canceled at t = 1_500),
 * carol -> bob (mint B, id 1) and alice -> bob (mint B, id 3). Bob withdrew 100_000 from the first one.
 */
async function populated() {
  const s = await scenario();
  await createStream(s, s.alice, s.bob, s.mintA, 1n, 1_000_000n, 1_000n, 2_000n);
  await createStream(s, s.alice, s.dave, s.mintA, 2n, 2_000_000n, 1_500n, 3_000n);
  await createStream(s, s.carol, s.bob, s.mintB, 1n, 500_000n, 0n, 100n);
  await createStream(s, s.alice, s.bob, s.mintB, 3n, 300_000n, 100n, 200n);
  setTime(s.svm, 1_500n);
  await withdraw(s, s.alice, s.bob, s.mintA, 1n, 100_000n);
  await cancel(s, s.alice, s.dave, s.mintA, 2n);
  return s;
}

function plant(svm: LiteSVM, address: Address, programAddress: Address, data: Uint8Array): EncodedAccount {
  const account: EncodedAccount = { address, data, executable: false, lamports: lamports(svm.minimumBalanceForRentExemption(BigInt(data.length))), programAddress, space: BigInt(data.length) };
  svm.setAccount(account);
  return account;
}

function rawStream(fields: Omit<StreamFields, "sender" | "recipient" | "mint"> & { sender: Uint8Array; recipient: Uint8Array; mint: Uint8Array }): Uint8Array {
  const data = Buffer.alloc(146);
  data.set(STREAM_DISCRIMINATOR, 0);
  data.set(fields.sender, 8);
  data.set(fields.recipient, 40);
  data.set(fields.mint, 72);
  data.writeBigUInt64LE(fields.id, 104);
  data.writeBigUInt64LE(fields.deposit, 112);
  data.writeBigUInt64LE(fields.withdrawn, 120);
  data.writeBigInt64LE(fields.startTime, 128);
  data.writeBigInt64LE(fields.endTime, 136);
  data[144] = fields.canceled ? 1 : 0;
  data[145] = fields.bump;
  return data;
}

/** What a node does with `filters`: every filter must match. */
function matchesRpcFilters(account: EncodedAccount, filters: readonly RpcFilter[]): boolean {
  return filters.every((filter) => {
    if ("dataSize" in filter) {
      return BigInt(account.data.length) === filter.dataSize;
    }
    const expected = getBase58Encoder().encode(filter.memcmp.bytes);
    const offset = Number(filter.memcmp.offset);
    return expected.every((byte, i) => account.data[offset + i] === byte);
  });
}
```

Full tested solution: [`ts/src/solutions/p1144_kit_decode_program_accounts.ts`](../ts/src/solutions/p1144_kit_decode_program_accounts.ts)

</details>
