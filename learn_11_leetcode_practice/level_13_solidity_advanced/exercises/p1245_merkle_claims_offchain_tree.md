# Problem 1245: Merkle Airdrop Claims from an Off-Chain Tree

- **Difficulty:** Medium
- **Topics:** Merkle tree, `keccak256`, ABI encoding, sorted-pair hashing, double-hashed leaves, proofs, claim bitmap, viem
- **Source:** Original · [OpenZeppelin: MerkleProof](https://docs.openzeppelin.com/contracts/5.x/api/utils/cryptography#MerkleProof), [viem: encodeAbiParameters](https://viem.sh/docs/abi/encodeAbiParameters), [Uniswap: merkle-distributor](https://github.com/Uniswap/merkle-distributor)

## Real-world context

**From job descriptions:** an EVM role that lists "Storage layout and packing, gas mechanics, memory versus calldata versus storage, ABI encoding"
among the skills it wants ([CoinList: Senior Smart Contract Engineer](https://web3.career/senior-smart-contract-engineer-coinlist/155815)).

Token launches pay airdrops through a contract that only stores one Merkle root. The tree and the
proofs are built off-chain by a TypeScript service, and every wrong byte in the leaf encoding makes the
on-chain `claim` revert, so this is the code that gets reviewed before a launch.

## Problem

The given contract `contracts/MerkleAirdrop1245.sol` (together with `AirdropToken1245`) pays an
airdrop in the style of Uniswap's `MerkleDistributor`: it stores a `merkleRoot` and a bitmap of
claimed indexes, and `claim(index, account, amount, proof)` can be sent by anyone (the tokens always
go to `account`). Its leaf is the double-hashed ABI encoding that OpenZeppelin's `StandardMerkleTree`
uses (Uniswap's original hashes `abi.encodePacked` once), and it rebuilds the root with OpenZeppelin's
`MerkleProof`, so your off-chain tree must use exactly the same rules (the tree layout below is a
simplified one; only the leaf and the pair rules have to match the contract):

- **Leaf:** `leafHash(index, allocation)` is `keccak256(keccak256(abi.encode(index, account, amount)))`
  with `index` and `amount` as `uint256` and `account` as `address`. The hash is applied twice on
  purpose: a leaf is then a 32-byte value that can never equal the preimage of an inner node, which
  closes the second-preimage attack on Merkle trees.
- **Inner node:** the hash of two children is `keccak256(a ++ b)` where `a` and `b` are ordered so that
  `a` is the smaller one when both are read as 256-bit numbers (sorted pairs). Sorted pairs are what
  lets a proof be a plain list of hashes without left/right flags.
- **Tree:** `buildTree(allocations)` puts the leaf of `allocations[i]` (index `i`) at position `i` of
  `layers[0]`. Each next layer pairs the neighbours `(0, 1)`, `(2, 3)`, and so on. A last node without
  a partner is carried up unchanged (it is not duplicated and not hashed with itself). Building stops
  at the layer that holds one node, which is `root`. `buildTree([])` throws `Error("empty airdrop")`.
- **Proof:** `proofFor(tree, index)` lists the sibling of the node at every layer, from the leaf upwards,
  skipping the layers where the node was carried up. An `index` that has no leaf throws
  `Error("no leaf at index <index>")`.
- `verifyProof(root, leaf, proof)` folds the proof over the leaf with the inner-node rule and compares
  with `root`. It is the off-chain twin of `MerkleProof.verify`.
- `claimRequest(tree, allocations, index)` is what the service sends to the claimant's wallet:
  `{ index, account, amount, proof }` for allocation `index`.
- `submitClaim(viem, airdrop, request, sender)` sends `claim` from the wallet `sender`, waits for the
  receipt and returns the arguments of the `Claimed` event of that receipt as `{ index, account, amount }`.

## Examples

```text
allocations (index 0..4): wallet0 -> 1000, wallet1 -> 2500, wallet2 -> 400, wallet3 -> 7500, wallet4 -> 123
layer sizes of the tree:   [5, 3, 2, 1]        (leaf 4 is carried up twice)
proofFor(tree, 0).length   -> 3                (leaf 1, node (2,3), leaf 4)
proofFor(tree, 4).length   -> 1                (only the node (0..3))
submitClaim(... request of index 1, sent by wallet 9)
                           -> { index: 1n, account: wallet1, amount: 2500n }, wallet1 receives 2500
submitClaim(... same request again) -> reverts with AlreadyClaimed(1)
```

## Constraints

- `1 <= allocations.length <= 1000` for a non-empty tree; indexes are the positions `0..length-1`.
- Use viem helpers (`encodeAbiParameters`, `keccak256`, `concat`) and no extra packages.
- Run `npx hardhat build` once before the tests so that the typed contract names exist.

## Hints

1. `encodeAbiParameters(parseAbiParameters("uint256, address, uint256"), [index, account, amount])`
   is `abi.encode`. `keccak256` of a hex string hashes its bytes, so applying it twice is a plain nesting.
2. Two `0x` hashes of the same length that are lowercase compare like numbers: `BigInt(a) < BigInt(b)`.
3. Walk the layers with the node position `p`: the sibling is `p ^ 1` when it exists, and the next
   position is `p >> 1`.

## Starter code

Write your code in [`ts/src/practice/p1245_merkle_claims_offchain_tree.ts`](../ts/src/practice/p1245_merkle_claims_offchain_tree.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1245_merkle_claims_offchain_tree.ts
```

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import type { ContractReturnType } from "@nomicfoundation/hardhat-viem/types";
import { concat, encodeAbiParameters, keccak256, parseAbiParameters, parseEventLogs, type Address, type Hex } from "viem";

type Viem = Awaited<ReturnType<typeof network.create>>["viem"];
type Wallet = Awaited<ReturnType<Viem["getWalletClients"]>>[number];
export type Airdrop = ContractReturnType<"MerkleAirdrop1245">;
export type AirdropToken = ContractReturnType<"AirdropToken1245">;

export interface Allocation {
  account: Address;
  amount: bigint;
}

export interface MerkleTree {
  root: Hex;
  layers: Hex[][];
}

export interface ClaimRequest {
  index: bigint;
  account: Address;
  amount: bigint;
  proof: Hex[];
}

export interface Claimed {
  index: bigint;
  account: Address;
  amount: bigint;
}


export function leafHash(index: number, allocation: Allocation): Hex {
  throw new Error("Write your solution here");
}

export function buildTree(allocations: Allocation[]): MerkleTree {
  throw new Error("Write your solution here");
}

export function proofFor(tree: MerkleTree, index: number): Hex[] {
  throw new Error("Write your solution here");
}

export function verifyProof(root: Hex, leaf: Hex, proof: Hex[]): boolean {
  throw new Error("Write your solution here");
}

export function claimRequest(tree: MerkleTree, allocations: Allocation[], index: number): ClaimRequest {
  throw new Error("Write your solution here");
}

export async function submitClaim(viem: Viem, airdrop: Airdrop, request: ClaimRequest, sender: Wallet): Promise<Claimed> {
  throw new Error("Write your solution here");
}

/** Given: deploys the token and the airdrop for `allocations`, and funds the airdrop with the total. */
async function deployAirdrop(viem: Viem, allocations: Allocation[], tree: MerkleTree) {
  const total = allocations.reduce((sum, allocation) => sum + allocation.amount, 0n);
  const token = await viem.deployContract("AirdropToken1245", [total]);
  const airdrop = await viem.deployContract("MerkleAirdrop1245", [token.address, tree.root]);
  await token.write.transfer([airdrop.address, total]);
  return { token, airdrop };
}

/** The first five Hardhat accounts and their allocations; wallet `i` of the in-process network owns `ACCOUNTS[i]`. */
const ACCOUNTS: Address[] = [
  "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266",
  "0x70997970C51812dc3A010C7d01b50e0d17dc79C8",
  "0x3C44CdDdB6a900fa2b585dd299e03d12FA4293BC",
  "0x90F79bf6EB2c4f870365E785982E1f101E93b906",
  "0x15d34AAf54267DB7D7c367839AAf71A00a2C6A65",
];
const AMOUNTS = [1000n, 2500n, 400n, 7500n, 123n];
const ALLOCATIONS: Allocation[] = ACCOUNTS.map((account, i) => ({ account, amount: AMOUNTS[i] }));

async function setup() {
  const { viem } = await network.create();
  const wallets = await viem.getWalletClients();
  return { viem, wallets, allocations: ALLOCATIONS };
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("leafHash double-hashes the ABI encoding of (index, account, amount)", () => {
  const first = leafHash(0, { account: "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266", amount: 1000n });
  assert.equal(first, "0xb3e5919a0bef02efeec3e57b552e2bbd6954a232adabc52a79f6edad43c5e0d0");
  const second = leafHash(1, { account: "0x70997970C51812dc3A010C7d01b50e0d17dc79C8", amount: 2500n });
  assert.equal(second, "0xaee3e58a312d122c96d2da1eb1087af28908129ba6cf6a1b7b860f5706fb340d");
  assert.notEqual(leafHash(2, { account: "0x70997970C51812dc3A010C7d01b50e0d17dc79C8", amount: 2500n }), second);
});

test("buildTree of five allocations has the expected layers and root", () => {
  const tree = buildTree(ALLOCATIONS);
  assert.deepEqual(
    tree.layers.map((layer) => layer.length),
    [5, 3, 2, 1],
  );
  assert.equal(tree.layers[0][3], "0x61549b0594b32bcf3b103da37336ef88fad9e5c36b7f09d0fe05f277a3e1c8ef");
  assert.equal(tree.layers[1][0], "0x2629798b33188c436c80c386efccf283d19cd865869225b6ae86d79b44603771");
  assert.equal(tree.layers[1][2], tree.layers[0][4], "the odd leaf is carried up unchanged");
  assert.equal(tree.root, "0x03d35829019ac91c6b8fdf6f40bea01b8d8c6bebf7508e9719dd4dc59e4e163c");
});

test("a single allocation is its own root and an empty airdrop is rejected", () => {
  const single = buildTree([ALLOCATIONS[0]]);
  assert.equal(single.root, leafHash(0, ALLOCATIONS[0]));
  assert.deepEqual(proofFor(single, 0), []);
  assert.throws(() => buildTree([]), /empty airdrop/);
});

test("proofFor lists the siblings and skips the layers where the node was carried up", () => {
  const tree = buildTree(ALLOCATIONS);
  assert.deepEqual(proofFor(tree, 0), [
    "0xaee3e58a312d122c96d2da1eb1087af28908129ba6cf6a1b7b860f5706fb340d",
    "0xe314895df8d089549ecb02c8337cc6f079b77b0b4339834fe94125b0eba61109",
    "0xa4cc83b5b6d56b40e2957ebbb00dab79e4ebf97434fbc1682085d8005011ca79",
  ]);
  assert.deepEqual(proofFor(tree, 3), [
    "0x3f1ba693eee9e13ced4fdf341bfad29cc53101d813cb64ba4770ae2c3091895b",
    "0x2629798b33188c436c80c386efccf283d19cd865869225b6ae86d79b44603771",
    "0xa4cc83b5b6d56b40e2957ebbb00dab79e4ebf97434fbc1682085d8005011ca79",
  ]);
  assert.deepEqual(proofFor(tree, 4), ["0x64ade86294de43b6944a645ba5625c90114d792035669d9356e88ccb8a89ba6c"]);
  assert.throws(() => proofFor(tree, 5), /no leaf at index 5/);
  assert.throws(() => proofFor(tree, -1), /no leaf at index -1/);
});

test("verifyProof accepts every honest proof and rejects tampered data", () => {
  const allocations = ALLOCATIONS;
  const tree = buildTree(allocations);
  for (let index = 0; index < allocations.length; index++) {
    assert.equal(verifyProof(tree.root, leafHash(index, allocations[index]), proofFor(tree, index)), true);
  }
  const honest = proofFor(tree, 1);
  const inflated = { ...allocations[1], amount: allocations[1].amount + 1n };
  assert.equal(verifyProof(tree.root, leafHash(1, inflated), honest), false);
  assert.equal(verifyProof(tree.root, leafHash(2, allocations[1]), honest), false, "the index is part of the leaf");
  assert.equal(verifyProof(tree.root, leafHash(1, allocations[1]), honest.slice(1)), false);
});

test("claimRequest bundles the allocation and its proof", () => {
  const allocations = ALLOCATIONS;
  const tree = buildTree(allocations);
  const request = claimRequest(tree, allocations, 3);
  assert.equal(request.index, 3n);
  assert.equal(request.account, allocations[3].account);
  assert.equal(request.amount, 7500n);
  assert.deepEqual(request.proof, proofFor(tree, 3));
  assert.throws(() => claimRequest(tree, allocations, 9), /no leaf at index 9/);
});

test("anyone can submit the claims and every account receives its allocation", async () => {
  const { viem, wallets, allocations } = await setup();
  const tree = buildTree(allocations);
  const { token, airdrop } = await deployAirdrop(viem, allocations, tree);
  assert.equal(await airdrop.read.merkleRoot(), tree.root);
  const relayer = wallets[9];
  for (let index = 0; index < allocations.length; index++) {
    const event = await submitClaim(viem, airdrop, claimRequest(tree, allocations, index), relayer);
    assert.deepEqual(event, { index: BigInt(index), account: allocations[index].account, amount: allocations[index].amount });
    assert.equal(await airdrop.read.isClaimed([BigInt(index)]), true);
  }
  for (const allocation of allocations) {
    assert.equal(await token.read.balanceOf([allocation.account]), allocation.amount);
  }
  assert.equal(await token.read.balanceOf([airdrop.address]), 0n);
  assert.equal(await token.read.balanceOf([relayer.account.address]), 0n);
});

test("a claim cannot be repeated and a tampered request is rejected", async () => {
  const { viem, wallets, allocations } = await setup();
  const tree = buildTree(allocations);
  const { token, airdrop } = await deployAirdrop(viem, allocations, tree);
  const request = claimRequest(tree, allocations, 1);
  await submitClaim(viem, airdrop, request, wallets[1]);
  await viem.assertions.revertWithCustomErrorWithArgs(submitClaim(viem, airdrop, request, wallets[1]), airdrop, "AlreadyClaimed", [1n]);
  const inflated = { ...claimRequest(tree, allocations, 2), amount: 4000n };
  await viem.assertions.revertWithCustomError(submitClaim(viem, airdrop, inflated, wallets[2]), airdrop, "InvalidProof");
  const wrongIndex = { ...claimRequest(tree, allocations, 3), index: 4n };
  await viem.assertions.revertWithCustomError(submitClaim(viem, airdrop, wrongIndex, wallets[3]), airdrop, "InvalidProof");
  assert.equal(await token.read.balanceOf([allocations[1].account]), 2500n);
  assert.equal(await token.read.balanceOf([allocations[2].account]), 0n);
  assert.equal(await airdrop.read.isClaimed([2n]), false);
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the contract only checks that hashing the leaf with the proof reproduces the root, so the
off-chain code must reproduce its leaf encoding and pair order bit for bit. The tree is built layer by
layer; a proof is the list of siblings met on the way up, and a node that was carried up has no sibling
on that layer.

**TypeScript concepts:**

- `encodeAbiParameters` and `keccak256` from viem give the same bytes as Solidity's `abi.encode` and
  `keccak256` ([viem: encodeAbiParameters](https://viem.sh/docs/abi/encodeAbiParameters)).
- Hex strings of equal length compare like numbers once converted with `BigInt`.
- A layered tree is a `Hex[][]`; the position of a node in the next layer is `position >> 1`.
- `parseEventLogs` decodes the `Claimed` event from the receipt; `bigint` keeps amounts exact.
- `viem.assertions.revertWithCustomErrorWithArgs` checks a Solidity custom error with its arguments.

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import type { ContractReturnType } from "@nomicfoundation/hardhat-viem/types";
import { concat, encodeAbiParameters, keccak256, parseAbiParameters, parseEventLogs, type Address, type Hex } from "viem";

type Viem = Awaited<ReturnType<typeof network.create>>["viem"];
type Wallet = Awaited<ReturnType<Viem["getWalletClients"]>>[number];
export type Airdrop = ContractReturnType<"MerkleAirdrop1245">;
export type AirdropToken = ContractReturnType<"AirdropToken1245">;

export interface Allocation {
  account: Address;
  amount: bigint;
}

export interface MerkleTree {
  root: Hex;
  layers: Hex[][];
}

export interface ClaimRequest {
  index: bigint;
  account: Address;
  amount: bigint;
  proof: Hex[];
}

export interface Claimed {
  index: bigint;
  account: Address;
  amount: bigint;
}

function hashPair(a: Hex, b: Hex): Hex {
  return BigInt(a) < BigInt(b) ? keccak256(concat([a, b])) : keccak256(concat([b, a]));
}

export function leafHash(index: number, allocation: Allocation): Hex {
  const encoded = encodeAbiParameters(parseAbiParameters("uint256, address, uint256"), [
    BigInt(index),
    allocation.account,
    allocation.amount,
  ]);
  return keccak256(keccak256(encoded));
}

export function buildTree(allocations: Allocation[]): MerkleTree {
  if (allocations.length === 0) {
    throw new Error("empty airdrop");
  }
  const layers: Hex[][] = [allocations.map((allocation, index) => leafHash(index, allocation))];
  while (layers[layers.length - 1].length > 1) {
    const current = layers[layers.length - 1];
    const next: Hex[] = [];
    for (let i = 0; i < current.length; i += 2) {
      next.push(i + 1 < current.length ? hashPair(current[i], current[i + 1]) : current[i]);
    }
    layers.push(next);
  }
  return { root: layers[layers.length - 1][0], layers };
}

export function proofFor(tree: MerkleTree, index: number): Hex[] {
  if (!Number.isInteger(index) || index < 0 || index >= tree.layers[0].length) {
    throw new Error(`no leaf at index ${index}`);
  }
  const proof: Hex[] = [];
  let position = index;
  for (const layer of tree.layers.slice(0, -1)) {
    const sibling = position ^ 1;
    if (sibling < layer.length) {
      proof.push(layer[sibling]);
    }
    position >>= 1;
  }
  return proof;
}

export function verifyProof(root: Hex, leaf: Hex, proof: Hex[]): boolean {
  return proof.reduce(hashPair, leaf) === root;
}

export function claimRequest(tree: MerkleTree, allocations: Allocation[], index: number): ClaimRequest {
  const proof = proofFor(tree, index);
  const { account, amount } = allocations[index];
  return { index: BigInt(index), account, amount, proof };
}

export async function submitClaim(viem: Viem, airdrop: Airdrop, request: ClaimRequest, sender: Wallet): Promise<Claimed> {
  const publicClient = await viem.getPublicClient();
  const hash = await airdrop.write.claim([request.index, request.account, request.amount, request.proof], {
    account: sender.account,
  });
  const receipt = await publicClient.waitForTransactionReceipt({ hash });
  const [event] = parseEventLogs({ abi: airdrop.abi, eventName: "Claimed", logs: receipt.logs });
  return { index: event.args.index, account: event.args.account, amount: event.args.amount };
}

/** Given: deploys the token and the airdrop for `allocations`, and funds the airdrop with the total. */
async function deployAirdrop(viem: Viem, allocations: Allocation[], tree: MerkleTree) {
  const total = allocations.reduce((sum, allocation) => sum + allocation.amount, 0n);
  const token = await viem.deployContract("AirdropToken1245", [total]);
  const airdrop = await viem.deployContract("MerkleAirdrop1245", [token.address, tree.root]);
  await token.write.transfer([airdrop.address, total]);
  return { token, airdrop };
}

/** The first five Hardhat accounts and their allocations; wallet `i` of the in-process network owns `ACCOUNTS[i]`. */
const ACCOUNTS: Address[] = [
  "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266",
  "0x70997970C51812dc3A010C7d01b50e0d17dc79C8",
  "0x3C44CdDdB6a900fa2b585dd299e03d12FA4293BC",
  "0x90F79bf6EB2c4f870365E785982E1f101E93b906",
  "0x15d34AAf54267DB7D7c367839AAf71A00a2C6A65",
];
const AMOUNTS = [1000n, 2500n, 400n, 7500n, 123n];
const ALLOCATIONS: Allocation[] = ACCOUNTS.map((account, i) => ({ account, amount: AMOUNTS[i] }));

async function setup() {
  const { viem } = await network.create();
  const wallets = await viem.getWalletClients();
  return { viem, wallets, allocations: ALLOCATIONS };
}
```

Full tested solution: [`ts/src/solutions/p1245_merkle_claims_offchain_tree.ts`](../ts/src/solutions/p1245_merkle_claims_offchain_tree.ts)

</details>
