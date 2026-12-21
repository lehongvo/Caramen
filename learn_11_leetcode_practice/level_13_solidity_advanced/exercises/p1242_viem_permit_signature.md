# Problem 1242: Sign an EIP-2612 Permit with viem and Submit It Gaslessly

- **Difficulty:** Medium
- **Topics:** EIP-2612 `permit`, EIP-712 typed data, `signTypedData`, ERC-5267 `eip712Domain`, signature splitting, nonces, deadlines on chain time, relayers
- **Source:** Original · [EIP-2612: Permit](https://eips.ethereum.org/EIPS/eip-2612), [EIP-712: Typed structured data hashing and signing](https://eips.ethereum.org/EIPS/eip-712), [ERC-5267: Retrieval of EIP-712 domain](https://eips.ethereum.org/EIPS/eip-5267), [viem: signTypedData](https://viem.sh/docs/actions/wallet/signTypedData)

## Real-world context

**From job descriptions:** a payments and clearing role that asks to "Implement an EIP-712 voucher schema counterparties can sign"
([Alpaca: Senior Software Engineer, Onchain Architect](https://web3.career/senior-software-engineer-onchain-architect-multimodal-clearing-alpaca/156652)).

A permit is the smallest EIP-712 voucher: a user signs an allowance off-chain and a backend relayer
submits it, so the user needs no ETH for gas and no separate `approve` transaction. Wallet, backend
and contract must agree on every byte of the typed data, and most production bugs here are a wrong
domain, a stale nonce or a deadline taken from the wrong clock.

## Problem

The given contract `contracts/PermitToken1242.sol` is an OpenZeppelin ERC-20 with `permit`. Its
EIP-712 domain name is `"PUSD Permit"` while its ERC-20 name is `"Permit Dollar"`, so the domain
has to be read from the token (`eip712Domain()`, ERC-5267), not guessed. Write four functions:

- `permitTypedData(token, request)` returns the typed data the owner must sign, as an object with
  exactly the keys `domain`, `types`, `primaryType` and `message`:
  - `domain` has exactly `name`, `version`, `chainId` and `verifyingContract`, each as returned by
    `token.read.eip712Domain()` (the chain id is a `bigint`);
  - `types` is `{ Permit: [...] }` with the fields `owner` (`address`), `spender` (`address`),
    `value` (`uint256`), `nonce` (`uint256`) and `deadline` (`uint256`), in this order;
  - `primaryType` is `"Permit"`;
  - `message` holds `owner`, `spender`, `value`, `deadline` from the request and `nonce` read from
    `token.read.nonces([owner])`.
- `signPermit(wallet, token, spender, value, deadline)` builds the typed data for
  `owner = wallet.account.address`, signs it with the wallet and returns the 65-byte signature.
- `submitPermit(viem, relayer, token, request, signature)` sends `permit(owner, spender, value,
  deadline, v, r, s)` from the relayer's account, waits for the receipt and returns it. The
  contract wants `v` as a number and `r`, `s` as 32-byte words, so split the signature first.
- `deadlineAfter(viem, seconds)` returns the timestamp of the latest block plus `seconds`. A
  deadline is compared with the chain's `block.timestamp`, never with the wall clock of the machine.

## Examples

```text
alice signs a permit for 500 PUSD to the merchant, deadline = deadlineAfter(viem, 3600n)
relayer submits it            -> receipt.status = "success", receipt.from = relayer
                                 alice paid no gas; allowance(alice, merchant) = 500; nonces(alice) = 1
merchant transferFrom(alice)  -> moves 500 PUSD to the merchant
relayer submits it again      -> reverts: the nonce was used, so the signer no longer recovers
3601 seconds later            -> reverts ERC2612ExpiredSignature(deadline)
```

## Constraints

- Run `npx hardhat build` once before the tests.
- The result of `permitTypedData` is compared with `deepStrictEqual`, so add no extra keys, keep the
  field order of `Permit` as listed and copy the addresses of the request unchanged.

## Hints

1. `eip712Domain()` returns a tuple `[fields, name, version, chainId, verifyingContract, salt,
   extensions]`. You need the middle four.
2. `wallet.signTypedData({ account: wallet.account, ...typedData })` asks the wallet to sign;
   `parseSignature(hex)` returns `{ r, s, v, yParity }`.
3. `v` is `27n` or `28n` as a `bigint` (it can be missing for compact signatures, then it is
   `27 + yParity`); `permit` takes a `uint8`, so pass a `number`.

## Starter code

Write your code in [`ts/src/practice/p1242_viem_permit_signature.ts`](../ts/src/practice/p1242_viem_permit_signature.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1242_viem_permit_signature.ts
```

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import type { ContractReturnType } from "@nomicfoundation/hardhat-viem/types";
import { getAddress, parseSignature, type Address, type Hex, type TransactionReceipt } from "viem";

type Viem = Awaited<ReturnType<typeof network.create>>["viem"];
type Wallet = Awaited<ReturnType<Viem["getWalletClients"]>>[number];
export type PermitToken = ContractReturnType<"PermitToken1242">;

export type PermitRequest = {
  owner: Address;
  spender: Address;
  value: bigint;
  deadline: bigint;
};

export type PermitTypedData = {
  domain: { name: string; version: string; chainId: bigint; verifyingContract: Address };
  types: { Permit: { name: string; type: string }[] };
  primaryType: "Permit";
  message: PermitRequest & { nonce: bigint };
};

export async function permitTypedData(token: PermitToken, request: PermitRequest): Promise<PermitTypedData> {
  throw new Error("Write your solution here");
}

export async function signPermit(
  wallet: Wallet,
  token: PermitToken,
  spender: Address,
  value: bigint,
  deadline: bigint,
): Promise<Hex> {
  throw new Error("Write your solution here");
}

export async function submitPermit(
  viem: Viem,
  relayer: Wallet,
  token: PermitToken,
  request: PermitRequest,
  signature: Hex,
): Promise<TransactionReceipt> {
  throw new Error("Write your solution here");
}

export async function deadlineAfter(viem: Viem, seconds: bigint): Promise<bigint> {
  throw new Error("Write your solution here");
}

async function setup() {
  const { viem, networkHelpers } = await network.create();
  const wallets = await viem.getWalletClients();
  const publicClient = await viem.getPublicClient();
  const [alice, relayer, merchant] = wallets;
  const token = await viem.deployContract("PermitToken1242", [10_000n], { client: { wallet: alice } });
  return { viem, networkHelpers, publicClient, token, alice, relayer, merchant };
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("deadlineAfter adds the seconds to the timestamp of the latest block", async () => {
  const { viem, networkHelpers, publicClient } = await setup();
  const first = await deadlineAfter(viem, 60n);
  assert.equal(first, (await publicClient.getBlock()).timestamp + 60n);
  await networkHelpers.time.increase(1_000);
  const second = await deadlineAfter(viem, 60n);
  assert.equal(second, (await publicClient.getBlock()).timestamp + 60n);
  assert.ok(second >= first + 1_000n);
});

test("permitTypedData reads the domain from the token and the nonce of the owner", async () => {
  const { token, alice, merchant } = await setup();
  const owner = getAddress(alice.account.address);
  const spender = getAddress(merchant.account.address);
  const request = { owner, spender, value: 500n, deadline: 4_000_000_000n };
  assert.deepEqual(await permitTypedData(token, request), {
    domain: { name: "PUSD Permit", version: "1", chainId: 31337n, verifyingContract: getAddress(token.address) },
    types: {
      Permit: [
        { name: "owner", type: "address" },
        { name: "spender", type: "address" },
        { name: "value", type: "uint256" },
        { name: "nonce", type: "uint256" },
        { name: "deadline", type: "uint256" },
      ],
    },
    primaryType: "Permit",
    message: { owner, spender, value: 500n, nonce: 0n, deadline: 4_000_000_000n },
  });
});

test("a relayer submits the owner's signature: the allowance is set and the owner pays no gas", async () => {
  const { viem, publicClient, token, alice, relayer, merchant } = await setup();
  const deadline = await deadlineAfter(viem, 3_600n);
  const request = { owner: alice.account.address, spender: merchant.account.address, value: 500n, deadline };
  const signature = await signPermit(alice, token, request.spender, request.value, deadline);
  const ownerEthBefore = await publicClient.getBalance({ address: alice.account.address });

  const receipt = await submitPermit(viem, relayer, token, request, signature);

  assert.equal(receipt.status, "success");
  assert.equal(getAddress(receipt.from), getAddress(relayer.account.address));
  assert.equal(await publicClient.getBalance({ address: alice.account.address }), ownerEthBefore);
  assert.equal(await token.read.allowance([alice.account.address, merchant.account.address]), 500n);
  assert.equal(await token.read.nonces([alice.account.address]), 1n);
});

test("the spender can pull exactly the permitted amount, and no more", async () => {
  const { viem, token, alice, relayer, merchant } = await setup();
  const deadline = await deadlineAfter(viem, 3_600n);
  const request = { owner: alice.account.address, spender: merchant.account.address, value: 500n, deadline };
  await submitPermit(viem, relayer, token, request, await signPermit(alice, token, request.spender, 500n, deadline));

  await token.write.transferFrom([alice.account.address, merchant.account.address, 500n], { account: merchant.account });
  assert.equal(await token.read.balanceOf([merchant.account.address]), 500n);
  assert.equal(await token.read.balanceOf([alice.account.address]), 9_500n);
  await viem.assertions.revertWithCustomErrorWithArgs(
    token.write.transferFrom([alice.account.address, merchant.account.address, 1n], { account: merchant.account }),
    token,
    "ERC20InsufficientAllowance",
    [merchant.account.address, 0n, 1n],
  );
});

test("a signature works once: the second submission is rejected because the nonce moved", async () => {
  const { viem, token, alice, relayer, merchant } = await setup();
  const deadline = await deadlineAfter(viem, 3_600n);
  const request = { owner: alice.account.address, spender: merchant.account.address, value: 500n, deadline };
  const signature = await signPermit(alice, token, request.spender, request.value, deadline);
  await submitPermit(viem, relayer, token, request, signature);
  await viem.assertions.revertWithCustomError(
    submitPermit(viem, relayer, token, request, signature),
    token,
    "ERC2612InvalidSigner",
  );
});

test("a permit cannot be raised: a changed amount no longer matches the signature", async () => {
  const { viem, token, alice, relayer, merchant } = await setup();
  const deadline = await deadlineAfter(viem, 3_600n);
  const signature = await signPermit(alice, token, merchant.account.address, 500n, deadline);
  const forged = { owner: alice.account.address, spender: merchant.account.address, value: 5_000n, deadline };
  await viem.assertions.revertWithCustomError(
    submitPermit(viem, relayer, token, forged, signature),
    token,
    "ERC2612InvalidSigner",
  );
  assert.equal(await token.read.allowance([alice.account.address, merchant.account.address]), 0n);
});

test("a permit that the merchant signed in the owner's name is rejected with the signer and the claimed owner", async () => {
  const { viem, token, alice, relayer, merchant } = await setup();
  const deadline = await deadlineAfter(viem, 3_600n);
  const claimsAlice = { owner: alice.account.address, spender: merchant.account.address, value: 500n, deadline };
  const typedData = await permitTypedData(token, claimsAlice);
  const merchantSignature = await merchant.signTypedData({ account: merchant.account, ...typedData });
  await viem.assertions.revertWithCustomErrorWithArgs(
    submitPermit(viem, relayer, token, claimsAlice, merchantSignature),
    token,
    "ERC2612InvalidSigner",
    [merchant.account.address, alice.account.address],
  );
});

test("an expired permit is rejected with its deadline", async () => {
  const { viem, networkHelpers, token, alice, relayer, merchant } = await setup();
  const deadline = await deadlineAfter(viem, 3_600n);
  const request = { owner: alice.account.address, spender: merchant.account.address, value: 500n, deadline };
  const signature = await signPermit(alice, token, request.spender, request.value, deadline);
  await networkHelpers.time.increase(3_601);
  await viem.assertions.revertWithCustomErrorWithArgs(
    submitPermit(viem, relayer, token, request, signature),
    token,
    "ERC2612ExpiredSignature",
    [deadline],
  );
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the contract recovers the signer from `keccak256(0x1901 || domainSeparator || structHash)`
and requires it to equal `owner`; the structure hash includes the owner's current `nonce`, which
the contract bumps, so each signature works exactly once. The client has to reproduce the same
domain and the same type string. Reading the domain from `eip712Domain()` makes the code right for
tokens whose permit name or version differs from their ERC-20 name.
Anyone can submit the signature: the relayer pays the gas, and the signature alone proves the
owner's consent.

**TypeScript concepts:**

- `signTypedData` takes `domain`, `types`, `primaryType` and `message`; `bigint` values are signed
  as `uint256` ([viem: signTypedData](https://viem.sh/docs/actions/wallet/signTypedData)).
- `parseSignature` splits a 65-byte signature into `r`, `s` and `v`
  ([viem: parseSignature](https://viem.sh/docs/utilities/parseSignature)).
- Tuple results: a function with several return values comes back as an array, which you destructure.
- Chain time (`getBlock().timestamp`) can differ from `Date.now()`, for example after
  `networkHelpers.time.increase`, so deadlines must come from the chain.

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import type { ContractReturnType } from "@nomicfoundation/hardhat-viem/types";
import { getAddress, parseSignature, type Address, type Hex, type TransactionReceipt } from "viem";

type Viem = Awaited<ReturnType<typeof network.create>>["viem"];
type Wallet = Awaited<ReturnType<Viem["getWalletClients"]>>[number];
export type PermitToken = ContractReturnType<"PermitToken1242">;

export type PermitRequest = {
  owner: Address;
  spender: Address;
  value: bigint;
  deadline: bigint;
};

export type PermitTypedData = {
  domain: { name: string; version: string; chainId: bigint; verifyingContract: Address };
  types: { Permit: { name: string; type: string }[] };
  primaryType: "Permit";
  message: PermitRequest & { nonce: bigint };
};

export async function permitTypedData(token: PermitToken, request: PermitRequest): Promise<PermitTypedData> {
  const [, name, version, chainId, verifyingContract] = await token.read.eip712Domain();
  const nonce = await token.read.nonces([request.owner]);
  return {
    domain: { name, version, chainId, verifyingContract },
    types: {
      Permit: [
        { name: "owner", type: "address" },
        { name: "spender", type: "address" },
        { name: "value", type: "uint256" },
        { name: "nonce", type: "uint256" },
        { name: "deadline", type: "uint256" },
      ],
    },
    primaryType: "Permit",
    message: { owner: request.owner, spender: request.spender, value: request.value, nonce, deadline: request.deadline },
  };
}

export async function signPermit(
  wallet: Wallet,
  token: PermitToken,
  spender: Address,
  value: bigint,
  deadline: bigint,
): Promise<Hex> {
  const typedData = await permitTypedData(token, { owner: wallet.account.address, spender, value, deadline });
  return wallet.signTypedData({ account: wallet.account, ...typedData });
}

export async function submitPermit(
  viem: Viem,
  relayer: Wallet,
  token: PermitToken,
  request: PermitRequest,
  signature: Hex,
): Promise<TransactionReceipt> {
  const { r, s, v, yParity } = parseSignature(signature);
  const recoveryId = v === undefined ? 27 + yParity : Number(v);
  const hash = await token.write.permit(
    [request.owner, request.spender, request.value, request.deadline, recoveryId, r, s],
    { account: relayer.account },
  );
  const publicClient = await viem.getPublicClient();
  return publicClient.waitForTransactionReceipt({ hash });
}

export async function deadlineAfter(viem: Viem, seconds: bigint): Promise<bigint> {
  const publicClient = await viem.getPublicClient();
  const block = await publicClient.getBlock();
  return block.timestamp + seconds;
}

async function setup() {
  const { viem, networkHelpers } = await network.create();
  const wallets = await viem.getWalletClients();
  const publicClient = await viem.getPublicClient();
  const [alice, relayer, merchant] = wallets;
  const token = await viem.deployContract("PermitToken1242", [10_000n], { client: { wallet: alice } });
  return { viem, networkHelpers, publicClient, token, alice, relayer, merchant };
}
```

Full tested solution: [`ts/src/solutions/p1242_viem_permit_signature.ts`](../ts/src/solutions/p1242_viem_permit_signature.ts)

</details>
