# Problem 1243: Sign a Permit2 Batch Transfer in TypeScript and Execute It

- **Difficulty:** Hard
- **Topics:** Permit2 `SignatureTransfer`, EIP-712 typed data with struct arrays, `spender` binding, unordered nonce bitmap, bit operations on `bigint`, viem `signTypedData`
- **Source:** Original · [Uniswap Permit2: SignatureTransfer](https://docs.uniswap.org/contracts/permit2/reference/signature-transfer), [Uniswap/permit2 source](https://github.com/Uniswap/permit2/blob/main/src/SignatureTransfer.sol), [EIP-712: Typed structured data hashing and signing](https://eips.ethereum.org/EIPS/eip-712)

## Real-world context

**From job descriptions:** a blockchain security role that asks for "Strong proficiency in Solidity and the EVM, including storage, delegatecall, proxies, signatures, gas behavior, and transaction lifecycle."
([BNY: Blockchain Security Engineer (Smart Contract)](https://web3.career/blockchain-security-engineer-smart-contract-bny/156461)).

Wallets, swap routers and payment backends sign and submit Permit2 messages every day: one approval
to Permit2, then a signature per payment. Getting the typed data, the `spender` and the nonce right
is client-side work, and a reviewer has to know why a signature is bound to the contract that
calls Permit2.

## Problem

`contracts/Permit2Lite1243.sol` is the batch signature-transfer part of Uniswap's Permit2. The real
Permit2 is deployed at `0x000000000022D473030F116dDEE9F6B43aC78BA3` on every chain Uniswap supports
except zkSync. The owner approves Permit2 once per token with a normal ERC-20 `approve`. After that,
any `spender` that holds the owner's signature can call
`permitTransferFrom(permit, transferDetails, owner, signature)`:

- `permit` is `{ permitted: [{ token, amount }, ...], nonce, deadline }`;
- `transferDetails` is `[{ to, requestedAmount }, ...]`, one entry per permitted token, in order;
  `requestedAmount` may be less than `amount`;
- the signature covers the permit **and the address that calls Permit2** (`msg.sender`), so only that
  spender can use it;
- the nonce is unordered: bit `nonce % 256` of the word `nonceBitmap(owner, nonce / 256)` is set when
  the nonce is used, and any unused nonce can be signed in any order.

Write four functions:

- `permitBatchTypedData(chainId, permit2, spender, permit)` returns the typed data as an object with
  exactly the keys `domain`, `types`, `primaryType` and `message`:
  - `domain` is `{ name: "Permit2", chainId, verifyingContract: permit2 }` (no `version`);
  - `types` has `PermitBatchTransferFrom` with `permitted` (`TokenPermissions[]`), `spender`
    (`address`), `nonce` (`uint256`), `deadline` (`uint256`) in this order, and `TokenPermissions`
    with `token` (`address`) and `amount` (`uint256`);
  - `primaryType` is `"PermitBatchTransferFrom"`;
  - `message` is `{ permitted, spender, nonce, deadline }` with the values of the arguments.
- `signBatchPermit(owner, permit2, spender, permit)` signs that typed data with the owner's wallet
  (take the chain id from the wallet) and returns the signature.
- `firstFreeNonce(permit2, owner)` returns the smallest nonce whose bit is not set yet, reading
  `nonceBitmap` word by word starting at word 0 (a word with all 256 bits set is full).
- `executeBatch(viem, permit2, spender, owner, permit, payouts, signature)` calls `permitTransferFrom`
  from the spender's account with one `{ to, requestedAmount: amount }` per payout, waits for the
  receipt and returns it.

## Examples

```text
alice approves Permit2 for USDX and WETHX, then signs for spender = router:
  permitted = [USDX 1_000, WETHX 3], nonce = firstFreeNonce(...) = 0, deadline = now + 1h
router executeBatch payouts [{ to: carol, 600 }, { to: dave, 3 }]
  -> carol +600 USDX, dave +3 WETHX, alice -600 USDX and -3 WETHX; bit 0 of word 0 is set
the same call again          -> reverts InvalidNonce()
another wallet executes it   -> reverts InvalidSigner() (the signature names router as spender)
alice calls invalidateUnorderedNonces(0, 0b1011)  -> firstFreeNonce = 2
alice sets all 256 bits of word 0 the same way   -> firstFreeNonce = 256
```

## Constraints

- Run `npx hardhat build` once before the tests.
- `permitBatchTypedData` is compared with `deepStrictEqual`: no extra keys, field order as listed,
  the addresses and amounts of the arguments copied unchanged.
- Use `bigint` for every amount and nonce; `chainId` is a `number`.

## Hints

1. `owner.signTypedData({ account: owner.account, ...typedData })` signs; `owner.getChainId()`
   gives the chain id. Struct arrays use the type name with `[]`: `"TokenPermissions[]"`.
2. `permit2.read.nonceBitmap([owner, wordPos])` returns the 256-bit word as a `bigint`.
3. A word is full when it equals `(1n << 256n) - 1n`. Inside a word test bit `i` with
   `(word >> BigInt(i)) & 1n`.

## Starter code

Write your code in [`ts/src/practice/p1243_viem_permit2_batch.ts`](../ts/src/practice/p1243_viem_permit2_batch.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1243_viem_permit2_batch.ts
```

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import type { ContractReturnType } from "@nomicfoundation/hardhat-viem/types";
import { getAddress, type Address, type Hex, type TransactionReceipt } from "viem";

type Viem = Awaited<ReturnType<typeof network.create>>["viem"];
type Wallet = Awaited<ReturnType<Viem["getWalletClients"]>>[number];
export type Permit2 = ContractReturnType<"Permit2Lite1243">;

export type TokenPermission = { token: Address; amount: bigint };
export type BatchPermit = { permitted: TokenPermission[]; nonce: bigint; deadline: bigint };
export type Payout = { to: Address; amount: bigint };

export type BatchTypedData = {
  domain: { name: string; chainId: number; verifyingContract: Address };
  types: {
    PermitBatchTransferFrom: { name: string; type: string }[];
    TokenPermissions: { name: string; type: string }[];
  };
  primaryType: "PermitBatchTransferFrom";
  message: { permitted: TokenPermission[]; spender: Address; nonce: bigint; deadline: bigint };
};

export function permitBatchTypedData(
  chainId: number,
  permit2: Address,
  spender: Address,
  permit: BatchPermit,
): BatchTypedData {
  throw new Error("Write your solution here");
}

export async function signBatchPermit(
  owner: Wallet,
  permit2: Permit2,
  spender: Address,
  permit: BatchPermit,
): Promise<Hex> {
  throw new Error("Write your solution here");
}

export async function firstFreeNonce(permit2: Permit2, owner: Address): Promise<bigint> {
  throw new Error("Write your solution here");
}

export async function executeBatch(
  viem: Viem,
  permit2: Permit2,
  spender: Wallet,
  owner: Address,
  permit: BatchPermit,
  payouts: Payout[],
  signature: Hex,
): Promise<TransactionReceipt> {
  throw new Error("Write your solution here");
}

async function setup() {
  const { viem, networkHelpers } = await network.create();
  const wallets = await viem.getWalletClients();
  const [alice, router, carol, dave, mallory] = wallets;
  const permit2 = await viem.deployContract("Permit2Lite1243");
  const usdx = await viem.deployContract("Coin1243", ["Test Dollar", "USDX", 1_000_000n], { client: { wallet: alice } });
  const wethx = await viem.deployContract("Coin1243", ["Test Ether", "WETHX", 1_000n], { client: { wallet: alice } });
  const everything = 2n ** 256n - 1n;
  await usdx.write.approve([permit2.address, everything], { account: alice.account });
  await wethx.write.approve([permit2.address, everything], { account: alice.account });
  const deadline = (await (await viem.getPublicClient()).getBlock()).timestamp + 3_600n;
  const permit = (nonce: bigint, usdxAmount = 1_000n, wethxAmount = 3n): BatchPermit => ({
    permitted: [
      { token: getAddress(usdx.address), amount: usdxAmount },
      { token: getAddress(wethx.address), amount: wethxAmount },
    ],
    nonce,
    deadline,
  });
  const payouts = (usdxAmount = 600n, wethxAmount = 3n): Payout[] => [
    { to: getAddress(carol.account.address), amount: usdxAmount },
    { to: getAddress(dave.account.address), amount: wethxAmount },
  ];
  return { viem, networkHelpers, permit2, usdx, wethx, alice, router, carol, dave, mallory, deadline, permit, payouts };
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("permitBatchTypedData lays out the Permit2 domain, both struct types and the message", () => {
  const permit2 = getAddress("0x000000000022D473030F116dDEE9F6B43aC78BA3");
  const spender = getAddress("0x70997970C51812dc3A010C7d01b50e0d17dc79C8");
  const usdc = getAddress("0x5FbDB2315678afecb367f032d93F642f64180aa3");
  const weth = getAddress("0xe7f1725E7734CE288F8367e1Bb143E90bb3F0512");
  const permit = {
    permitted: [
      { token: usdc, amount: 1_500_000n },
      { token: weth, amount: 2n },
    ],
    nonce: 258n,
    deadline: 1_800_000_000n,
  };
  assert.deepEqual(permitBatchTypedData(1, permit2, spender, permit), {
    domain: { name: "Permit2", chainId: 1, verifyingContract: permit2 },
    types: {
      PermitBatchTransferFrom: [
        { name: "permitted", type: "TokenPermissions[]" },
        { name: "spender", type: "address" },
        { name: "nonce", type: "uint256" },
        { name: "deadline", type: "uint256" },
      ],
      TokenPermissions: [
        { name: "token", type: "address" },
        { name: "amount", type: "uint256" },
      ],
    },
    primaryType: "PermitBatchTransferFrom",
    message: { permitted: permit.permitted, spender, nonce: 258n, deadline: 1_800_000_000n },
  });
});

test("the router executes alice's signed batch: two tokens go to two recipients and the nonce bit is set", async () => {
  const { viem, permit2, usdx, wethx, alice, router, carol, dave, permit, payouts } = await setup();
  const alicePermit = permit(0n);
  const signature = await signBatchPermit(alice, permit2, router.account.address, alicePermit);

  const receipt = await executeBatch(viem, permit2, router, alice.account.address, alicePermit, payouts(), signature);

  assert.equal(receipt.status, "success");
  assert.equal(await usdx.read.balanceOf([carol.account.address]), 600n);
  assert.equal(await wethx.read.balanceOf([dave.account.address]), 3n);
  assert.equal(await usdx.read.balanceOf([alice.account.address]), 999_400n);
  assert.equal(await wethx.read.balanceOf([alice.account.address]), 997n);
  assert.equal(await permit2.read.nonceBitmap([alice.account.address, 0n]), 1n);
});

test("a signature is single use: replaying it reverts with InvalidNonce", async () => {
  const { viem, permit2, alice, router, permit, payouts } = await setup();
  const alicePermit = permit(5n);
  const signature = await signBatchPermit(alice, permit2, router.account.address, alicePermit);
  await executeBatch(viem, permit2, router, alice.account.address, alicePermit, payouts(), signature);
  await viem.assertions.revertWithCustomError(
    executeBatch(viem, permit2, router, alice.account.address, alicePermit, payouts(), signature),
    permit2,
    "InvalidNonce",
  );
  assert.equal(await permit2.read.nonceBitmap([alice.account.address, 0n]), 1n << 5n);
});

test("the signature names its spender: any other caller is rejected with InvalidSigner", async () => {
  const { viem, permit2, usdx, alice, router, mallory, permit, payouts } = await setup();
  const alicePermit = permit(0n);
  const signature = await signBatchPermit(alice, permit2, router.account.address, alicePermit);
  await viem.assertions.revertWithCustomError(
    executeBatch(viem, permit2, mallory, alice.account.address, alicePermit, payouts(), signature),
    permit2,
    "InvalidSigner",
  );
  assert.equal(await usdx.read.balanceOf([alice.account.address]), 1_000_000n);
});

test("the spender may take less than permitted but never more, and the lists must match", async () => {
  const { viem, permit2, wethx, alice, router, dave, permit, payouts } = await setup();
  const alicePermit = permit(0n);
  const signature = await signBatchPermit(alice, permit2, router.account.address, alicePermit);

  await viem.assertions.revertWithCustomErrorWithArgs(
    executeBatch(viem, permit2, router, alice.account.address, alicePermit, payouts(600n, 4n), signature),
    permit2,
    "InvalidAmount",
    [3n],
  );
  await viem.assertions.revertWithCustomError(
    executeBatch(viem, permit2, router, alice.account.address, alicePermit, payouts().slice(0, 1), signature),
    permit2,
    "LengthMismatch",
  );
  await executeBatch(viem, permit2, router, alice.account.address, alicePermit, payouts(100n, 1n), signature);
  assert.equal(await wethx.read.balanceOf([dave.account.address]), 1n);
});

test("an expired signature is rejected with its deadline", async () => {
  const { viem, networkHelpers, permit2, alice, router, deadline, permit, payouts } = await setup();
  const alicePermit = permit(0n);
  const signature = await signBatchPermit(alice, permit2, router.account.address, alicePermit);
  await networkHelpers.time.increase(3_601);
  await viem.assertions.revertWithCustomErrorWithArgs(
    executeBatch(viem, permit2, router, alice.account.address, alicePermit, payouts(), signature),
    permit2,
    "SignatureExpired",
    [deadline],
  );
});

test("nonces are unordered: signatures with nonces 5 and 2 can be used in either order", async () => {
  const { viem, permit2, usdx, alice, router, carol, permit, payouts } = await setup();
  const first = permit(5n);
  const second = permit(2n);
  const firstSignature = await signBatchPermit(alice, permit2, router.account.address, first);
  const secondSignature = await signBatchPermit(alice, permit2, router.account.address, second);

  await executeBatch(viem, permit2, router, alice.account.address, second, payouts(10n, 1n), secondSignature);
  await executeBatch(viem, permit2, router, alice.account.address, first, payouts(20n, 1n), firstSignature);

  assert.equal(await usdx.read.balanceOf([carol.account.address]), 30n);
  assert.equal(await permit2.read.nonceBitmap([alice.account.address, 0n]), (1n << 5n) | (1n << 2n));
});

test("firstFreeNonce skips used bits, full words and picks up in the next word", async () => {
  const { viem, permit2, alice, router, permit, payouts } = await setup();
  assert.equal(await firstFreeNonce(permit2, alice.account.address), 0n);

  await permit2.write.invalidateUnorderedNonces([0n, 0b1011n], { account: alice.account });
  assert.equal(await firstFreeNonce(permit2, alice.account.address), 2n);

  const next = permit(2n);
  const signature = await signBatchPermit(alice, permit2, router.account.address, next);
  await executeBatch(viem, permit2, router, alice.account.address, next, payouts(1n, 1n), signature);
  assert.equal(await firstFreeNonce(permit2, alice.account.address), 4n);

  await permit2.write.invalidateUnorderedNonces([0n, 2n ** 256n - 1n], { account: alice.account });
  assert.equal(await firstFreeNonce(permit2, alice.account.address), 256n);

  await permit2.write.invalidateUnorderedNonces([1n, 0b11n], { account: alice.account });
  assert.equal(await firstFreeNonce(permit2, alice.account.address), 258n);
  assert.equal(await firstFreeNonce(permit2, router.account.address), 0n);
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** Permit2 turns "approve then transferFrom" into "sign one transfer". The contract rebuilds
the struct hash with `msg.sender` as spender, so a signature leaked to another contract is useless,
and it flips a bit instead of incrementing a counter, so many signatures can be outstanding and be
used in any order. The client mirrors both rules: it puts the caller's address into the signed
message and picks a fresh bit by scanning the bitmap from word 0.

**TypeScript concepts:**

- EIP-712 with a struct array: the nested `TokenPermissions` type is listed in `types` and used as
  `"TokenPermissions[]"`; viem hashes the array as the hash of the concatenated element hashes, which
  is what the contract does with `abi.encodePacked` ([EIP-712](https://eips.ethereum.org/EIPS/eip-712)).
- Bit arithmetic with `bigint`: `1n << 256n`, `>>`, `&`; `Number` would lose precision above 2^53.
- Passing nested structs to a viem contract write: the ABI tuple becomes a plain object, an array of
  tuples becomes an array of objects.
- `async` loops: each word is read with `await` because the next iteration depends on the result.

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import type { ContractReturnType } from "@nomicfoundation/hardhat-viem/types";
import { getAddress, type Address, type Hex, type TransactionReceipt } from "viem";

type Viem = Awaited<ReturnType<typeof network.create>>["viem"];
type Wallet = Awaited<ReturnType<Viem["getWalletClients"]>>[number];
export type Permit2 = ContractReturnType<"Permit2Lite1243">;

export type TokenPermission = { token: Address; amount: bigint };
export type BatchPermit = { permitted: TokenPermission[]; nonce: bigint; deadline: bigint };
export type Payout = { to: Address; amount: bigint };

export type BatchTypedData = {
  domain: { name: string; chainId: number; verifyingContract: Address };
  types: {
    PermitBatchTransferFrom: { name: string; type: string }[];
    TokenPermissions: { name: string; type: string }[];
  };
  primaryType: "PermitBatchTransferFrom";
  message: { permitted: TokenPermission[]; spender: Address; nonce: bigint; deadline: bigint };
};

export function permitBatchTypedData(
  chainId: number,
  permit2: Address,
  spender: Address,
  permit: BatchPermit,
): BatchTypedData {
  return {
    domain: { name: "Permit2", chainId, verifyingContract: permit2 },
    types: {
      PermitBatchTransferFrom: [
        { name: "permitted", type: "TokenPermissions[]" },
        { name: "spender", type: "address" },
        { name: "nonce", type: "uint256" },
        { name: "deadline", type: "uint256" },
      ],
      TokenPermissions: [
        { name: "token", type: "address" },
        { name: "amount", type: "uint256" },
      ],
    },
    primaryType: "PermitBatchTransferFrom",
    message: { permitted: permit.permitted, spender, nonce: permit.nonce, deadline: permit.deadline },
  };
}

export async function signBatchPermit(
  owner: Wallet,
  permit2: Permit2,
  spender: Address,
  permit: BatchPermit,
): Promise<Hex> {
  const chainId = await owner.getChainId();
  const typedData = permitBatchTypedData(chainId, permit2.address, spender, permit);
  return owner.signTypedData({ account: owner.account, ...typedData });
}

export async function firstFreeNonce(permit2: Permit2, owner: Address): Promise<bigint> {
  const fullWord = (1n << 256n) - 1n;
  for (let wordPos = 0n; ; wordPos++) {
    const word = await permit2.read.nonceBitmap([owner, wordPos]);
    if (word === fullWord) continue;
    let bitPos = 0n;
    while ((word >> bitPos) & 1n) bitPos++;
    return (wordPos << 8n) | bitPos;
  }
}

export async function executeBatch(
  viem: Viem,
  permit2: Permit2,
  spender: Wallet,
  owner: Address,
  permit: BatchPermit,
  payouts: Payout[],
  signature: Hex,
): Promise<TransactionReceipt> {
  const transferDetails = payouts.map((payout) => ({ to: payout.to, requestedAmount: payout.amount }));
  const hash = await permit2.write.permitTransferFrom([permit, transferDetails, owner, signature], {
    account: spender.account,
  });
  const publicClient = await viem.getPublicClient();
  return publicClient.waitForTransactionReceipt({ hash });
}

async function setup() {
  const { viem, networkHelpers } = await network.create();
  const wallets = await viem.getWalletClients();
  const [alice, router, carol, dave, mallory] = wallets;
  const permit2 = await viem.deployContract("Permit2Lite1243");
  const usdx = await viem.deployContract("Coin1243", ["Test Dollar", "USDX", 1_000_000n], { client: { wallet: alice } });
  const wethx = await viem.deployContract("Coin1243", ["Test Ether", "WETHX", 1_000n], { client: { wallet: alice } });
  const everything = 2n ** 256n - 1n;
  await usdx.write.approve([permit2.address, everything], { account: alice.account });
  await wethx.write.approve([permit2.address, everything], { account: alice.account });
  const deadline = (await (await viem.getPublicClient()).getBlock()).timestamp + 3_600n;
  const permit = (nonce: bigint, usdxAmount = 1_000n, wethxAmount = 3n): BatchPermit => ({
    permitted: [
      { token: getAddress(usdx.address), amount: usdxAmount },
      { token: getAddress(wethx.address), amount: wethxAmount },
    ],
    nonce,
    deadline,
  });
  const payouts = (usdxAmount = 600n, wethxAmount = 3n): Payout[] => [
    { to: getAddress(carol.account.address), amount: usdxAmount },
    { to: getAddress(dave.account.address), amount: wethxAmount },
  ];
  return { viem, networkHelpers, permit2, usdx, wethx, alice, router, carol, dave, mallory, deadline, permit, payouts };
}
```

Full tested solution: [`ts/src/solutions/p1243_viem_permit2_batch.ts`](../ts/src/solutions/p1243_viem_permit2_batch.ts)

</details>
