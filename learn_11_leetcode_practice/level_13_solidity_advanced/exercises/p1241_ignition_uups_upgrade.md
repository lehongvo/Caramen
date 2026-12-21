# Problem 1241: Deploy a UUPS Proxy with Ignition and Upgrade It to V2

- **Difficulty:** Medium
- **Topics:** Hardhat Ignition, UUPS proxy (ERC-1822, ERC-1967), `m.contractAt`, `m.encodeFunctionCall`, `upgradeToAndCall`, `reinitializer`, implementation slot, upgrade tests
- **Source:** Original · [Hardhat Ignition: upgradeable proxies](https://hardhat.org/ignition/docs/guides/upgradeable-proxies), [ERC-1967: Proxy Storage Slots](https://eips.ethereum.org/EIPS/eip-1967), [OpenZeppelin: UUPSUpgradeable](https://docs.openzeppelin.com/contracts/5.x/api/proxy#UUPSUpgradeable)

## Real-world context

**From job descriptions:** a security engineering role that asks to "Review smart contract changes and upgrades before they ship, across Solidity (EVM), Rust (Solana), and Soroban (Stellar)."
([Rain: Senior Blockchain Security Engineer](https://jobs.ashbyhq.com/rain/aa39ee38-a16f-4538-9137-fa517c66fd6b)).

An upgrade is a deployment with a second contract, one privileged call and an initialiser that runs
once. Teams script it as a module so that the same steps run on a fork, on a testnet and in
production, and a test then proves that the proxy kept its address, its owner and its balances.

## Problem

Three contracts are given in `contracts/`:

- `LedgerV1_1241` is a UUPS implementation: `initialize(owner)` (once), `credit(account, amount)`
  (owner only), `credits(account)`, `totalCredits()`, `owner()` and `version()` = 1. Its constructor
  disables initialisers, so the implementation contract itself can never be initialised.
  `upgradeToAndCall(newImplementation, data)` is owner only.
- `LedgerV2_1241` extends V1: `version()` = 2, `initializeV2(cap)` (`reinitializer(2)`, owner only,
  sets `creditCap`), a cap that `credit` enforces (`CapExceeded`) and `debit(account, amount)`.
- `LedgerProxy1241(implementation, data)` is OpenZeppelin's ERC-1967 proxy: it stores the
  implementation address and runs `data` as a delegatecall to it while it is constructed.

Write four functions:

- `ledgerProxyModule()` returns the module with the id `"LedgerProxyModule"`. It deploys
  `LedgerV1_1241`, deploys `LedgerProxy1241` pointing at it with the call data of
  `initialize(owner)` where `owner` is the deployment account (`m.getAccount(0)`), and exposes the
  proxy through the V1 ABI. It returns `{ implementation, proxy, ledger }`, where `ledger` is
  `m.contractAt("LedgerV1_1241", proxy, ...)`.
- `ledgerUpgradeModule()` returns the module with the id `"LedgerUpgradeModule"` for a proxy that
  already exists. Its parameters are `proxy` (address, required) and `creditCap` (`bigint`, default
  `1_000_000n`). It deploys `LedgerV2_1241`, calls `upgradeToAndCall(implementationV2, data)` on the
  proxy with the call data of `initializeV2(creditCap)`, and returns `{ implementationV2, ledger }`,
  where `ledger` is the proxy seen through the V2 ABI.
- `implementationSlot()` returns the ERC-1967 storage slot that holds the implementation address:
  `bytes32(uint256(keccak256("eip1967.proxy.implementation")) - 1)`.
- `readImplementation(publicClient, proxy)` reads that slot of `proxy` with `getStorageAt` and
  returns the implementation as a checksummed address (the address is the low 20 bytes of the word).

## Examples

```text
deploy ledgerProxyModule()
  -> ledger.version() = 1, ledger.owner() = the deployer,
     readImplementation(proxy) = implementation.address
credit(alice, 70), credit(bob, 30), then deploy ledgerUpgradeModule() with { proxy, creditCap: 120n }
  -> same proxy address, version() = 2, credits(alice) = 70, totalCredits() = 100, creditCap() = 120
  -> readImplementation(proxy) = implementationV2.address
credit(alice, 30) after the upgrade -> reverts CapExceeded(130, 120)
deploy ledgerUpgradeModule() with {} -> rejected: Module parameter 'proxy' requires a value
```

## Constraints

- Run `npx hardhat build` once before the tests.
- The in-process network does not keep Ignition's journal between two `ignition.deploy` calls, so
  the upgrade module takes the proxy address as a parameter instead of reusing the first module.
- Every future id must be unique inside a module. Deploying `LedgerV1_1241` and attaching its ABI
  to the proxy both default to the id `LedgerV1_1241`, so one of them needs an explicit `id`.

## Hints

1. `m.encodeFunctionCall(implementation, "initialize", [owner])` produces the `data` argument; the
   ABI comes from the future you pass. `m.contractAt(name, address, { id })` attaches an ABI to an
   address without deploying.
2. Compute the slot with viem: `keccak256(toHex("eip1967.proxy.implementation"))` is a hex string,
   `hexToBigInt` turns it into a number, and `toHex(value, { size: 32 })` pads it back to 32 bytes.
3. `publicClient.getStorageAt({ address, slot })` returns a 32-byte hex word (or `undefined`);
   `slice(word, 12)` keeps the last 20 bytes and `getAddress` checksums them.

## Starter code

Write your code in [`ts/src/practice/p1241_ignition_uups_upgrade.ts`](../ts/src/practice/p1241_ignition_uups_upgrade.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1241_ignition_uups_upgrade.ts
```

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import { buildModule } from "@nomicfoundation/hardhat-ignition/modules";
import type {
  IgnitionModule,
  NamedArtifactContractAtFuture,
  NamedArtifactContractDeploymentFuture,
} from "@nomicfoundation/ignition-core";
import { getAddress, hexToBigInt, keccak256, slice, toHex, type Address, type Hex } from "viem";

type Viem = Awaited<ReturnType<typeof network.create>>["viem"];
type PublicClient = Awaited<ReturnType<Viem["getPublicClient"]>>;

export type LedgerProxyModule = IgnitionModule<
  "LedgerProxyModule",
  string,
  {
    implementation: NamedArtifactContractDeploymentFuture<"LedgerV1_1241">;
    proxy: NamedArtifactContractDeploymentFuture<"LedgerProxy1241">;
    ledger: NamedArtifactContractAtFuture<"LedgerV1_1241">;
  }
>;

export type LedgerUpgradeModule = IgnitionModule<
  "LedgerUpgradeModule",
  string,
  {
    implementationV2: NamedArtifactContractDeploymentFuture<"LedgerV2_1241">;
    ledger: NamedArtifactContractAtFuture<"LedgerV2_1241">;
  }
>;

export function ledgerProxyModule(): LedgerProxyModule {
  throw new Error("Write your solution here");
}

export function ledgerUpgradeModule(): LedgerUpgradeModule {
  throw new Error("Write your solution here");
}

export function implementationSlot(): Hex {
  throw new Error("Write your solution here");
}

export async function readImplementation(publicClient: PublicClient, proxy: Address): Promise<Address> {
  throw new Error("Write your solution here");
}

async function setup() {
  const { viem, ignition } = await network.create();
  const wallets = await viem.getWalletClients();
  const publicClient = await viem.getPublicClient();
  return { viem, ignition, wallets, publicClient, addresses: wallets.map((w) => w.account.address) };
}

async function deployV1() {
  const ctx = await setup();
  const deployed = await ctx.ignition.deploy(ledgerProxyModule());
  return { ...ctx, ...deployed };
}

async function upgradeToV2(ctx: Awaited<ReturnType<typeof deployV1>>, creditCap?: bigint) {
  const parameters = { LedgerUpgradeModule: { proxy: ctx.proxy.address, ...(creditCap === undefined ? {} : { creditCap }) } };
  return ctx.ignition.deploy(ledgerUpgradeModule(), { parameters });
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("implementationSlot is the ERC-1967 implementation slot", () => {
  assert.equal(implementationSlot(), "0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc");
});

test("the proxy module deploys a V1 ledger owned by the deployment account and initialised through the proxy", async () => {
  const ctx = await deployV1();
  assert.equal(await ctx.ledger.read.version(), 1n);
  assert.equal(getAddress(await ctx.ledger.read.owner()), getAddress(ctx.addresses[0]));
  assert.equal(await readImplementation(ctx.publicClient, ctx.proxy.address), getAddress(ctx.implementation.address));
  assert.notEqual(getAddress(ctx.implementation.address), getAddress(ctx.proxy.address));
  await ctx.ledger.write.credit([ctx.addresses[1], 70n]);
  assert.equal(await ctx.ledger.read.credits([ctx.addresses[1]]), 70n);
  await ctx.viem.assertions.revertWithCustomErrorWithArgs(
    ctx.ledger.write.credit([ctx.addresses[1], 1n], { account: ctx.wallets[2].account }),
    ctx.ledger,
    "NotOwner",
    [ctx.addresses[2]],
  );
});

test("neither the proxy nor the implementation can be initialised again", async () => {
  const ctx = await deployV1();
  await ctx.viem.assertions.revertWithCustomError(
    ctx.ledger.write.initialize([ctx.addresses[3]], { account: ctx.wallets[3].account }),
    ctx.ledger,
    "InvalidInitialization",
  );
  const implementation = await ctx.viem.getContractAt("LedgerV1_1241", ctx.implementation.address);
  await ctx.viem.assertions.revertWithCustomError(
    implementation.write.initialize([ctx.addresses[3]], { account: ctx.wallets[3].account }),
    implementation,
    "InvalidInitialization",
  );
});

test("the upgrade keeps the proxy address, the owner and every balance, and switches the implementation", async () => {
  const ctx = await deployV1();
  await ctx.ledger.write.credit([ctx.addresses[1], 70n]);
  await ctx.ledger.write.credit([ctx.addresses[2], 30n]);

  const upgraded = await upgradeToV2(ctx, 120n);

  assert.equal(getAddress(upgraded.ledger.address), getAddress(ctx.proxy.address));
  assert.equal(await upgraded.ledger.read.version(), 2n);
  assert.equal(getAddress(await upgraded.ledger.read.owner()), getAddress(ctx.addresses[0]));
  assert.equal(await upgraded.ledger.read.credits([ctx.addresses[1]]), 70n);
  assert.equal(await upgraded.ledger.read.credits([ctx.addresses[2]]), 30n);
  assert.equal(await upgraded.ledger.read.totalCredits(), 100n);
  assert.equal(await upgraded.ledger.read.creditCap(), 120n);
  assert.equal(
    await readImplementation(ctx.publicClient, ctx.proxy.address),
    getAddress(upgraded.implementationV2.address),
  );
});

test("V2 code runs on the V1 state: the cap counts old credits and debit spends them", async () => {
  const ctx = await deployV1();
  await ctx.ledger.write.credit([ctx.addresses[1], 70n]);
  await ctx.ledger.write.credit([ctx.addresses[2], 30n]);
  const { ledger } = await upgradeToV2(ctx, 120n);

  await ctx.viem.assertions.revertWithCustomErrorWithArgs(ledger.write.credit([ctx.addresses[1], 30n]), ledger, "CapExceeded", [
    130n,
    120n,
  ]);
  await ledger.write.credit([ctx.addresses[1], 20n]);
  await ledger.write.debit([ctx.addresses[1], 50n]);
  assert.equal(await ledger.read.credits([ctx.addresses[1]]), 40n);
  assert.equal(await ledger.read.totalCredits(), 70n);
});

test("the cap defaults to 1_000_000 and initializeV2 cannot run twice", async () => {
  const ctx = await deployV1();
  const { ledger } = await upgradeToV2(ctx);
  assert.equal(await ledger.read.creditCap(), 1_000_000n);
  await ctx.viem.assertions.revertWithCustomError(ledger.write.initializeV2([5n]), ledger, "InvalidInitialization");
});

test("only the owner can upgrade: a deployment from another account fails and leaves V1 in place", async () => {
  const ctx = await deployV1();
  await assert.rejects(
    ctx.ignition.deploy(ledgerUpgradeModule(), {
      parameters: { LedgerUpgradeModule: { proxy: ctx.proxy.address } },
      defaultSender: ctx.addresses[2],
    }),
    /NotOwner/,
  );
  assert.equal(await ctx.ledger.read.version(), 1n);
  assert.equal(await readImplementation(ctx.publicClient, ctx.proxy.address), getAddress(ctx.implementation.address));
});

test("the upgrade module has no default proxy address", async () => {
  const { ignition } = await setup();
  await assert.rejects(ignition.deploy(ledgerUpgradeModule()), /Module parameter 'proxy' requires a value but was given none/);
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** a UUPS upgrade is one transaction from the owner to the proxy: `upgradeToAndCall(newImpl,
data)`. The proxy checks `_authorizeUpgrade`, writes the new implementation into the ERC-1967 slot
and delegatecalls `data` (here `initializeV2`) in the proxy's own storage. Nothing moves: the proxy
keeps its address, owner and balances, only the code behind it changes. The initialiser guard is
what makes the setup safe: `initialize` runs once through the proxy, `initializeV2` once as
`reinitializer(2)`, and the bare implementation contracts are locked by `_disableInitializers()`.
Reading the ERC-1967 slot is how a reviewer, a block explorer or a monitoring script finds the
current implementation of a proxy without trusting the proxy's own ABI.

**TypeScript concepts:**

- `m.contractAt` gives the same address two different typed views (V1 ABI before, V2 ABI after);
  an explicit `id` keeps futures of the same contract name apart.
- Parameters can feed `contractAt` addresses, so a module can act on infrastructure that an earlier
  deployment created.
- `m.encodeFunctionCall` builds calldata inside the graph, so the proxy constructor and
  `upgradeToAndCall` take the future's value when the module runs.
- viem utilities for slots and words: `keccak256`, `toHex`, `hexToBigInt`, `slice`, `getAddress`.

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { network } from "hardhat";
import { buildModule } from "@nomicfoundation/hardhat-ignition/modules";
import type {
  IgnitionModule,
  NamedArtifactContractAtFuture,
  NamedArtifactContractDeploymentFuture,
} from "@nomicfoundation/ignition-core";
import { getAddress, hexToBigInt, keccak256, slice, toHex, type Address, type Hex } from "viem";

type Viem = Awaited<ReturnType<typeof network.create>>["viem"];
type PublicClient = Awaited<ReturnType<Viem["getPublicClient"]>>;

export type LedgerProxyModule = IgnitionModule<
  "LedgerProxyModule",
  string,
  {
    implementation: NamedArtifactContractDeploymentFuture<"LedgerV1_1241">;
    proxy: NamedArtifactContractDeploymentFuture<"LedgerProxy1241">;
    ledger: NamedArtifactContractAtFuture<"LedgerV1_1241">;
  }
>;

export type LedgerUpgradeModule = IgnitionModule<
  "LedgerUpgradeModule",
  string,
  {
    implementationV2: NamedArtifactContractDeploymentFuture<"LedgerV2_1241">;
    ledger: NamedArtifactContractAtFuture<"LedgerV2_1241">;
  }
>;

export function ledgerProxyModule(): LedgerProxyModule {
  return buildModule("LedgerProxyModule", (m) => {
    const owner = m.getAccount(0);
    const implementation = m.contract("LedgerV1_1241");
    const initialize = m.encodeFunctionCall(implementation, "initialize", [owner]);
    const proxy = m.contract("LedgerProxy1241", [implementation, initialize]);
    const ledger = m.contractAt("LedgerV1_1241", proxy, { id: "LedgerV1AtProxy" });
    return { implementation, proxy, ledger };
  });
}

export function ledgerUpgradeModule(): LedgerUpgradeModule {
  return buildModule("LedgerUpgradeModule", (m) => {
    const proxyAddress = m.getParameter<string>("proxy");
    const creditCap = m.getParameter("creditCap", 1_000_000n);

    const ledgerV1 = m.contractAt("LedgerV1_1241", proxyAddress, { id: "LedgerV1AtProxy" });
    const implementationV2 = m.contract("LedgerV2_1241");
    const initializeV2 = m.encodeFunctionCall(implementationV2, "initializeV2", [creditCap]);
    const upgrade = m.call(ledgerV1, "upgradeToAndCall", [implementationV2, initializeV2]);

    const ledger = m.contractAt("LedgerV2_1241", proxyAddress, { id: "LedgerV2AtProxy", after: [upgrade] });
    return { implementationV2, ledger };
  });
}

export function implementationSlot(): Hex {
  return toHex(hexToBigInt(keccak256(toHex("eip1967.proxy.implementation"))) - 1n, { size: 32 });
}

export async function readImplementation(publicClient: PublicClient, proxy: Address): Promise<Address> {
  const word = await publicClient.getStorageAt({ address: proxy, slot: implementationSlot() });
  return getAddress(slice(word ?? "0x", 12));
}

async function setup() {
  const { viem, ignition } = await network.create();
  const wallets = await viem.getWalletClients();
  const publicClient = await viem.getPublicClient();
  return { viem, ignition, wallets, publicClient, addresses: wallets.map((w) => w.account.address) };
}

async function deployV1() {
  const ctx = await setup();
  const deployed = await ctx.ignition.deploy(ledgerProxyModule());
  return { ...ctx, ...deployed };
}

async function upgradeToV2(ctx: Awaited<ReturnType<typeof deployV1>>, creditCap?: bigint) {
  const parameters = { LedgerUpgradeModule: { proxy: ctx.proxy.address, ...(creditCap === undefined ? {} : { creditCap }) } };
  return ctx.ignition.deploy(ledgerUpgradeModule(), { parameters });
}
```

Full tested solution: [`ts/src/solutions/p1241_ignition_uups_upgrade.ts`](../ts/src/solutions/p1241_ignition_uups_upgrade.ts)

</details>
