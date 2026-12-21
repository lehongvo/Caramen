# Problem 1143: Encode an Anchor Instruction by Hand With Kit Codecs

- **Difficulty:** Medium
- **Topics:** Anchor instruction discriminator, SHA-256, Borsh little-endian arguments, `@solana/kit` struct codecs, account metas and roles, instruction dispatch, LiteSVM
- **Source:** Original · [Anchor: IDL and discriminators](https://www.anchor-lang.com/docs/basics/idl), [Borsh specification](https://borsh.io/), [@solana/kit codecs](https://github.com/anza-xyz/kit/tree/main/packages/codecs)

## Real-world context

**From job descriptions:** a Solana developer role at Solstice Labs that lists Anchor, spl-token, borsh and the account model among the skills
([Solana Developer: Solstice Labs](https://jobs.solana.com/companies/solstice-labs/jobs/45680788-solana-developer)).

Generated clients hide the instruction layout, so when one of them is wrong the failure says little about the cause.
Engineers who can encode an Anchor instruction by hand can debug any client, build a thin bot without the full Anchor
stack, and recognise which instruction a transaction carried.

## Problem

Write a client for the payment stream program of problem 1134 that builds instructions byte by byte. Anchor
dispatches on an 8-byte discriminator, the first 8 bytes of SHA-256 over `global:` followed by the instruction's
snake_case name, and the rest of the instruction data is the arguments in Borsh: integers are little-endian and fixed
width, in declaration order, with no padding. Tests send your instructions to the program in LiteSVM.

Build `anchor/solutions/p1134_payment_stream_program` first (run `cargo build-sbf --manifest-path
solutions/p1134_payment_stream_program/Cargo.toml` inside `anchor/`); the tests load
`anchor/target/deploy/p1134_payment_stream_program.so`.

- `getInstructionDiscriminator(name)` returns the 8 bytes for `name`, for example `create_stream`.
- `encodeInstructionData(name, argsEncoder, args)` returns the discriminator followed by `argsEncoder.encode(args)`.
- `getCreateStreamArgsEncoder()` encodes `{ id, deposit, startTime, endTime }` as `u64, u64, i64, i64`;
  `getWithdrawArgsEncoder()` encodes `{ amount }` as `u64`. Both are Kit struct encoders of fixed size.
- `createStreamInstruction(accounts, args)`, `withdrawInstruction(accounts, args)` and `cancelInstruction(accounts)`
  return instructions for the program `STREAM_PROGRAM_ADDRESS`, with the accounts listed below in that order. Signers
  are given as `TransactionSigner` objects (`sender`, `recipient`, `canceler`) and must travel inside the account
  metas (`{ address, role, signer }`), so that `signTransactionMessageWithSigners` signs with them. A signer that is
  also writable uses `AccountRole.WRITABLE_SIGNER`, otherwise `AccountRole.READONLY_SIGNER`.
- `identifyInstruction(data)` returns which of `create_stream`, `withdraw`, `cancel` the instruction data belongs
  to, or `null` if it is shorter than 8 bytes or its first 8 bytes match none of them.

Account order and roles are part of the interface (Anchor matches accounts by position):

```text
create_stream(id, deposit, start_time, end_time)
  1 sender          writable, signer      5 stream          writable
  2 recipient       read-only             6 vault           writable
  3 mint            read-only             7 tokenProgram    read-only
  4 senderToken     writable              8 systemProgram   read-only (the System program)
withdraw(amount)
  1 recipient       signer                4 vault           writable
  2 stream          writable              5 recipientToken  writable
  3 mint            read-only             6 tokenProgram    read-only
cancel()
  1 canceler        signer                5 senderToken     writable
  2 stream          writable              6 recipientToken  writable
  3 mint            read-only             7 tokenProgram    read-only
  4 vault           writable
```

The account and argument types, the program id and the PDA helpers are given.

## Examples

```text
getInstructionDiscriminator("create_stream")   -> [71, 188, 111, 127, 108, 40, 229, 158]
getInstructionDiscriminator("withdraw")        -> [183, 18, 70, 156, 148, 109, 161, 34]
getInstructionDiscriminator("initialize")      -> [175, 175, 109, 31, 13, 152, 155, 237]   (the Anchor docs example)
create_stream data for { id: 1, deposit: 1_000_000, startTime: 1_000, endTime: 2_000 }, in hex:
  47bc6f7f6c28e59e 0100000000000000 40420f0000000000 e803000000000000 d007000000000000
withdraw data for { amount: 150_000 }:  b712469c946da122 f049020000000000
cancel data:                            e8dbdf29dbecdcbe
identifyInstruction(first 8 bytes of any of these) -> its name;   identifyInstruction([1, 2, 3]) -> null
```

## Constraints

- The instruction name is the Rust function name (`create_stream`), not the camelCase name of the IDL. A discriminator
  made from `createStream` is a valid hash but selects no instruction, so the program fails with
  `InstructionFallbackNotFound` (error 101).
- All amounts, ids and timestamps are `bigint`; `i64` timestamps may be negative.
- Hash with `crypto.subtle.digest("SHA-256", ...)`, no extra packages.

## Hints

1. `new TextEncoder().encode("global:" + name)` gives the bytes to hash; `.slice(0, 8)` keeps the discriminator.
2. `getStructEncoder([["id", getU64Encoder()], ...])` encodes fields in order; `getU64Encoder` and `getI64Encoder`
   are little-endian by default and accept `bigint`.
3. `mergeBytes([discriminator, argumentBytes])` joins the two parts.

## Starter code

Write your code in [`ts/src/practice/p1143_kit_encode_anchor_instruction.ts`](../ts/src/practice/p1143_kit_encode_anchor_instruction.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1143_kit_encode_anchor_instruction.ts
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
  getI64Encoder,
  getProgramDerivedAddress,
  getStructEncoder,
  getU64Encoder,
  lamports,
  mergeBytes,
  pipe,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signTransactionMessageWithSigners,
  type Address,
  type FixedSizeEncoder,
  type Encoder,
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

export const STREAM_INSTRUCTIONS = ["create_stream", "withdraw", "cancel"] as const;
export type StreamInstructionName = (typeof STREAM_INSTRUCTIONS)[number];

export type CreateStreamArgs = { id: bigint; deposit: bigint; startTime: bigint; endTime: bigint };
export type WithdrawArgs = { amount: bigint };

export type CreateStreamAccounts = {
  sender: TransactionSigner;
  recipient: Address;
  mint: Address;
  senderToken: Address;
  stream: Address;
  vault: Address;
  tokenProgram: Address;
};
export type WithdrawAccounts = {
  recipient: TransactionSigner;
  stream: Address;
  mint: Address;
  vault: Address;
  recipientToken: Address;
  tokenProgram: Address;
};
export type CancelAccounts = {
  canceler: TransactionSigner;
  stream: Address;
  mint: Address;
  vault: Address;
  senderToken: Address;
  recipientToken: Address;
  tokenProgram: Address;
};

/** An instruction whose account metas may carry signers. */
export type SignableInstruction = Instruction & InstructionWithSigners;
type AccountMetas = NonNullable<InstructionWithSigners["accounts"]>;

export async function findStreamAddress(sender: Address, id: bigint): Promise<Address> {
  const [address] = await getProgramDerivedAddress({
    programAddress: STREAM_PROGRAM_ADDRESS,
    seeds: ["stream", getAddressEncoder().encode(sender), getU64Encoder().encode(id)],
  });
  return address;
}

export async function findVaultAddress(stream: Address): Promise<Address> {
  const [address] = await getProgramDerivedAddress({ programAddress: STREAM_PROGRAM_ADDRESS, seeds: ["vault", getAddressEncoder().encode(stream)] });
  return address;
}

export async function getInstructionDiscriminator(name: string): Promise<Uint8Array> {
  throw new Error("Write your solution here");
}

export async function encodeInstructionData<T>(name: string, argsEncoder: Encoder<T>, args: T): Promise<Uint8Array> {
  throw new Error("Write your solution here");
}

export function getCreateStreamArgsEncoder(): FixedSizeEncoder<CreateStreamArgs> {
  throw new Error("Write your solution here");
}

export function getWithdrawArgsEncoder(): FixedSizeEncoder<WithdrawArgs> {
  throw new Error("Write your solution here");
}

export async function createStreamInstruction(accounts: CreateStreamAccounts, args: CreateStreamArgs): Promise<SignableInstruction> {
  throw new Error("Write your solution here");
}

export async function withdrawInstruction(accounts: WithdrawAccounts, args: WithdrawArgs): Promise<SignableInstruction> {
  throw new Error("Write your solution here");
}

export async function cancelInstruction(accounts: CancelAccounts): Promise<SignableInstruction> {
  throw new Error("Write your solution here");
}

export async function identifyInstruction(data: Uint8Array): Promise<StreamInstructionName | null> {
  throw new Error("Write your solution here");
}

const SENDER_FUNDS = 10_000_000n;
const TOKEN_AMOUNT_OFFSET = 64;

function hex(bytes: ArrayLike<number>): string {
  return Buffer.from(bytes).toString("hex");
}

async function send(svm: LiteSVM, payer: TransactionSigner, instructions: SignableInstruction[]): Promise<TransactionMetadata | FailedTransactionMetadata> {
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

function customError(result: TransactionMetadata | FailedTransactionMetadata): number | null {
  if (!(result instanceof FailedTransactionMetadata)) {
    return null;
  }
  const match = /InstructionErrorCustom \{ code: (\d+) \}/.exec(String(result.err()));
  return match === null ? null : Number(match[1]);
}

function setTime(svm: LiteSVM, unixTimestamp: bigint): void {
  const clock = svm.getClock();
  clock.unixTimestamp = unixTimestamp;
  svm.setClock(clock);
}

function tokenBalance(svm: LiteSVM, token: Address): bigint {
  const account = svm.getAccount(token);
  assert.ok(account.exists, `token account ${token} does not exist`);
  return new DataView(account.data.buffer, account.data.byteOffset).getBigUint64(TOKEN_AMOUNT_OFFSET, true);
}

/** Alice (sender) holds 10_000_000 base units of a 6-decimals mint, Bob (recipient) holds none; the clock is at 500. */
async function world() {
  const svm = new LiteSVM();
  svm.addProgramFromFile(STREAM_PROGRAM_ADDRESS, new URL("../../../anchor/target/deploy/p1134_payment_stream_program.so", import.meta.url).pathname);
  const sender = await generateKeyPairSigner();
  const recipient = await generateKeyPairSigner();
  svm.airdrop(sender.address, lamports(10_000_000_000n));
  svm.airdrop(recipient.address, lamports(1_000_000_000n));
  const mintKey = await generateKeyPairSigner();
  const mint = mintKey.address;
  const mintSpace = BigInt(getMintSize());
  const [senderToken] = await findAssociatedTokenPda({ owner: sender.address, mint, tokenProgram: TOKEN_PROGRAM_ADDRESS });
  const [recipientToken] = await findAssociatedTokenPda({ owner: recipient.address, mint, tokenProgram: TOKEN_PROGRAM_ADDRESS });
  const setup = await send(svm, sender, [
    getCreateAccountInstruction({ payer: sender, newAccount: mintKey, lamports: svm.minimumBalanceForRentExemption(mintSpace), space: mintSpace, programAddress: TOKEN_PROGRAM_ADDRESS }),
    getInitializeMint2Instruction({ mint, decimals: 6, mintAuthority: sender.address }),
    getCreateAssociatedTokenInstruction({ payer: sender, ata: senderToken, owner: sender.address, mint }),
    getCreateAssociatedTokenInstruction({ payer: sender, ata: recipientToken, owner: recipient.address, mint }),
    getMintToInstruction({ mint, token: senderToken, mintAuthority: sender, amount: SENDER_FUNDS }),
  ]);
  assert.ok(setup instanceof TransactionMetadata, "test setup failed");
  setTime(svm, 500n);
  return { svm, sender, recipient, mint, senderToken, recipientToken };
}
type World = Awaited<ReturnType<typeof world>>;

async function createAccounts(w: World, id: bigint): Promise<CreateStreamAccounts> {
  const stream = await findStreamAddress(w.sender.address, id);
  return {
    sender: w.sender,
    recipient: w.recipient.address,
    mint: w.mint,
    senderToken: w.senderToken,
    stream,
    vault: await findVaultAddress(stream),
    tokenProgram: TOKEN_PROGRAM_ADDRESS,
  };
}

async function createStream(w: World, id: bigint, args: Partial<CreateStreamArgs> = {}): Promise<TransactionMetadata | FailedTransactionMetadata> {
  const ix = await createStreamInstruction(await createAccounts(w, id), { id, deposit: 1_000_000n, startTime: 1_000n, endTime: 2_000n, ...args });
  return send(w.svm, w.sender, [ix]);
}

function withdrawAccounts(w: World, c: CreateStreamAccounts): WithdrawAccounts {
  return { recipient: w.recipient, stream: c.stream, mint: w.mint, vault: c.vault, recipientToken: w.recipientToken, tokenProgram: TOKEN_PROGRAM_ADDRESS };
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("the discriminator is the first 8 bytes of sha256 of global:<name>", async () => {
  assert.deepEqual([...(await getInstructionDiscriminator("create_stream"))], [71, 188, 111, 127, 108, 40, 229, 158]);
  assert.deepEqual([...(await getInstructionDiscriminator("withdraw"))], [183, 18, 70, 156, 148, 109, 161, 34]);
  assert.deepEqual([...(await getInstructionDiscriminator("cancel"))], [232, 219, 223, 41, 219, 236, 220, 190]);
  assert.deepEqual([...(await getInstructionDiscriminator("initialize"))], [175, 175, 109, 31, 13, 152, 155, 237], "the example of the Anchor docs");
  assert.notDeepEqual(await getInstructionDiscriminator("createStream"), await getInstructionDiscriminator("create_stream"));
});

test("arguments are fixed-width little-endian Borsh in declaration order", async () => {
  assert.equal(getCreateStreamArgsEncoder().fixedSize, 32);
  assert.equal(getWithdrawArgsEncoder().fixedSize, 8);
  const create = await encodeInstructionData("create_stream", getCreateStreamArgsEncoder(), { id: 1n, deposit: 1_000_000n, startTime: 1_000n, endTime: 2_000n });
  assert.equal(hex(create), "47bc6f7f6c28e59e010000000000000040420f0000000000e803000000000000d007000000000000");
  const extremes = await encodeInstructionData("create_stream", getCreateStreamArgsEncoder(), {
    id: 2n ** 64n - 1n,
    deposit: 2n ** 64n - 1n,
    startTime: -1n,
    endTime: 2n ** 63n - 1n,
  });
  assert.equal(hex(extremes), "47bc6f7f6c28e59effffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f");
  assert.equal(hex(await encodeInstructionData("withdraw", getWithdrawArgsEncoder(), { amount: 150_000n })), "b712469c946da122f049020000000000");
  assert.equal(hex(await encodeInstructionData("withdraw", getWithdrawArgsEncoder(), { amount: 2n ** 64n - 1n })), "b712469c946da122ffffffffffffffff");
});

test("instructions list the accounts in the order and with the roles of the program", async () => {
  const w = await world();
  const c = await createAccounts(w, 1n);
  const create = await createStreamInstruction(c, { id: 1n, deposit: 5n, startTime: 0n, endTime: 10n });
  assert.equal(create.programAddress, STREAM_PROGRAM_ADDRESS);
  assert.deepEqual(
    create.accounts?.map((a) => [a.address, a.role]),
    [
      [w.sender.address, AccountRole.WRITABLE_SIGNER],
      [w.recipient.address, AccountRole.READONLY],
      [w.mint, AccountRole.READONLY],
      [w.senderToken, AccountRole.WRITABLE],
      [c.stream, AccountRole.WRITABLE],
      [c.vault, AccountRole.WRITABLE],
      [TOKEN_PROGRAM_ADDRESS, AccountRole.READONLY],
      [SYSTEM_PROGRAM_ADDRESS, AccountRole.READONLY],
    ],
  );
  assert.equal(create.accounts?.[0] && "signer" in create.accounts[0] ? create.accounts[0].signer : null, w.sender);
  const withdraw = await withdrawInstruction(withdrawAccounts(w, c), { amount: 5n });
  assert.deepEqual(
    withdraw.accounts?.map((a) => [a.address, a.role]),
    [
      [w.recipient.address, AccountRole.READONLY_SIGNER],
      [c.stream, AccountRole.WRITABLE],
      [w.mint, AccountRole.READONLY],
      [c.vault, AccountRole.WRITABLE],
      [w.recipientToken, AccountRole.WRITABLE],
      [TOKEN_PROGRAM_ADDRESS, AccountRole.READONLY],
    ],
  );
  const cancel = await cancelInstruction({ canceler: w.recipient, stream: c.stream, mint: w.mint, vault: c.vault, senderToken: w.senderToken, recipientToken: w.recipientToken, tokenProgram: TOKEN_PROGRAM_ADDRESS });
  assert.deepEqual(
    cancel.accounts?.map((a) => [a.address, a.role]),
    [
      [w.recipient.address, AccountRole.READONLY_SIGNER],
      [c.stream, AccountRole.WRITABLE],
      [w.mint, AccountRole.READONLY],
      [c.vault, AccountRole.WRITABLE],
      [w.senderToken, AccountRole.WRITABLE],
      [w.recipientToken, AccountRole.WRITABLE],
      [TOKEN_PROGRAM_ADDRESS, AccountRole.READONLY],
    ],
  );
  assert.equal(hex(cancel.data ?? new Uint8Array()), "e8dbdf29dbecdcbe");
});

test("create_stream stores the arguments and locks the deposit in the vault", async () => {
  const w = await world();
  const result = await createStream(w, 7n);
  assert.ok(result instanceof TransactionMetadata, `create_stream failed: ${String(result)}`);
  const c = await createAccounts(w, 7n);
  assert.equal(tokenBalance(w.svm, c.vault), 1_000_000n);
  assert.equal(tokenBalance(w.svm, w.senderToken), SENDER_FUNDS - 1_000_000n);
  const stream = w.svm.getAccount(c.stream);
  assert.ok(stream.exists);
  assert.equal(stream.data.length, 146);
  const view = new DataView(stream.data.buffer, stream.data.byteOffset);
  assert.equal(getAddressDecoder().decode(stream.data, 8), w.sender.address);
  assert.equal(getAddressDecoder().decode(stream.data, 40), w.recipient.address);
  assert.equal(view.getBigUint64(104, true), 7n);
  assert.equal(view.getBigUint64(112, true), 1_000_000n);
  assert.deepEqual([view.getBigInt64(128, true), view.getBigInt64(136, true)], [1_000n, 2_000n]);
});

test("withdraw and cancel move the accrued and the remaining tokens", async () => {
  const w = await world();
  assert.ok((await createStream(w, 1n)) instanceof TransactionMetadata);
  const c = await createAccounts(w, 1n);
  setTime(w.svm, 1_500n);
  const withdraw = await send(w.svm, w.sender, [await withdrawInstruction(withdrawAccounts(w, c), { amount: 100_000n })]);
  assert.ok(withdraw instanceof TransactionMetadata, `withdraw failed: ${String(withdraw)}`);
  assert.equal(tokenBalance(w.svm, w.recipientToken), 100_000n);
  setTime(w.svm, 1_750n);
  const cancel = await send(w.svm, w.sender, [
    await cancelInstruction({ canceler: w.sender, stream: c.stream, mint: w.mint, vault: c.vault, senderToken: w.senderToken, recipientToken: w.recipientToken, tokenProgram: TOKEN_PROGRAM_ADDRESS }),
  ]);
  assert.ok(cancel instanceof TransactionMetadata, `cancel failed: ${String(cancel)}`);
  assert.equal(tokenBalance(w.svm, w.recipientToken), 750_000n, "the recipient earned 750_000 of 1_000_000 by t = 1_750");
  assert.equal(tokenBalance(w.svm, w.senderToken), SENDER_FUNDS - 750_000n);
  assert.equal(tokenBalance(w.svm, c.vault), 0n);
});

test("the program's own errors come back with their numbers", async () => {
  const w = await world();
  assert.equal(customError(await createStream(w, 1n, { deposit: 0n })), 6000, "ZeroDeposit");
  assert.equal(customError(await createStream(w, 2n, { startTime: 2_000n, endTime: 1_000n })), 6001, "InvalidTimeRange");
  assert.ok((await createStream(w, 3n)) instanceof TransactionMetadata);
  const c = await createAccounts(w, 3n);
  setTime(w.svm, 1_250n);
  const tooMuch = await send(w.svm, w.recipient, [await withdrawInstruction(withdrawAccounts(w, c), { amount: 250_001n })]);
  assert.equal(customError(tooMuch), 6003, "ExceedsAvailable: only 250_000 have accrued");
  const stranger = await send(w.svm, w.sender, [await withdrawInstruction({ ...withdrawAccounts(w, c), recipient: w.sender, recipientToken: w.senderToken }, { amount: 1n })]);
  assert.equal(customError(stranger), 6005, "Unauthorized: only the recipient may withdraw");
});

test("a discriminator built from the camelCase name selects no instruction", async () => {
  const w = await world();
  const ix = await createStreamInstruction(await createAccounts(w, 1n), { id: 1n, deposit: 1n, startTime: 0n, endTime: 1n });
  const wrong = { ...ix, data: await encodeInstructionData("createStream", getCreateStreamArgsEncoder(), { id: 1n, deposit: 1n, startTime: 0n, endTime: 1n }) };
  assert.equal(customError(await send(w.svm, w.sender, [wrong])), 101, "InstructionFallbackNotFound");
});

test("identifyInstruction names the instruction from its data", async () => {
  const w = await world();
  const c = await createAccounts(w, 1n);
  const create = await createStreamInstruction(c, { id: 1n, deposit: 1n, startTime: 0n, endTime: 1n });
  const withdraw = await withdrawInstruction(withdrawAccounts(w, c), { amount: 1n });
  const cancel = await cancelInstruction({ canceler: w.sender, stream: c.stream, mint: w.mint, vault: c.vault, senderToken: w.senderToken, recipientToken: w.recipientToken, tokenProgram: TOKEN_PROGRAM_ADDRESS });
  assert.equal(await identifyInstruction(new Uint8Array(create.data ?? [])), "create_stream");
  assert.equal(await identifyInstruction(new Uint8Array(withdraw.data ?? [])), "withdraw");
  assert.equal(await identifyInstruction(new Uint8Array(cancel.data ?? [])), "cancel");
  assert.equal(await identifyInstruction(Uint8Array.of(1, 2, 3)), null);
  assert.equal(await identifyInstruction(new Uint8Array(8)), null);
  assert.equal(await identifyInstruction((await getInstructionDiscriminator("createStream")).slice(0, 7)), null);
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** an Anchor program is a dispatcher: the first 8 bytes select the handler, the Borsh bytes that follow are the
handler's arguments, and the accounts are matched by position, not by name. Everything a generated client does fits in
a hash, a struct codec and a table of account roles. Because the discriminator is the hash of the name, a typo
produces a perfectly well-formed instruction that no handler claims, which is why the error is "fallback not found"
and not a decoding error. Comparing the first 8 bytes of instruction data with the known discriminators is also how
explorers and indexers label the instructions of a transaction.

**TypeScript concepts:**

- Struct codecs compose: `getStructEncoder` over `getU64Encoder` and `getI64Encoder` is Borsh for plain integers
  ([@solana/kit codecs](https://github.com/anza-xyz/kit/tree/main/packages/codecs)).
- A union of string literals (`"create_stream" | "withdraw" | "cancel"`) gives a closed set of names that the compiler checks.
- Account metas with a `signer` field let Kit collect the signers from the instructions
  ([@solana/kit](https://github.com/anza-xyz/kit)).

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
  getI64Encoder,
  getProgramDerivedAddress,
  getStructEncoder,
  getU64Encoder,
  lamports,
  mergeBytes,
  pipe,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signTransactionMessageWithSigners,
  type Address,
  type FixedSizeEncoder,
  type Encoder,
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

export const STREAM_INSTRUCTIONS = ["create_stream", "withdraw", "cancel"] as const;
export type StreamInstructionName = (typeof STREAM_INSTRUCTIONS)[number];

export type CreateStreamArgs = { id: bigint; deposit: bigint; startTime: bigint; endTime: bigint };
export type WithdrawArgs = { amount: bigint };

export type CreateStreamAccounts = {
  sender: TransactionSigner;
  recipient: Address;
  mint: Address;
  senderToken: Address;
  stream: Address;
  vault: Address;
  tokenProgram: Address;
};
export type WithdrawAccounts = {
  recipient: TransactionSigner;
  stream: Address;
  mint: Address;
  vault: Address;
  recipientToken: Address;
  tokenProgram: Address;
};
export type CancelAccounts = {
  canceler: TransactionSigner;
  stream: Address;
  mint: Address;
  vault: Address;
  senderToken: Address;
  recipientToken: Address;
  tokenProgram: Address;
};

/** An instruction whose account metas may carry signers. */
export type SignableInstruction = Instruction & InstructionWithSigners;
type AccountMetas = NonNullable<InstructionWithSigners["accounts"]>;

export async function findStreamAddress(sender: Address, id: bigint): Promise<Address> {
  const [address] = await getProgramDerivedAddress({
    programAddress: STREAM_PROGRAM_ADDRESS,
    seeds: ["stream", getAddressEncoder().encode(sender), getU64Encoder().encode(id)],
  });
  return address;
}

export async function findVaultAddress(stream: Address): Promise<Address> {
  const [address] = await getProgramDerivedAddress({ programAddress: STREAM_PROGRAM_ADDRESS, seeds: ["vault", getAddressEncoder().encode(stream)] });
  return address;
}

export async function getInstructionDiscriminator(name: string): Promise<Uint8Array> {
  const hash = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(`global:${name}`));
  return new Uint8Array(hash).slice(0, 8);
}

export async function encodeInstructionData<T>(name: string, argsEncoder: Encoder<T>, args: T): Promise<Uint8Array> {
  return mergeBytes([await getInstructionDiscriminator(name), new Uint8Array(argsEncoder.encode(args))]);
}

export function getCreateStreamArgsEncoder(): FixedSizeEncoder<CreateStreamArgs> {
  return getStructEncoder([
    ["id", getU64Encoder()],
    ["deposit", getU64Encoder()],
    ["startTime", getI64Encoder()],
    ["endTime", getI64Encoder()],
  ]);
}

export function getWithdrawArgsEncoder(): FixedSizeEncoder<WithdrawArgs> {
  return getStructEncoder([["amount", getU64Encoder()]]);
}

export async function createStreamInstruction(accounts: CreateStreamAccounts, args: CreateStreamArgs): Promise<SignableInstruction> {
  const metas: AccountMetas = [
    { address: accounts.sender.address, role: AccountRole.WRITABLE_SIGNER, signer: accounts.sender },
    { address: accounts.recipient, role: AccountRole.READONLY },
    { address: accounts.mint, role: AccountRole.READONLY },
    { address: accounts.senderToken, role: AccountRole.WRITABLE },
    { address: accounts.stream, role: AccountRole.WRITABLE },
    { address: accounts.vault, role: AccountRole.WRITABLE },
    { address: accounts.tokenProgram, role: AccountRole.READONLY },
    { address: SYSTEM_PROGRAM_ADDRESS, role: AccountRole.READONLY },
  ];
  const data = await encodeInstructionData("create_stream", getCreateStreamArgsEncoder(), args);
  return { programAddress: STREAM_PROGRAM_ADDRESS, accounts: metas, data };
}

export async function withdrawInstruction(accounts: WithdrawAccounts, args: WithdrawArgs): Promise<SignableInstruction> {
  const metas: AccountMetas = [
    { address: accounts.recipient.address, role: AccountRole.READONLY_SIGNER, signer: accounts.recipient },
    { address: accounts.stream, role: AccountRole.WRITABLE },
    { address: accounts.mint, role: AccountRole.READONLY },
    { address: accounts.vault, role: AccountRole.WRITABLE },
    { address: accounts.recipientToken, role: AccountRole.WRITABLE },
    { address: accounts.tokenProgram, role: AccountRole.READONLY },
  ];
  const data = await encodeInstructionData("withdraw", getWithdrawArgsEncoder(), args);
  return { programAddress: STREAM_PROGRAM_ADDRESS, accounts: metas, data };
}

export async function cancelInstruction(accounts: CancelAccounts): Promise<SignableInstruction> {
  const metas: AccountMetas = [
    { address: accounts.canceler.address, role: AccountRole.READONLY_SIGNER, signer: accounts.canceler },
    { address: accounts.stream, role: AccountRole.WRITABLE },
    { address: accounts.mint, role: AccountRole.READONLY },
    { address: accounts.vault, role: AccountRole.WRITABLE },
    { address: accounts.senderToken, role: AccountRole.WRITABLE },
    { address: accounts.recipientToken, role: AccountRole.WRITABLE },
    { address: accounts.tokenProgram, role: AccountRole.READONLY },
  ];
  const data = await encodeInstructionData("cancel", getStructEncoder([]), {});
  return { programAddress: STREAM_PROGRAM_ADDRESS, accounts: metas, data };
}

export async function identifyInstruction(data: Uint8Array): Promise<StreamInstructionName | null> {
  if (data.length < 8) {
    return null;
  }
  for (const name of STREAM_INSTRUCTIONS) {
    const discriminator = await getInstructionDiscriminator(name);
    if (discriminator.every((byte, i) => byte === data[i])) {
      return name;
    }
  }
  return null;
}

const SENDER_FUNDS = 10_000_000n;
const TOKEN_AMOUNT_OFFSET = 64;

function hex(bytes: ArrayLike<number>): string {
  return Buffer.from(bytes).toString("hex");
}

async function send(svm: LiteSVM, payer: TransactionSigner, instructions: SignableInstruction[]): Promise<TransactionMetadata | FailedTransactionMetadata> {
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

function customError(result: TransactionMetadata | FailedTransactionMetadata): number | null {
  if (!(result instanceof FailedTransactionMetadata)) {
    return null;
  }
  const match = /InstructionErrorCustom \{ code: (\d+) \}/.exec(String(result.err()));
  return match === null ? null : Number(match[1]);
}

function setTime(svm: LiteSVM, unixTimestamp: bigint): void {
  const clock = svm.getClock();
  clock.unixTimestamp = unixTimestamp;
  svm.setClock(clock);
}

function tokenBalance(svm: LiteSVM, token: Address): bigint {
  const account = svm.getAccount(token);
  assert.ok(account.exists, `token account ${token} does not exist`);
  return new DataView(account.data.buffer, account.data.byteOffset).getBigUint64(TOKEN_AMOUNT_OFFSET, true);
}

/** Alice (sender) holds 10_000_000 base units of a 6-decimals mint, Bob (recipient) holds none; the clock is at 500. */
async function world() {
  const svm = new LiteSVM();
  svm.addProgramFromFile(STREAM_PROGRAM_ADDRESS, new URL("../../../anchor/target/deploy/p1134_payment_stream_program.so", import.meta.url).pathname);
  const sender = await generateKeyPairSigner();
  const recipient = await generateKeyPairSigner();
  svm.airdrop(sender.address, lamports(10_000_000_000n));
  svm.airdrop(recipient.address, lamports(1_000_000_000n));
  const mintKey = await generateKeyPairSigner();
  const mint = mintKey.address;
  const mintSpace = BigInt(getMintSize());
  const [senderToken] = await findAssociatedTokenPda({ owner: sender.address, mint, tokenProgram: TOKEN_PROGRAM_ADDRESS });
  const [recipientToken] = await findAssociatedTokenPda({ owner: recipient.address, mint, tokenProgram: TOKEN_PROGRAM_ADDRESS });
  const setup = await send(svm, sender, [
    getCreateAccountInstruction({ payer: sender, newAccount: mintKey, lamports: svm.minimumBalanceForRentExemption(mintSpace), space: mintSpace, programAddress: TOKEN_PROGRAM_ADDRESS }),
    getInitializeMint2Instruction({ mint, decimals: 6, mintAuthority: sender.address }),
    getCreateAssociatedTokenInstruction({ payer: sender, ata: senderToken, owner: sender.address, mint }),
    getCreateAssociatedTokenInstruction({ payer: sender, ata: recipientToken, owner: recipient.address, mint }),
    getMintToInstruction({ mint, token: senderToken, mintAuthority: sender, amount: SENDER_FUNDS }),
  ]);
  assert.ok(setup instanceof TransactionMetadata, "test setup failed");
  setTime(svm, 500n);
  return { svm, sender, recipient, mint, senderToken, recipientToken };
}
type World = Awaited<ReturnType<typeof world>>;

async function createAccounts(w: World, id: bigint): Promise<CreateStreamAccounts> {
  const stream = await findStreamAddress(w.sender.address, id);
  return {
    sender: w.sender,
    recipient: w.recipient.address,
    mint: w.mint,
    senderToken: w.senderToken,
    stream,
    vault: await findVaultAddress(stream),
    tokenProgram: TOKEN_PROGRAM_ADDRESS,
  };
}

async function createStream(w: World, id: bigint, args: Partial<CreateStreamArgs> = {}): Promise<TransactionMetadata | FailedTransactionMetadata> {
  const ix = await createStreamInstruction(await createAccounts(w, id), { id, deposit: 1_000_000n, startTime: 1_000n, endTime: 2_000n, ...args });
  return send(w.svm, w.sender, [ix]);
}

function withdrawAccounts(w: World, c: CreateStreamAccounts): WithdrawAccounts {
  return { recipient: w.recipient, stream: c.stream, mint: w.mint, vault: c.vault, recipientToken: w.recipientToken, tokenProgram: TOKEN_PROGRAM_ADDRESS };
}
```

Full tested solution: [`ts/src/solutions/p1143_kit_encode_anchor_instruction.ts`](../ts/src/solutions/p1143_kit_encode_anchor_instruction.ts)

</details>
