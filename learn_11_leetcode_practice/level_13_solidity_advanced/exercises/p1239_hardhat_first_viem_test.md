# Problem 1239: Your First Hardhat 3 Test with viem

- **Difficulty:** Easy
- **Topics:** Hardhat 3, viem, `network.create`, typed contract instances, events, custom errors, `node:test`
- **Source:** Original · [Hardhat: writing TypeScript tests](https://hardhat.org/docs/guides/testing/using-viem), [viem: contract instances](https://viem.sh/docs/contract/getContract), [OpenZeppelin ERC-20](https://docs.openzeppelin.com/contracts/5.x/erc20)

## Real-world context

**From job descriptions:** a tokenization custody role that asks for "Foundry or Hardhat, and
integration libraries such as Viem or Ethers.js"
([Bullish: Senior Engineer, Custody Engineering (Tokenization)](https://web3.career/senior-engineer-custody-engineering-tokenization-bullish/150575)).

Backend and integration code talks to contracts from TypeScript. Teams test that path with Hardhat
and viem: deploy, send a transaction as a given account, wait for the receipt, read the events.

## Problem

The given contract `contracts/PaymentToken1239.sol` is an OpenZeppelin ERC-20 whose deployer
receives the whole supply. Build the three helpers the tests use:

- `deployPaymentToken(viem, initialSupply)` deploys `PaymentToken1239` with `initialSupply` and
  returns the typed contract instance (`viem.deployContract`).
- `pay(viem, token, from, to, amount)` sends `transfer(to, amount)` from the wallet `from`, waits
  for the receipt and returns `{ status, transfers }`: the receipt status and the `Transfer` events
  of that receipt as `{ from, to, value }` objects (decode them with viem's `parseEventLogs`).
- `balances(token, accounts)` returns the token balance of every address, in the same order.

## Examples

```text
deploy with 1_000_000 (deployer = wallet 0)
pay(wallet 0 -> wallet 1, 250)    -> { status: "success", transfers: [{ from: w0, to: w1, value: 250n }] }
balances([w0, w1])                -> [999_750n, 250n]
pay(wallet 1 -> wallet 2, 251)    -> reverts with ERC20InsufficientBalance(w1, 250, 251)
```

## Constraints

- Run `npx hardhat build` once before the tests: it compiles `contracts/` and writes the types that
  make `viem.deployContract("PaymentToken1239", ...)` typed.
- Every test creates its own in-process network with `network.create()`, so tests do not share state.

## Hints

1. `token.write.transfer([to, amount], { account: from.account })` sends the transaction and returns
   its hash; `publicClient.waitForTransactionReceipt({ hash })` waits for it.
2. `parseEventLogs({ abi: token.abi, eventName: "Transfer", logs: receipt.logs })` decodes events.
3. `token.read.balanceOf([address])` is a free `eth_call`.

## Starter code

Write your code in [`ts/src/practice/p1239_hardhat_first_viem_test.ts`](../ts/src/practice/p1239_hardhat_first_viem_test.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1239_hardhat_first_viem_test.ts
```

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import type { ContractReturnType } from "@nomicfoundation/hardhat-viem/types";
import { parseEventLogs, type Address } from "viem";

type Viem = Awaited<ReturnType<typeof network.create>>["viem"];
type Wallet = Awaited<ReturnType<Viem["getWalletClients"]>>[number];
export type PaymentToken = ContractReturnType<"PaymentToken1239">;

export interface Transfer {
  from: Address;
  to: Address;
  value: bigint;
}

export async function deployPaymentToken(viem: Viem, initialSupply: bigint): Promise<PaymentToken> {
  throw new Error("Write your solution here");
}

export async function pay(
  viem: Viem,
  token: PaymentToken,
  from: Wallet,
  to: Address,
  amount: bigint,
): Promise<{ status: "success" | "reverted"; transfers: Transfer[] }> {
  throw new Error("Write your solution here");
}

export async function balances(token: PaymentToken, accounts: Address[]): Promise<bigint[]> {
  throw new Error("Write your solution here");
}

async function setup() {
  const { viem } = await network.create();
  const wallets = await viem.getWalletClients();
  return { viem, wallets, addresses: wallets.map((w) => w.account.address) };
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("deployPaymentToken gives the deployer the whole supply", async () => {
  const { viem, addresses } = await setup();
  const token = await deployPaymentToken(viem, 1_000_000n);
  assert.equal(await token.read.totalSupply(), 1_000_000n);
  assert.deepEqual(await balances(token, [addresses[0], addresses[1]]), [1_000_000n, 0n]);
});

test("pay returns the receipt status and the decoded Transfer event", async () => {
  const { viem, wallets, addresses } = await setup();
  const token = await deployPaymentToken(viem, 1_000_000n);
  const result = await pay(viem, token, wallets[0], addresses[1], 250n);
  assert.equal(result.status, "success");
  assert.equal(result.transfers.length, 1);
  assert.equal(result.transfers[0].from.toLowerCase(), addresses[0].toLowerCase());
  assert.equal(result.transfers[0].to.toLowerCase(), addresses[1].toLowerCase());
  assert.equal(result.transfers[0].value, 250n);
  assert.deepEqual(await balances(token, [addresses[0], addresses[1]]), [999_750n, 250n]);
});

test("pay from a second wallet moves its own tokens only", async () => {
  const { viem, wallets, addresses } = await setup();
  const token = await deployPaymentToken(viem, 1_000n);
  await pay(viem, token, wallets[0], addresses[1], 300n);
  await pay(viem, token, wallets[1], addresses[2], 120n);
  assert.deepEqual(await balances(token, addresses.slice(0, 3)), [700n, 180n, 120n]);
});

test("paying more than the balance reverts with ERC20InsufficientBalance", async () => {
  const { viem, wallets, addresses } = await setup();
  const token = await deployPaymentToken(viem, 1_000_000n);
  await pay(viem, token, wallets[0], addresses[1], 250n);
  await viem.assertions.revertWithCustomErrorWithArgs(
    pay(viem, token, wallets[1], addresses[2], 251n),
    token,
    "ERC20InsufficientBalance",
    [addresses[1], 250n, 251n],
  );
  assert.deepEqual(await balances(token, [addresses[1], addresses[2]]), [250n, 0n]);
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** treat the test like a small client: deploy, act as a chosen wallet, wait for the receipt
and decode what happened from its logs instead of trusting return values (a transaction's return
value is not visible on-chain; its events are).

**TypeScript concepts:**

- Hardhat 3 generates types from the compiled artifacts, so `deployContract("PaymentToken1239")`
  returns an instance whose `read`/`write` methods know the ABI
  ([Hardhat: viem](https://hardhat.org/docs/guides/testing/using-viem)).
- `parseEventLogs` turns raw logs into typed `args`; `bigint` keeps token amounts exact.
- `Promise.all` runs independent reads at the same time.
- `viem.assertions.revertWithCustomErrorWithArgs` checks the exact Solidity custom error.

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import type { ContractReturnType } from "@nomicfoundation/hardhat-viem/types";
import { parseEventLogs, type Address } from "viem";

type Viem = Awaited<ReturnType<typeof network.create>>["viem"];
type Wallet = Awaited<ReturnType<Viem["getWalletClients"]>>[number];
export type PaymentToken = ContractReturnType<"PaymentToken1239">;

export interface Transfer {
  from: Address;
  to: Address;
  value: bigint;
}

export async function deployPaymentToken(viem: Viem, initialSupply: bigint): Promise<PaymentToken> {
  return viem.deployContract("PaymentToken1239", [initialSupply]);
}

export async function pay(
  viem: Viem,
  token: PaymentToken,
  from: Wallet,
  to: Address,
  amount: bigint,
): Promise<{ status: "success" | "reverted"; transfers: Transfer[] }> {
  const publicClient = await viem.getPublicClient();
  const hash = await token.write.transfer([to, amount], { account: from.account });
  const receipt = await publicClient.waitForTransactionReceipt({ hash });
  const transfers = parseEventLogs({ abi: token.abi, eventName: "Transfer", logs: receipt.logs }).map((log) => ({
    from: log.args.from,
    to: log.args.to,
    value: log.args.value,
  }));
  return { status: receipt.status, transfers };
}

export async function balances(token: PaymentToken, accounts: Address[]): Promise<bigint[]> {
  return Promise.all(accounts.map((account) => token.read.balanceOf([account])));
}

async function setup() {
  const { viem } = await network.create();
  const wallets = await viem.getWalletClients();
  return { viem, wallets, addresses: wallets.map((w) => w.account.address) };
}
```

Full tested solution: [`ts/src/solutions/p1239_hardhat_first_viem_test.ts`](../ts/src/solutions/p1239_hardhat_first_viem_test.ts)

</details>
