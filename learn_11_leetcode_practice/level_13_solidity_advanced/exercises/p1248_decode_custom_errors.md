# Problem 1248: Decode Revert Data into Custom Errors

- **Difficulty:** Medium
- **Topics:** revert data, custom errors, `Error(string)`, `Panic(uint256)`, `decodeErrorResult`, viem error causes, user-facing messages
- **Source:** Original · [Solidity: Errors and the revert statement](https://docs.soliditylang.org/en/latest/control-structures.html#revert-statement), [viem: decodeErrorResult](https://viem.sh/docs/contract/decodeErrorResult), [Solidity: Panic via assert and Error via require](https://docs.soliditylang.org/en/latest/control-structures.html#panic-via-assert-and-error-via-require)

## Real-world context

**From job descriptions:** a custody and tokenization role that asks for "Foundry or Hardhat, and integration libraries such as Viem or Ethers.js"
([Bullish: Senior Engineer, Custody Engineering (Tokenization)](https://web3.career/senior-engineer-custody-engineering-tokenization-bullish/150575)).

A backend that sends transactions has to tell the support team and the user why one failed. The node
only returns raw revert bytes, so the service decodes them against the contract ABI and maps the result
to a message; a custom error from a contract that was called underneath is the case that trips people up.

## Problem

The given contracts in `contracts/Treasury1248.sol` fail in every way a Solidity contract can: custom
errors with and without arguments (`InsufficientBalance(address,uint256,uint256)`, `Unauthorized(address)`,
`DeadlinePassed(uint256,uint256)`, `Frozen()`), `require(false, "...")` (the built-in `Error(string)`),
arithmetic overflow, division by zero, an array index out of bounds and a failed `assert` (the built-in
`Panic(uint256)`), a bare `revert()`, and a custom error `PriceStale(uint256,uint256)` that is raised by a
second contract (`PriceSource1248`) and bubbles up through `Treasury1248.settle()`, so it is **not** in
the `Treasury1248` ABI. Build four functions.

- `revertDataFromError(error)` finds the raw revert bytes in an error thrown by viem. It looks at the
  error itself and then at each `cause` in turn (an error can nest several levels deep). At each level it
  checks the property `raw` and then the property `data`; the first value that is a hex string
  (`isHex`) is returned, including `"0x"` for an empty revert. It returns `undefined` when no level has
  one: that error is not a revert (a dropped connection, for example). Hardhat's node reports a failed
  `eth_call` through a cause with a hex `data`, and `readContract` wraps it in a
  `ContractFunctionRevertedError` that also has a hex `raw`; both must work.
- `decodeRevert(abi, data)` returns one of five shapes:
  - `{ kind: "empty" }` for `0x`;
  - `{ kind: "error", reason }` for `Error(string)` (selector `0x08c379a0`);
  - `{ kind: "panic", code }` for `Panic(uint256)` (selector `0x4e487b71`), `code` a `bigint`;
  - `{ kind: "custom", name, args }` for an error declared in `abi`, where `args` maps every parameter
    name of the error to its decoded value (`{}` for an error without parameters);
  - `{ kind: "unknown", selector }` for everything else: a selector that `abi` does not declare, data
    shorter than 4 bytes (then `selector` is the data as given), or arguments that cannot be decoded
    (then `selector` is the first 4 bytes).
- `describeRevert(decoded)` turns a decoded revert into the user message of this table (`<x>` is the
  decoded value printed with `String(...)`, addresses as decoded):

```text
empty                        The call reverted without a reason.
error                        The call reverted: <reason>
panic                        Panic 0x<code in hex, two digits>: <meaning>
custom InsufficientBalance   Insufficient balance: <account> needs <needed> but only <available> is available
custom Unauthorized          <caller> is not allowed to do this
custom DeadlinePassed        The deadline <deadline> has passed (block time <timestamp>)
custom Frozen                The treasury is frozen
any other custom error       Contract error <name>(<value of each argument in order, joined by ", ">)
unknown                      The call reverted with unknown error <selector>

panic meanings: 0x00 generic compiler panic, 0x01 assertion failed, 0x11 arithmetic overflow or underflow,
0x12 division or modulo by zero, 0x21 invalid enum value, 0x22 corrupted storage byte array,
0x31 pop from an empty array, 0x32 array index out of bounds, 0x41 memory allocation too large,
0x51 call to an uninitialized function pointer, any other code: unknown panic code
```

- `explainCall(client, abi, call)` performs `client.call({ account, to, data })`. On success it returns
  `{ ok: true, data }` (`"0x"` when the call returns nothing). On a revert it returns
  `{ ok: false, revertData, decoded, message }` built with the three functions above. An error that
  carries no revert data is not swallowed: it is rethrown unchanged.

## Examples

```text
revert data 0xdb42144d.. (InsufficientBalance(0x7099.., 150, 100))
  -> { kind: "custom", name: "InsufficientBalance", args: { account: 0x7099.., needed: 150n, available: 100n } }
  -> "Insufficient balance: 0x7099.. needs 150 but only 100 is available"
0x4e487b71 + uint256 0x12   -> { kind: "panic", code: 18n }   -> "Panic 0x12: division or modulo by zero"
0x                          -> { kind: "empty" }              -> "The call reverted without a reason."
Treasury1248.settle() with only the Treasury ABI -> { kind: "unknown", selector: "0x0710a50f" }
  the same call with the Treasury and PriceSource ABIs merged -> custom PriceStale(1700000000, 3600)
```

## Constraints

- `abi` is a viem `Abi` array; it may declare only some of the errors a call can produce.
- Run `npx hardhat build` once before the tests so that the typed contract names exist.

## Hints

1. `decodeErrorResult({ abi, data })` also understands `Error(string)` and `Panic(uint256)`; it throws
   for a selector it cannot find, so catch it.
2. The parameter names are in the ABI item: `abi.find((item) => item.type === "error" && item.name === name)`.
3. `isHex(value)` from viem checks the `0x` prefix; the walk over `cause` ends when it is not an object.

## Starter code

Write your code in [`ts/src/practice/p1248_decode_custom_errors.ts`](../ts/src/practice/p1248_decode_custom_errors.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1248_decode_custom_errors.ts
```

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import {
  concat,
  decodeErrorResult,
  encodeAbiParameters,
  encodeErrorResult,
  encodeFunctionData,
  getAddress,
  isHex,
  size,
  slice,
  toFunctionSelector,
  type Abi,
  type AbiParameter,
  type Address,
  type Hex,
} from "viem";

type Viem = Awaited<ReturnType<typeof network.create>>["viem"];
type PublicClient = Awaited<ReturnType<Viem["getPublicClient"]>>;

export type DecodedRevert =
  | { kind: "empty" }
  | { kind: "error"; reason: string }
  | { kind: "panic"; code: bigint }
  | { kind: "custom"; name: string; args: Record<string, unknown> }
  | { kind: "unknown"; selector: Hex };

export type CallOutcome =
  | { ok: true; data: Hex }
  | { ok: false; revertData: Hex; decoded: DecodedRevert; message: string };

export interface CallRequest {
  account?: Address;
  to: Address;
  data: Hex;
}


export function revertDataFromError(error: unknown): Hex | undefined {
  throw new Error("Write your solution here");
}

export function decodeRevert(abi: Abi, data: Hex): DecodedRevert {
  throw new Error("Write your solution here");
}

export function describeRevert(decoded: DecodedRevert): string {
  throw new Error("Write your solution here");
}

export async function explainCall(client: Pick<PublicClient, "call">, abi: Abi, call: CallRequest): Promise<CallOutcome> {
  throw new Error("Write your solution here");
}

const ERROR_SELECTOR = "0x08c379a0";
const PANIC_SELECTOR = "0x4e487b71";
const WALLET_1: Address = "0x70997970C51812dc3A010C7d01b50e0d17dc79C8";

/** ABI of the errors the tests build revert data for. */
const ERRORS_ABI = [
  {
    type: "error",
    name: "InsufficientBalance",
    inputs: [
      { name: "account", type: "address" },
      { name: "needed", type: "uint256" },
      { name: "available", type: "uint256" },
    ],
  },
  { type: "error", name: "Unauthorized", inputs: [{ name: "caller", type: "address" }] },
  { type: "error", name: "Frozen", inputs: [] },
  {
    type: "error",
    name: "PriceStale",
    inputs: [
      { name: "updatedAt", type: "uint256" },
      { name: "maxAge", type: "uint256" },
    ],
  },
] as const satisfies Abi;

function builtinError(reason: string): Hex {
  return concat([ERROR_SELECTOR, encodeAbiParameters([{ type: "string" }], [reason])]);
}

function builtinPanic(code: bigint): Hex {
  return concat([PANIC_SELECTOR, encodeAbiParameters([{ type: "uint256" }], [code])]);
}

async function setup() {
  const { viem, networkHelpers } = await network.create();
  const publicClient = await viem.getPublicClient();
  const wallets = await viem.getWalletClients();
  const priceSource = await viem.deployContract("PriceSource1248");
  const treasury = await viem.deployContract("Treasury1248", [100n, priceSource.address]);
  return { viem, networkHelpers, publicClient, wallets, priceSource, treasury };
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("revertDataFromError walks the cause chain and only accepts hex strings", () => {
  assert.equal(revertDataFromError(new Error("boom")), undefined);
  assert.equal(revertDataFromError("not an error"), undefined);
  assert.equal(revertDataFromError(undefined), undefined);
  const deep = new Error("outer", { cause: new Error("middle", { cause: Object.assign(new Error("inner"), { data: "0x1234" }) }) });
  assert.equal(revertDataFromError(deep), "0x1234");
  const bare = Object.assign(new Error("bare"), { data: "0x" });
  assert.equal(revertDataFromError(bare), "0x", "an empty revert is still a revert");
  const wrapped = Object.assign(new Error("wrapped"), { data: { errorName: "X" }, raw: "0xaabb", cause: { data: "0xccdd" } });
  assert.equal(revertDataFromError(wrapped), "0xaabb", "raw wins over data, and a non-hex data is skipped");
  const notHex = Object.assign(new Error("not hex"), { data: "revert", cause: { data: 42 } });
  assert.equal(revertDataFromError(notHex), undefined);
});

test("revertDataFromError reads the bytes out of real viem errors", async () => {
  const { publicClient, wallets, treasury } = await setup();
  const account = wallets[1].account.address;
  const expected = encodeErrorResult({
    abi: treasury.abi,
    errorName: "InsufficientBalance",
    args: [getAddress(account), 150n, 100n],
  });
  const viaCall = await publicClient
    .call({ account, to: treasury.address, data: encodeFunctionData({ abi: treasury.abi, functionName: "withdraw", args: [150n] }) })
    .then(
      () => assert.fail("the call should revert"),
      (error: unknown) => error,
    );
  assert.equal(revertDataFromError(viaCall), expected);
  const viaRead = await treasury.read.withdraw([150n], { account }).then(
    () => assert.fail("the read should revert"),
    (error: unknown) => error,
  );
  assert.equal(revertDataFromError(viaRead), expected);
  const bare = await publicClient
    .call({ account, to: treasury.address, data: encodeFunctionData({ abi: treasury.abi, functionName: "bareRevert" }) })
    .then(
      () => assert.fail("the call should revert"),
      (error: unknown) => error,
    );
  assert.equal(revertDataFromError(bare), "0x");
});

test("decodeRevert names the custom error and its arguments", () => {
  const data = encodeErrorResult({ abi: ERRORS_ABI, errorName: "InsufficientBalance", args: [WALLET_1, 150n, 100n] });
  assert.deepEqual(decodeRevert(ERRORS_ABI, data), {
    kind: "custom",
    name: "InsufficientBalance",
    args: { account: WALLET_1, needed: 150n, available: 100n },
  });
  assert.deepEqual(decodeRevert(ERRORS_ABI, encodeErrorResult({ abi: ERRORS_ABI, errorName: "Frozen" })), {
    kind: "custom",
    name: "Frozen",
    args: {},
  });
  assert.deepEqual(decodeRevert(ERRORS_ABI, encodeErrorResult({ abi: ERRORS_ABI, errorName: "Unauthorized", args: [WALLET_1] })), {
    kind: "custom",
    name: "Unauthorized",
    args: { caller: WALLET_1 },
  });
});

test("decodeRevert understands the two built-in errors, an empty revert and unknown data", () => {
  assert.deepEqual(decodeRevert(ERRORS_ABI, builtinError("only the owner can do this")), {
    kind: "error",
    reason: "only the owner can do this",
  });
  assert.deepEqual(decodeRevert([], builtinPanic(0x11n)), { kind: "panic", code: 17n });
  assert.deepEqual(decodeRevert(ERRORS_ABI, "0x"), { kind: "empty" });
  const stale = encodeErrorResult({ abi: ERRORS_ABI, errorName: "PriceStale", args: [1_700_000_000n, 3600n] });
  const withoutStale = ERRORS_ABI.filter((item) => item.name !== "PriceStale");
  assert.deepEqual(decodeRevert(withoutStale, stale), { kind: "unknown", selector: toFunctionSelector("PriceStale(uint256,uint256)") });
  assert.deepEqual(decodeRevert(ERRORS_ABI, "0x12"), { kind: "unknown", selector: "0x12" });
  const truncated = slice(encodeErrorResult({ abi: ERRORS_ABI, errorName: "InsufficientBalance", args: [WALLET_1, 1n, 2n] }), 0, 14);
  assert.deepEqual(decodeRevert(ERRORS_ABI, truncated), { kind: "unknown", selector: "0xdb42144d" });
});

test("describeRevert renders the message table", () => {
  const custom = (name: string, args: Record<string, unknown>): DecodedRevert => ({ kind: "custom", name, args });
  assert.equal(describeRevert({ kind: "empty" }), "The call reverted without a reason.");
  assert.equal(describeRevert({ kind: "error", reason: "only the owner can do this" }), "The call reverted: only the owner can do this");
  assert.equal(
    describeRevert(custom("InsufficientBalance", { account: WALLET_1, needed: 150n, available: 100n })),
    `Insufficient balance: ${WALLET_1} needs 150 but only 100 is available`,
  );
  assert.equal(describeRevert(custom("Unauthorized", { caller: WALLET_1 })), `${WALLET_1} is not allowed to do this`);
  assert.equal(
    describeRevert(custom("DeadlinePassed", { deadline: 5n, timestamp: 2_000_000_000n })),
    "The deadline 5 has passed (block time 2000000000)",
  );
  assert.equal(describeRevert(custom("Frozen", {})), "The treasury is frozen");
  assert.equal(describeRevert(custom("PriceStale", { updatedAt: 1_700_000_000n, maxAge: 3600n })), "Contract error PriceStale(1700000000, 3600)");
  assert.equal(describeRevert({ kind: "unknown", selector: "0x0710a50f" }), "The call reverted with unknown error 0x0710a50f");
});

test("describeRevert explains every panic code", () => {
  const panic = (code: bigint) => describeRevert({ kind: "panic", code });
  assert.equal(panic(0x00n), "Panic 0x00: generic compiler panic");
  assert.equal(panic(0x01n), "Panic 0x01: assertion failed");
  assert.equal(panic(0x11n), "Panic 0x11: arithmetic overflow or underflow");
  assert.equal(panic(0x12n), "Panic 0x12: division or modulo by zero");
  assert.equal(panic(0x21n), "Panic 0x21: invalid enum value");
  assert.equal(panic(0x22n), "Panic 0x22: corrupted storage byte array");
  assert.equal(panic(0x31n), "Panic 0x31: pop from an empty array");
  assert.equal(panic(0x32n), "Panic 0x32: array index out of bounds");
  assert.equal(panic(0x41n), "Panic 0x41: memory allocation too large");
  assert.equal(panic(0x51n), "Panic 0x51: call to an uninitialized function pointer");
  assert.equal(panic(0x99n), "Panic 0x99: unknown panic code");
  assert.equal(panic(0x100n), "Panic 0x100: unknown panic code");
});

test("explainCall decodes every way Treasury1248 can fail", async () => {
  const { networkHelpers, wallets, publicClient, treasury } = await setup();
  await networkHelpers.time.increaseTo(2_000_000_000n);
  const account = wallets[1].account.address;
  const user = getAddress(account);
  const cases: { name: string; args: readonly unknown[]; decoded: DecodedRevert; message: string }[] = [
    {
      name: "withdraw",
      args: [150n],
      decoded: { kind: "custom", name: "InsufficientBalance", args: { account: user, needed: 150n, available: 100n } },
      message: `Insufficient balance: ${user} needs 150 but only 100 is available`,
    },
    {
      name: "ownerAction",
      args: [],
      decoded: { kind: "custom", name: "Unauthorized", args: { caller: user } },
      message: `${user} is not allowed to do this`,
    },
    {
      name: "executeBefore",
      args: [5n],
      decoded: { kind: "custom", name: "DeadlinePassed", args: { deadline: 5n, timestamp: 2_000_000_000n } },
      message: "The deadline 5 has passed (block time 2000000000)",
    },
    { name: "freeze", args: [], decoded: { kind: "custom", name: "Frozen", args: {} }, message: "The treasury is frozen" },
    {
      name: "ownerOnlyText",
      args: [],
      decoded: { kind: "error", reason: "only the owner can do this" },
      message: "The call reverted: only the owner can do this",
    },
    { name: "add", args: [2n ** 256n - 1n, 1n], decoded: { kind: "panic", code: 0x11n }, message: "Panic 0x11: arithmetic overflow or underflow" },
    { name: "divide", args: [1n, 0n], decoded: { kind: "panic", code: 0x12n }, message: "Panic 0x12: division or modulo by zero" },
    { name: "slot", args: [9n], decoded: { kind: "panic", code: 0x32n }, message: "Panic 0x32: array index out of bounds" },
    { name: "brokenInvariant", args: [], decoded: { kind: "panic", code: 0x01n }, message: "Panic 0x01: assertion failed" },
    { name: "bareRevert", args: [], decoded: { kind: "empty" }, message: "The call reverted without a reason." },
  ];
  for (const { name, args, decoded, message } of cases) {
    const data = encodeFunctionData({ abi: treasury.abi, functionName: name, args } as Parameters<typeof encodeFunctionData>[0]);
    const outcome = await explainCall(publicClient, treasury.abi, { account, to: treasury.address, data });
    assert.equal(outcome.ok, false, name);
    if (!outcome.ok) {
      assert.deepEqual(outcome.decoded, decoded, name);
      assert.equal(outcome.message, message, name);
    }
  }
});

test("explainCall returns the data of a call that succeeds", async () => {
  const { wallets, publicClient, treasury } = await setup();
  const withdraw = encodeFunctionData({ abi: treasury.abi, functionName: "withdraw", args: [40n] });
  const ok = await explainCall(publicClient, treasury.abi, { account: wallets[1].account.address, to: treasury.address, data: withdraw });
  assert.deepEqual(ok, { ok: true, data: encodeAbiParameters([{ type: "uint256" }], [60n]) });
  const ownerAction = encodeFunctionData({ abi: treasury.abi, functionName: "ownerAction" });
  const empty = await explainCall(publicClient, treasury.abi, { account: wallets[0].account.address, to: treasury.address, data: ownerAction });
  assert.deepEqual(empty, { ok: true, data: "0x" });
});

test("an error raised by another contract needs that contract's ABI", async () => {
  const { wallets, publicClient, treasury, priceSource } = await setup();
  const request = {
    account: wallets[1].account.address,
    to: treasury.address,
    data: encodeFunctionData({ abi: treasury.abi, functionName: "settle" }),
  };
  const selector = toFunctionSelector("PriceStale(uint256,uint256)");
  assert.equal(selector, "0x0710a50f");
  const alone = await explainCall(publicClient, treasury.abi, request);
  assert.equal(alone.ok, false);
  if (!alone.ok) {
    assert.deepEqual(alone.decoded, { kind: "unknown", selector });
    assert.equal(alone.message, "The call reverted with unknown error 0x0710a50f");
  }
  const merged = await explainCall(publicClient, [...treasury.abi, ...priceSource.abi], request);
  assert.equal(merged.ok, false);
  if (!merged.ok) {
    assert.deepEqual(merged.decoded, { kind: "custom", name: "PriceStale", args: { updatedAt: 1_700_000_000n, maxAge: 3600n } });
    assert.equal(merged.message, "Contract error PriceStale(1700000000, 3600)");
  }
});

test("explainCall rethrows an error that is not a revert", async () => {
  const offline = {
    call: () => Promise.reject(new Error("network down")),
  } as unknown as Pick<PublicClient, "call">;
  await assert.rejects(explainCall(offline, ERRORS_ABI, { to: WALLET_1, data: "0x" }), /network down/);
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a revert is only bytes: a 4-byte selector and ABI-encoded arguments. Decoding them needs the
ABI of the contract that raised the error, which may not be the contract that was called. The code
therefore separates three jobs: find the bytes in a nested error, decode them against the ABI at hand
(and keep an `unknown` shape for what it cannot read), and render a message for people.

**TypeScript concepts:**

- Viem wraps errors in layers; walking `cause` finds the original node response
  ([viem: Error handling](https://viem.sh/docs/error-handling)).
- `decodeErrorResult` decodes custom errors and the two built-ins; `try`/`catch` turns its failures into
  the `unknown` shape.
- A discriminated union (`kind`) lets `switch` narrow each case and makes the message mapping exhaustive.
- `Record<string, unknown>` holds named arguments; `String(bigint)` prints decimal digits.

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import {
  concat,
  decodeErrorResult,
  encodeAbiParameters,
  encodeErrorResult,
  encodeFunctionData,
  getAddress,
  isHex,
  size,
  slice,
  toFunctionSelector,
  type Abi,
  type AbiParameter,
  type Address,
  type Hex,
} from "viem";

type Viem = Awaited<ReturnType<typeof network.create>>["viem"];
type PublicClient = Awaited<ReturnType<Viem["getPublicClient"]>>;

export type DecodedRevert =
  | { kind: "empty" }
  | { kind: "error"; reason: string }
  | { kind: "panic"; code: bigint }
  | { kind: "custom"; name: string; args: Record<string, unknown> }
  | { kind: "unknown"; selector: Hex };

export type CallOutcome =
  | { ok: true; data: Hex }
  | { ok: false; revertData: Hex; decoded: DecodedRevert; message: string };

export interface CallRequest {
  account?: Address;
  to: Address;
  data: Hex;
}

const PANIC_MEANINGS: Record<string, string> = {
  "0": "generic compiler panic",
  "1": "assertion failed",
  "17": "arithmetic overflow or underflow",
  "18": "division or modulo by zero",
  "33": "invalid enum value",
  "34": "corrupted storage byte array",
  "49": "pop from an empty array",
  "50": "array index out of bounds",
  "65": "memory allocation too large",
  "81": "call to an uninitialized function pointer",
};

export function revertDataFromError(error: unknown): Hex | undefined {
  let current: unknown = error;
  for (let depth = 0; depth < 32 && typeof current === "object" && current !== null; depth++) {
    const level = current as { raw?: unknown; data?: unknown; cause?: unknown };
    for (const candidate of [level.raw, level.data]) {
      if (typeof candidate === "string" && isHex(candidate)) {
        return candidate;
      }
    }
    current = level.cause;
  }
  return undefined;
}

export function decodeRevert(abi: Abi, data: Hex): DecodedRevert {
  if (data === "0x") {
    return { kind: "empty" };
  }
  if (size(data) < 4) {
    return { kind: "unknown", selector: data };
  }
  try {
    const decoded = decodeErrorResult({ abi, data });
    const values: readonly unknown[] = decoded.args ?? [];
    if (decoded.errorName === "Error") {
      return { kind: "error", reason: String(values[0]) };
    }
    if (decoded.errorName === "Panic") {
      return { kind: "panic", code: values[0] as bigint };
    }
    const item = abi.find((entry) => entry.type === "error" && entry.name === decoded.errorName);
    const inputs: readonly AbiParameter[] = item !== undefined && item.type === "error" ? item.inputs : [];
    const args: Record<string, unknown> = {};
    inputs.forEach((input, position) => {
      args[input.name || String(position)] = values[position];
    });
    return { kind: "custom", name: decoded.errorName, args };
  } catch {
    return { kind: "unknown", selector: slice(data, 0, 4) };
  }
}

export function describeRevert(decoded: DecodedRevert): string {
  switch (decoded.kind) {
    case "empty":
      return "The call reverted without a reason.";
    case "error":
      return `The call reverted: ${decoded.reason}`;
    case "panic": {
      const meaning = PANIC_MEANINGS[decoded.code.toString()] ?? "unknown panic code";
      return `Panic 0x${decoded.code.toString(16).padStart(2, "0")}: ${meaning}`;
    }
    case "unknown":
      return `The call reverted with unknown error ${decoded.selector}`;
    case "custom": {
      const { args } = decoded;
      switch (decoded.name) {
        case "InsufficientBalance":
          return `Insufficient balance: ${String(args.account)} needs ${String(args.needed)} but only ${String(args.available)} is available`;
        case "Unauthorized":
          return `${String(args.caller)} is not allowed to do this`;
        case "DeadlinePassed":
          return `The deadline ${String(args.deadline)} has passed (block time ${String(args.timestamp)})`;
        case "Frozen":
          return "The treasury is frozen";
        default:
          return `Contract error ${decoded.name}(${Object.values(args).map(String).join(", ")})`;
      }
    }
  }
}

export async function explainCall(client: Pick<PublicClient, "call">, abi: Abi, call: CallRequest): Promise<CallOutcome> {
  try {
    const result = await client.call({ account: call.account, to: call.to, data: call.data });
    return { ok: true, data: result.data ?? "0x" };
  } catch (error) {
    const revertData = revertDataFromError(error);
    if (revertData === undefined) {
      throw error;
    }
    const decoded = decodeRevert(abi, revertData);
    return { ok: false, revertData, decoded, message: describeRevert(decoded) };
  }
}

const ERROR_SELECTOR = "0x08c379a0";
const PANIC_SELECTOR = "0x4e487b71";
const WALLET_1: Address = "0x70997970C51812dc3A010C7d01b50e0d17dc79C8";

/** ABI of the errors the tests build revert data for. */
const ERRORS_ABI = [
  {
    type: "error",
    name: "InsufficientBalance",
    inputs: [
      { name: "account", type: "address" },
      { name: "needed", type: "uint256" },
      { name: "available", type: "uint256" },
    ],
  },
  { type: "error", name: "Unauthorized", inputs: [{ name: "caller", type: "address" }] },
  { type: "error", name: "Frozen", inputs: [] },
  {
    type: "error",
    name: "PriceStale",
    inputs: [
      { name: "updatedAt", type: "uint256" },
      { name: "maxAge", type: "uint256" },
    ],
  },
] as const satisfies Abi;

function builtinError(reason: string): Hex {
  return concat([ERROR_SELECTOR, encodeAbiParameters([{ type: "string" }], [reason])]);
}

function builtinPanic(code: bigint): Hex {
  return concat([PANIC_SELECTOR, encodeAbiParameters([{ type: "uint256" }], [code])]);
}

async function setup() {
  const { viem, networkHelpers } = await network.create();
  const publicClient = await viem.getPublicClient();
  const wallets = await viem.getWalletClients();
  const priceSource = await viem.deployContract("PriceSource1248");
  const treasury = await viem.deployContract("Treasury1248", [100n, priceSource.address]);
  return { viem, networkHelpers, publicClient, wallets, priceSource, treasury };
}
```

Full tested solution: [`ts/src/solutions/p1248_decode_custom_errors.ts`](../ts/src/solutions/p1248_decode_custom_errors.ts)

</details>
