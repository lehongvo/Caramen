# Problem 1246: Reorg-Safe Event Indexer

- **Difficulty:** Hard
- **Topics:** `getLogs` pagination, confirmation depth, block-hash checkpoints, chain reorganisations, `evm_snapshot`/`evm_revert`, viem
- **Source:** Original · [viem: getLogs](https://viem.sh/docs/actions/public/getLogs), [Hardhat Network Helpers: takeSnapshot](https://hardhat.org/docs/plugins/hardhat-network-helpers), [ethereum.org: Blocks](https://ethereum.org/en/developers/docs/blocks/)

## Real-world context

**From job descriptions:** a protocol role for engineers who also build the off-chain services around
the contracts, which the posting lists as "execution bots, relayers, solvers, keepers, or indexers"
([Fomo: Staff Protocol Engineer](https://web3.career/staff-protocol-engineer-fomo/156222)).

An indexer copies contract events into a database for the app and for keepers to read. The classic
production bug is an indexer that keeps rows of a block that was later replaced by a reorganisation,
so a balance or a position shows up twice or never existed.

## Problem

The given contract `contracts/TransferToken1246.sol` is an ERC-20 whose `Transfer` events (the mint in
the constructor included) you index. `TRANSFER_EVENT` is the event definition to pass to `getLogs`.
Build two things.

**1. `fetchTransfers(client, token, fromBlock, toBlock, pageSize)`** reads the `Transfer` logs of the
address `token` for the blocks `fromBlock..=toBlock` with paginated `getLogs` calls. Node providers cap
the block range of one `getLogs` request, so the range is split into consecutive windows of at most
`pageSize` blocks: `[fromBlock, fromBlock + pageSize - 1]`, then the next `pageSize` blocks, and so on;
the last window ends at `toBlock`. It makes exactly one `getLogs` call per window, in ascending order
(pass `strict: true`), and returns `{ rows, pages }`: the rows in call order and the number of calls.
Each row is `{ blockNumber, blockHash, logIndex, transactionHash, from, to, value }`.
`fromBlock > toBlock` makes no call and returns `{ rows: [], pages: 0 }`. `pageSize < 1n` throws
`Error("pageSize must be positive")` before anything else.

**2. `class TransferIndexer`** keeps rows in memory and syncs them from the chain.
`new TransferIndexer(client, { token, startBlock, confirmations, pageSize })`, where `startBlock` is the
first block to index (the deployment block) and `confirmations` is how many blocks must sit on top of a
block before its logs are stored (`0n` stores up to the head).

- `cursor()` is the last block whose logs are stored: `startBlock - 1n` before the first sync, and the
  last checkpoint's block number afterwards.
- `rows()` returns a copy of the stored rows ordered by `(blockNumber, logIndex)`.
- `sync()` brings the index up to date and returns `{ head, cursor, pages, added, removed }`:
  1. `head` is `getBlockNumber()`.
  2. **Rewind.** The indexer keeps a list of checkpoints `{ blockNumber, blockHash }`. Look at the newest
     checkpoint: it is still valid when `blockNumber <= head` and `getBlock({ blockNumber })` returns the
     same hash. While the newest checkpoint is not valid, drop it. After that, delete every stored row
     whose `blockNumber` is greater than the new `cursor()`; `removed` is the number of rows deleted.
     (Only the newest checkpoint is checked once it is valid: a block hash commits to all its ancestors.)
  3. **Fetch.** `target = head - confirmations`. When `target > cursor()`, call
     `fetchTransfers(client, token, cursor() + 1n, target, pageSize)`, append its rows and add a
     checkpoint for `target` with the hash `getBlock({ blockNumber: target })` returns now (read it
     after the logs). `pages` and `added` are the call count and the number of rows appended; both are
     `0` when nothing was fetched, and then no `getLogs` call is made.
  4. The returned `cursor` is `cursor()` after the sync.

A reorganisation deeper than `confirmations` is the case the checkpoints exist for. The tests simulate
one with a snapshot: `networkHelpers.takeSnapshot()`, mine some blocks, then `snapshot.restore()` rewinds
the chain and different transactions can take the place of the old ones.

## Examples

```text
chain: block 1 deploys the token (mint), blocks 2..5 hold one transfer each, head = 5
fetchTransfers(client, token, 1n, 5n, 2n)  -> windows [1,2] [3,4] [5,5], pages 3, rows from blocks 1..5
fetchTransfers(client, token, 4n, 3n, 2n)  -> { rows: [], pages: 0 }
indexer { startBlock: 1n, confirmations: 2n, pageSize: 2n }
  sync()  -> { head: 5n, cursor: 3n, pages: 2, added: 3, removed: 0 }    (target = 5 - 2 = 3)
  sync()  -> { head: 5n, cursor: 3n, pages: 0, added: 0, removed: 0 }    (nothing new, no getLogs call)
after a reorg replaced block 3 (and a few more blocks were mined)
  sync()  -> the rows of the old block 3 are removed and the new chain's rows are added
```

## Constraints

- Block numbers are `bigint`; `logIndex` is a `number`; `from` and `to` are the checksummed addresses that
  viem decodes from the log.
- Only `getBlockNumber`, `getBlock` and `getLogs` of the client are used (`LogClient`).
- Run `npx hardhat build` once before the tests so that the typed contract names exist.

## Hints

1. A window ends at `min(from + pageSize - 1n, toBlock)`; the next window starts at `from + pageSize`.
2. Keep the checkpoints in an array with the newest last; the rewind is a loop that pops while the
   newest checkpoint no longer matches the chain.
3. `getBlock({ blockNumber })` throws for a block that does not exist, so test `blockNumber <= head`
   before calling it.

## Starter code

Write your code in [`ts/src/practice/p1246_reorg_safe_event_indexer.ts`](../ts/src/practice/p1246_reorg_safe_event_indexer.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1246_reorg_safe_event_indexer.ts
```

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import { getAddress, parseAbiItem, type Address, type Hex } from "viem";

type Viem = Awaited<ReturnType<typeof network.create>>["viem"];
type PublicClient = Awaited<ReturnType<Viem["getPublicClient"]>>;
export type LogClient = Pick<PublicClient, "getBlockNumber" | "getBlock" | "getLogs">;

export const TRANSFER_EVENT = parseAbiItem("event Transfer(address indexed from, address indexed to, uint256 value)");

export interface TransferRow {
  blockNumber: bigint;
  blockHash: Hex;
  logIndex: number;
  transactionHash: Hex;
  from: Address;
  to: Address;
  value: bigint;
}

export interface IndexerConfig {
  token: Address;
  startBlock: bigint;
  confirmations: bigint;
  pageSize: bigint;
}

export interface SyncReport {
  head: bigint;
  cursor: bigint;
  pages: number;
  added: number;
  removed: number;
}

export async function fetchTransfers(
  client: LogClient,
  token: Address,
  fromBlock: bigint,
  toBlock: bigint,
  pageSize: bigint,
): Promise<{ rows: TransferRow[]; pages: number }> {
  throw new Error("Write your solution here");
}

export class TransferIndexer {

  constructor(client: LogClient, config: IndexerConfig) {
    throw new Error("Write your solution here");
  }

  cursor(): bigint {
    throw new Error("Write your solution here");
  }

  rows(): TransferRow[] {
    throw new Error("Write your solution here");
  }

  async sync(): Promise<SyncReport> {
    throw new Error("Write your solution here");
  }
}

type Wallet = Awaited<ReturnType<Viem["getWalletClients"]>>[number];
type Token = Awaited<ReturnType<typeof deployToken>>;

async function deployToken(viem: Viem, symbol: string) {
  return viem.deployContract("TransferToken1246", [`${symbol} Token`, symbol, 1_000_000n]);
}

/** Sends one transfer from `from` and mines it in its own block (automine). */
async function send(token: Token, from: Wallet, to: Address, value: bigint): Promise<void> {
  await token.write.transfer([to, value], { account: from.account });
}

/** Wraps a client so that the `[fromBlock, toBlock]` window of every `getLogs` call is recorded. */
function recordWindows(client: PublicClient): { client: LogClient; windows: [bigint, bigint][] } {
  const windows: [bigint, bigint][] = [];
  const getLogs = ((args: Parameters<PublicClient["getLogs"]>[0]) => {
    windows.push([args?.fromBlock as bigint, args?.toBlock as bigint]);
    return client.getLogs(args);
  }) as PublicClient["getLogs"];
  return { client: { getBlockNumber: client.getBlockNumber, getBlock: client.getBlock, getLogs }, windows };
}

function summary(rows: TransferRow[]): [bigint, bigint][] {
  return rows.map((row) => [row.blockNumber, row.value]);
}

async function setup() {
  const { viem, networkHelpers } = await network.create();
  const publicClient = await viem.getPublicClient();
  const wallets = await viem.getWalletClients();
  const token = await deployToken(viem, "IDX");
  const startBlock = await publicClient.getBlockNumber();
  return { viem, networkHelpers, publicClient, wallets, token, startBlock };
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("fetchTransfers splits the range into windows of at most pageSize blocks", async () => {
  const { publicClient, wallets, token, startBlock } = await setup();
  for (const value of [10n, 20n, 30n, 40n]) {
    await send(token, wallets[0], wallets[1].account.address, value);
  }
  assert.equal(startBlock, 1n);
  assert.equal(await publicClient.getBlockNumber(), 5n);
  const spy = recordWindows(publicClient);
  const { rows, pages } = await fetchTransfers(spy.client, token.address, 1n, 5n, 2n);
  assert.equal(pages, 3);
  assert.deepEqual(spy.windows, [
    [1n, 2n],
    [3n, 4n],
    [5n, 5n],
  ]);
  assert.deepEqual(summary(rows), [
    [1n, 1_000_000n],
    [2n, 10n],
    [3n, 20n],
    [4n, 30n],
    [5n, 40n],
  ]);
  assert.equal(rows[0].from, "0x0000000000000000000000000000000000000000");
  assert.equal(rows[1].to, getAddress(wallets[1].account.address));
  assert.equal(rows[1].logIndex, 0);
  assert.equal((await publicClient.getBlock({ blockNumber: 3n })).hash, rows[2].blockHash);
});

test("fetchTransfers makes no call for an empty range and rejects a zero page size", async () => {
  const { publicClient, token } = await setup();
  const spy = recordWindows(publicClient);
  assert.deepEqual(await fetchTransfers(spy.client, token.address, 4n, 3n, 2n), { rows: [], pages: 0 });
  assert.equal(spy.windows.length, 0);
  await assert.rejects(fetchTransfers(spy.client, token.address, 1n, 3n, 0n), /pageSize must be positive/);
  assert.equal(spy.windows.length, 0);
});

test("fetchTransfers returns only the Transfer events of the requested token", async () => {
  const { viem, publicClient, wallets, token } = await setup();
  const other = await deployToken(viem, "OTH");
  await send(token, wallets[0], wallets[1].account.address, 5n);
  await send(other, wallets[0], wallets[2].account.address, 6n);
  await token.write.approve([wallets[2].account.address, 7n]);
  const { rows } = await fetchTransfers(publicClient, token.address, 0n, await publicClient.getBlockNumber(), 100n);
  assert.deepEqual(
    rows.map((row) => row.value),
    [1_000_000n, 5n],
  );
});

test("the confirmation depth keeps the newest blocks out of the index until they are buried", async () => {
  const { networkHelpers, publicClient, wallets, token, startBlock } = await setup();
  const indexer = new TransferIndexer(publicClient, { token: token.address, startBlock, confirmations: 2n, pageSize: 2n });
  assert.equal(indexer.cursor(), 0n);
  assert.deepEqual(indexer.rows(), []);
  for (const value of [10n, 20n, 30n, 40n]) {
    await send(token, wallets[0], wallets[1].account.address, value);
  }
  assert.deepEqual(await indexer.sync(), { head: 5n, cursor: 3n, pages: 2, added: 3, removed: 0 });
  assert.deepEqual(summary(indexer.rows()), [
    [1n, 1_000_000n],
    [2n, 10n],
    [3n, 20n],
  ]);
  assert.deepEqual(await indexer.sync(), { head: 5n, cursor: 3n, pages: 0, added: 0, removed: 0 });
  await networkHelpers.mine(2);
  assert.deepEqual(await indexer.sync(), { head: 7n, cursor: 5n, pages: 1, added: 2, removed: 0 });
  assert.deepEqual(
    indexer.rows().map((row) => row.value),
    [1_000_000n, 10n, 20n, 30n, 40n],
  );
});

test("a sync with nothing new does not call getLogs", async () => {
  const { publicClient, wallets, token, startBlock } = await setup();
  const spy = recordWindows(publicClient);
  const indexer = new TransferIndexer(spy.client, { token: token.address, startBlock, confirmations: 0n, pageSize: 10n });
  await send(token, wallets[0], wallets[1].account.address, 1n);
  await indexer.sync();
  assert.deepEqual(spy.windows, [[1n, 2n]]);
  const report = await indexer.sync();
  assert.deepEqual(report, { head: 2n, cursor: 2n, pages: 0, added: 0, removed: 0 });
  assert.equal(spy.windows.length, 1);
});

test("a reorganisation inside the confirmation depth never reaches the index", async () => {
  const { networkHelpers, publicClient, wallets, token, startBlock } = await setup();
  const indexer = new TransferIndexer(publicClient, { token: token.address, startBlock, confirmations: 2n, pageSize: 5n });
  await send(token, wallets[0], wallets[1].account.address, 10n);
  const snapshot = await networkHelpers.takeSnapshot();
  await send(token, wallets[0], wallets[1].account.address, 20n);
  await send(token, wallets[0], wallets[1].account.address, 30n);
  assert.deepEqual(await indexer.sync(), { head: 4n, cursor: 2n, pages: 1, added: 2, removed: 0 });
  await snapshot.restore();
  await send(token, wallets[0], wallets[2].account.address, 21n);
  await send(token, wallets[0], wallets[2].account.address, 31n);
  await send(token, wallets[0], wallets[2].account.address, 41n);
  const report = await indexer.sync();
  assert.deepEqual(report, { head: 5n, cursor: 3n, pages: 1, added: 1, removed: 0 });
  assert.deepEqual(summary(indexer.rows()), [
    [1n, 1_000_000n],
    [2n, 10n],
    [3n, 21n],
  ]);
});

test("a deeper reorganisation rewinds to the last valid checkpoint and re-indexes the new chain", async () => {
  const { networkHelpers, publicClient, wallets, token, startBlock } = await setup();
  const indexer = new TransferIndexer(publicClient, { token: token.address, startBlock, confirmations: 0n, pageSize: 2n });
  await send(token, wallets[0], wallets[1].account.address, 10n);
  assert.deepEqual(await indexer.sync(), { head: 2n, cursor: 2n, pages: 1, added: 2, removed: 0 });
  const snapshot = await networkHelpers.takeSnapshot();
  await send(token, wallets[0], wallets[1].account.address, 20n);
  await send(token, wallets[0], wallets[1].account.address, 30n);
  assert.deepEqual(await indexer.sync(), { head: 4n, cursor: 4n, pages: 1, added: 2, removed: 0 });

  await snapshot.restore();
  await send(token, wallets[0], wallets[2].account.address, 25n);
  await send(token, wallets[0], wallets[2].account.address, 35n);
  await send(token, wallets[0], wallets[2].account.address, 45n);
  assert.deepEqual(await indexer.sync(), { head: 5n, cursor: 5n, pages: 2, added: 3, removed: 2 });

  assert.deepEqual(summary(indexer.rows()), [
    [1n, 1_000_000n],
    [2n, 10n],
    [3n, 25n],
    [4n, 35n],
    [5n, 45n],
  ]);
  const canonical = await fetchTransfers(publicClient, token.address, startBlock, 5n, 10n);
  assert.deepEqual(indexer.rows(), canonical.rows);
});

test("a reorganisation to a shorter chain drops the checkpoints above the new head", async () => {
  const { networkHelpers, publicClient, wallets, token, startBlock } = await setup();
  const indexer = new TransferIndexer(publicClient, { token: token.address, startBlock, confirmations: 0n, pageSize: 3n });
  await send(token, wallets[0], wallets[1].account.address, 10n);
  await indexer.sync();
  const snapshot = await networkHelpers.takeSnapshot();
  await send(token, wallets[0], wallets[1].account.address, 20n);
  await send(token, wallets[0], wallets[1].account.address, 30n);
  await send(token, wallets[0], wallets[1].account.address, 40n);
  assert.deepEqual(await indexer.sync(), { head: 5n, cursor: 5n, pages: 1, added: 3, removed: 0 });

  await snapshot.restore();
  await send(token, wallets[0], wallets[2].account.address, 22n);
  const report = await indexer.sync();
  assert.deepEqual(report, { head: 3n, cursor: 3n, pages: 1, added: 1, removed: 3 });
  assert.deepEqual(summary(indexer.rows()), [
    [1n, 1_000_000n],
    [2n, 10n],
    [3n, 22n],
  ]);
});

test("a reorganisation that empties a block removes its rows", async () => {
  const { networkHelpers, publicClient, wallets, token, startBlock } = await setup();
  const indexer = new TransferIndexer(publicClient, { token: token.address, startBlock, confirmations: 1n, pageSize: 4n });
  await send(token, wallets[0], wallets[1].account.address, 10n);
  const snapshot = await networkHelpers.takeSnapshot();
  await send(token, wallets[0], wallets[1].account.address, 20n);
  await networkHelpers.mine(1);
  assert.deepEqual(await indexer.sync(), { head: 4n, cursor: 3n, pages: 1, added: 3, removed: 0 });

  await snapshot.restore();
  await networkHelpers.mine(3);
  assert.deepEqual(await indexer.sync(), { head: 5n, cursor: 4n, pages: 1, added: 2, removed: 3 });
  assert.deepEqual(summary(indexer.rows()), [
    [1n, 1_000_000n],
    [2n, 10n],
  ]);
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a stored row is only as good as the block that holds it. The checkpoints remember the hash of
the block at the end of every sync; if the chain no longer has that hash, everything stored after the
previous valid checkpoint is suspect and is deleted and fetched again. The confirmation depth makes this
rare: a block that already has `confirmations` blocks on top is not stored until then, so the common
one-block reorganisation never reaches the database.

**TypeScript concepts:**

- `getLogs` with an `event` definition and `strict: true` returns typed `args`; ranges are `bigint`.
- A loop with a `bigint` counter walks the windows; `Pick<PublicClient, ...>` narrows a client to the
  methods the code needs, which also makes it easy to wrap for a test.
- A class with private fields keeps the checkpoints and rows; `async` methods await sequential RPC calls.
- `networkHelpers.takeSnapshot()` and `snapshot.restore()` rewind the in-process chain, which is how a
  reorganisation is simulated ([Hardhat Network Helpers](https://hardhat.org/docs/plugins/hardhat-network-helpers)).

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import { getAddress, parseAbiItem, type Address, type Hex } from "viem";

type Viem = Awaited<ReturnType<typeof network.create>>["viem"];
type PublicClient = Awaited<ReturnType<Viem["getPublicClient"]>>;
export type LogClient = Pick<PublicClient, "getBlockNumber" | "getBlock" | "getLogs">;

export const TRANSFER_EVENT = parseAbiItem("event Transfer(address indexed from, address indexed to, uint256 value)");

export interface TransferRow {
  blockNumber: bigint;
  blockHash: Hex;
  logIndex: number;
  transactionHash: Hex;
  from: Address;
  to: Address;
  value: bigint;
}

export interface IndexerConfig {
  token: Address;
  startBlock: bigint;
  confirmations: bigint;
  pageSize: bigint;
}

export interface SyncReport {
  head: bigint;
  cursor: bigint;
  pages: number;
  added: number;
  removed: number;
}

export async function fetchTransfers(
  client: LogClient,
  token: Address,
  fromBlock: bigint,
  toBlock: bigint,
  pageSize: bigint,
): Promise<{ rows: TransferRow[]; pages: number }> {
  if (pageSize < 1n) {
    throw new Error("pageSize must be positive");
  }
  const rows: TransferRow[] = [];
  let pages = 0;
  for (let from = fromBlock; from <= toBlock; from += pageSize) {
    const to = from + pageSize - 1n < toBlock ? from + pageSize - 1n : toBlock;
    const logs = await client.getLogs({ address: token, event: TRANSFER_EVENT, fromBlock: from, toBlock: to, strict: true });
    pages += 1;
    for (const log of logs) {
      rows.push({
        blockNumber: log.blockNumber,
        blockHash: log.blockHash,
        logIndex: log.logIndex,
        transactionHash: log.transactionHash,
        from: log.args.from,
        to: log.args.to,
        value: log.args.value,
      });
    }
  }
  return { rows, pages };
}

export class TransferIndexer {
  private readonly client: LogClient;
  private readonly config: IndexerConfig;
  private stored: TransferRow[] = [];
  private checkpoints: { blockNumber: bigint; blockHash: Hex }[] = [];

  constructor(client: LogClient, config: IndexerConfig) {
    this.client = client;
    this.config = config;
  }

  cursor(): bigint {
    const newest = this.checkpoints[this.checkpoints.length - 1];
    return newest === undefined ? this.config.startBlock - 1n : newest.blockNumber;
  }

  rows(): TransferRow[] {
    return [...this.stored];
  }

  async sync(): Promise<SyncReport> {
    const head = await this.client.getBlockNumber();

    while (this.checkpoints.length > 0) {
      const newest = this.checkpoints[this.checkpoints.length - 1];
      if (newest.blockNumber <= head) {
        const block = await this.client.getBlock({ blockNumber: newest.blockNumber });
        if (block.hash === newest.blockHash) {
          break;
        }
      }
      this.checkpoints.pop();
    }
    const kept = this.stored.filter((row) => row.blockNumber <= this.cursor());
    const removed = this.stored.length - kept.length;
    this.stored = kept;

    const target = head - this.config.confirmations;
    let pages = 0;
    let added = 0;
    if (target > this.cursor()) {
      const { token, pageSize } = this.config;
      const fetched = await fetchTransfers(this.client, token, this.cursor() + 1n, target, pageSize);
      const block = await this.client.getBlock({ blockNumber: target });
      this.stored.push(...fetched.rows);
      this.checkpoints.push({ blockNumber: target, blockHash: block.hash });
      pages = fetched.pages;
      added = fetched.rows.length;
    }
    return { head, cursor: this.cursor(), pages, added, removed };
  }
}

type Wallet = Awaited<ReturnType<Viem["getWalletClients"]>>[number];
type Token = Awaited<ReturnType<typeof deployToken>>;

async function deployToken(viem: Viem, symbol: string) {
  return viem.deployContract("TransferToken1246", [`${symbol} Token`, symbol, 1_000_000n]);
}

/** Sends one transfer from `from` and mines it in its own block (automine). */
async function send(token: Token, from: Wallet, to: Address, value: bigint): Promise<void> {
  await token.write.transfer([to, value], { account: from.account });
}

/** Wraps a client so that the `[fromBlock, toBlock]` window of every `getLogs` call is recorded. */
function recordWindows(client: PublicClient): { client: LogClient; windows: [bigint, bigint][] } {
  const windows: [bigint, bigint][] = [];
  const getLogs = ((args: Parameters<PublicClient["getLogs"]>[0]) => {
    windows.push([args?.fromBlock as bigint, args?.toBlock as bigint]);
    return client.getLogs(args);
  }) as PublicClient["getLogs"];
  return { client: { getBlockNumber: client.getBlockNumber, getBlock: client.getBlock, getLogs }, windows };
}

function summary(rows: TransferRow[]): [bigint, bigint][] {
  return rows.map((row) => [row.blockNumber, row.value]);
}

async function setup() {
  const { viem, networkHelpers } = await network.create();
  const publicClient = await viem.getPublicClient();
  const wallets = await viem.getWalletClients();
  const token = await deployToken(viem, "IDX");
  const startBlock = await publicClient.getBlockNumber();
  return { viem, networkHelpers, publicClient, wallets, token, startBlock };
}
```

Full tested solution: [`ts/src/solutions/p1246_reorg_safe_event_indexer.ts`](../ts/src/solutions/p1246_reorg_safe_event_indexer.ts)

</details>
