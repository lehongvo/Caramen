# Problem 1247: Time-Travel Tests for a Vesting Contract

- **Difficulty:** Medium
- **Topics:** Hardhat network helpers, `time.increaseTo`, `time.setNextBlockTimestamp`, snapshots, vesting schedules, cliff boundaries, viem
- **Source:** Original · [Hardhat Network Helpers](https://hardhat.org/docs/plugins/hardhat-network-helpers), [OpenZeppelin: VestingWallet](https://docs.openzeppelin.com/contracts/5.x/api/finance#VestingWallet), [viem: waitForTransactionReceipt](https://viem.sh/docs/actions/public/waitForTransactionReceipt)

## Real-world context

**From job descriptions:** a blockchain protocol role at a Vietnamese company that asks for "Familiarity with Web3 tooling and frameworks, such as Hardhat, Foundry, Truffle"
([Varmeta: Senior Smart Contract Engineer (Blockchain Protocol)](https://vn.joboko.com/viec-lam-remote-vietnam-senior-smart-contract-engineer-blockchain-protocol-xvi6873177)).

Token teams lock team and investor allocations in vesting contracts, and the audit question is always
what the contract pays at the cliff, in the middle and after the end. Those tests are only as good as
the helpers that move the chain clock to an exact second, which is what you build here.

## Problem

The given contract `contracts/TokenVesting1247.sol` is OpenZeppelin's `VestingWalletCliff`: the
beneficiary owns it, anyone can call `release(token)` and the tokens always go to the beneficiary. With
`total = tokenBalance + released(token)`, the amount vested at time `t` is

```text
vested(t) = 0                                   if t < cliff
          = total                               if t >= end
          = floor(total * (t - start) / duration)   otherwise       (integer division)
releasable = vested(block.timestamp) - released
```

where `cliff = start + cliffSeconds` and `end = start + durationSeconds`. Build the four helpers the
tests are written with. `conn` is the object returned by `network.create()`, so `conn.viem` and
`conn.networkHelpers` are the viem helpers and the Hardhat network helpers of one in-process chain.

- `setupVesting(conn, params)` reads the latest block time `now`, sets `start = now + params.startIn`,
  deploys `VestingToken1247` with `params.total` (the deployer is wallet 0), deploys `TokenVesting1247`
  for the beneficiary wallet 1 with `(start, params.durationSeconds, params.cliffSeconds)`, transfers
  all `params.total` tokens to the vesting contract and returns
  `{ token, vesting, beneficiary, start, cliff, end, total }`.
- `releasableAt(conn, scenario, timestamp)` moves the chain forward so that the latest block has exactly
  this timestamp (`time.increaseTo`) and returns `vesting.releasable(token)` as the contract computes it
  at that moment.
- `releaseAt(conn, scenario, timestamp, caller)` makes the release transaction land in a block whose
  timestamp is exactly `timestamp`. The wallet `caller` sends `release(token)`. It returns
  `{ amount, blockTimestamp }`: the `amount` of the `ERC20Released` event of the receipt and the
  timestamp of the block that holds the transaction. Remember that `time.increaseTo` mines a block at the
  target time and the next transaction would go into a later block.
- `probeCurve(conn, scenario, offsets)` returns `releasableAt(start + offset)` for every offset (they
  are strictly increasing and in the future) and then puts the chain back exactly as it was before the
  call: same latest block number and same latest timestamp (`takeSnapshot` / `restore`).

## Examples

```text
total 1_000_000, duration 1000 s, cliff 250 s, start = now + 1000
releasableAt(start + 249)  -> 0                  (one second before the cliff)
releasableAt(start + 250)  -> 250_000            (the cliff second counts)
releasableAt(start + 1000) -> 1_000_000          (fully vested; later times give the same)
releaseAt(start + 250, caller = wallet 2)   -> { amount: 250_000n, blockTimestamp: start + 250 }
releaseAt(start + 600, caller = wallet 2)   -> { amount: 350_000n, blockTimestamp: start + 600 }
probeCurve([0, 250, 500])  -> [0n, 250_000n, 500_000n], and the chain is back at its earlier time
```

## Constraints

- Timestamps and amounts are `bigint`; `time.latest()` returns a `number`.
- Every requested time is later than the latest block time (a chain clock never goes back, except by
  restoring a snapshot).
- Run `npx hardhat build` once before the tests so that the typed contract names exist.

## Hints

1. `networkHelpers.time.setNextBlockTimestamp(t)` fixes the timestamp of the next block, which is the
   block that holds the next transaction sent on the automining chain.
2. `parseEventLogs({ abi: vesting.abi, eventName: "ERC20Released", logs: receipt.logs })` decodes the amount.
3. `const snapshot = await networkHelpers.takeSnapshot(); ... await snapshot.restore();`

## Starter code

Write your code in [`ts/src/practice/p1247_time_travel_vesting_tests.ts`](../ts/src/practice/p1247_time_travel_vesting_tests.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1247_time_travel_vesting_tests.ts
```

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import type { ContractReturnType } from "@nomicfoundation/hardhat-viem/types";
import { parseEventLogs, type Address } from "viem";

type Connection = Awaited<ReturnType<typeof network.create>>;
type Wallet = Awaited<ReturnType<Connection["viem"]["getWalletClients"]>>[number];
export type VestingToken = ContractReturnType<"VestingToken1247">;
export type TokenVesting = ContractReturnType<"TokenVesting1247">;

export interface VestingParams {
  total: bigint;
  startIn: bigint;
  durationSeconds: bigint;
  cliffSeconds: bigint;
}

export interface VestingScenario {
  token: VestingToken;
  vesting: TokenVesting;
  beneficiary: Address;
  start: bigint;
  cliff: bigint;
  end: bigint;
  total: bigint;
}

export async function setupVesting(conn: Connection, params: VestingParams): Promise<VestingScenario> {
  throw new Error("Write your solution here");
}

export async function releasableAt(conn: Connection, scenario: VestingScenario, timestamp: bigint): Promise<bigint> {
  throw new Error("Write your solution here");
}

export async function releaseAt(
  conn: Connection,
  scenario: VestingScenario,
  timestamp: bigint,
  caller: Wallet,
): Promise<{ amount: bigint; blockTimestamp: bigint }> {
  throw new Error("Write your solution here");
}

export async function probeCurve(conn: Connection, scenario: VestingScenario, offsets: bigint[]): Promise<bigint[]> {
  throw new Error("Write your solution here");
}

const PARAMS: VestingParams = { total: 1_000_000n, startIn: 1000n, durationSeconds: 1000n, cliffSeconds: 250n };

/** The schedule as the statement defines it, used as the reference model of the tests. */
function expectedVested(s: VestingScenario, timestamp: bigint): bigint {
  if (timestamp < s.cliff) return 0n;
  if (timestamp >= s.end) return s.total;
  return (s.total * (timestamp - s.start)) / (s.end - s.start);
}

async function setup(params: VestingParams = PARAMS) {
  const conn = await network.create();
  const wallets = await conn.viem.getWalletClients();
  const publicClient = await conn.viem.getPublicClient();
  const scenario = await setupVesting(conn, params);
  return { conn, wallets, publicClient, scenario };
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("setupVesting deploys and funds the schedule in the future", async () => {
  const { conn, wallets, scenario } = await setup();
  const { vesting, token } = scenario;
  assert.equal(scenario.beneficiary, wallets[1].account.address);
  assert.equal((await vesting.read.owner()).toLowerCase(), wallets[1].account.address.toLowerCase());
  assert.equal(await vesting.read.start(), scenario.start);
  assert.equal(await vesting.read.cliff(), scenario.start + 250n);
  assert.equal(await vesting.read.end(), scenario.start + 1000n);
  assert.equal(scenario.cliff, scenario.start + 250n);
  assert.equal(scenario.end, scenario.start + 1000n);
  assert.equal(scenario.total, 1_000_000n);
  assert.equal(await token.read.balanceOf([vesting.address]), 1_000_000n);
  assert.ok(scenario.start > BigInt(await conn.networkHelpers.time.latest()) + 900n, "the schedule starts about 1000 s ahead");
});

test("releasableAt follows the schedule around the cliff and the end", async () => {
  const { conn, scenario } = await setup();
  const { start } = scenario;
  assert.equal(await releasableAt(conn, scenario, start - 500n), 0n, "before the start");
  assert.equal(BigInt(await conn.networkHelpers.time.latest()), start - 500n);
  assert.equal(await releasableAt(conn, scenario, start + 249n), 0n, "one second before the cliff");
  assert.equal(await releasableAt(conn, scenario, start + 250n), 250_000n, "the cliff second");
  assert.equal(await releasableAt(conn, scenario, start + 500n), 500_000n);
  assert.equal(await releasableAt(conn, scenario, start + 999n), 999_000n);
  assert.equal(await releasableAt(conn, scenario, start + 1000n), 1_000_000n, "the end second");
  assert.equal(await releasableAt(conn, scenario, start + 5000n), 1_000_000n, "long after the end");
  assert.equal(BigInt(await conn.networkHelpers.time.latest()), start + 5000n);
});

test("releaseAt lands in a block with exactly the requested timestamp", async () => {
  const { conn, wallets, scenario } = await setup();
  const { token, start } = scenario;
  const first = await releaseAt(conn, scenario, start + 250n, wallets[2]);
  assert.deepEqual(first, { amount: 250_000n, blockTimestamp: start + 250n });
  assert.equal(await token.read.balanceOf([scenario.beneficiary]), 250_000n, "the beneficiary is paid, not the caller");
  assert.equal(await token.read.balanceOf([wallets[2].account.address]), 0n);
  const second = await releaseAt(conn, scenario, start + 600n, wallets[2]);
  assert.deepEqual(second, { amount: 350_000n, blockTimestamp: start + 600n });
  const third = await releaseAt(conn, scenario, start + 5000n, wallets[0]);
  assert.deepEqual(third, { amount: 400_000n, blockTimestamp: start + 5000n });
  assert.equal(await token.read.balanceOf([scenario.beneficiary]), 1_000_000n);
  assert.equal(await token.read.balanceOf([scenario.vesting.address]), 0n);
  assert.equal(await scenario.vesting.read.released([token.address]), 1_000_000n);
});

test("a release before the cliff pays nothing", async () => {
  const { conn, wallets, scenario } = await setup();
  const early = await releaseAt(conn, scenario, scenario.start + 100n, wallets[2]);
  assert.deepEqual(early, { amount: 0n, blockTimestamp: scenario.start + 100n });
  assert.equal(await scenario.token.read.balanceOf([scenario.beneficiary]), 0n);
  const afterCliff = await releaseAt(conn, scenario, scenario.cliff, wallets[2]);
  assert.deepEqual(afterCliff, { amount: 250_000n, blockTimestamp: scenario.cliff });
});

test("probeCurve reads the curve and leaves the chain where it was", async () => {
  const { conn, wallets, publicClient, scenario } = await setup();
  const blockBefore = await publicClient.getBlockNumber();
  const timeBefore = await conn.networkHelpers.time.latest();
  const offsets = [0n, 249n, 250n, 500n, 1000n, 2000n];
  const curve = await probeCurve(conn, scenario, offsets);
  assert.deepEqual(curve, [0n, 0n, 250_000n, 500_000n, 1_000_000n, 1_000_000n]);
  assert.equal(await publicClient.getBlockNumber(), blockBefore);
  assert.equal(await conn.networkHelpers.time.latest(), timeBefore);
  const real = await releaseAt(conn, scenario, scenario.start + 300n, wallets[2]);
  assert.deepEqual(real, { amount: 300_000n, blockTimestamp: scenario.start + 300n });
});

test("probeCurve matches the reference formula, including rounding down", async () => {
  const params: VestingParams = { total: 1_000_003n, startIn: 500n, durationSeconds: 997n, cliffSeconds: 100n };
  const { conn, scenario } = await setup(params);
  const offsets = [0n, 1n, 99n, 100n, 101n, 166n, 500n, 996n, 997n, 998n, 3000n];
  const curve = await probeCurve(conn, scenario, offsets);
  assert.deepEqual(
    curve,
    offsets.map((offset) => expectedVested(scenario, scenario.start + offset)),
  );
  assert.equal(curve[5], 166_499n, "1_000_003 * 166 / 997 = 166_499.998 rounds down, not to the nearest");
});

test("releasing in steps pays the same total as one release at the end", async () => {
  const { conn, wallets, scenario } = await setup();
  const snapshot = await conn.networkHelpers.takeSnapshot();
  let paid = 0n;
  for (const offset of [100n, 300n, 450n, 800n, 1000n]) {
    const { amount } = await releaseAt(conn, scenario, scenario.start + offset, wallets[2]);
    paid += amount;
    assert.equal(paid, expectedVested(scenario, scenario.start + offset));
  }
  assert.equal(await scenario.token.read.balanceOf([scenario.beneficiary]), 1_000_000n);
  await snapshot.restore();
  assert.equal(await scenario.token.read.balanceOf([scenario.beneficiary]), 0n);
  const single = await releaseAt(conn, scenario, scenario.end, wallets[2]);
  assert.equal(single.amount, 1_000_000n);
  assert.equal(await scenario.token.read.balanceOf([scenario.beneficiary]), 1_000_000n);
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a vesting test is a sequence of "go to second `t`, then look". Reading uses `increaseTo`,
which mines a block stamped `t`, so a read-only call sees exactly that second. Sending a transaction
at an exact second needs `setNextBlockTimestamp(t)` before it, because the transaction itself is
what mines the block. Snapshots let a probe look at many moments without disturbing the test that
called it.

**TypeScript concepts:**

- `time.increaseTo(t)` mines a block with timestamp `t`; `time.setNextBlockTimestamp(t)` only fixes the
  time of the next block ([Hardhat Network Helpers](https://hardhat.org/docs/plugins/hardhat-network-helpers)).
- `takeSnapshot()` returns an object whose `restore()` rewinds blocks and the clock.
- `parseEventLogs` decodes events from a receipt; `getBlock({ blockNumber })` gives the block time.
- Sequential `await` in a `for` loop keeps the chain operations in order.

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import type { ContractReturnType } from "@nomicfoundation/hardhat-viem/types";
import { parseEventLogs, type Address } from "viem";

type Connection = Awaited<ReturnType<typeof network.create>>;
type Wallet = Awaited<ReturnType<Connection["viem"]["getWalletClients"]>>[number];
export type VestingToken = ContractReturnType<"VestingToken1247">;
export type TokenVesting = ContractReturnType<"TokenVesting1247">;

export interface VestingParams {
  total: bigint;
  startIn: bigint;
  durationSeconds: bigint;
  cliffSeconds: bigint;
}

export interface VestingScenario {
  token: VestingToken;
  vesting: TokenVesting;
  beneficiary: Address;
  start: bigint;
  cliff: bigint;
  end: bigint;
  total: bigint;
}

export async function setupVesting(conn: Connection, params: VestingParams): Promise<VestingScenario> {
  const { viem, networkHelpers } = conn;
  const [, beneficiary] = await viem.getWalletClients();
  const start = BigInt(await networkHelpers.time.latest()) + params.startIn;
  const token = await viem.deployContract("VestingToken1247", [params.total]);
  const vesting = await viem.deployContract("TokenVesting1247", [
    beneficiary.account.address,
    start,
    params.durationSeconds,
    params.cliffSeconds,
  ]);
  await token.write.transfer([vesting.address, params.total]);
  return {
    token,
    vesting,
    beneficiary: beneficiary.account.address,
    start,
    cliff: start + params.cliffSeconds,
    end: start + params.durationSeconds,
    total: params.total,
  };
}

export async function releasableAt(conn: Connection, scenario: VestingScenario, timestamp: bigint): Promise<bigint> {
  await conn.networkHelpers.time.increaseTo(timestamp);
  return scenario.vesting.read.releasable([scenario.token.address]);
}

export async function releaseAt(
  conn: Connection,
  scenario: VestingScenario,
  timestamp: bigint,
  caller: Wallet,
): Promise<{ amount: bigint; blockTimestamp: bigint }> {
  const publicClient = await conn.viem.getPublicClient();
  await conn.networkHelpers.time.setNextBlockTimestamp(timestamp);
  const hash = await scenario.vesting.write.release([scenario.token.address], { account: caller.account });
  const receipt = await publicClient.waitForTransactionReceipt({ hash });
  const block = await publicClient.getBlock({ blockNumber: receipt.blockNumber });
  const [released] = parseEventLogs({ abi: scenario.vesting.abi, eventName: "ERC20Released", logs: receipt.logs });
  return { amount: released.args.amount, blockTimestamp: block.timestamp };
}

export async function probeCurve(conn: Connection, scenario: VestingScenario, offsets: bigint[]): Promise<bigint[]> {
  const snapshot = await conn.networkHelpers.takeSnapshot();
  const curve: bigint[] = [];
  for (const offset of offsets) {
    curve.push(await releasableAt(conn, scenario, scenario.start + offset));
  }
  await snapshot.restore();
  return curve;
}

const PARAMS: VestingParams = { total: 1_000_000n, startIn: 1000n, durationSeconds: 1000n, cliffSeconds: 250n };

/** The schedule as the statement defines it, used as the reference model of the tests. */
function expectedVested(s: VestingScenario, timestamp: bigint): bigint {
  if (timestamp < s.cliff) return 0n;
  if (timestamp >= s.end) return s.total;
  return (s.total * (timestamp - s.start)) / (s.end - s.start);
}

async function setup(params: VestingParams = PARAMS) {
  const conn = await network.create();
  const wallets = await conn.viem.getWalletClients();
  const publicClient = await conn.viem.getPublicClient();
  const scenario = await setupVesting(conn, params);
  return { conn, wallets, publicClient, scenario };
}
```

Full tested solution: [`ts/src/solutions/p1247_time_travel_vesting_tests.ts`](../ts/src/solutions/p1247_time_travel_vesting_tests.ts)

</details>
