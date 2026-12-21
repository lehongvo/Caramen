# Problem 1244: Sign an EIP-7702 Authorization and Send a Type-4 Batch Call

- **Difficulty:** Hard
- **Topics:** EIP-7702 set-code transactions (type 4), authorization tuples, delegation indicator `0xef0100`, authorization nonce rule, viem `signAuthorization`, `authorizationList`, ABI encoding of structs, batching
- **Source:** Original · [EIP-7702: Set Code for EOAs](https://eips.ethereum.org/EIPS/eip-7702), [EIP-2718: Typed Transaction Envelope](https://eips.ethereum.org/EIPS/eip-2718), [viem: signAuthorization](https://viem.sh/docs/eip7702/signAuthorization), [viem: sending EIP-7702 transactions](https://viem.sh/docs/eip7702/sending-transactions)

## Real-world context

**From job descriptions:** a stablecoin L1 role that asks for "Deep knowledge of low-level EVM mechanics and Solidity"
([Circle: Senior Software Engineer, Arc](https://www.workingnomads.com/jobs/senior-software-engineer-arc-circle)).

Since the Pectra upgrade an externally owned account can delegate its code to a contract with a
type-4 transaction, which gives wallets batching and sponsorship without a new address. Backends that
build these transactions have to know the authorization nonce rule and what the chain does when a
tuple is invalid or a batch reverts.

## Problem

The given contract `contracts/BatchExecutor1244.sol` is the code an EOA delegates to. Its
`execute((address to, uint256 value, bytes data)[] calls)` (selector `0x3f707e6b`) runs the calls one
after another with the account's own identity and reverts the whole batch with `CallFailed(index,
returnData)` if one fails. It accepts only calls that the account made itself (`msg.sender ==
address(this)`), otherwise it reverts with `NotSelf(caller)`.

The tests use the given `makeEoa(provider, chain, privateKey)`, a viem wallet client with a local
account (a JSON-RPC wallet cannot sign authorizations). Write three functions:

- `encodeBatch(calls)` returns the call data of `execute(calls)`.
- `signDelegation(eoa, delegate, sender)` signs an EIP-7702 authorization with the account of the
  wallet `eoa` that delegates to the contract `delegate`, for a transaction that `sender` (an address)
  will send. The authorization needs the chain id of the connected chain and the **nonce** that
  EIP-7702 checks: the authority's current transaction count, plus one when `sender` is the authority
  itself, because the sender's nonce is bumped before the authorization list is processed.
- `sendBatch(viem, sender, eoa, calls, authorization, gas?)` sends one type-4 transaction from the
  wallet `sender` to the address `eoa`, with `encodeBatch(calls)` as data and `[authorization]` as
  its authorization list (pass `gas` when it is given), waits for the receipt and returns it.

## Examples

```text
EOA e (holds 1_000 CRD) delegates to BatchExecutor1244 and sends the batch itself:
  calls = [ CRD.approve(vault, 100), Vault.deposit(100) ]
  signDelegation(e, executor, e.address)  -> nonce = count(e) + 1, chainId = 31337
  sendBatch(...)  -> receipt.type = "eip7702", getCode(e) = 0xef0100 || executor,
                     vault.balanceOf(e) = 100, allowance(e, vault) = 0
the second call fails (deposit 5_000) -> sendBatch rejects with CallFailed; the approve is rolled back,
                     but getCode(e) still shows the delegation
a sponsor sends the batch for e       -> sendBatch rejects with NotSelf(sponsor); e is delegated all the same
authorization signed for a sponsor (nonce one too low) but sent by e itself
                                      -> the transaction succeeds, nothing is executed, e has no code
delegating to the zero address        -> getCode(e) is empty again
```

## Constraints

- Run `npx hardhat build` once before the tests. Hardhat's in-process network runs the Osaka
  hardfork, so type-4 transactions are supported.
- On this network a transaction that reverts is mined but `sendTransaction` throws with the revert
  reason, so `sendBatch` rejects; give `gas` for such a transaction because gas estimation would
  fail first.
- Use `bigint` for values and `number` for the chain id. An authorization is a `SignedAuthorization`
  (`address`, `chainId`, `nonce`, `r`, `s`, `yParity`).

## Hints

1. `encodeFunctionData({ abi: parseAbi(["function execute((address to, uint256 value, bytes data)[] calls) payable"]), functionName: "execute", args: [calls] })`.
2. `eoa.signAuthorization({ contractAddress: delegate, executor: sender })` fills the chain id and
   the nonce for you, adding one when the executor is the authority; you may also read
   `getTransactionCount` and pass `nonce` yourself.
3. `sender.sendTransaction({ account: sender.account, to, data, authorizationList: [authorization], gas })`.

## Starter code

Write your code in [`ts/src/practice/p1244_viem_eip7702_authorization.ts`](../ts/src/practice/p1244_viem_eip7702_authorization.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1244_viem_eip7702_authorization.ts
```

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import {
  createWalletClient,
  custom,
  encodeFunctionData,
  getAddress,
  parseAbi,
  parseEther,
  zeroAddress,
  type Address,
  type Chain,
  type CustomTransport,
  type Hex,
  type SignedAuthorization,
  type TransactionReceipt,
  type WalletClient,
} from "viem";
import { privateKeyToAccount, type PrivateKeyAccount } from "viem/accounts";
import { recoverAuthorizationAddress } from "viem/utils";

type Connection = Awaited<ReturnType<typeof network.create>>;
type Viem = Connection["viem"];
type Wallet = Awaited<ReturnType<Viem["getWalletClients"]>>[number];
export type EoaWallet = WalletClient<CustomTransport, Chain, PrivateKeyAccount>;

export type Call = { to: Address; value: bigint; data: Hex };

/** A wallet client with a local account: the only kind that can sign EIP-7702 authorizations. */
export function makeEoa(provider: Connection["provider"], chain: Chain, privateKey: Hex): EoaWallet {
  return createWalletClient({ account: privateKeyToAccount(privateKey), chain, transport: custom(provider) });
}

export function encodeBatch(calls: Call[]): Hex {
  throw new Error("Write your solution here");
}

export async function signDelegation(
  eoa: EoaWallet,
  delegate: Address,
  sender: Address,
): Promise<SignedAuthorization> {
  throw new Error("Write your solution here");
}

export async function sendBatch(
  viem: Viem,
  sender: Wallet | EoaWallet,
  eoa: Address,
  calls: Call[],
  authorization: SignedAuthorization,
  gas?: bigint,
): Promise<TransactionReceipt> {
  throw new Error("Write your solution here");
}

// A fixed key (keccak256 of a label, not one of Hardhat's funded accounts), so every run signs the same bytes.
const EOA_KEY: Hex = "0xac9851dc4e65902599bb412203c2b85ee054281436934bd0cae16b78cedd34c5";
const designator = (delegate: Address): Hex => `0xef0100${delegate.slice(2).toLowerCase()}`;

async function setup() {
  const connection = await network.create();
  const { viem, networkHelpers, provider } = connection;
  const publicClient = await viem.getPublicClient();
  const wallets = await viem.getWalletClients();
  const eoa = makeEoa(provider, publicClient.chain, EOA_KEY);
  await networkHelpers.setBalance(eoa.account.address, parseEther("1"));
  const executor = await viem.deployContract("BatchExecutor1244");
  const token = await viem.deployContract("CreditToken1244", [eoa.account.address, 1_000n]);
  const vault = await viem.deployContract("Vault1244", [token.address]);
  const sponsor = wallets[3];
  const approveAndDeposit = (amount: bigint): Call[] => [
    { to: token.address, value: 0n, data: encodeFunctionData({ abi: token.abi, functionName: "approve", args: [vault.address, amount] }) },
    { to: vault.address, value: 0n, data: encodeFunctionData({ abi: vault.abi, functionName: "deposit", args: [amount] }) },
  ];
  const codeOf = async (address: Address) => (await publicClient.getCode({ address })) ?? "0x";
  return { viem, publicClient, eoa, executor, token, vault, sponsor, approveAndDeposit, codeOf };
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("encodeBatch produces the call data of execute(calls)", () => {
  const calls: Call[] = [
    { to: "0x70997970C51812dc3A010C7d01b50e0d17dc79C8", value: 1_000n, data: "0xdeadbeef" },
    { to: "0x3C44CdDdB6a900fa2b585dd299e03d12FA4293BC", value: 0n, data: "0x" },
  ];
  assert.equal(
    encodeBatch(calls),
    "0x3f707e6b00000000000000000000000000000000000000000000000000000000000000200000000000000000000000000000000000000000000000000000000000000002000000000000000000000000000000000000000000000000000000000000004000000000000000000000000000000000000000000000000000000000000000e000000000000000000000000070997970c51812dc3a010c7d01b50e0d17dc79c800000000000000000000000000000000000000000000000000000000000003e800000000000000000000000000000000000000000000000000000000000000600000000000000000000000000000000000000000000000000000000000000004deadbeef000000000000000000000000000000000000000000000000000000000000000000000000000000003c44cdddb6a900fa2b585dd299e03d12fa4293bc000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000600000000000000000000000000000000000000000000000000000000000000000",
  );
  assert.equal(encodeBatch([]), "0x3f707e6b00000000000000000000000000000000000000000000000000000000000000200000000000000000000000000000000000000000000000000000000000000000");
});

test("signDelegation for a self-sent transaction uses the transaction count plus one and recovers to the EOA", async () => {
  const { publicClient, eoa, executor, sponsor } = await setup();
  const first = await signDelegation(eoa, executor.address, eoa.account.address);
  assert.equal(getAddress(first.address), getAddress(executor.address));
  assert.equal(first.chainId, 31337);
  assert.equal(first.nonce, 1);
  assert.equal(await recoverAuthorizationAddress({ authorization: first }), eoa.account.address);

  // After the EOA sends a transaction of its own, its count and so the authorization nonce move on.
  await eoa.sendTransaction({ account: eoa.account, to: sponsor.account.address, value: 1n });
  assert.equal(await publicClient.getTransactionCount({ address: eoa.account.address }), 1);
  const second = await signDelegation(eoa, executor.address, eoa.account.address);
  assert.equal(second.nonce, 2);
  assert.notEqual(second.r, first.r);
});

test("signDelegation for a sponsored transaction uses the plain transaction count", async () => {
  const { eoa, executor, sponsor } = await setup();
  const authorization = await signDelegation(eoa, executor.address, sponsor.account.address);
  assert.equal(authorization.nonce, 0);
  assert.equal(authorization.chainId, 31337);
  assert.equal(await recoverAuthorizationAddress({ authorization }), eoa.account.address);
});

test("a self-sent type-4 transaction delegates the EOA and runs approve + deposit as one batch", async () => {
  const { viem, publicClient, eoa, executor, token, vault, approveAndDeposit, codeOf } = await setup();
  assert.equal(await codeOf(eoa.account.address), "0x");
  const authorization = await signDelegation(eoa, executor.address, eoa.account.address);

  const receipt = await sendBatch(viem, eoa, eoa.account.address, approveAndDeposit(100n), authorization);

  assert.equal(receipt.status, "success");
  assert.equal(receipt.type, "eip7702");
  assert.equal(await codeOf(eoa.account.address), designator(executor.address));
  assert.equal(await vault.read.balanceOf([eoa.account.address]), 100n);
  assert.equal(await token.read.balanceOf([vault.address]), 100n);
  assert.equal(await token.read.allowance([eoa.account.address, vault.address]), 0n);
  assert.equal(await publicClient.getTransactionCount({ address: eoa.account.address }), 2);
});

test("a batch with a failing call reverts as a whole, yet the delegation stays", async () => {
  const { viem, eoa, executor, token, vault, approveAndDeposit, codeOf } = await setup();
  const authorization = await signDelegation(eoa, executor.address, eoa.account.address);

  await assert.rejects(
    sendBatch(viem, eoa, eoa.account.address, approveAndDeposit(5_000n), authorization, 500_000n),
    /CallFailed/,
  );

  assert.equal(await token.read.allowance([eoa.account.address, vault.address]), 0n);
  assert.equal(await vault.read.balanceOf([eoa.account.address]), 0n);
  assert.equal(await codeOf(eoa.account.address), designator(executor.address));
});

test("a sponsor cannot run the batch (NotSelf), but the authorization it carried is applied", async () => {
  const { viem, publicClient, eoa, executor, sponsor, vault, approveAndDeposit, codeOf } = await setup();
  const authorization = await signDelegation(eoa, executor.address, sponsor.account.address);

  await assert.rejects(
    sendBatch(viem, sponsor, eoa.account.address, approveAndDeposit(100n), authorization, 500_000n),
    /NotSelf/,
  );

  assert.equal(await codeOf(eoa.account.address), designator(executor.address));
  assert.equal(await publicClient.getTransactionCount({ address: eoa.account.address }), 1);
  assert.equal(await vault.read.balanceOf([eoa.account.address]), 0n);
});

test("an authorization with the stale nonce is skipped silently: the transaction succeeds and nothing runs", async () => {
  const { viem, eoa, executor, vault, approveAndDeposit, codeOf } = await setup();
  const staleForSelfSend = await signDelegation(eoa, executor.address, "0x000000000000000000000000000000000000dEaD");
  assert.equal(staleForSelfSend.nonce, 0);

  const receipt = await sendBatch(viem, eoa, eoa.account.address, approveAndDeposit(100n), staleForSelfSend);

  assert.equal(receipt.status, "success");
  assert.equal(await codeOf(eoa.account.address), "0x");
  assert.equal(await vault.read.balanceOf([eoa.account.address]), 0n);
});

test("delegating to the zero address removes the delegation again", async () => {
  const { viem, eoa, executor, vault, approveAndDeposit, codeOf } = await setup();
  await sendBatch(viem, eoa, eoa.account.address, approveAndDeposit(100n), await signDelegation(eoa, executor.address, eoa.account.address));
  assert.equal(await codeOf(eoa.account.address), designator(executor.address));

  const clear = await signDelegation(eoa, zeroAddress, eoa.account.address);
  const receipt = await sendBatch(viem, eoa, eoa.account.address, [], clear);

  assert.equal(receipt.status, "success");
  assert.equal(await codeOf(eoa.account.address), "0x");
  assert.equal(await vault.read.balanceOf([eoa.account.address]), 100n);
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** an authorization is a signed statement "this account delegates to that contract on this
chain, valid while my nonce is N". The sender includes it in a type-4 transaction. After the sender's
nonce is incremented and before the call runs, the chain checks every tuple (chain id, nonce, a
signature that recovers to the authority), writes `0xef0100 || address` into the authority's code and
increments its nonce. Three consequences matter in practice. When the authority is also the sender,
its nonce has already moved by one, so the tuple needs `nonce + 1`; otherwise the tuple is skipped
without an error and the call goes to an empty account. A tuple that was applied stays applied even
if the call later reverts, because only the execution is rolled back. And delegating to the zero
address removes the delegation.

**TypeScript concepts:**

- viem's `signAuthorization` only works with local accounts (it signs
  `keccak256(0x05 || rlp([chainId, address, nonce]))` itself); the `executor` option selects the nonce rule
  ([viem: signAuthorization](https://viem.sh/docs/eip7702/signAuthorization)).
- `authorizationList` on `sendTransaction` turns the transaction into type `eip7702`
  ([viem: sending transactions](https://viem.sh/docs/eip7702/sending-transactions)).
- `parseAbi` accepts human-readable signatures with tuple arrays, so call data can be built without an
  artifact.
- Error propagation: a promise that rejects with a revert reason can be asserted with `assert.rejects`
  and a pattern on the message.

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import {
  createWalletClient,
  custom,
  encodeFunctionData,
  getAddress,
  parseAbi,
  parseEther,
  zeroAddress,
  type Address,
  type Chain,
  type CustomTransport,
  type Hex,
  type SignedAuthorization,
  type TransactionReceipt,
  type WalletClient,
} from "viem";
import { privateKeyToAccount, type PrivateKeyAccount } from "viem/accounts";
import { recoverAuthorizationAddress } from "viem/utils";

type Connection = Awaited<ReturnType<typeof network.create>>;
type Viem = Connection["viem"];
type Wallet = Awaited<ReturnType<Viem["getWalletClients"]>>[number];
export type EoaWallet = WalletClient<CustomTransport, Chain, PrivateKeyAccount>;

export type Call = { to: Address; value: bigint; data: Hex };

/** A wallet client with a local account: the only kind that can sign EIP-7702 authorizations. */
export function makeEoa(provider: Connection["provider"], chain: Chain, privateKey: Hex): EoaWallet {
  return createWalletClient({ account: privateKeyToAccount(privateKey), chain, transport: custom(provider) });
}

export function encodeBatch(calls: Call[]): Hex {
  const abi = parseAbi(["function execute((address to, uint256 value, bytes data)[] calls) payable"]);
  return encodeFunctionData({ abi, functionName: "execute", args: [calls] });
}

export async function signDelegation(
  eoa: EoaWallet,
  delegate: Address,
  sender: Address,
): Promise<SignedAuthorization> {
  return eoa.signAuthorization({ contractAddress: delegate, executor: sender });
}

export async function sendBatch(
  viem: Viem,
  sender: Wallet | EoaWallet,
  eoa: Address,
  calls: Call[],
  authorization: SignedAuthorization,
  gas?: bigint,
): Promise<TransactionReceipt> {
  const hash = await sender.sendTransaction({
    account: sender.account,
    to: eoa,
    data: encodeBatch(calls),
    authorizationList: [authorization],
    gas,
  });
  const publicClient = await viem.getPublicClient();
  return publicClient.waitForTransactionReceipt({ hash });
}

// A fixed key (keccak256 of a label, not one of Hardhat's funded accounts), so every run signs the same bytes.
const EOA_KEY: Hex = "0xac9851dc4e65902599bb412203c2b85ee054281436934bd0cae16b78cedd34c5";
const designator = (delegate: Address): Hex => `0xef0100${delegate.slice(2).toLowerCase()}`;

async function setup() {
  const connection = await network.create();
  const { viem, networkHelpers, provider } = connection;
  const publicClient = await viem.getPublicClient();
  const wallets = await viem.getWalletClients();
  const eoa = makeEoa(provider, publicClient.chain, EOA_KEY);
  await networkHelpers.setBalance(eoa.account.address, parseEther("1"));
  const executor = await viem.deployContract("BatchExecutor1244");
  const token = await viem.deployContract("CreditToken1244", [eoa.account.address, 1_000n]);
  const vault = await viem.deployContract("Vault1244", [token.address]);
  const sponsor = wallets[3];
  const approveAndDeposit = (amount: bigint): Call[] => [
    { to: token.address, value: 0n, data: encodeFunctionData({ abi: token.abi, functionName: "approve", args: [vault.address, amount] }) },
    { to: vault.address, value: 0n, data: encodeFunctionData({ abi: vault.abi, functionName: "deposit", args: [amount] }) },
  ];
  const codeOf = async (address: Address) => (await publicClient.getCode({ address })) ?? "0x";
  return { viem, publicClient, eoa, executor, token, vault, sponsor, approveAndDeposit, codeOf };
}
```

Full tested solution: [`ts/src/solutions/p1244_viem_eip7702_authorization.ts`](../ts/src/solutions/p1244_viem_eip7702_authorization.ts)

</details>
