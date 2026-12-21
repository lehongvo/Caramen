# Problem 1145: Size a Transaction by Simulation: Compute-Unit Limit and Priority Fee

- **Difficulty:** Medium
- **Topics:** ComputeBudget program, `SetComputeUnitLimit`, `SetComputeUnitPrice`, `simulateTransaction`, compute units consumed, priority fee rounding, base fee per signature, LiteSVM
- **Source:** Original · [ComputeBudgetInstruction](https://docs.rs/solana-compute-budget-interface/latest/solana_compute_budget_interface/enum.ComputeBudgetInstruction.html), [@solana-program/compute-budget](https://github.com/solana-program/compute-budget), [LiteSVM](https://github.com/LiteSVM/litesvm)

## Real-world context

**From interviews:** interview notes for a Solana and Rust role that list compute budget next to owner checks, PDA vaults, missing signers and CPI routing
([Bobby Interview Notes: Solana Rust interview](https://interview-tpq.pages.dev/solana-rust-interview)).

Wallets and trading bots set a compute-unit limit and a price on every transaction. A limit that is too low fails with
`ComputationalBudgetExceeded`; a limit that is far too high wastes money, because the priority fee is charged on the
limit you ask for, not on the units the transaction used.

## Problem

A transaction pays a base fee of 5_000 lamports per signature plus a priority fee. The priority fee is
`ceil(limit * price / 1_000_000)` lamports, where `limit` is the compute-unit limit of the transaction and `price` is
the compute-unit price in micro-lamports (millionths of a lamport) per unit. The limit is set by a `SetComputeUnitLimit`
instruction, the price by a `SetComputeUnitPrice` instruction (both from `@solana-program/compute-budget`), and the
ComputeBudget program itself costs 150 units for every instruction of the transaction that is addressed to it.

Write a sender that finds the limit by simulation. Tests run it in LiteSVM. Given: the error class, the constants and
`signTransaction(svm, payer, instructions)`, which builds a version-0 message with the latest blockhash and signs it.

- `limitWithMargin(used, marginPercent)` returns `ceil(used * (100 + marginPercent) / 100)`, but never more than
  `MAX_COMPUTE_UNIT_LIMIT` (1_400_000).
- `priorityFeeLamports(limit, microLamportsPerUnit)` returns the priority fee, rounded up to a whole lamport.
- `withBudget(instructions, limit, microLamportsPerUnit)` returns a new array: first the `SetComputeUnitLimit`
  instruction, then the `SetComputeUnitPrice` instruction (both always present), then the given instructions in their
  order. The input array is not changed.
- `estimateUnits(svm, payer, instructions)` simulates `withBudget(instructions, MAX_COMPUTE_UNIT_LIMIT, 0n)` with
  `svm.simulateTransaction` and returns the compute units consumed. If the simulation fails it throws
  `TransactionFailed` with `phase` `"simulation"`, `reason` set to `String(result.err())` and `logs` set to
  `result.meta().logs()`. The estimate includes the 150 units of each of the two budget instructions because the
  simulated transaction has the same shape as the one you will send. Use price 0 for the simulation: with the maximum
  limit the simulated priority fee is `ceil(1_400_000 * price / 1_000_000)` lamports, which can exceed the payer's
  balance even when the real transaction is affordable, and then the simulation fails for lack of funds.
- `sendWithBudget(svm, payer, instructions, { marginPercent, microLamportsPerUnit })` estimates the units, sets the
  limit to `limitWithMargin(estimate, marginPercent)`, signs `withBudget(instructions, limit, microLamportsPerUnit)`
  and sends it with `svm.sendTransaction`. If the send fails it throws `TransactionFailed` with `phase` `"send"` (same
  `reason` and `logs`). On success it returns `{ signature, unitsEstimated, unitsLimit, baseFee, priorityFee }`:
  `baseFee` is 5_000 times the number of signatures of the signed transaction, `priorityFee` follows from the limit
  and the price.

## Examples

```text
limitWithMargin(300n, 10n)           -> 330n         limitWithMargin(301n, 10n)       -> 332n   (331.1 rounds up)
limitWithMargin(1_300_000n, 20n)     -> 1_400_000n   (clamped to the maximum)
priorityFeeLamports(450n, 1_000_000n) -> 450n        priorityFeeLamports(100_001n, 3n) -> 1n    (0.3 rounds up)
one System transfer: estimateUnits -> 450n           (150 for the transfer, 150 for each budget instruction)
sendWithBudget(.., one transfer of 1_000_000, { marginPercent: 10n, microLamportsPerUnit: 5_000n })
  -> unitsEstimated 450n, unitsLimit 495n, baseFee 5_000n, priorityFee 3n   (495 * 5_000 / 1_000_000 = 2.475)
     the payer loses 1_000_000 + 5_000 + 3 lamports
```

## Constraints

- All amounts are `bigint`; `getSetComputeUnitLimitInstruction` takes the limit as a `number`.
- The estimate must not charge a fee: simulating changes no balance.
- LiteSVM reports a transaction error that has no fields as a number, so `String(result.err())` is `"4"` for
  `InsufficientFundsForFee`; errors with fields, such as an instruction error, print their names and fields.

## Hints

1. Integer ceiling division on `bigint`: `(a + b - 1n) / b`.
2. `getSetComputeUnitLimitInstruction({ units })` and `getSetComputeUnitPriceInstruction({ microLamports })` build the
   two instructions.
3. `svm.simulateTransaction(tx)` returns a `SimulatedTransactionInfo` (read `meta().computeUnitsConsumed()`) or a
   `FailedTransactionMetadata`. The signed transaction keeps its signatures in `tx.signatures`, an object with one key per
   signer.

## Starter code

Write your code in [`ts/src/practice/p1145_kit_compute_budget_and_priority_fee.ts`](../ts/src/practice/p1145_kit_compute_budget_and_priority_fee.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1145_kit_compute_budget_and_priority_fee.ts
```

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { FailedTransactionMetadata, LiteSVM, TransactionMetadata } from "litesvm";
import {
  appendTransactionMessageInstructions,
  createTransactionMessage,
  generateKeyPairSigner,
  getSignatureFromTransaction,
  lamports,
  pipe,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signTransactionMessageWithSigners,
  type Address,
  type Instruction,
  type InstructionWithSigners,
  type Signature,
  type Transaction,
  type TransactionSigner,
} from "@solana/kit";
import { getCreateAccountInstruction, getTransferSolInstruction } from "@solana-program/system";
import {
  COMPUTE_BUDGET_PROGRAM_ADDRESS,
  getSetComputeUnitLimitInstruction,
  getSetComputeUnitLimitInstructionDataDecoder,
  getSetComputeUnitPriceInstruction,
  getSetComputeUnitPriceInstructionDataDecoder,
} from "@solana-program/compute-budget";
import {
  findAssociatedTokenPda,
  getCreateAssociatedTokenInstruction,
  getInitializeMint2Instruction,
  getMintSize,
  TOKEN_PROGRAM_ADDRESS,
} from "@solana-program/token";

export const MAX_COMPUTE_UNIT_LIMIT = 1_400_000n;
export const BASE_FEE_PER_SIGNATURE = 5_000n;
export const MICRO_LAMPORTS_PER_LAMPORT = 1_000_000n;

export type SignableInstruction = Instruction & InstructionWithSigners;
export type Budget = { marginPercent: bigint; microLamportsPerUnit: bigint };
export type BudgetedSend = { signature: Signature; unitsEstimated: bigint; unitsLimit: bigint; baseFee: bigint; priorityFee: bigint };

export class TransactionFailed extends Error {
  readonly phase: "simulation" | "send";
  readonly reason: string;
  readonly logs: string[];
  constructor(phase: "simulation" | "send", reason: string, logs: string[]) {
    super(`${phase} failed: ${reason}`);
    this.phase = phase;
    this.reason = reason;
    this.logs = logs;
  }
}

/** Builds a version-0 message with the latest blockhash and `payer` as fee payer, and signs it with every signer it contains. */
export async function signTransaction(svm: LiteSVM, payer: TransactionSigner, instructions: readonly SignableInstruction[]): Promise<Transaction> {
  const message = pipe(
    createTransactionMessage({ version: 0 }),
    (m) => setTransactionMessageFeePayerSigner(payer, m),
    (m) => setTransactionMessageLifetimeUsingBlockhash({ blockhash: svm.latestBlockhash(), lastValidBlockHeight: 0n }, m),
    (m) => appendTransactionMessageInstructions(instructions, m),
  );
  return await signTransactionMessageWithSigners(message);
}

export function limitWithMargin(used: bigint, marginPercent: bigint): bigint {
  throw new Error("Write your solution here");
}

export function priorityFeeLamports(limit: bigint, microLamportsPerUnit: bigint): bigint {
  throw new Error("Write your solution here");
}

export function withBudget(instructions: readonly SignableInstruction[], limit: bigint, microLamportsPerUnit: bigint): SignableInstruction[] {
  throw new Error("Write your solution here");
}

export async function estimateUnits(svm: LiteSVM, payer: TransactionSigner, instructions: readonly SignableInstruction[]): Promise<bigint> {
  throw new Error("Write your solution here");
}

export async function sendWithBudget(svm: LiteSVM, payer: TransactionSigner, instructions: readonly SignableInstruction[], budget: Budget): Promise<BudgetedSend> {
  throw new Error("Write your solution here");
}

// ---- test support (given) ----

async function setup() {
  const svm = new LiteSVM();
  const payer = await generateKeyPairSigner();
  const destination = (await generateKeyPairSigner()).address;
  svm.airdrop(payer.address, lamports(10_000_000_000n));
  svm.airdrop(destination, lamports(1_000_000_000n));
  return { svm, payer, destination };
}
type World = Awaited<ReturnType<typeof setup>>;

function balance(svm: LiteSVM, address: Address): bigint {
  const value = svm.getBalance(address);
  assert.notEqual(value, null, `${address} has no account`);
  return BigInt(value ?? 0n);
}

function transfer(w: World, amount: bigint): SignableInstruction {
  return getTransferSolInstruction({ source: w.payer, destination: w.destination, amount });
}

/** Sends `instructions` with a fixed limit and price (budget instructions at the end), without any estimation. */
async function sendRaw(w: World, instructions: SignableInstruction[], limit: bigint, price: bigint): Promise<TransactionMetadata | FailedTransactionMetadata> {
  const budget = [getSetComputeUnitLimitInstruction({ units: Number(limit) }), getSetComputeUnitPriceInstruction({ microLamports: price })];
  const result = w.svm.sendTransaction(await signTransaction(w.svm, w.payer, [...instructions, ...budget]));
  w.svm.expireBlockhash();
  return result;
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("limitWithMargin rounds up and never exceeds the maximum", () => {
  assert.equal(limitWithMargin(300n, 10n), 330n);
  assert.equal(limitWithMargin(301n, 10n), 332n);
  assert.equal(limitWithMargin(1_000n, 0n), 1_000n);
  assert.equal(limitWithMargin(1n, 1n), 2n);
  assert.equal(limitWithMargin(0n, 50n), 0n);
  assert.equal(limitWithMargin(1_300_000n, 20n), 1_400_000n);
  assert.equal(limitWithMargin(1_400_000n, 0n), 1_400_000n);
});

test("priorityFeeLamports is ceil(limit * price / 1_000_000)", () => {
  assert.equal(priorityFeeLamports(450n, 1_000_000n), 450n);
  assert.equal(priorityFeeLamports(100_001n, 3n), 1n);
  assert.equal(priorityFeeLamports(1_400_000n, 1n), 2n);
  assert.equal(priorityFeeLamports(200_000n, 5_000n), 1_000n);
  assert.equal(priorityFeeLamports(495n, 5_000n), 3n);
  assert.equal(priorityFeeLamports(0n, 5_000n), 0n);
  assert.equal(priorityFeeLamports(1_000_000n, 0n), 0n);
});

test("withBudget puts the limit and the price in front and leaves the input alone", async () => {
  const w = await setup();
  const original = [transfer(w, 1n), transfer(w, 2n)];
  const result = withBudget(original, 450n, 7_000n);
  assert.equal(original.length, 2);
  assert.equal(result.length, 4);
  assert.deepEqual(
    result.slice(0, 2).map((ix) => ix.programAddress),
    [COMPUTE_BUDGET_PROGRAM_ADDRESS, COMPUTE_BUDGET_PROGRAM_ADDRESS],
  );
  assert.equal(getSetComputeUnitLimitInstructionDataDecoder().decode(result[0].data ?? new Uint8Array()).units, 450);
  assert.equal(getSetComputeUnitPriceInstructionDataDecoder().decode(result[1].data ?? new Uint8Array()).microLamports, 7_000n);
  assert.equal(result[2], original[0]);
  assert.equal(result[3], original[1]);
});

test("estimateUnits equals what the transaction really consumes, and costs nothing", async () => {
  const w = await setup();
  const before = balance(w.svm, w.payer.address);
  const units = await estimateUnits(w.svm, w.payer, [transfer(w, 1_000_000n)]);
  assert.equal(units, 450n, "150 for the transfer and 150 for each of the two budget instructions");
  assert.equal(balance(w.svm, w.payer.address), before, "a simulation pays no fee");
  assert.equal(balance(w.svm, w.destination), 1_000_000_000n);
  assert.ok((await sendRaw(w, [transfer(w, 1_000_000n)], units, 0n)) instanceof TransactionMetadata, "the estimate is enough");
  const tooLow = await sendRaw(w, [transfer(w, 1_000_000n)], units - 1n, 0n);
  assert.ok(tooLow instanceof FailedTransactionMetadata, "one unit less is not enough");
  assert.match(String(tooLow.err()), /ComputationalBudgetExceeded/);
});

test("estimateUnits measures a heavier transaction and agrees with the real run", async () => {
  const w = await setup();
  const mint = await generateKeyPairSigner();
  const space = BigInt(getMintSize());
  const created = await sendRaw(
    w,
    [
      getCreateAccountInstruction({ payer: w.payer, newAccount: mint, lamports: w.svm.minimumBalanceForRentExemption(space), space, programAddress: TOKEN_PROGRAM_ADDRESS }),
      getInitializeMint2Instruction({ mint: mint.address, decimals: 6, mintAuthority: w.payer.address }),
    ],
    200_000n,
    0n,
  );
  assert.ok(created instanceof TransactionMetadata);
  const [ata] = await findAssociatedTokenPda({ owner: w.destination, mint: mint.address, tokenProgram: TOKEN_PROGRAM_ADDRESS });
  const createAta = getCreateAssociatedTokenInstruction({ payer: w.payer, ata, owner: w.destination, mint: mint.address });
  const units = await estimateUnits(w.svm, w.payer, [createAta]);
  assert.ok(units > 10_000n, `creating an associated token account costs thousands of units, got ${units}`);
  const real = await sendRaw(w, [createAta], MAX_COMPUTE_UNIT_LIMIT, 0n);
  assert.ok(real instanceof TransactionMetadata);
  assert.equal(real.computeUnitsConsumed(), units);
});

test("a failing transaction fails the estimate with its reason and logs, without a fee", async () => {
  const w = await setup();
  const before = balance(w.svm, w.payer.address);
  await assert.rejects(
    estimateUnits(w.svm, w.payer, [transfer(w, 50_000_000_000n)]),
    (e: unknown) =>
      e instanceof TransactionFailed &&
      e.phase === "simulation" &&
      e.reason.includes("InstructionErrorCustom { code: 1 }") &&
      e.logs.some((line) => line.includes("insufficient lamports")),
  );
  assert.equal(balance(w.svm, w.payer.address), before);
});

test("sendWithBudget charges the base fee plus a priority fee computed on the limit", async () => {
  const w = await setup();
  const before = balance(w.svm, w.payer.address);
  const sent = await sendWithBudget(w.svm, w.payer, [transfer(w, 1_000_000n)], { marginPercent: 10n, microLamportsPerUnit: 5_000n });
  assert.deepEqual(
    [sent.unitsEstimated, sent.unitsLimit, sent.baseFee, sent.priorityFee],
    [450n, 495n, 5_000n, 3n],
  );
  assert.equal(before - balance(w.svm, w.payer.address), 1_000_000n + 5_000n + 3n);
  assert.equal(balance(w.svm, w.destination), 1_001_000_000n);
  const meta = w.svm.getTransaction(sent.signature);
  assert.ok(meta instanceof TransactionMetadata);
  assert.equal(meta.computeUnitsConsumed(), sent.unitsEstimated);
});

test("a bigger margin or a bigger price costs exactly the extra priority fee", async () => {
  const w = await setup();
  const cost = async (budget: Budget): Promise<bigint> => {
    const before = balance(w.svm, w.payer.address);
    const sent = await sendWithBudget(w.svm, w.payer, [transfer(w, 1_000n)], budget);
    w.svm.expireBlockhash();
    const paid = before - balance(w.svm, w.payer.address);
    assert.equal(paid, 1_000n + sent.baseFee + sent.priorityFee, "the reported fees are what the payer paid");
    return sent.priorityFee;
  };
  assert.equal(await cost({ marginPercent: 0n, microLamportsPerUnit: 2_000_000n }), 900n, "limit 450 at 2 lamports per unit");
  assert.equal(await cost({ marginPercent: 100n, microLamportsPerUnit: 2_000_000n }), 1_800n, "limit 900 at 2 lamports per unit");
  assert.equal(await cost({ marginPercent: 100n, microLamportsPerUnit: 1n }), 1n, "0.0009 lamports round up to one");
  const naive = (MAX_COMPUTE_UNIT_LIMIT * 2_000_000n) / MICRO_LAMPORTS_PER_LAMPORT;
  assert.ok(naive > 1_800n * 1_000n, "asking for the maximum limit would have cost 2_800_000 lamports");
});

test("every signature of the transaction pays the base fee", async () => {
  const w = await setup();
  const other = await generateKeyPairSigner();
  w.svm.airdrop(other.address, lamports(1_000_000_000n));
  const otherBefore = balance(w.svm, other.address);
  const before = balance(w.svm, w.payer.address);
  const fromOther = getTransferSolInstruction({ source: other, destination: w.destination, amount: 2_000_000n });
  const sent = await sendWithBudget(w.svm, w.payer, [fromOther], { marginPercent: 0n, microLamportsPerUnit: 1_000_000n });
  assert.equal(sent.baseFee, 10_000n);
  assert.equal(before - balance(w.svm, w.payer.address), 10_000n + sent.priorityFee, "the fee payer pays for both signatures");
  assert.equal(otherBefore - balance(w.svm, other.address), 2_000_000n);
});

test("a price the payer cannot afford fails the send, not the estimate", async () => {
  const svm = new LiteSVM();
  const payer = await generateKeyPairSigner();
  const destination = (await generateKeyPairSigner()).address;
  svm.airdrop(payer.address, lamports(1_000_000n));
  svm.airdrop(destination, lamports(1_000_000n));
  const w: World = { svm, payer, destination };
  await assert.rejects(
    sendWithBudget(svm, payer, [transfer(w, 1_000n)], { marginPercent: 10n, microLamportsPerUnit: 5_000_000_000n }),
    (e: unknown) => e instanceof TransactionFailed && e.phase === "send" && e.reason === "4" && e.logs.length === 0,
  );
  assert.equal(balance(svm, payer.address), 1_000_000n, "a transaction that cannot pay its fee is not processed");
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the number of units a transaction uses is known only by running it, and simulation runs it without paying. Build
the transaction exactly as it will be sent (same instructions, same two budget instructions) but with the maximum
limit and no price, read the units consumed, and add a safety margin for state that can change before the real send.
The margin costs money, because the priority fee is computed on the limit, so keep it small; and the fee is
rounded up, so a tiny price on a small limit still costs one lamport. If the limit is a unit too low the whole
transaction fails and the fee is still paid.

**TypeScript concepts:**

- `bigint` ceiling division, `(a + b - 1n) / b`, keeps money arithmetic exact
  ([@solana-program/compute-budget](https://github.com/solana-program/compute-budget)).
- Spreading arrays (`[limitIx, priceIx, ...instructions]`) builds a new list instead of changing the caller's.
- `instanceof` narrows the union `SimulatedTransactionInfo | FailedTransactionMetadata`
  ([LiteSVM](https://github.com/LiteSVM/litesvm)).

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { FailedTransactionMetadata, LiteSVM, TransactionMetadata } from "litesvm";
import {
  appendTransactionMessageInstructions,
  createTransactionMessage,
  generateKeyPairSigner,
  getSignatureFromTransaction,
  lamports,
  pipe,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signTransactionMessageWithSigners,
  type Address,
  type Instruction,
  type InstructionWithSigners,
  type Signature,
  type Transaction,
  type TransactionSigner,
} from "@solana/kit";
import { getCreateAccountInstruction, getTransferSolInstruction } from "@solana-program/system";
import {
  COMPUTE_BUDGET_PROGRAM_ADDRESS,
  getSetComputeUnitLimitInstruction,
  getSetComputeUnitLimitInstructionDataDecoder,
  getSetComputeUnitPriceInstruction,
  getSetComputeUnitPriceInstructionDataDecoder,
} from "@solana-program/compute-budget";
import {
  findAssociatedTokenPda,
  getCreateAssociatedTokenInstruction,
  getInitializeMint2Instruction,
  getMintSize,
  TOKEN_PROGRAM_ADDRESS,
} from "@solana-program/token";

export const MAX_COMPUTE_UNIT_LIMIT = 1_400_000n;
export const BASE_FEE_PER_SIGNATURE = 5_000n;
export const MICRO_LAMPORTS_PER_LAMPORT = 1_000_000n;

export type SignableInstruction = Instruction & InstructionWithSigners;
export type Budget = { marginPercent: bigint; microLamportsPerUnit: bigint };
export type BudgetedSend = { signature: Signature; unitsEstimated: bigint; unitsLimit: bigint; baseFee: bigint; priorityFee: bigint };

export class TransactionFailed extends Error {
  readonly phase: "simulation" | "send";
  readonly reason: string;
  readonly logs: string[];
  constructor(phase: "simulation" | "send", reason: string, logs: string[]) {
    super(`${phase} failed: ${reason}`);
    this.phase = phase;
    this.reason = reason;
    this.logs = logs;
  }
}

/** Builds a version-0 message with the latest blockhash and `payer` as fee payer, and signs it with every signer it contains. */
export async function signTransaction(svm: LiteSVM, payer: TransactionSigner, instructions: readonly SignableInstruction[]): Promise<Transaction> {
  const message = pipe(
    createTransactionMessage({ version: 0 }),
    (m) => setTransactionMessageFeePayerSigner(payer, m),
    (m) => setTransactionMessageLifetimeUsingBlockhash({ blockhash: svm.latestBlockhash(), lastValidBlockHeight: 0n }, m),
    (m) => appendTransactionMessageInstructions(instructions, m),
  );
  return await signTransactionMessageWithSigners(message);
}

export function limitWithMargin(used: bigint, marginPercent: bigint): bigint {
  const limit = (used * (100n + marginPercent) + 99n) / 100n;
  return limit > MAX_COMPUTE_UNIT_LIMIT ? MAX_COMPUTE_UNIT_LIMIT : limit;
}

export function priorityFeeLamports(limit: bigint, microLamportsPerUnit: bigint): bigint {
  return (limit * microLamportsPerUnit + MICRO_LAMPORTS_PER_LAMPORT - 1n) / MICRO_LAMPORTS_PER_LAMPORT;
}

export function withBudget(instructions: readonly SignableInstruction[], limit: bigint, microLamportsPerUnit: bigint): SignableInstruction[] {
  return [
    getSetComputeUnitLimitInstruction({ units: Number(limit) }),
    getSetComputeUnitPriceInstruction({ microLamports: microLamportsPerUnit }),
    ...instructions,
  ];
}

export async function estimateUnits(svm: LiteSVM, payer: TransactionSigner, instructions: readonly SignableInstruction[]): Promise<bigint> {
  const tx = await signTransaction(svm, payer, withBudget(instructions, MAX_COMPUTE_UNIT_LIMIT, 0n));
  const result = svm.simulateTransaction(tx);
  if (result instanceof FailedTransactionMetadata) {
    throw new TransactionFailed("simulation", String(result.err()), result.meta().logs());
  }
  return result.meta().computeUnitsConsumed();
}

export async function sendWithBudget(svm: LiteSVM, payer: TransactionSigner, instructions: readonly SignableInstruction[], budget: Budget): Promise<BudgetedSend> {
  const unitsEstimated = await estimateUnits(svm, payer, instructions);
  const unitsLimit = limitWithMargin(unitsEstimated, budget.marginPercent);
  const tx = await signTransaction(svm, payer, withBudget(instructions, unitsLimit, budget.microLamportsPerUnit));
  const result = svm.sendTransaction(tx);
  if (result instanceof FailedTransactionMetadata) {
    throw new TransactionFailed("send", String(result.err()), result.meta().logs());
  }
  return {
    signature: getSignatureFromTransaction(tx),
    unitsEstimated,
    unitsLimit,
    baseFee: BASE_FEE_PER_SIGNATURE * BigInt(Object.keys(tx.signatures).length),
    priorityFee: priorityFeeLamports(unitsLimit, budget.microLamportsPerUnit),
  };
}

// ---- test support (given) ----

async function setup() {
  const svm = new LiteSVM();
  const payer = await generateKeyPairSigner();
  const destination = (await generateKeyPairSigner()).address;
  svm.airdrop(payer.address, lamports(10_000_000_000n));
  svm.airdrop(destination, lamports(1_000_000_000n));
  return { svm, payer, destination };
}
type World = Awaited<ReturnType<typeof setup>>;

function balance(svm: LiteSVM, address: Address): bigint {
  const value = svm.getBalance(address);
  assert.notEqual(value, null, `${address} has no account`);
  return BigInt(value ?? 0n);
}

function transfer(w: World, amount: bigint): SignableInstruction {
  return getTransferSolInstruction({ source: w.payer, destination: w.destination, amount });
}

/** Sends `instructions` with a fixed limit and price (budget instructions at the end), without any estimation. */
async function sendRaw(w: World, instructions: SignableInstruction[], limit: bigint, price: bigint): Promise<TransactionMetadata | FailedTransactionMetadata> {
  const budget = [getSetComputeUnitLimitInstruction({ units: Number(limit) }), getSetComputeUnitPriceInstruction({ microLamports: price })];
  const result = w.svm.sendTransaction(await signTransaction(w.svm, w.payer, [...instructions, ...budget]));
  w.svm.expireBlockhash();
  return result;
}
```

Full tested solution: [`ts/src/solutions/p1145_kit_compute_budget_and_priority_fee.ts`](../ts/src/solutions/p1145_kit_compute_budget_and_priority_fee.ts)

</details>
