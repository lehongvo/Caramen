# Problem 1249: Estimate the L1 Data Fee on a Simulated OP Chain

- **Difficulty:** Hard
- **Topics:** OP Stack fees, L1 data fee, Fjord FastLZ estimator, `GasPriceOracle` predeploy, `L1Block`, `serializeTransaction`, Hardhat `chainType: "op"`, `setStorageAt`
- **Source:** Original · [Optimism spec: Fjord L1 cost](https://specs.optimism.io/protocol/fjord/exec-engine.html), [Optimism spec: Fjord predeploys](https://specs.optimism.io/protocol/fjord/predeploys.html), [Hardhat: multichain support (OP Stack)](https://hardhat.org/docs/explanations/multichain-support), [viem: estimateL1Fee](https://viem.sh/op-stack/actions/estimateL1Fee)

## Real-world context

**From job descriptions:** a stablecoin and payments role that expects engineers to "connect contracts to backend services through Ethers or Web3"
([KOR Protocol: Senior Smart Contract Engineer](https://web3.career/senior-smart-contract-engineer-kor-protocol/156733)).

A backend that pays gas for users, quotes a fee or budgets a relayer on Base or OP Mainnet must add the L1
data fee to the execution fee, and that fee moves with the price of Ethereum blob space. Estimating it
and checking the estimate against what the chain really charged is routine work for such a service.

## Problem

`network.create({ chainType: "op" })` gives an in-process OP Stack chain (chain id 31337) that has the
OP predeploys. A transaction on it pays `gasUsed * effectiveGasPrice` for execution plus an **L1 data
fee** for posting its bytes to Ethereum. The `GasPriceOracle` predeploy at
`0x420000000000000000000000000000000000000F` reads its inputs from the `L1Block` predeploy at
`0x4200000000000000000000000000000000000015`. After the Fjord upgrade the fee is

```text
l1FeeScaled          = baseFeeScalar * l1BaseFee * 16 + blobBaseFeeScalar * blobBaseFee
estimatedSizeScaled  = max(100 * 1_000_000, -42_585_600 + 836_500 * fastlzSize)
l1Fee                = estimatedSizeScaled * l1FeeScaled / 1_000_000_000_000        (integer division)
```

where `fastlzSize` is the FastLZ-compressed size of the transaction in bytes. The oracle estimates it
for an unsigned transaction as `flz(unsignedBytes) + 68`, the 68 standing for the missing signature.
The oracle also offers `getL1FeeUpperBound(unsignedTxSize)`, which assumes the worst compression:
`txSize = unsignedTxSize + 68` and `fastlzSize = txSize + txSize / 255 + 16` (integer division).
Build six functions. `client` is the public client of an OP connection.

- `readOracleParams(client)` reads `baseFeeScalar`, `blobBaseFeeScalar`, `l1BaseFee` and `blobBaseFee`
  from the oracle with `oracleAbi` and returns them as `bigint` fields of `OracleParams`.
  (The two scalars are `uint32`: viem decodes them as `number`.)
- `fjordL1Fee(params, fastlzSize)` computes the formula above locally.
- `l1FeeUpperBound(params, unsignedTxSize)` is the local twin of the oracle's `getL1FeeUpperBound`.
- `estimateL1Fee(client, tx)` serializes the unsigned EIP-1559 transaction `tx` (with the chain id of
  `client`; no signature) with `serializeTransaction` and returns the oracle's `getL1Fee` for those bytes.
- `estimateTotalFee(client, tx)` returns `{ l2Fee, l1Fee, total }`: `l2Fee = gas * maxFeePerGas` (the
  most the execution can cost), `l1Fee` from `estimateL1Fee`, and their sum.
- `setL1Fees(networkHelpers, fees)` simulates a change of the L1 gas market on the simulated chain. It
  writes `fees.l1BaseFee` to storage slot `1` of `L1Block` (its `basefee`) and `fees.blobBaseFee` to
  slot `7` (its `blobBaseFee`) with `networkHelpers.setStorageAt`, as 32-byte values; a field that is
  `undefined` is left alone. The change is visible to the oracle at once and applies to the next transaction.

## Examples

```text
default oracle values on the simulated chain: baseFeeScalar 5227, blobBaseFeeScalar 1014213,
                                              l1BaseFee 10 gwei, blobBaseFee 10 gwei
fjordL1Fee(defaults, 50n)    -> 1_097_845_000_000n     (below the 100-byte floor)
fjordL1Fee(defaults, 184n)   -> 1_222_235_229_880n
l1FeeUpperBound(defaults, 100n) -> 1_222_235_229_880n  (txSize 168, fastlzSize 168 + 0 + 16 = 184)
estimateTotalFee(plain transfer, gas 21_000, maxFeePerGas 2 gwei)
                             -> { l2Fee: 42_000_000_000_000n, l1Fee: 1_097_845_000_000n, total: 43_097_845_000_000n }
after setL1Fees({ l1BaseFee: 40 gwei }) the same plain transfer has an L1 fee of 1_348_741_000_000n
```

## Constraints

- All amounts are `bigint` wei; `nonce` is a `number`.
- Use viem's `serializeTransaction` for the bytes; do not hand-write RLP.
- Run `npx hardhat build` once before the tests so that the typed contract names exist.

## Hints

1. `max` of two `bigint` values: `a > b ? a : b`. Do the multiplications before the single division.
2. `serializeTransaction({ type: "eip1559", chainId, ...tx })` without a `signature` gives the unsigned bytes.
3. `networkHelpers.setStorageAt(address, slot, value)` takes the value as a 32-byte hex string:
   `pad(toHex(amount), { size: 32 })`.

## Starter code

Write your code in [`ts/src/practice/p1249_op_chain_l1_fee_estimate.ts`](../ts/src/practice/p1249_op_chain_l1_fee_estimate.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1249_op_chain_l1_fee_estimate.ts
```

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import { encodeFunctionData, pad, parseAbi, serializeTransaction, toHex, type Address, type Hex } from "viem";

type OpConnection = Awaited<ReturnType<typeof network.create<"op">>>;
type OpPublicClient = Awaited<ReturnType<OpConnection["viem"]["getPublicClient"]>>;
export type OpClient = Pick<OpPublicClient, "readContract" | "getChainId">;
export type NetworkHelpers = OpConnection["networkHelpers"];

export const GAS_PRICE_ORACLE: Address = "0x420000000000000000000000000000000000000F";
export const L1_BLOCK: Address = "0x4200000000000000000000000000000000000015";

export const oracleAbi = parseAbi([
  "function baseFeeScalar() view returns (uint32)",
  "function blobBaseFeeScalar() view returns (uint32)",
  "function l1BaseFee() view returns (uint256)",
  "function blobBaseFee() view returns (uint256)",
  "function getL1Fee(bytes _data) view returns (uint256)",
  "function getL1FeeUpperBound(uint256 _unsignedTxSize) view returns (uint256)",
]);

export interface OracleParams {
  baseFeeScalar: bigint;
  blobBaseFeeScalar: bigint;
  l1BaseFee: bigint;
  blobBaseFee: bigint;
}

export interface Eip1559Tx {
  to: Address;
  data: Hex;
  value: bigint;
  nonce: number;
  gas: bigint;
  maxFeePerGas: bigint;
  maxPriorityFeePerGas: bigint;
}

export interface FeeEstimate {
  l2Fee: bigint;
  l1Fee: bigint;
  total: bigint;
}

export interface L1Fees {
  l1BaseFee?: bigint;
  blobBaseFee?: bigint;
}

export async function readOracleParams(client: OpClient): Promise<OracleParams> {
  throw new Error("Write your solution here");
}

export function fjordL1Fee(params: OracleParams, fastlzSize: bigint): bigint {
  throw new Error("Write your solution here");
}

export function l1FeeUpperBound(params: OracleParams, unsignedTxSize: bigint): bigint {
  throw new Error("Write your solution here");
}

export async function estimateL1Fee(client: OpClient, tx: Eip1559Tx): Promise<bigint> {
  throw new Error("Write your solution here");
}

export async function estimateTotalFee(client: OpClient, tx: Eip1559Tx): Promise<FeeEstimate> {
  throw new Error("Write your solution here");
}

export async function setL1Fees(networkHelpers: NetworkHelpers, fees: L1Fees): Promise<void> {
  throw new Error("Write your solution here");
}

const GWEI = 1_000_000_000n;
const DEFAULTS: OracleParams = {
  baseFeeScalar: 5227n,
  blobBaseFeeScalar: 1_014_213n,
  l1BaseFee: 10n * GWEI,
  blobBaseFee: 10n * GWEI,
};
const WALLET_1: Address = "0x70997970C51812dc3A010C7d01b50e0d17dc79C8";
/** A plain ETH transfer: far below the 100-byte floor of the estimator. */
const TRANSFER: Eip1559Tx = {
  to: WALLET_1,
  data: "0x",
  value: 1n,
  nonce: 0,
  gas: 21_000n,
  maxFeePerGas: 2n * GWEI,
  maxPriorityFeePerGas: GWEI,
};
/** 300 bytes of calldata that FastLZ compresses only a little. */
const PAYLOAD = `0x${Array.from({ length: 300 }, (_, i) => ((i * 37 + 11) % 256).toString(16).padStart(2, "0")).join("")}` as Hex;

async function setup() {
  const conn = await network.create({ chainType: "op" });
  const publicClient = await conn.viem.getPublicClient();
  const wallets = await conn.viem.getWalletClients();
  const anchor = await conn.viem.deployContract("DataAnchor1249");
  return { conn, publicClient, wallets, anchor };
}

/** Sends `tx` from wallet 0 and splits what the chain charged into the execution fee and the L1 data fee. */
async function sendAndMeasure(conn: OpConnection, tx: Eip1559Tx) {
  const publicClient = await conn.viem.getPublicClient();
  const [wallet] = await conn.viem.getWalletClients();
  const hash = await wallet.sendTransaction(tx);
  const receipt = await publicClient.waitForTransactionReceipt({ hash });
  const address = wallet.account.address;
  const before = await publicClient.getBalance({ address, blockNumber: receipt.blockNumber - 1n });
  const after = await publicClient.getBalance({ address, blockNumber: receipt.blockNumber });
  const l2Fee = receipt.gasUsed * receipt.effectiveGasPrice;
  return { receipt, l2Fee, l1Fee: before - after - tx.value - l2Fee };
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("readOracleParams reads the four inputs of the L1 fee", async () => {
  const { publicClient } = await setup();
  assert.deepEqual(await readOracleParams(publicClient), DEFAULTS);
});

test("fjordL1Fee applies the size floor and the Fjord linear estimate", () => {
  assert.equal(fjordL1Fee(DEFAULTS, 0n), 1_097_845_000_000n);
  assert.equal(fjordL1Fee(DEFAULTS, 50n), 1_097_845_000_000n);
  assert.equal(fjordL1Fee(DEFAULTS, 170n), 1_097_845_000_000n, "836_500 * 170 - 42_585_600 is still below the floor");
  assert.equal(fjordL1Fee(DEFAULTS, 171n), 1_102_850_075_355n, "the first size above the floor");
  assert.equal(fjordL1Fee(DEFAULTS, 184n), 1_222_235_229_880n);
  assert.equal(fjordL1Fee(DEFAULTS, 300n), 2_287_518_147_180n);
  assert.equal(fjordL1Fee(DEFAULTS, 1000n), 8_715_949_544_680n);
  assert.equal(fjordL1Fee(DEFAULTS, 5000n), 45_449_843_244_680n);
});

test("fjordL1Fee follows the L1 base fee and the blob base fee", () => {
  const busy = { ...DEFAULTS, l1BaseFee: 40n * GWEI };
  assert.equal(fjordL1Fee(busy, 50n), 1_348_741_000_000n);
  assert.equal(fjordL1Fee(busy, 300n), 2_810_296_092_204n);
  const noBlobs = { ...DEFAULTS, blobBaseFee: 0n };
  assert.equal(fjordL1Fee(noBlobs, 50n), 83_632_000_000n);
  assert.equal(fjordL1Fee(noBlobs, 1000n), 663_966_491_008n);
});

test("l1FeeUpperBound matches the oracle's getL1FeeUpperBound", async () => {
  const { conn, publicClient } = await setup();
  assert.equal(l1FeeUpperBound(DEFAULTS, 0n), 1_097_845_000_000n);
  assert.equal(l1FeeUpperBound(DEFAULTS, 100n), 1_222_235_229_880n);
  assert.equal(l1FeeUpperBound(DEFAULTS, 255n), 2_654_857_084_180n);
  assert.equal(l1FeeUpperBound(DEFAULTS, 1000n), 9_524_095_206_080n);
  assert.equal(l1FeeUpperBound(DEFAULTS, 24_000n), 221_570_496_589_330n);
  for (const fees of [{}, { l1BaseFee: 40n * GWEI }, { blobBaseFee: 0n }, { l1BaseFee: 3n * GWEI, blobBaseFee: 7n }]) {
    await setL1Fees(conn.networkHelpers, fees);
    const params = await readOracleParams(publicClient);
    for (const size of [0n, 1n, 100n, 254n, 255n, 256n, 1000n, 24_000n]) {
      const onChain = await publicClient.readContract({
        address: GAS_PRICE_ORACLE,
        abi: oracleAbi,
        functionName: "getL1FeeUpperBound",
        args: [size],
      });
      assert.equal(l1FeeUpperBound(params, size), onChain, `size ${size}`);
    }
  }
});

test("estimateL1Fee asks the oracle about the serialized unsigned transaction", async () => {
  const { publicClient, anchor } = await setup();
  assert.equal(anchor.address.toLowerCase(), "0x5fbdb2315678afecb367f032d93f642f64180aa3");
  assert.equal(await estimateL1Fee(publicClient, TRANSFER), 1_097_845_000_000n);
  const post: Eip1559Tx = {
    to: anchor.address,
    data: encodeFunctionData({ abi: anchor.abi, functionName: "post", args: [PAYLOAD] }),
    value: 0n,
    nonce: 2,
    gas: 100_000n,
    maxFeePerGas: 2n * GWEI,
    maxPriorityFeePerGas: GWEI,
  };
  assert.equal(await estimateL1Fee(publicClient, post), 3_288_516_750_505n);
  const unsigned = serializeTransaction({ type: "eip1559", chainId: 31337, ...post });
  const direct = await publicClient.readContract({ address: GAS_PRICE_ORACLE, abi: oracleAbi, functionName: "getL1Fee", args: [unsigned] });
  assert.equal(direct, 3_288_516_750_505n);
});

test("estimateTotalFee adds the execution cap and the L1 data fee", async () => {
  const { publicClient } = await setup();
  assert.deepEqual(await estimateTotalFee(publicClient, TRANSFER), {
    l2Fee: 42_000_000_000_000n,
    l1Fee: 1_097_845_000_000n,
    total: 43_097_845_000_000n,
  });
  const heavy = { ...TRANSFER, data: PAYLOAD, gas: 100_000n, maxFeePerGas: 3n * GWEI };
  const estimate = await estimateTotalFee(publicClient, heavy);
  assert.equal(estimate.l2Fee, 300_000_000_000_000n);
  assert.equal(estimate.total, estimate.l2Fee + estimate.l1Fee);
  assert.ok(estimate.l1Fee > 2_000_000_000_000n);
});

test("the estimate is exact for a small transaction and within one percent for a data-heavy one", async () => {
  const { conn, publicClient, wallets, anchor } = await setup();
  const transfer = { ...TRANSFER, nonce: await publicClient.getTransactionCount({ address: wallets[0].account.address }) };
  const estimate = await estimateTotalFee(publicClient, transfer);
  const charged = await sendAndMeasure(conn, transfer);
  assert.equal(charged.l1Fee, estimate.l1Fee, "both sit on the 100-byte floor");
  assert.equal(estimate.total - (charged.l2Fee + charged.l1Fee), (transfer.maxFeePerGas - charged.receipt.effectiveGasPrice) * charged.receipt.gasUsed);

  const post: Eip1559Tx = {
    to: anchor.address,
    data: encodeFunctionData({ abi: anchor.abi, functionName: "post", args: [PAYLOAD] }),
    value: 0n,
    nonce: await publicClient.getTransactionCount({ address: wallets[0].account.address }),
    gas: 100_000n,
    maxFeePerGas: 2n * GWEI,
    maxPriorityFeePerGas: GWEI,
  };
  const l1Estimate = await estimateL1Fee(publicClient, post);
  const heavy = await sendAndMeasure(conn, post);
  assert.ok(heavy.l1Fee > 2_000_000_000_000n, "far above the floor");
  assert.ok(l1Estimate >= heavy.l1Fee, "the oracle assumes 68 bytes of signature");
  assert.ok((l1Estimate - heavy.l1Fee) * 100n <= heavy.l1Fee, "within one percent");
});

test("setL1Fees moves the oracle inputs and the fee the chain charges", async () => {
  const { conn, publicClient } = await setup();
  await setL1Fees(conn.networkHelpers, { l1BaseFee: 40n * GWEI });
  assert.deepEqual(await readOracleParams(publicClient), { ...DEFAULTS, l1BaseFee: 40n * GWEI });
  assert.equal(await estimateL1Fee(publicClient, TRANSFER), 1_348_741_000_000n);
  const charged = await sendAndMeasure(conn, { ...TRANSFER, nonce: 1 });
  assert.equal(charged.l1Fee, 1_348_741_000_000n);

  await setL1Fees(conn.networkHelpers, { blobBaseFee: 0n });
  assert.deepEqual(await readOracleParams(publicClient), { ...DEFAULTS, l1BaseFee: 40n * GWEI, blobBaseFee: 0n });
  await setL1Fees(conn.networkHelpers, {});
  assert.equal((await readOracleParams(publicClient)).l1BaseFee, 40n * GWEI);
  await setL1Fees(conn.networkHelpers, { l1BaseFee: 10n * GWEI, blobBaseFee: 10n * GWEI });
  assert.deepEqual(await readOracleParams(publicClient), DEFAULTS);
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the L1 fee is a price (set by the L1 gas market through four numbers in `L1Block`) times a size
(an estimate of the compressed transaction). A service reads the numbers, asks the oracle for the size
part of an unsigned transaction, and can recompute the whole thing locally; moving the numbers in
`L1Block` shows how the same transaction gets more expensive when Ethereum is busy.

**TypeScript concepts:**

- `serializeTransaction` builds the unsigned EIP-1559 bytes the oracle expects
  ([viem: serializeTransaction](https://viem.sh/docs/utilities/serializeTransaction)).
- `bigint` arithmetic: multiplication first, one integer division at the end, and a manual `max`.
- viem decodes small Solidity integers (`uint32`) as `number` and large ones as `bigint`; convert with `BigInt`.
- `networkHelpers.setStorageAt` writes a storage slot of any account, including the OP predeploys.

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import { encodeFunctionData, pad, parseAbi, serializeTransaction, toHex, type Address, type Hex } from "viem";

type OpConnection = Awaited<ReturnType<typeof network.create<"op">>>;
type OpPublicClient = Awaited<ReturnType<OpConnection["viem"]["getPublicClient"]>>;
export type OpClient = Pick<OpPublicClient, "readContract" | "getChainId">;
export type NetworkHelpers = OpConnection["networkHelpers"];

export const GAS_PRICE_ORACLE: Address = "0x420000000000000000000000000000000000000F";
export const L1_BLOCK: Address = "0x4200000000000000000000000000000000000015";

export const oracleAbi = parseAbi([
  "function baseFeeScalar() view returns (uint32)",
  "function blobBaseFeeScalar() view returns (uint32)",
  "function l1BaseFee() view returns (uint256)",
  "function blobBaseFee() view returns (uint256)",
  "function getL1Fee(bytes _data) view returns (uint256)",
  "function getL1FeeUpperBound(uint256 _unsignedTxSize) view returns (uint256)",
]);

export interface OracleParams {
  baseFeeScalar: bigint;
  blobBaseFeeScalar: bigint;
  l1BaseFee: bigint;
  blobBaseFee: bigint;
}

export interface Eip1559Tx {
  to: Address;
  data: Hex;
  value: bigint;
  nonce: number;
  gas: bigint;
  maxFeePerGas: bigint;
  maxPriorityFeePerGas: bigint;
}

export interface FeeEstimate {
  l2Fee: bigint;
  l1Fee: bigint;
  total: bigint;
}

export interface L1Fees {
  l1BaseFee?: bigint;
  blobBaseFee?: bigint;
}

export async function readOracleParams(client: OpClient): Promise<OracleParams> {
  const address = GAS_PRICE_ORACLE;
  const [baseFeeScalar, blobBaseFeeScalar, l1BaseFee, blobBaseFee] = await Promise.all([
    client.readContract({ address, abi: oracleAbi, functionName: "baseFeeScalar" }),
    client.readContract({ address, abi: oracleAbi, functionName: "blobBaseFeeScalar" }),
    client.readContract({ address, abi: oracleAbi, functionName: "l1BaseFee" }),
    client.readContract({ address, abi: oracleAbi, functionName: "blobBaseFee" }),
  ]);
  return {
    baseFeeScalar: BigInt(baseFeeScalar),
    blobBaseFeeScalar: BigInt(blobBaseFeeScalar),
    l1BaseFee,
    blobBaseFee,
  };
}

export function fjordL1Fee(params: OracleParams, fastlzSize: bigint): bigint {
  const feeScaled = params.baseFeeScalar * params.l1BaseFee * 16n + params.blobBaseFeeScalar * params.blobBaseFee;
  const sizeScaled = -42_585_600n + 836_500n * fastlzSize;
  const floor = 100n * 1_000_000n;
  return ((sizeScaled > floor ? sizeScaled : floor) * feeScaled) / 1_000_000_000_000n;
}

export function l1FeeUpperBound(params: OracleParams, unsignedTxSize: bigint): bigint {
  const txSize = unsignedTxSize + 68n;
  return fjordL1Fee(params, txSize + txSize / 255n + 16n);
}

export async function estimateL1Fee(client: OpClient, tx: Eip1559Tx): Promise<bigint> {
  const chainId = await client.getChainId();
  const unsigned = serializeTransaction({ type: "eip1559", chainId, ...tx });
  return client.readContract({ address: GAS_PRICE_ORACLE, abi: oracleAbi, functionName: "getL1Fee", args: [unsigned] });
}

export async function estimateTotalFee(client: OpClient, tx: Eip1559Tx): Promise<FeeEstimate> {
  const l1Fee = await estimateL1Fee(client, tx);
  const l2Fee = tx.gas * tx.maxFeePerGas;
  return { l2Fee, l1Fee, total: l2Fee + l1Fee };
}

export async function setL1Fees(networkHelpers: NetworkHelpers, fees: L1Fees): Promise<void> {
  if (fees.l1BaseFee !== undefined) {
    await networkHelpers.setStorageAt(L1_BLOCK, 1, pad(toHex(fees.l1BaseFee), { size: 32 }));
  }
  if (fees.blobBaseFee !== undefined) {
    await networkHelpers.setStorageAt(L1_BLOCK, 7, pad(toHex(fees.blobBaseFee), { size: 32 }));
  }
}

const GWEI = 1_000_000_000n;
const DEFAULTS: OracleParams = {
  baseFeeScalar: 5227n,
  blobBaseFeeScalar: 1_014_213n,
  l1BaseFee: 10n * GWEI,
  blobBaseFee: 10n * GWEI,
};
const WALLET_1: Address = "0x70997970C51812dc3A010C7d01b50e0d17dc79C8";
/** A plain ETH transfer: far below the 100-byte floor of the estimator. */
const TRANSFER: Eip1559Tx = {
  to: WALLET_1,
  data: "0x",
  value: 1n,
  nonce: 0,
  gas: 21_000n,
  maxFeePerGas: 2n * GWEI,
  maxPriorityFeePerGas: GWEI,
};
/** 300 bytes of calldata that FastLZ compresses only a little. */
const PAYLOAD = `0x${Array.from({ length: 300 }, (_, i) => ((i * 37 + 11) % 256).toString(16).padStart(2, "0")).join("")}` as Hex;

async function setup() {
  const conn = await network.create({ chainType: "op" });
  const publicClient = await conn.viem.getPublicClient();
  const wallets = await conn.viem.getWalletClients();
  const anchor = await conn.viem.deployContract("DataAnchor1249");
  return { conn, publicClient, wallets, anchor };
}

/** Sends `tx` from wallet 0 and splits what the chain charged into the execution fee and the L1 data fee. */
async function sendAndMeasure(conn: OpConnection, tx: Eip1559Tx) {
  const publicClient = await conn.viem.getPublicClient();
  const [wallet] = await conn.viem.getWalletClients();
  const hash = await wallet.sendTransaction(tx);
  const receipt = await publicClient.waitForTransactionReceipt({ hash });
  const address = wallet.account.address;
  const before = await publicClient.getBalance({ address, blockNumber: receipt.blockNumber - 1n });
  const after = await publicClient.getBalance({ address, blockNumber: receipt.blockNumber });
  const l2Fee = receipt.gasUsed * receipt.effectiveGasPrice;
  return { receipt, l2Fee, l1Fee: before - after - tx.value - l2Fee };
}
```

Full tested solution: [`ts/src/solutions/p1249_op_chain_l1_fee_estimate.ts`](../ts/src/solutions/p1249_op_chain_l1_fee_estimate.ts)

</details>
