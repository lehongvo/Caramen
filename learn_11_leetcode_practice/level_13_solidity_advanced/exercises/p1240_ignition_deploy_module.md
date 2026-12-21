# Problem 1240: Deploy and Wire Two Contracts with an Ignition Module

- **Difficulty:** Medium
- **Topics:** Hardhat Ignition, `buildModule`, module parameters, `m.call`, `after` ordering, typed deployment results
- **Source:** Original · [Hardhat Ignition: creating modules](https://hardhat.org/ignition/docs/guides/creating-modules), [Hardhat: deploying with Ignition](https://hardhat.org/docs/guides/deployment/using-ignition)

## Real-world context

**From job descriptions:** a blockchain protocol role that asks for "Familiarity with Web3 tooling and frameworks, such as Hardhat, Foundry, Truffle"
([Varmeta: Senior Smart Contract Engineer (Blockchain Protocol)](https://vn.joboko.com/viec-lam-remote-vietnam-senior-smart-contract-engineer-blockchain-protocol-xvi6873177)).

Deploying a system is more than creating two contracts: the token must exist before the distributor,
the distributor must be authorised, and ownership must move to the admin last. Ignition describes
those steps as a dependency graph that can be reviewed, parameterised per network and re-run, and a
test can deploy the very module a release uses.

## Problem

Two contracts are given in `contracts/`:

- `RewardToken1240` is an ERC-20 with an owner. The deployer is the first owner and receives
  `initialSupply`. `setMinter(address)` (owner only) names the one address that may call `mint`.
- `RewardDistributor1240(token, rewardPerClaim)` lets every address call `claim()` once and mints
  `rewardPerClaim` tokens to it. This works only after the token's minter is the distributor.

Write `paymentSystemModule()`. It returns an Ignition module with the id `"PaymentSystem1240"` that
runs these steps, in this order:

1. deploy `RewardToken1240` with the module parameter `initialSupply`;
2. deploy `RewardDistributor1240` with the token and the module parameter `rewardPerClaim`;
3. call `setMinter(distributor)` on the token;
4. call `transferOwnership(admin)` on the token, only after step 3 has finished;
5. return `{ token, distributor }` (the two deployment futures; the type `PaymentSystemModule` fixes the names).

Module parameters (the names are exact):

| Parameter | Type | Default |
| --- | --- | --- |
| `initialSupply` | `bigint` | `1_000_000n` |
| `rewardPerClaim` | `bigint` | `50n` |
| `admin` | address | none: a deployment without it must fail |

## Examples

```text
deploy with { admin: A }
  -> token.totalSupply() = 1_000_000, distributor.rewardPerClaim() = 50
  -> token.minter() = the distributor, token.owner() = A
deploy with { admin: A, initialSupply: 7n, rewardPerClaim: 3n }
  -> token.totalSupply() = 7, distributor.rewardPerClaim() = 3
deploy with {}
  -> rejected: Module parameter 'admin' requires a value but was given none
```

## Constraints

- Run `npx hardhat build` once before the tests so that the contract artifacts and their types exist.
- Parameters are given to a deployment as `{ parameters: { PaymentSystem1240: { admin: "0x..." } } }`:
  the key is the module id.
- Ignition orders futures only by their dependencies: a future used as an argument, or listed in `after`.

## Hints

1. `buildModule("PaymentSystem1240", (m) => { ...; return { token, distributor }; })` builds the module.
   `m.getParameter("name", defaultValue)` creates a parameter; leave the default out to make it required.
2. A future can be used as a constructor or call argument: `m.contract("Name", [otherFuture, param])`.
3. `m.call(contract, "fn", args, { after: [otherFuture] })` waits for `otherFuture`. Without it, the
   ownership transfer may run before `setMinter` and the deployment fails with
   `OwnableUnauthorizedAccount`.

## Starter code

Write your code in [`ts/src/practice/p1240_ignition_deploy_module.ts`](../ts/src/practice/p1240_ignition_deploy_module.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1240_ignition_deploy_module.ts
```

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import { buildModule } from "@nomicfoundation/hardhat-ignition/modules";
import type { IgnitionModule, NamedArtifactContractDeploymentFuture } from "@nomicfoundation/ignition-core";
import { getAddress } from "viem";

export type PaymentSystemModule = IgnitionModule<
  "PaymentSystem1240",
  string,
  {
    token: NamedArtifactContractDeploymentFuture<"RewardToken1240">;
    distributor: NamedArtifactContractDeploymentFuture<"RewardDistributor1240">;
  }
>;

export function paymentSystemModule(): PaymentSystemModule {
  throw new Error("Write your solution here");
}

async function setup() {
  const { viem, ignition } = await network.create();
  const wallets = await viem.getWalletClients();
  return { viem, ignition, wallets, addresses: wallets.map((w) => w.account.address) };
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("defaults: 1_000_000 tokens, 50 per claim, distributor is the minter, admin is the owner", async () => {
  const { ignition, addresses } = await setup();
  const { token, distributor } = await ignition.deploy(paymentSystemModule(), {
    parameters: { PaymentSystem1240: { admin: addresses[1] } },
  });
  assert.equal(await token.read.totalSupply(), 1_000_000n);
  assert.equal(await token.read.balanceOf([addresses[0]]), 1_000_000n);
  assert.equal(await distributor.read.rewardPerClaim(), 50n);
  assert.equal(getAddress(await distributor.read.token()), getAddress(token.address));
  assert.equal(getAddress(await token.read.minter()), getAddress(distributor.address));
  assert.equal(getAddress(await token.read.owner()), getAddress(addresses[1]));
});

test("parameters override the defaults", async () => {
  const { ignition, addresses } = await setup();
  const { token, distributor } = await ignition.deploy(paymentSystemModule(), {
    parameters: { PaymentSystem1240: { admin: addresses[1], initialSupply: 7n, rewardPerClaim: 3n } },
  });
  assert.equal(await token.read.totalSupply(), 7n);
  assert.equal(await distributor.read.rewardPerClaim(), 3n);
});

test("a claim mints the reward, so the distributor really is the minter", async () => {
  const { viem, ignition, wallets, addresses } = await setup();
  const { token, distributor } = await ignition.deploy(paymentSystemModule(), {
    parameters: { PaymentSystem1240: { admin: addresses[1] } },
  });
  await distributor.write.claim({ account: wallets[2].account });
  assert.equal(await token.read.balanceOf([addresses[2]]), 50n);
  assert.equal(await token.read.totalSupply(), 1_000_050n);
  await viem.assertions.revertWithCustomErrorWithArgs(
    distributor.write.claim({ account: wallets[2].account }),
    distributor,
    "AlreadyClaimed",
    [addresses[2]],
  );
});

test("ownership went to the admin: the deployer cannot appoint a minter any more, the admin can", async () => {
  const { viem, ignition, wallets, addresses } = await setup();
  const { token } = await ignition.deploy(paymentSystemModule(), {
    parameters: { PaymentSystem1240: { admin: addresses[1] } },
  });
  await viem.assertions.revertWithCustomErrorWithArgs(
    token.write.setMinter([addresses[3]], { account: wallets[0].account }),
    token,
    "OwnableUnauthorizedAccount",
    [addresses[0]],
  );
  await token.write.setMinter([addresses[3]], { account: wallets[1].account });
  assert.equal(getAddress(await token.read.minter()), getAddress(addresses[3]));
});

test("admin has no default: a deployment without it is rejected before anything is sent", async () => {
  const { viem, ignition } = await setup();
  const publicClient = await viem.getPublicClient();
  const blockBefore = await publicClient.getBlockNumber();
  await assert.rejects(
    ignition.deploy(paymentSystemModule()),
    /Module parameter 'admin' requires a value but was given none/,
  );
  assert.equal(await publicClient.getBlockNumber(), blockBefore);
});

test("the whole system is deployed and wired by whichever account is the default sender", async () => {
  const { ignition, addresses } = await setup();
  const { token } = await ignition.deploy(paymentSystemModule(), {
    parameters: { PaymentSystem1240: { admin: addresses[1], initialSupply: 900n } },
    defaultSender: addresses[2],
  });
  assert.equal(await token.read.balanceOf([addresses[2]]), 900n);
  assert.equal(await token.read.balanceOf([addresses[0]]), 0n);
  assert.equal(getAddress(await token.read.owner()), getAddress(addresses[1]));
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** an Ignition module is a graph of futures. Arguments that are futures or parameters create
the dependencies (the distributor needs the token's address), but `setMinter` and
`transferOwnership` touch the same contract without sharing a value, so nothing orders them unless
`after` does. Wrong order is a real failure: once the owner is `admin`, the deployer can no longer
authorise the distributor. A parameter without a default turns a forgotten setting into a
deployment-time validation error instead of a silently wrong deployment.

**TypeScript concepts:**

- `buildModule(id, (m) => ...)` runs the callback once and records futures; nothing is sent to the
  chain until `ignition.deploy` runs the module
  ([Ignition: creating modules](https://hardhat.org/ignition/docs/guides/creating-modules)).
- `m.getParameter<string>("admin")` is a required, typed runtime value; `m.getParameter("x", 50n)`
  has a default that a deployment can override.
- The deployment result is typed from the returned futures, so `token.read.owner()` is checked
  against the ABI of `RewardToken1240`.
- Returning a module from a function (instead of exporting a constant) keeps the callback from
  running when the file is imported, which is why a failing starter fails inside the test.

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import { buildModule } from "@nomicfoundation/hardhat-ignition/modules";
import type { IgnitionModule, NamedArtifactContractDeploymentFuture } from "@nomicfoundation/ignition-core";
import { getAddress } from "viem";

export type PaymentSystemModule = IgnitionModule<
  "PaymentSystem1240",
  string,
  {
    token: NamedArtifactContractDeploymentFuture<"RewardToken1240">;
    distributor: NamedArtifactContractDeploymentFuture<"RewardDistributor1240">;
  }
>;

export function paymentSystemModule(): PaymentSystemModule {
  return buildModule("PaymentSystem1240", (m) => {
    const initialSupply = m.getParameter("initialSupply", 1_000_000n);
    const rewardPerClaim = m.getParameter("rewardPerClaim", 50n);
    const admin = m.getParameter<string>("admin");

    const token = m.contract("RewardToken1240", [initialSupply]);
    const distributor = m.contract("RewardDistributor1240", [token, rewardPerClaim]);

    const authorise = m.call(token, "setMinter", [distributor]);
    m.call(token, "transferOwnership", [admin], { after: [authorise] });

    return { token, distributor };
  });
}

async function setup() {
  const { viem, ignition } = await network.create();
  const wallets = await viem.getWalletClients();
  return { viem, ignition, wallets, addresses: wallets.map((w) => w.account.address) };
}
```

Full tested solution: [`ts/src/solutions/p1240_ignition_deploy_module.ts`](../ts/src/solutions/p1240_ignition_deploy_module.ts)

</details>
