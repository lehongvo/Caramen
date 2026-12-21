# Problem 1141: Send SOL and Check the Result with @solana/kit

- **Difficulty:** Easy
- **Topics:** `@solana/kit` transaction messages, signers, System program transfer, fees, rent-exempt minimum, LiteSVM
- **Source:** Original · [@solana/kit](https://github.com/anza-xyz/kit), [LiteSVM](https://github.com/LiteSVM/litesvm)

## Real-world context

**From job descriptions:** a Solana solutions engineering role that asks for "Comfort reading and
writing code (TypeScript & Rust preferred)"
([Helius: Solutions Engineer](https://jobs.ashbyhq.com/helius/e98b2c54-2baa-4bc5-8bd8-eb5b1b35b910)).

Every Solana backend, bot and wallet builds, signs and sends transactions from TypeScript. The
mistakes that cost money are small: a failed transaction still pays its fee, and a payment that
leaves a new account below the rent-exempt minimum is rejected by the runtime.

## Problem

Write a small client that pays SOL with the System program. Tests run it against LiteSVM, an
in-process Solana runtime with the same rules as a real cluster.

- `buildTransferMessage(payer, destination, amount, blockhash)` returns a version-0 transaction
  message whose fee payer is `payer`, whose lifetime is `blockhash` (use `lastValidBlockHeight: 0n`),
  and whose only instruction is a System transfer of `amount` lamports from `payer` to `destination`.
- `sendSol(svm, payer, destination, amount)` checks the payment first, then signs and sends it:
  - if `destination` has no account yet (`svm.getBalance(destination)` is `null`) and `amount` is
    below `svm.minimumBalanceForRentExemption(0n)`, throw `RentTooLow` without sending anything;
  - otherwise build the message with `svm.latestBlockhash()`, sign it with
    `signTransactionMessageWithSigners` and send it with `svm.sendTransaction`;
  - if the result is a `FailedTransactionMetadata`, throw `TransferFailed` with `reason` set to
    `String(result.err())` and `logs` set to `result.meta().logs()`;
  - on success return the transaction signature (`getSignatureFromTransaction`).
- `transferCost(amount, signatures)` returns what the payer loses: `amount` plus the base fee of
  5000 lamports per signature (no priority fee).

The error classes are given.

## Examples

```text
payer has 2_000_000_000, destination is new, rent-exempt minimum is m
sendSol(.., 1_000_000) (>= m)   -> ok; payer 1_998_995_000, destination 1_000_000
sendSol(.., 1_000)    (< m)     -> RentTooLow, nothing sent, payer balance unchanged
sendSol(.., 5_000_000_000)      -> TransferFailed, reason contains "InstructionErrorCustom { code: 1 }",
                                   the payer still pays the 5_000 lamport fee
transferCost(1_000_000n, 1)     -> 1_005_000n
```

## Constraints

- Amounts are `bigint` lamports (1 SOL = 1_000_000_000 lamports).
- Do not hard-code the rent-exempt minimum: it comes from the cluster's Rent parameters, so always
  ask the runtime (`getMinimumBalanceForRentExemption` on a real RPC node).

## Hints

1. Build the message with `pipe(createTransactionMessage({ version: 0 }), m => ..., m => ...)`.
2. `getTransferSolInstruction({ source: payer, destination, amount })` comes from
   `@solana-program/system`; passing the signer as `source` marks it as a signer of the instruction.
3. `result instanceof FailedTransactionMetadata` tells a failed send from a successful one.

## Starter code

Write your code in [`ts/src/practice/p1141_kit_transfer_and_confirm.ts`](../ts/src/practice/p1141_kit_transfer_and_confirm.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1141_kit_transfer_and_confirm.ts
```

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { FailedTransactionMetadata, LiteSVM, TransactionMetadata } from "litesvm";
import {
  appendTransactionMessageInstruction,
  createTransactionMessage,
  generateKeyPairSigner,
  getSignatureFromTransaction,
  lamports,
  pipe,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signTransactionMessageWithSigners,
  type Address,
  type Blockhash,
  type Signature,
  type TransactionMessage,
  type TransactionMessageWithBlockhashLifetime,
  type TransactionMessageWithFeePayerSigner,
  type TransactionSigner,
} from "@solana/kit";
import { getTransferSolInstruction, SYSTEM_PROGRAM_ADDRESS } from "@solana-program/system";

export class RentTooLow extends Error {
  readonly minimum: bigint;
  constructor(minimum: bigint) {
    super(`a new account needs at least ${minimum} lamports`);
    this.minimum = minimum;
  }
}

export class TransferFailed extends Error {
  readonly reason: string;
  readonly logs: string[];
  constructor(reason: string, logs: string[]) {
    super(`transfer failed: ${reason}`);
    this.reason = reason;
    this.logs = logs;
  }
}

export const BASE_FEE_PER_SIGNATURE = 5_000n;

/** A message that `signTransactionMessageWithSigners` can sign: fee payer signer and blockhash lifetime set. */
export type SignableMessage = TransactionMessage & TransactionMessageWithFeePayerSigner & TransactionMessageWithBlockhashLifetime;

export function buildTransferMessage(
  payer: TransactionSigner,
  destination: Address,
  amount: bigint,
  blockhash: Blockhash,
): SignableMessage {
  throw new Error("Write your solution here");
}

export async function sendSol(svm: LiteSVM, payer: TransactionSigner, destination: Address, amount: bigint): Promise<Signature> {
  throw new Error("Write your solution here");
}

export function transferCost(amount: bigint, signatures: number): bigint {
  throw new Error("Write your solution here");
}

async function setup() {
  const svm = new LiteSVM();
  const payer = await generateKeyPairSigner();
  svm.airdrop(payer.address, lamports(2_000_000_000n));
  const destination = (await generateKeyPairSigner()).address;
  return { svm, payer, destination };
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("buildTransferMessage sets fee payer, lifetime and one System transfer", async () => {
  const { svm, payer, destination } = await setup();
  const blockhash = svm.latestBlockhash();
  const message = buildTransferMessage(payer, destination, 7n, blockhash);
  assert.equal(message.version, 0);
  assert.equal(message.feePayer.address, payer.address);
  assert.equal(message.lifetimeConstraint.blockhash, blockhash);
  assert.equal(message.instructions.length, 1);
  assert.equal(message.instructions[0].programAddress, SYSTEM_PROGRAM_ADDRESS);
});

test("sendSol moves the lamports and the payer pays amount plus one base fee", async () => {
  const { svm, payer, destination } = await setup();
  const signature = await sendSol(svm, payer, destination, 1_000_000n);
  assert.equal(svm.getBalance(destination), 1_000_000n);
  assert.equal(svm.getBalance(payer.address), 2_000_000_000n - transferCost(1_000_000n, 1));
  assert.ok(svm.getTransaction(signature) instanceof TransactionMetadata);
});

test("sendSol refuses a payment below the rent-exempt minimum before sending it", async () => {
  const { svm, payer, destination } = await setup();
  const minimum = svm.minimumBalanceForRentExemption(0n);
  await assert.rejects(sendSol(svm, payer, destination, minimum - 1n), (e: unknown) => e instanceof RentTooLow && e.minimum === minimum);
  assert.equal(svm.getBalance(payer.address), 2_000_000_000n, "nothing was sent, so no fee was paid");
  assert.equal(svm.getBalance(destination), null);
});

test("sendSol allows a small payment to an account that already exists", async () => {
  const { svm, payer, destination } = await setup();
  await sendSol(svm, payer, destination, 1_000_000n);
  svm.expireBlockhash();
  await sendSol(svm, payer, destination, 1_000n);
  assert.equal(svm.getBalance(destination), 1_001_000n);
});

test("a failed transfer throws TransferFailed and still costs the fee", async () => {
  const { svm, payer, destination } = await setup();
  await assert.rejects(
    sendSol(svm, payer, destination, 5_000_000_000n),
    (e: unknown) =>
      e instanceof TransferFailed &&
      e.reason.includes("InstructionErrorCustom { code: 1 }") &&
      e.logs.some((line) => line.includes("insufficient lamports")),
  );
  assert.equal(svm.getBalance(payer.address), 2_000_000_000n - BASE_FEE_PER_SIGNATURE);
});

test("transferCost adds the base fee for every signature", () => {
  assert.equal(transferCost(1_000_000n, 1), 1_005_000n);
  assert.equal(transferCost(0n, 3), 15_000n);
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a transaction message is built step by step (version, fee payer, lifetime, instructions)
and every step returns a new, more precise type, so TypeScript rejects a message that cannot be
signed. Check what you can before sending: a rejected transaction still costs its fee.

**TypeScript concepts:**

- `pipe` threads a value through functions; each `setTransactionMessage...` call returns a new
  message type ([@solana/kit](https://github.com/anza-xyz/kit)).
- Signers (`TransactionSigner`) travel inside the message, so `signTransactionMessageWithSigners`
  finds every key that must sign.
- `bigint` keeps lamport amounts exact; mixing it with `number` is a type error, not a silent bug.
- `instanceof` narrows a union such as `TransactionMetadata | FailedTransactionMetadata`.

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { FailedTransactionMetadata, LiteSVM, TransactionMetadata } from "litesvm";
import {
  appendTransactionMessageInstruction,
  createTransactionMessage,
  generateKeyPairSigner,
  getSignatureFromTransaction,
  lamports,
  pipe,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signTransactionMessageWithSigners,
  type Address,
  type Blockhash,
  type Signature,
  type TransactionMessage,
  type TransactionMessageWithBlockhashLifetime,
  type TransactionMessageWithFeePayerSigner,
  type TransactionSigner,
} from "@solana/kit";
import { getTransferSolInstruction, SYSTEM_PROGRAM_ADDRESS } from "@solana-program/system";

export class RentTooLow extends Error {
  readonly minimum: bigint;
  constructor(minimum: bigint) {
    super(`a new account needs at least ${minimum} lamports`);
    this.minimum = minimum;
  }
}

export class TransferFailed extends Error {
  readonly reason: string;
  readonly logs: string[];
  constructor(reason: string, logs: string[]) {
    super(`transfer failed: ${reason}`);
    this.reason = reason;
    this.logs = logs;
  }
}

export const BASE_FEE_PER_SIGNATURE = 5_000n;

/** A message that `signTransactionMessageWithSigners` can sign: fee payer signer and blockhash lifetime set. */
export type SignableMessage = TransactionMessage & TransactionMessageWithFeePayerSigner & TransactionMessageWithBlockhashLifetime;

export function buildTransferMessage(
  payer: TransactionSigner,
  destination: Address,
  amount: bigint,
  blockhash: Blockhash,
): SignableMessage {
  return pipe(
    createTransactionMessage({ version: 0 }),
    (m) => setTransactionMessageFeePayerSigner(payer, m),
    (m) => setTransactionMessageLifetimeUsingBlockhash({ blockhash, lastValidBlockHeight: 0n }, m),
    (m) => appendTransactionMessageInstruction(getTransferSolInstruction({ source: payer, destination, amount }), m),
  );
}

export async function sendSol(svm: LiteSVM, payer: TransactionSigner, destination: Address, amount: bigint): Promise<Signature> {
  const minimum = svm.minimumBalanceForRentExemption(0n);
  if (svm.getBalance(destination) === null && amount < minimum) {
    throw new RentTooLow(minimum);
  }
  const tx = await signTransactionMessageWithSigners(buildTransferMessage(payer, destination, amount, svm.latestBlockhash()));
  const result = svm.sendTransaction(tx);
  if (result instanceof FailedTransactionMetadata) {
    throw new TransferFailed(String(result.err()), result.meta().logs());
  }
  return getSignatureFromTransaction(tx);
}

export function transferCost(amount: bigint, signatures: number): bigint {
  return amount + BASE_FEE_PER_SIGNATURE * BigInt(signatures);
}

async function setup() {
  const svm = new LiteSVM();
  const payer = await generateKeyPairSigner();
  svm.airdrop(payer.address, lamports(2_000_000_000n));
  const destination = (await generateKeyPairSigner()).address;
  return { svm, payer, destination };
}
```

Full tested solution: [`ts/src/solutions/p1141_kit_transfer_and_confirm.ts`](../ts/src/solutions/p1141_kit_transfer_and_confirm.ts)

</details>
