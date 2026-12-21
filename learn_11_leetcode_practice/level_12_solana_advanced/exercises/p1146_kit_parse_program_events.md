# Problem 1146: Turn Transaction Logs Into Typed Events and Errors

- **Difficulty:** Hard
- **Topics:** Anchor events (`Program data:`), event discriminators, base64, Kit struct decoders, program invocation stack in logs, custom program errors, log truncation, LiteSVM
- **Source:** Original · [Anchor: events](https://www.anchor-lang.com/docs/features/events), [Anchor: errors](https://www.anchor-lang.com/docs/features/errors), [@solana/kit codecs](https://github.com/anza-xyz/kit/tree/main/packages/codecs)

## Real-world context

**From job descriptions:** a Solana opening at Ellipsis Labs that asks for "Rust or TypeScript proficiency"
([Software Engineer, 2027 New Grads: Ellipsis Labs](https://jobs.ashbyhq.com/ellipsislabs/256c2ec2-01c8-4ff6-9ad0-b926fe40472d)).

Indexers, notification bots and support tools learn what a transaction did from its logs: events that a program
printed and the error that stopped it. Parsing them well means more than decoding base64: a program must not be able to
forge another program's event, a failed transaction did not happen, and truncated logs must be reported as such.

## Problem

The payment stream program of problem 1134 emits two events with Anchor's `emit!`, which logs one line
`Program data: <base64>` per event. The bytes are an 8-byte discriminator followed by the Borsh fields (integers
little-endian, an `Address` is 32 raw bytes, no padding):

```text
StreamCreated  discriminator [93, 150, 91, 15, 166, 8, 251, 166]; 168 bytes in all
               stream, sender, recipient, mint (Addresses), id (u64), deposit (u64), startTime (i64), endTime (i64)
Withdrawn      discriminator [20, 89, 223, 198, 194, 124, 219, 13];  88 bytes in all
               stream, recipient (Addresses), amount (u64), totalWithdrawn (u64)
```

Build `anchor/solutions/p1134_payment_stream_program` first (run `cargo build-sbf --manifest-path
solutions/p1134_payment_stream_program/Cargo.toml` inside `anchor/`); the tests send real transactions to
`anchor/target/deploy/p1134_payment_stream_program.so` in LiteSVM and parse their logs. Write:

- `decodeStreamEvent(data)` returns the event as a `StreamEvent` (`{ name: "StreamCreated", stream, sender,
  recipient, mint, id, deposit, startTime, endTime }` or `{ name: "Withdrawn", stream, recipient, amount,
  totalWithdrawn }`), or `null` if `data` is shorter than 8 bytes, starts with an unknown discriminator, or does not
  have exactly the length of that event.
- `parseStreamLogs(logs)` reads the log lines of one transaction and returns
  `{ events, failure, truncated, undecoded }`:
  - **Invocation stack.** A line `Program <id> invoke [<depth>]` pushes `<id>`. A line `Program <id> success` or
    `Program <id> failed: <reason>` pops the stack (nothing happens if it is empty). `<id>` must be a valid address of
    32 to 44 base58 characters; every other line shape leaves the stack alone. Line shapes are matched at the start of
    the line only, so text a program prints with `msg!` (which arrives as `Program log: ...`) cannot change the stack.
  - **Events.** A line that starts with `Program data: ` belongs to the program on top of the stack. It counts only
    when that program is `STREAM_PROGRAM_ADDRESS`; lines of any other program, or lines with an empty stack, are ignored
    and not counted. For a line of the stream program, the rest of the line must be one base64 string (no spaces) that
    `decodeStreamEvent` accepts; if not (several fields, invalid base64, `null` from the decoder), add 1 to
    `undecoded`. Decoded events keep the order of the log.
  - **Failure.** If a `Program <id> failed: <reason>` line exists, `failure` describes the first one (an instruction that
    fails ends the transaction, so the first failure is the root cause): `programId` is `<id>`, `reason` is the text
    after `failed: `, and `code` is the number when the reason is `custom program error: 0x<hex>` (else `null`). `name`
    is, in this order: `STREAM_ERROR_NAMES[code]` when `programId` is the stream program and `code` is in the table;
    else the `<Name>` of the last line before the failure that reads `Program log: AnchorError ... Error Code: <Name>.
    Error Number: <number>.` whose `<number>` equals `code`; else `null`.
  - **Failed transactions did not happen.** When `failure` is not `null`, `events` is empty, because the state changes
    that went with those events were rolled back.
  - **Truncation.** `truncated` is `true` when a line is exactly `Log truncated`.

`StreamEvent`, `ParsedLogs`, the discriminators and the error table are given.

## Examples

```text
logs of create_stream(id 1, deposit 1_000_000, 1_000..2_000) by Alice for Bob:
  Program BQt1..URM invoke [1] / Program log: Instruction: CreateStream / ... / Program data: XZZbD6YI+6... / ... success
  -> events [{ name: "StreamCreated", stream, sender: Alice, recipient: Bob, mint, id: 1n, deposit: 1_000_000n,
              startTime: 1_000n, endTime: 2_000n }], failure null, truncated false, undecoded 0
logs of withdraw(900_000) at t = 1_250 (250_000 accrued):
  Program log: AnchorError thrown in .../lib.rs:181. Error Code: ExceedsAvailable. Error Number: 6003. Error Message: ...
  Program BQt1..URM failed: custom program error: 0x1773
  -> events [], failure { programId: "BQt1..URM", reason: "custom program error: 0x1773", code: 6003, name: "ExceedsAvailable" }
a Program data line printed while another program (for example Memo) is on top of the stack -> ignored
```

## Constraints

- Programs in this level never catch a failed CPI, so every `failed` line ends the transaction.
- Do not mutate `logs`. Amounts are `bigint`.

## Hints

1. `getBase64Encoder().encode(text)` turns base64 text into bytes (it throws on characters that are not base64).
2. `getStructDecoder([...]).decode(bytes, 8)` starts reading at offset 8, after the discriminator.
3. Test line shapes with anchored regular expressions, for example `/^Program (\S+) invoke \[\d+\]$/`, and check the id
   with `isAddress` from `@solana/kit`.

## Starter code

Write your code in [`ts/src/practice/p1146_kit_parse_program_events.ts`](../ts/src/practice/p1146_kit_parse_program_events.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1146_kit_parse_program_events.ts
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
  getBase64Encoder,
  getI64Decoder,
  getProgramDerivedAddress,
  getStructDecoder,
  getU64Decoder,
  getU64Encoder,
  isAddress,
  lamports,
  pipe,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signTransactionMessageWithSigners,
  type Address,
  type Instruction,
  type InstructionWithSigners,
  type TransactionSigner,
} from "@solana/kit";
import { getSetComputeUnitLimitInstruction } from "@solana-program/compute-budget";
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
export const STREAM_CREATED_DISCRIMINATOR = Uint8Array.of(93, 150, 91, 15, 166, 8, 251, 166);
export const WITHDRAWN_DISCRIMINATOR = Uint8Array.of(20, 89, 223, 198, 194, 124, 219, 13);
export const STREAM_CREATED_SIZE = 168;
export const WITHDRAWN_SIZE = 88;

/** The errors of the program, by code (Anchor starts custom errors at 6000). */
export const STREAM_ERROR_NAMES: Readonly<Record<number, string>> = {
  6000: "ZeroDeposit",
  6001: "InvalidTimeRange",
  6002: "ZeroAmount",
  6003: "ExceedsAvailable",
  6004: "StreamCanceled",
  6005: "Unauthorized",
  6006: "Overflow",
};

export type StreamCreated = {
  name: "StreamCreated";
  stream: Address;
  sender: Address;
  recipient: Address;
  mint: Address;
  id: bigint;
  deposit: bigint;
  startTime: bigint;
  endTime: bigint;
};
export type Withdrawn = { name: "Withdrawn"; stream: Address; recipient: Address; amount: bigint; totalWithdrawn: bigint };
export type StreamEvent = StreamCreated | Withdrawn;

export type ProgramFailure = { programId: Address; reason: string; code: number | null; name: string | null };
export type ParsedLogs = { events: StreamEvent[]; failure: ProgramFailure | null; truncated: boolean; undecoded: number };

function startsWith(data: Uint8Array, prefix: Uint8Array): boolean {
  return prefix.every((byte, i) => data[i] === byte);
}

export function decodeStreamEvent(data: Uint8Array): StreamEvent | null {
  throw new Error("Write your solution here");
}

export function parseStreamLogs(logs: readonly string[]): ParsedLogs {
  throw new Error("Write your solution here");
}

// ---- test support (given) ----

type Signable = Instruction & InstructionWithSigners;
type AccountMetas = NonNullable<InstructionWithSigners["accounts"]>;

const CREATE_STREAM_TAG = Uint8Array.of(71, 188, 111, 127, 108, 40, 229, 158);
const WITHDRAW_TAG = Uint8Array.of(183, 18, 70, 156, 148, 109, 161, 34);
const MEMO_PROGRAM = "MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr";

type Sent = TransactionMetadata | FailedTransactionMetadata;

async function send(svm: LiteSVM, payer: TransactionSigner, instructions: Signable[]): Promise<Sent> {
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

function logsOf(result: Sent): string[] {
  return result instanceof TransactionMetadata ? result.logs() : result.meta().logs();
}

function setTime(svm: LiteSVM, unixTimestamp: bigint): void {
  const clock = svm.getClock();
  clock.unixTimestamp = unixTimestamp;
  svm.setClock(clock);
}

async function world() {
  const svm = new LiteSVM();
  svm.addProgramFromFile(STREAM_PROGRAM_ADDRESS, new URL("../../../anchor/target/deploy/p1134_payment_stream_program.so", import.meta.url).pathname);
  const alice = await generateKeyPairSigner();
  const bob = await generateKeyPairSigner();
  svm.airdrop(alice.address, lamports(10_000_000_000n));
  svm.airdrop(bob.address, lamports(1_000_000_000n));
  const mintKey = await generateKeyPairSigner();
  const mint = mintKey.address;
  const space = BigInt(getMintSize());
  const [aliceToken] = await findAssociatedTokenPda({ owner: alice.address, mint, tokenProgram: TOKEN_PROGRAM_ADDRESS });
  const [bobToken] = await findAssociatedTokenPda({ owner: bob.address, mint, tokenProgram: TOKEN_PROGRAM_ADDRESS });
  const setup = await send(svm, alice, [
    getCreateAccountInstruction({ payer: alice, newAccount: mintKey, lamports: svm.minimumBalanceForRentExemption(space), space, programAddress: TOKEN_PROGRAM_ADDRESS }),
    getInitializeMint2Instruction({ mint, decimals: 6, mintAuthority: alice.address }),
    getCreateAssociatedTokenInstruction({ payer: alice, ata: aliceToken, owner: alice.address, mint }),
    getCreateAssociatedTokenInstruction({ payer: alice, ata: bobToken, owner: bob.address, mint }),
    getMintToInstruction({ mint, token: aliceToken, mintAuthority: alice, amount: 10_000_000n }),
  ]);
  assert.ok(setup instanceof TransactionMetadata, "test setup failed");
  setTime(svm, 500n);
  return { svm, alice, bob, mint, aliceToken, bobToken };
}
type World = Awaited<ReturnType<typeof world>>;

async function pdas(w: World, id: bigint) {
  const [stream] = await getProgramDerivedAddress({
    programAddress: STREAM_PROGRAM_ADDRESS,
    seeds: ["stream", getAddressEncoder().encode(w.alice.address), getU64Encoder().encode(id)],
  });
  const [vault] = await getProgramDerivedAddress({ programAddress: STREAM_PROGRAM_ADDRESS, seeds: ["vault", getAddressEncoder().encode(stream)] });
  return { stream, vault };
}

async function createIx(w: World, id: bigint, deposit: bigint, start = 1_000n, end = 2_000n): Promise<Signable> {
  const { stream, vault } = await pdas(w, id);
  const data = Buffer.alloc(40);
  data.set(CREATE_STREAM_TAG);
  data.writeBigUInt64LE(id, 8);
  data.writeBigUInt64LE(deposit, 16);
  data.writeBigInt64LE(start, 24);
  data.writeBigInt64LE(end, 32);
  const accounts: AccountMetas = [
    { address: w.alice.address, role: AccountRole.WRITABLE_SIGNER, signer: w.alice },
    { address: w.bob.address, role: AccountRole.READONLY },
    { address: w.mint, role: AccountRole.READONLY },
    { address: w.aliceToken, role: AccountRole.WRITABLE },
    { address: stream, role: AccountRole.WRITABLE },
    { address: vault, role: AccountRole.WRITABLE },
    { address: TOKEN_PROGRAM_ADDRESS, role: AccountRole.READONLY },
    { address: SYSTEM_PROGRAM_ADDRESS, role: AccountRole.READONLY },
  ];
  return { programAddress: STREAM_PROGRAM_ADDRESS, accounts, data };
}

async function withdrawIx(w: World, id: bigint, amount: bigint, overrides: { recipientToken?: Address; keepAccounts?: number } = {}): Promise<Signable> {
  const { stream, vault } = await pdas(w, id);
  const data = Buffer.alloc(16);
  data.set(WITHDRAW_TAG);
  data.writeBigUInt64LE(amount, 8);
  const accounts: AccountMetas = [
    { address: w.bob.address, role: AccountRole.READONLY_SIGNER, signer: w.bob },
    { address: stream, role: AccountRole.WRITABLE },
    { address: w.mint, role: AccountRole.READONLY },
    { address: vault, role: AccountRole.WRITABLE },
    { address: overrides.recipientToken ?? w.bobToken, role: AccountRole.WRITABLE },
    { address: TOKEN_PROGRAM_ADDRESS, role: AccountRole.READONLY },
  ];
  return { programAddress: STREAM_PROGRAM_ADDRESS, accounts: accounts.slice(0, overrides.keepAccounts ?? accounts.length), data };
}

function dataLines(logs: string[]): string[] {
  return logs.filter((line) => line.startsWith("Program data: "));
}

function eventBytes(parts: { tag: Uint8Array; addresses: Address[]; numbers: bigint[] }): Uint8Array {
  const out = Buffer.alloc(8 + 32 * parts.addresses.length + 8 * parts.numbers.length);
  out.set(parts.tag);
  parts.addresses.forEach((address, i) => out.set(getAddressEncoder().encode(address), 8 + 32 * i));
  const base = 8 + 32 * parts.addresses.length;
  parts.numbers.forEach((n, i) => out.writeBigInt64LE(BigInt.asIntN(64, n), base + 8 * i));
  return out;
}

const ADDR_A = "9fYLFVoVqwH37C3dyPi6cpeobfbQ2jtLpN5HgAYDDdkm" as Address;
const ADDR_B = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v" as Address;
const ADDR_C = TOKEN_PROGRAM_ADDRESS;
const ADDR_D = STREAM_PROGRAM_ADDRESS;

const created = eventBytes({ tag: STREAM_CREATED_DISCRIMINATOR, addresses: [ADDR_A, ADDR_B, ADDR_C, ADDR_D], numbers: [2n ** 64n - 1n, 1_000_000n, -5n, 2n ** 63n - 1n] });
const withdrawn = eventBytes({ tag: WITHDRAWN_DISCRIMINATOR, addresses: [ADDR_A, ADDR_B], numbers: [150_000n, 2n ** 64n - 1n] });
const b64 = (bytes: Uint8Array): string => Buffer.from(bytes).toString("base64");
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("decodeStreamEvent decodes both events and rejects anything else", () => {
  assert.equal(created.length, STREAM_CREATED_SIZE);
  assert.equal(withdrawn.length, WITHDRAWN_SIZE);
  assert.deepEqual(decodeStreamEvent(created), {
    name: "StreamCreated",
    stream: ADDR_A,
    sender: ADDR_B,
    recipient: ADDR_C,
    mint: ADDR_D,
    id: 18446744073709551615n,
    deposit: 1_000_000n,
    startTime: -5n,
    endTime: 9223372036854775807n,
  });
  assert.deepEqual(decodeStreamEvent(withdrawn), { name: "Withdrawn", stream: ADDR_A, recipient: ADDR_B, amount: 150_000n, totalWithdrawn: 18446744073709551615n });
  assert.equal(decodeStreamEvent(created.slice(0, 167)), null, "one byte short");
  assert.equal(decodeStreamEvent(Uint8Array.of(...created, 0)), null, "one byte too long");
  assert.equal(decodeStreamEvent(Uint8Array.of(...withdrawn, 0)), null);
  assert.equal(decodeStreamEvent(Uint8Array.of(...created.slice(0, 8), ...withdrawn.slice(8))), null, "StreamCreated tag with a Withdrawn-sized body");
  const unknown = Uint8Array.from(created);
  unknown[0] ^= 1;
  assert.equal(decodeStreamEvent(unknown), null);
  assert.equal(decodeStreamEvent(Uint8Array.of(93, 150, 91)), null);
  assert.equal(decodeStreamEvent(new Uint8Array(0)), null);
});

test("real logs of create_stream and two withdrawals give typed events in order", async () => {
  const w = await world();
  const create = await send(w.svm, w.alice, [await createIx(w, 1n, 1_000_000n)]);
  assert.ok(create instanceof TransactionMetadata);
  const { stream } = await pdas(w, 1n);
  const parsed = parseStreamLogs(logsOf(create));
  assert.deepEqual(parsed, {
    events: [
      { name: "StreamCreated", stream, sender: w.alice.address, recipient: w.bob.address, mint: w.mint, id: 1n, deposit: 1_000_000n, startTime: 1_000n, endTime: 2_000n },
    ],
    failure: null,
    truncated: false,
    undecoded: 0,
  });
  setTime(w.svm, 1_500n);
  const both = await send(w.svm, w.bob, [await withdrawIx(w, 1n, 100_000n), await withdrawIx(w, 1n, 50_000n)]);
  assert.ok(both instanceof TransactionMetadata, `withdrawals failed: ${logsOf(both).join(" | ")}`);
  assert.equal(dataLines(logsOf(both)).length, 2);
  const withdrawals = parseStreamLogs(logsOf(both));
  assert.deepEqual(withdrawals.events, [
    { name: "Withdrawn", stream, recipient: w.bob.address, amount: 100_000n, totalWithdrawn: 100_000n },
    { name: "Withdrawn", stream, recipient: w.bob.address, amount: 50_000n, totalWithdrawn: 150_000n },
  ]);
  assert.equal(withdrawals.failure, null);
});

test("a failed transaction reports its root-cause error and drops its events", async () => {
  const w = await world();
  const bad = await send(w.svm, w.alice, [await createIx(w, 1n, 0n)]);
  assert.deepEqual(parseStreamLogs(logsOf(bad)).failure, { programId: STREAM_PROGRAM_ADDRESS, reason: "custom program error: 0x1770", code: 6000, name: "ZeroDeposit" });
  assert.ok((await send(w.svm, w.alice, [await createIx(w, 1n, 1_000_000n)])) instanceof TransactionMetadata);
  setTime(w.svm, 1_250n);
  const mixed = await send(w.svm, w.bob, [await withdrawIx(w, 1n, 100_000n), await withdrawIx(w, 1n, 900_000n)]);
  assert.ok(mixed instanceof FailedTransactionMetadata);
  assert.equal(dataLines(logsOf(mixed)).length, 1, "the first withdrawal printed its event before the second one failed");
  assert.deepEqual(parseStreamLogs(logsOf(mixed)), {
    events: [],
    failure: { programId: STREAM_PROGRAM_ADDRESS, reason: "custom program error: 0x1773", code: 6003, name: "ExceedsAvailable" },
    truncated: false,
    undecoded: 0,
  });
});

test("errors that are not in the program's table are named by Anchor's log line, or not at all", async () => {
  const w = await world();
  assert.ok((await send(w.svm, w.alice, [await createIx(w, 1n, 1_000_000n)])) instanceof TransactionMetadata);
  setTime(w.svm, 1_250n);
  const wrongOwner = await send(w.svm, w.bob, [await withdrawIx(w, 1n, 1n, { recipientToken: w.aliceToken })]);
  assert.deepEqual(parseStreamLogs(logsOf(wrongOwner)).failure, { programId: STREAM_PROGRAM_ADDRESS, reason: "custom program error: 0x7df", code: 2015, name: "ConstraintTokenOwner" });
  const broke = await send(w.svm, w.alice, [await createIx(w, 2n, 50_000_000n)]);
  const cpi = parseStreamLogs(logsOf(broke)).failure;
  assert.deepEqual(cpi, { programId: TOKEN_PROGRAM_ADDRESS, reason: "custom program error: 0x1", code: 1, name: null }, "the Token program failed first: that is the root cause");
  const missing = await send(w.svm, w.bob, [await withdrawIx(w, 1n, 1n, { keepAccounts: 3 })]);
  assert.deepEqual(parseStreamLogs(logsOf(missing)).failure, { programId: STREAM_PROGRAM_ADDRESS, reason: "custom program error: 0xbbd", code: 3005, name: "AccountNotEnoughKeys" });
  const tight = await send(w.svm, w.alice, [getSetComputeUnitLimitInstruction({ units: 5_000 }), await createIx(w, 3n, 1_000_000n)]);
  assert.deepEqual(parseStreamLogs(logsOf(tight)).failure, { programId: STREAM_PROGRAM_ADDRESS, reason: "Computational budget exceeded", code: null, name: null }, "not a custom error");
});

test("a Program data line counts only for the program that is on top of the stack", () => {
  const forged = `Program data: ${b64(withdrawn)}`;
  const own = `Program data: ${b64(created)}`;
  const logs = [
    forged,
    `Program ${MEMO_PROGRAM} invoke [1]`,
    forged,
    `Program ${MEMO_PROGRAM} success`,
    `Program ${STREAM_PROGRAM_ADDRESS} invoke [1]`,
    "Program log: Instruction: CreateStream",
    `Program ${MEMO_PROGRAM} invoke [2]`,
    forged,
    `Program ${MEMO_PROGRAM} success`,
    "Program log: success",
    `Program log: ${forged}`,
    own,
    `Program ${STREAM_PROGRAM_ADDRESS} consumed 5000 of 200000 compute units`,
    `Program ${STREAM_PROGRAM_ADDRESS} success`,
    forged,
  ];
  const parsed = parseStreamLogs(logs);
  assert.deepEqual(parsed.events.map((e) => e.name), ["StreamCreated"]);
  assert.equal(parsed.undecoded, 0, "lines of other programs are not counted");
  assert.equal(parsed.failure, null);
  assert.equal(parsed.truncated, false);
  const before = [...logs];
  parseStreamLogs(logs);
  assert.deepEqual(logs, before);
});

test("data lines of the stream program that cannot be decoded are counted, the rest still parse", () => {
  const stream = `Program ${STREAM_PROGRAM_ADDRESS}`;
  const logs = [
    `${stream} invoke [1]`,
    `Program data: ${b64(withdrawn)}`,
    `Program data: ${b64(withdrawn)} ${b64(withdrawn)}`,
    `Program data: ${b64(created.slice(0, 100))}`,
    "Program data: !!!not-base64!!!",
    `Program data: ${b64(Uint8Array.of(1, 2, 3, 4, 5, 6, 7, 8, 9))}`,
    "Program data: ",
    `Program data: ${b64(withdrawn)}`,
    `${stream} success`,
  ];
  const parsed = parseStreamLogs(logs);
  assert.equal(parsed.events.length, 2);
  assert.equal(parsed.undecoded, 5);
});

test("truncated logs are reported as truncated, with or without the event", async () => {
  const w = await world();
  const full = await send(w.svm, w.alice, [await createIx(w, 1n, 1_000_000n)]);
  const lines = logsOf(full);
  const at = lines.findIndex((line) => line.startsWith("Program data: "));
  assert.ok(at > 0);
  const cutBefore = parseStreamLogs([...lines.slice(0, at), "Log truncated"]);
  assert.deepEqual([cutBefore.events.length, cutBefore.truncated, cutBefore.failure], [0, true, null]);
  const cutAfter = parseStreamLogs([...lines.slice(0, at + 1), "Log truncated"]);
  assert.deepEqual([cutAfter.events.length, cutAfter.truncated, cutAfter.failure], [1, true, null]);

  const limited = await world();
  limited.svm.withLogBytesLimit(900n);
  const result = await send(limited.svm, limited.alice, [await createIx(limited, 1n, 1_000_000n)]);
  assert.ok(result instanceof TransactionMetadata, "truncation does not fail a transaction");
  assert.ok(logsOf(result).includes("Log truncated"));
  const parsed = parseStreamLogs(logsOf(result));
  assert.equal(parsed.truncated, true);
  assert.equal(parsed.failure, null);
  assert.equal(parsed.events.length, dataLines(logsOf(result)).length, "events are exactly the data lines that survived");
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a transaction's logs are a flat list, but they encode a call tree: every `invoke` opens a frame and every
`success` or `failed` closes one. Anything printed while a frame is open belongs to the program of that frame, so the
parser keeps a stack and trusts `Program data:` only for the program that owns it; a program cannot sign another
program's events, and it cannot fake structure either, because its own text always arrives behind `Program log:`.
Decoding is strict (known discriminator, exact length) so a corrupt or foreign payload is counted instead of guessed.
A failed transaction rolls everything back, so its events are dropped and only the root-cause error is kept, named from
the program's own error table or from Anchor's log line for framework errors. When the node truncates the logs, the
parser cannot know what is missing, so it reports `truncated`; programs that must not lose events emit them in a CPI
(`emit_cpi!`) and read them from the inner instructions instead.

**TypeScript concepts:**

- Tagged unions (`name: "StreamCreated" | "Withdrawn"`) make `switch` exhaustive and keep each event's fields typed
  ([@solana/kit codecs](https://github.com/anza-xyz/kit/tree/main/packages/codecs)).
- Anchored regular expressions with capture groups, and `parseInt(text, 16)` for the hexadecimal error code
  ([Anchor: errors](https://www.anchor-lang.com/docs/features/errors)).
- Early `continue` in a loop keeps a small state machine (stack, counters, first failure) readable.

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
  getBase64Encoder,
  getI64Decoder,
  getProgramDerivedAddress,
  getStructDecoder,
  getU64Decoder,
  getU64Encoder,
  isAddress,
  lamports,
  pipe,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signTransactionMessageWithSigners,
  type Address,
  type Instruction,
  type InstructionWithSigners,
  type TransactionSigner,
} from "@solana/kit";
import { getSetComputeUnitLimitInstruction } from "@solana-program/compute-budget";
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
export const STREAM_CREATED_DISCRIMINATOR = Uint8Array.of(93, 150, 91, 15, 166, 8, 251, 166);
export const WITHDRAWN_DISCRIMINATOR = Uint8Array.of(20, 89, 223, 198, 194, 124, 219, 13);
export const STREAM_CREATED_SIZE = 168;
export const WITHDRAWN_SIZE = 88;

/** The errors of the program, by code (Anchor starts custom errors at 6000). */
export const STREAM_ERROR_NAMES: Readonly<Record<number, string>> = {
  6000: "ZeroDeposit",
  6001: "InvalidTimeRange",
  6002: "ZeroAmount",
  6003: "ExceedsAvailable",
  6004: "StreamCanceled",
  6005: "Unauthorized",
  6006: "Overflow",
};

export type StreamCreated = {
  name: "StreamCreated";
  stream: Address;
  sender: Address;
  recipient: Address;
  mint: Address;
  id: bigint;
  deposit: bigint;
  startTime: bigint;
  endTime: bigint;
};
export type Withdrawn = { name: "Withdrawn"; stream: Address; recipient: Address; amount: bigint; totalWithdrawn: bigint };
export type StreamEvent = StreamCreated | Withdrawn;

export type ProgramFailure = { programId: Address; reason: string; code: number | null; name: string | null };
export type ParsedLogs = { events: StreamEvent[]; failure: ProgramFailure | null; truncated: boolean; undecoded: number };

function startsWith(data: Uint8Array, prefix: Uint8Array): boolean {
  return prefix.every((byte, i) => data[i] === byte);
}

export function decodeStreamEvent(data: Uint8Array): StreamEvent | null {
  if (data.length === STREAM_CREATED_SIZE && startsWith(data, STREAM_CREATED_DISCRIMINATOR)) {
    const fields = getStructDecoder([
      ["stream", getAddressDecoder()],
      ["sender", getAddressDecoder()],
      ["recipient", getAddressDecoder()],
      ["mint", getAddressDecoder()],
      ["id", getU64Decoder()],
      ["deposit", getU64Decoder()],
      ["startTime", getI64Decoder()],
      ["endTime", getI64Decoder()],
    ]).decode(data, 8);
    return { name: "StreamCreated", ...fields };
  }
  if (data.length === WITHDRAWN_SIZE && startsWith(data, WITHDRAWN_DISCRIMINATOR)) {
    const fields = getStructDecoder([
      ["stream", getAddressDecoder()],
      ["recipient", getAddressDecoder()],
      ["amount", getU64Decoder()],
      ["totalWithdrawn", getU64Decoder()],
    ]).decode(data, 8);
    return { name: "Withdrawn", ...fields };
  }
  return null;
}

export function parseStreamLogs(logs: readonly string[]): ParsedLogs {
  const stack: string[] = [];
  const events: StreamEvent[] = [];
  const anchorErrors: { name: string; code: number }[] = [];
  let failure: ProgramFailure | null = null;
  let truncated = false;
  let undecoded = 0;
  for (const line of logs) {
    if (line === "Log truncated") {
      truncated = true;
      continue;
    }
    const invoke = /^Program (\S+) invoke \[\d+\]$/.exec(line);
    if (invoke !== null && isAddress(invoke[1])) {
      stack.push(invoke[1]);
      continue;
    }
    const success = /^Program (\S+) success$/.exec(line);
    if (success !== null && isAddress(success[1])) {
      stack.pop();
      continue;
    }
    const failed = /^Program (\S+) failed: (.*)$/.exec(line);
    if (failed !== null && isAddress(failed[1])) {
      stack.pop();
      if (failure === null) {
        const custom = /^custom program error: 0x([0-9a-fA-F]+)$/.exec(failed[2]);
        const code = custom === null ? null : parseInt(custom[1], 16);
        const programId = failed[1];
        const anchorName = anchorErrors.findLast((e) => e.code === code)?.name;
        const name = code === null ? null : programId === STREAM_PROGRAM_ADDRESS && code in STREAM_ERROR_NAMES ? STREAM_ERROR_NAMES[code] : (anchorName ?? null);
        failure = { programId, reason: failed[2], code, name };
      }
      continue;
    }
    const anchor = /^Program log: AnchorError .*Error Code: (\w+)\. Error Number: (\d+)\./.exec(line);
    if (anchor !== null) {
      anchorErrors.push({ name: anchor[1], code: Number(anchor[2]) });
      continue;
    }
    if (line.startsWith("Program data: ") && stack.at(-1) === STREAM_PROGRAM_ADDRESS) {
      const payload = line.slice("Program data: ".length);
      let event: StreamEvent | null = null;
      if (!payload.includes(" ")) {
        try {
          event = decodeStreamEvent(new Uint8Array(getBase64Encoder().encode(payload)));
        } catch {
          event = null;
        }
      }
      if (event === null) {
        undecoded += 1;
      } else {
        events.push(event);
      }
    }
  }
  return { events: failure === null ? events : [], failure, truncated, undecoded };
}

// ---- test support (given) ----

type Signable = Instruction & InstructionWithSigners;
type AccountMetas = NonNullable<InstructionWithSigners["accounts"]>;

const CREATE_STREAM_TAG = Uint8Array.of(71, 188, 111, 127, 108, 40, 229, 158);
const WITHDRAW_TAG = Uint8Array.of(183, 18, 70, 156, 148, 109, 161, 34);
const MEMO_PROGRAM = "MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr";

type Sent = TransactionMetadata | FailedTransactionMetadata;

async function send(svm: LiteSVM, payer: TransactionSigner, instructions: Signable[]): Promise<Sent> {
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

function logsOf(result: Sent): string[] {
  return result instanceof TransactionMetadata ? result.logs() : result.meta().logs();
}

function setTime(svm: LiteSVM, unixTimestamp: bigint): void {
  const clock = svm.getClock();
  clock.unixTimestamp = unixTimestamp;
  svm.setClock(clock);
}

async function world() {
  const svm = new LiteSVM();
  svm.addProgramFromFile(STREAM_PROGRAM_ADDRESS, new URL("../../../anchor/target/deploy/p1134_payment_stream_program.so", import.meta.url).pathname);
  const alice = await generateKeyPairSigner();
  const bob = await generateKeyPairSigner();
  svm.airdrop(alice.address, lamports(10_000_000_000n));
  svm.airdrop(bob.address, lamports(1_000_000_000n));
  const mintKey = await generateKeyPairSigner();
  const mint = mintKey.address;
  const space = BigInt(getMintSize());
  const [aliceToken] = await findAssociatedTokenPda({ owner: alice.address, mint, tokenProgram: TOKEN_PROGRAM_ADDRESS });
  const [bobToken] = await findAssociatedTokenPda({ owner: bob.address, mint, tokenProgram: TOKEN_PROGRAM_ADDRESS });
  const setup = await send(svm, alice, [
    getCreateAccountInstruction({ payer: alice, newAccount: mintKey, lamports: svm.minimumBalanceForRentExemption(space), space, programAddress: TOKEN_PROGRAM_ADDRESS }),
    getInitializeMint2Instruction({ mint, decimals: 6, mintAuthority: alice.address }),
    getCreateAssociatedTokenInstruction({ payer: alice, ata: aliceToken, owner: alice.address, mint }),
    getCreateAssociatedTokenInstruction({ payer: alice, ata: bobToken, owner: bob.address, mint }),
    getMintToInstruction({ mint, token: aliceToken, mintAuthority: alice, amount: 10_000_000n }),
  ]);
  assert.ok(setup instanceof TransactionMetadata, "test setup failed");
  setTime(svm, 500n);
  return { svm, alice, bob, mint, aliceToken, bobToken };
}
type World = Awaited<ReturnType<typeof world>>;

async function pdas(w: World, id: bigint) {
  const [stream] = await getProgramDerivedAddress({
    programAddress: STREAM_PROGRAM_ADDRESS,
    seeds: ["stream", getAddressEncoder().encode(w.alice.address), getU64Encoder().encode(id)],
  });
  const [vault] = await getProgramDerivedAddress({ programAddress: STREAM_PROGRAM_ADDRESS, seeds: ["vault", getAddressEncoder().encode(stream)] });
  return { stream, vault };
}

async function createIx(w: World, id: bigint, deposit: bigint, start = 1_000n, end = 2_000n): Promise<Signable> {
  const { stream, vault } = await pdas(w, id);
  const data = Buffer.alloc(40);
  data.set(CREATE_STREAM_TAG);
  data.writeBigUInt64LE(id, 8);
  data.writeBigUInt64LE(deposit, 16);
  data.writeBigInt64LE(start, 24);
  data.writeBigInt64LE(end, 32);
  const accounts: AccountMetas = [
    { address: w.alice.address, role: AccountRole.WRITABLE_SIGNER, signer: w.alice },
    { address: w.bob.address, role: AccountRole.READONLY },
    { address: w.mint, role: AccountRole.READONLY },
    { address: w.aliceToken, role: AccountRole.WRITABLE },
    { address: stream, role: AccountRole.WRITABLE },
    { address: vault, role: AccountRole.WRITABLE },
    { address: TOKEN_PROGRAM_ADDRESS, role: AccountRole.READONLY },
    { address: SYSTEM_PROGRAM_ADDRESS, role: AccountRole.READONLY },
  ];
  return { programAddress: STREAM_PROGRAM_ADDRESS, accounts, data };
}

async function withdrawIx(w: World, id: bigint, amount: bigint, overrides: { recipientToken?: Address; keepAccounts?: number } = {}): Promise<Signable> {
  const { stream, vault } = await pdas(w, id);
  const data = Buffer.alloc(16);
  data.set(WITHDRAW_TAG);
  data.writeBigUInt64LE(amount, 8);
  const accounts: AccountMetas = [
    { address: w.bob.address, role: AccountRole.READONLY_SIGNER, signer: w.bob },
    { address: stream, role: AccountRole.WRITABLE },
    { address: w.mint, role: AccountRole.READONLY },
    { address: vault, role: AccountRole.WRITABLE },
    { address: overrides.recipientToken ?? w.bobToken, role: AccountRole.WRITABLE },
    { address: TOKEN_PROGRAM_ADDRESS, role: AccountRole.READONLY },
  ];
  return { programAddress: STREAM_PROGRAM_ADDRESS, accounts: accounts.slice(0, overrides.keepAccounts ?? accounts.length), data };
}

function dataLines(logs: string[]): string[] {
  return logs.filter((line) => line.startsWith("Program data: "));
}

function eventBytes(parts: { tag: Uint8Array; addresses: Address[]; numbers: bigint[] }): Uint8Array {
  const out = Buffer.alloc(8 + 32 * parts.addresses.length + 8 * parts.numbers.length);
  out.set(parts.tag);
  parts.addresses.forEach((address, i) => out.set(getAddressEncoder().encode(address), 8 + 32 * i));
  const base = 8 + 32 * parts.addresses.length;
  parts.numbers.forEach((n, i) => out.writeBigInt64LE(BigInt.asIntN(64, n), base + 8 * i));
  return out;
}

const ADDR_A = "9fYLFVoVqwH37C3dyPi6cpeobfbQ2jtLpN5HgAYDDdkm" as Address;
const ADDR_B = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v" as Address;
const ADDR_C = TOKEN_PROGRAM_ADDRESS;
const ADDR_D = STREAM_PROGRAM_ADDRESS;

const created = eventBytes({ tag: STREAM_CREATED_DISCRIMINATOR, addresses: [ADDR_A, ADDR_B, ADDR_C, ADDR_D], numbers: [2n ** 64n - 1n, 1_000_000n, -5n, 2n ** 63n - 1n] });
const withdrawn = eventBytes({ tag: WITHDRAWN_DISCRIMINATOR, addresses: [ADDR_A, ADDR_B], numbers: [150_000n, 2n ** 64n - 1n] });
const b64 = (bytes: Uint8Array): string => Buffer.from(bytes).toString("base64");
```

Full tested solution: [`ts/src/solutions/p1146_kit_parse_program_events.ts`](../ts/src/solutions/p1146_kit_parse_program_events.ts)

</details>
