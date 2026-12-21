# Problem 1250: A Deploy Script with Config Variables and an Address Book

- **Difficulty:** Hard
- **Topics:** Hardhat 3 configuration variables, `ResolvedConfigurationVariable`, secrets handling, idempotent deployments, address book JSON, atomic file writes, viem
- **Source:** Original · [Hardhat: configuration variables](https://hardhat.org/docs/explanations/configuration-variables), [Hardhat: using viem](https://hardhat.org/docs/guides/testing/using-viem), [viem: getCode](https://viem.sh/docs/contract/getCode)

## Real-world context

**From job descriptions:** an onchain architect role at a clearing platform that pairs contract work with the services that run next to the contracts
([Alpaca: Senior Software Engineer, Onchain Architect](https://web3.career/senior-software-engineer-onchain-architect-multimodal-clearing-alpaca/156652)).

Every service beside a protocol (bots, indexers, front ends) needs to know where the contracts live, and
the deploy script is where that address book is produced. A script that leaks an RPC key, deploys a
second copy on every run or loses the addresses of a half-finished deployment is a common incident.

## Problem

The given contracts in `contracts/RewardFaucet1250.sol` are `RewardToken1250` (an ERC-20 that only its
`minter` can mint; its constructor takes the owner, and the owner calls `setMinter`) and `Faucet1250`
(constructor `(token, dripAmount)`; `drip()` mints `dripAmount` to the caller, which works once the
faucet is the token's minter). Write the deploy tooling for them. A **configuration variable**
(`configVariable("NAME")` in the Hardhat config) is resolved lazily from an environment variable or the
keystore; the config holds only the name, and code reads the value through a
`ResolvedConfigurationVariable`. Build four functions.

- `describeNetwork(config, name)` is the pre-flight check that prints what a deploy is about to use,
  without leaking secrets. `config` is the resolved `hre.config`. It returns `{ name, type }` plus, when
  they apply:
  - `host`: for an `http` network, the host of `url.getUrl()` (`URL.host`, so with the port if there is
    one, and never the path, query or credentials: many RPC URLs carry an API key there);
  - `deployer`: when `accounts` is a non-empty array, the checksummed address of its first account.
    An `edr-simulated` account is `{ balance, privateKey }`, an `http` account is the variable itself;
    read the key with `getHexString()` and turn it into an address with `privateKeyToAddress`.
    The key itself never appears in the result. For `"remote"` accounts or a mnemonic, `deployer` is omitted.
  A property that does not apply is left out (not set to `undefined`). An unknown network name throws
  `Error("unknown network: <name>")`. A variable that is not set, or a URL that is not valid, makes the
  promise reject with the error Hardhat throws; do not catch it.
- `loadAddressBook(path)` reads the address book `{ "<chainId>": { "<ContractName>": "<address>" } }`.
  A file that does not exist gives `{}`. Text that is not JSON, or JSON that is not an object of objects
  of strings, throws `Error("corrupt address book: <path>")`.
- `saveAddressBook(path, book)` writes it as `JSON.stringify(sortedBook, null, 2)` plus one final newline,
  with the contract names of every chain in ascending order. It creates missing parent directories and
  writes atomically: the text goes to `<path>.tmp` first, which is then renamed over `path`, so a crash
  never leaves a half-written book.
- `deployAll(conn, bookPath, params)` deploys and wires the system with wallet 0 of `conn` and is safe to
  run again. With `chainId = await publicClient.getChainId()`:
  1. **`RewardToken1250`**: reuse the address stored under `book[chainId]` when the chain has code at that
     address (`getCode` is neither `undefined` nor `"0x"`), step `"reused"`; otherwise deploy it with the
     deployer as owner, store its checksummed address and save the book at once, step `"deployed"`.
  2. **`Faucet1250`**: reuse the stored address when it has code **and** its `token()` is the address from
     step 1 **and** its `dripAmount()` equals `params.dripAmount`; otherwise deploy
     `(token, params.dripAmount)`, store it and save the book at once.
  3. **Wiring**: when `token.minter()` is not the faucet, send `setMinter(faucet)`, wait for the receipt
     and report `"wired"`; otherwise send nothing and report `"unchanged"`.

  Entries of other chains in the book are kept as they are. It returns
  `{ chainId, steps: [{ name: "RewardToken1250", action }, { name: "Faucet1250", action }, { name: "setMinter", action }], addresses: { RewardToken1250, Faucet1250 } }`.
  Saving after each deployment means that a failure in step 2 still leaves the token in the book.

## Examples

```text
describeNetwork(config, "sepolia")   // url = https://eth-sepolia.g.alchemy.com/v2/<secret>, one key account
  -> { name: "sepolia", type: "http", host: "eth-sepolia.g.alchemy.com", deployer: "0xf39F..2266" }
first deployAll         -> steps: deployed, deployed, wired     (3 transactions)
second deployAll        -> steps: reused, reused, unchanged     (no transaction, book file unchanged)
after a chain reset     -> steps: deployed, deployed, wired     (the book pointed at empty addresses)
new dripAmount          -> steps: reused, deployed, wired       (a new faucet becomes the minter)
book file for chain 31337:
{
  "31337": {
    "Faucet1250": "0x...",
    "RewardToken1250": "0x..."
  }
}
```

## Constraints

- Contract addresses in the book and in the report are EIP-55 checksummed (`getAddress`).
- The code may never print, return or store a private key or an RPC URL.
- Run `npx hardhat build` once before the tests so that the typed contract names exist.

## Hints

1. `config.networks[name]` is `{ type: "http", url, accounts, ... }` or `{ type: "edr-simulated", accounts, ... }`;
   `url.getUrl()` and `privateKey.getHexString()` are async and throw when the variable is missing.
2. `conn.viem.getContractAt("Faucet1250", address)` gives a typed instance for an address that is already deployed.
3. `mkdir(dirname(path), { recursive: true })`, then `writeFile(tmp, text)` and `rename(tmp, path)`.

## Starter code

Write your code in [`ts/src/practice/p1250_deploy_script_with_config_variables.ts`](../ts/src/practice/p1250_deploy_script_with_config_variables.ts) (replace every `throw new Error("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd ts
node --test src/practice/p1250_deploy_script_with_config_variables.ts
```

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readdir, readFile, rename, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import type { network } from "hardhat";
import { configVariable } from "hardhat/config";
import { createHardhatRuntimeEnvironment } from "hardhat/hre";
import type { HardhatConfig } from "hardhat/types/config";
import hardhatToolboxViem from "@nomicfoundation/hardhat-toolbox-viem";
import { getAddress, isAddressEqual, type Address, type Hex } from "viem";
import { privateKeyToAddress } from "viem/accounts";

type Connection = Awaited<ReturnType<typeof network.create>>;

export type AddressBook = Record<string, Record<string, string>>;

export interface NetworkSummary {
  name: string;
  type: "http" | "edr-simulated";
  host?: string;
  deployer?: Address;
}

export interface DeployParams {
  dripAmount: bigint;
}

export type StepAction = "deployed" | "reused" | "wired" | "unchanged";

export interface DeployReport {
  chainId: number;
  steps: { name: "RewardToken1250" | "Faucet1250" | "setMinter"; action: StepAction }[];
  addresses: { RewardToken1250: Address; Faucet1250: Address };
}

export async function describeNetwork(config: HardhatConfig, name: string): Promise<NetworkSummary> {
  throw new Error("Write your solution here");
}

export async function loadAddressBook(path: string): Promise<AddressBook> {
  throw new Error("Write your solution here");
}

export async function saveAddressBook(path: string, book: AddressBook): Promise<void> {
  throw new Error("Write your solution here");
}

export async function deployAll(conn: Connection, bookPath: string, params: DeployParams): Promise<DeployReport> {
  throw new Error("Write your solution here");
}

const PROJECT_ROOT = new URL("../../", import.meta.url).pathname;
/** The well-known private key of Hardhat's test account 0 (public and worthless, never a real key); the tests provide it as an env var. */
const TEST_KEY = "0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80";
const TEST_DEPLOYER: Address = "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266";
const FAKE_API_KEY = "k3y-9f8e7d6c5b4a";

/** Builds a Hardhat runtime environment from an in-memory config whose secrets are configuration variables. */
async function createHre() {
  return createHardhatRuntimeEnvironment(
    {
      plugins: [hardhatToolboxViem],
      paths: { sources: "./contracts" },
      solidity: { version: "0.8.33" },
      networks: {
        staging: {
          type: "edr-simulated",
          chainType: "l1",
          accounts: [{ privateKey: configVariable("DEPLOYER_KEY"), balance: "1000000000000000000000" }],
        },
        sepolia: {
          type: "http",
          url: configVariable("SEPOLIA_API_KEY", { format: "https://eth-sepolia.g.alchemy.com/v2/{variable}" }),
          accounts: [configVariable("DEPLOYER_KEY")],
        },
        ops: { type: "http", url: configVariable("OPS_RPC_URL"), accounts: "remote" },
      },
    },
    {},
    PROJECT_ROOT,
  );
}

/** Runs `body` with these environment variables set (`undefined` removes one), then restores the old values. */
async function withEnv<T>(values: Record<string, string | undefined>, body: () => Promise<T>): Promise<T> {
  const saved = Object.fromEntries(Object.keys(values).map((key) => [key, process.env[key]]));
  for (const [key, value] of Object.entries(values)) {
    if (value === undefined) delete process.env[key];
    else process.env[key] = value;
  }
  try {
    return await body();
  } finally {
    for (const [key, value] of Object.entries(saved)) {
      if (value === undefined) delete process.env[key];
      else process.env[key] = value;
    }
  }
}

async function withTempDir<T>(body: (dir: string) => Promise<T>): Promise<T> {
  const dir = await mkdtemp(join(tmpdir(), "address-book-"));
  try {
    return await body(dir);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}

async function deployScenario(body: (ctx: { hre: Awaited<ReturnType<typeof createHre>>; conn: Connection; bookPath: string }) => Promise<void>) {
  await withTempDir((dir) =>
    withEnv({ DEPLOYER_KEY: TEST_KEY }, async () => {
      const hre = await createHre();
      const conn = (await hre.network.create("staging")) as unknown as Connection;
      await body({ hre, conn, bookPath: join(dir, "deployments", "addresses.json") });
    }),
  );
}

const ENV = { DEPLOYER_KEY: TEST_KEY, SEPOLIA_API_KEY: FAKE_API_KEY, OPS_RPC_URL: "https://rpc.ops.example:8545/v1/private-path?token=abc" };
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```ts
test("describeNetwork summarises networks without leaking secrets", async () => {
  await withEnv(ENV, async () => {
    const { config } = await createHre();
    const sepolia = await describeNetwork(config, "sepolia");
    assert.deepEqual(sepolia, { name: "sepolia", type: "http", host: "eth-sepolia.g.alchemy.com", deployer: TEST_DEPLOYER });
    assert.deepEqual(await describeNetwork(config, "staging"), { name: "staging", type: "edr-simulated", deployer: TEST_DEPLOYER });
    assert.deepEqual(await describeNetwork(config, "ops"), { name: "ops", type: "http", host: "rpc.ops.example:8545" });
    for (const name of ["sepolia", "staging", "ops"]) {
      const text = JSON.stringify(await describeNetwork(config, name));
      for (const secret of [FAKE_API_KEY, TEST_KEY, TEST_KEY.slice(2), "private-path", "token=abc"]) {
        assert.equal(text.includes(secret), false, `${name} leaks ${secret}`);
      }
    }
  });
});

test("describeNetwork reports unknown networks and unresolved variables", async () => {
  // Hardhat caches a variable's value once it has been read, so every case gets its own environment.
  await withEnv({ ...ENV, SEPOLIA_API_KEY: undefined }, async () => {
    const { config } = await createHre();
    await assert.rejects(describeNetwork(config, "mainnet"), /unknown network: mainnet/);
    await assert.rejects(describeNetwork(config, "sepolia"), /SEPOLIA_API_KEY/);
    assert.equal((await describeNetwork(config, "staging")).deployer, TEST_DEPLOYER, "other networks are unaffected");
  });
  await withEnv({ ...ENV, OPS_RPC_URL: "not a url" }, async () => {
    const { config } = await createHre();
    await assert.rejects(describeNetwork(config, "ops"), /OPS_RPC_URL/);
  });
  await withEnv({ ...ENV, DEPLOYER_KEY: undefined }, async () => {
    const { config } = await createHre();
    await assert.rejects(describeNetwork(config, "staging"), /DEPLOYER_KEY/);
  });
});

test("saveAddressBook writes sorted, newline-terminated JSON atomically and loadAddressBook reads it back", async () => {
  await withTempDir(async (dir) => {
    const path = join(dir, "deployments", "addresses.json");
    assert.deepEqual(await loadAddressBook(path), {}, "a missing file is an empty book");
    const book: AddressBook = {
      "31337": { RewardToken1250: "0x5FbDB2315678afecb367f032d93F642f64180aa3", Faucet1250: "0xe7f1725E7734CE288F8367e1Bb143E90bb3F0512" },
      "5": { Alpha: "0x0000000000000000000000000000000000000001" },
    };
    await saveAddressBook(path, book);
    const text = await readFile(path, "utf8");
    assert.equal(
      text,
      [
        "{",
        '  "5": {',
        '    "Alpha": "0x0000000000000000000000000000000000000001"',
        "  },",
        '  "31337": {',
        '    "Faucet1250": "0xe7f1725E7734CE288F8367e1Bb143E90bb3F0512",',
        '    "RewardToken1250": "0x5FbDB2315678afecb367f032d93F642f64180aa3"',
        "  }",
        "}",
        "",
      ].join("\n"),
    );
    assert.deepEqual(await loadAddressBook(path), book);
    assert.deepEqual(await readdir(dirname(path)), ["addresses.json"], "no temporary file is left behind");
    await saveAddressBook(path, { "31337": {} });
    assert.equal(await readFile(path, "utf8"), '{\n  "31337": {}\n}\n');
  });
});

test("loadAddressBook rejects files that are not an address book", async () => {
  await withTempDir(async (dir) => {
    const path = join(dir, "book.json");
    for (const content of ["", "{not json", "[1, 2]", "null", '{"1": "0x01"}', '{"1": {"A": 5}}', '{"1": [ "0x01" ]}']) {
      await writeFile(path, content);
      await assert.rejects(loadAddressBook(path), new RegExp(`corrupt address book: ${path}`), `content ${JSON.stringify(content)}`);
    }
    await writeFile(path, "{}");
    assert.deepEqual(await loadAddressBook(path), {});
  });
});

test("the first deployAll deploys, wires and records the addresses", async () => {
  await deployScenario(async ({ conn, bookPath }) => {
    const report = await deployAll(conn, bookPath, { dripAmount: 100n });
    assert.equal(report.chainId, 31337);
    assert.deepEqual(report.steps, [
      { name: "RewardToken1250", action: "deployed" },
      { name: "Faucet1250", action: "deployed" },
      { name: "setMinter", action: "wired" },
    ]);
    assert.deepEqual(await loadAddressBook(bookPath), { "31337": report.addresses });
    assert.equal(report.addresses.RewardToken1250, getAddress(report.addresses.RewardToken1250));

    const token = await conn.viem.getContractAt("RewardToken1250", report.addresses.RewardToken1250);
    const faucet = await conn.viem.getContractAt("Faucet1250", report.addresses.Faucet1250);
    assert.equal(await faucet.read.dripAmount(), 100n);
    assert.equal(isAddressEqual(await faucet.read.token(), token.address), true);
    assert.equal(isAddressEqual(await token.read.minter(), faucet.address), true);
    await faucet.write.drip();
    const [deployer] = await conn.viem.getWalletClients();
    assert.equal(await token.read.balanceOf([deployer.account.address]), 100n);
  });
});

test("running deployAll again sends no transaction and leaves the book alone", async () => {
  await deployScenario(async ({ conn, bookPath }) => {
    const publicClient = await conn.viem.getPublicClient();
    const first = await deployAll(conn, bookPath, { dripAmount: 100n });
    const textBefore = await readFile(bookPath, "utf8");
    const blockBefore = await publicClient.getBlockNumber();
    const second = await deployAll(conn, bookPath, { dripAmount: 100n });
    assert.deepEqual(second.steps, [
      { name: "RewardToken1250", action: "reused" },
      { name: "Faucet1250", action: "reused" },
      { name: "setMinter", action: "unchanged" },
    ]);
    assert.deepEqual(second.addresses, first.addresses);
    assert.equal(await publicClient.getBlockNumber(), blockBefore, "no new block: nothing was sent");
    assert.equal(await readFile(bookPath, "utf8"), textBefore);
  });
});

test("a book that points at an empty chain is deployed again", async () => {
  await deployScenario(async ({ hre, conn, bookPath }) => {
    await deployAll(conn, bookPath, { dripAmount: 100n });
    const freshChain = (await hre.network.create("staging")) as unknown as Connection;
    const report = await deployAll(freshChain, bookPath, { dripAmount: 100n });
    assert.deepEqual(
      report.steps.map((step) => step.action),
      ["deployed", "deployed", "wired"],
    );
    const publicClient = await freshChain.viem.getPublicClient();
    assert.notEqual(await publicClient.getCode({ address: report.addresses.Faucet1250 }), undefined);
  });
});

test("a faucet that points at another token or drips another amount is replaced and wired", async () => {
  await deployScenario(async ({ conn, bookPath }) => {
    const first = await deployAll(conn, bookPath, { dripAmount: 100n });
    const newAmount = await deployAll(conn, bookPath, { dripAmount: 250n });
    assert.deepEqual(
      newAmount.steps.map((step) => step.action),
      ["reused", "deployed", "wired"],
    );
    assert.equal(newAmount.addresses.RewardToken1250, first.addresses.RewardToken1250);
    assert.notEqual(newAmount.addresses.Faucet1250, first.addresses.Faucet1250);
    const token = await conn.viem.getContractAt("RewardToken1250", newAmount.addresses.RewardToken1250);
    assert.equal(isAddressEqual(await token.read.minter(), newAmount.addresses.Faucet1250), true);

    const book = await loadAddressBook(bookPath);
    delete book["31337"].RewardToken1250;
    await saveAddressBook(bookPath, book);
    const newToken = await deployAll(conn, bookPath, { dripAmount: 250n });
    assert.deepEqual(
      newToken.steps.map((step) => step.action),
      ["deployed", "deployed", "wired"],
    );
    assert.notEqual(newToken.addresses.RewardToken1250, first.addresses.RewardToken1250);
    assert.notEqual(newToken.addresses.Faucet1250, newAmount.addresses.Faucet1250, "the old faucet points at the old token");
    assert.deepEqual(await loadAddressBook(bookPath), { "31337": newToken.addresses });
  });
});

test("a failure after the token keeps the token in the book and the next run continues", async () => {
  await deployScenario(async ({ conn, bookPath }) => {
    const failing = {
      ...conn,
      viem: {
        ...conn.viem,
        deployContract: (async (...args: Parameters<Connection["viem"]["deployContract"]>) => {
          if (args[0] === "Faucet1250") throw new Error("rpc timeout");
          return conn.viem.deployContract(...args);
        }) as Connection["viem"]["deployContract"],
      },
    } as unknown as Connection;
    await assert.rejects(deployAll(failing, bookPath, { dripAmount: 100n }), /rpc timeout/);
    const partial = await loadAddressBook(bookPath);
    assert.deepEqual(Object.keys(partial["31337"]), ["RewardToken1250"]);

    const report = await deployAll(conn, bookPath, { dripAmount: 100n });
    assert.deepEqual(
      report.steps.map((step) => step.action),
      ["reused", "deployed", "wired"],
    );
    assert.equal(report.addresses.RewardToken1250, partial["31337"].RewardToken1250);
  });
});

test("entries of other chains stay in the book", async () => {
  await deployScenario(async ({ conn, bookPath }) => {
    await saveAddressBook(bookPath, { "1": { RewardToken1250: "0x0000000000000000000000000000000000000001", Other: "0x0000000000000000000000000000000000000002" } });
    const report = await deployAll(conn, bookPath, { dripAmount: 5n });
    assert.deepEqual(await loadAddressBook(bookPath), {
      "1": { Other: "0x0000000000000000000000000000000000000002", RewardToken1250: "0x0000000000000000000000000000000000000001" },
      "31337": report.addresses,
    });
    assert.deepEqual(
      report.steps.map((step) => step.action),
      ["deployed", "deployed", "wired"],
    );
  });
});
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** treat the address book as the memory of the script and the chain as the truth. Before every
step ask the chain whether the recorded thing still exists and still means what the script needs, and
only then reuse it; write the book after each deployment so that a failed run can be continued. Secrets
stay in config variables, so the script only ever sees summaries of them (a host, an address).

**TypeScript concepts:**

- `ResolvedConfigurationVariable` getters (`getUrl`, `getHexString`) read a value lazily and validate it
  ([Hardhat: configuration variables](https://hardhat.org/docs/explanations/configuration-variables)).
- `URL.host` drops the path and credentials; `privateKeyToAddress` derives an address without exposing the key.
- `node:fs/promises` with `rename` gives an atomic replacement of a file on the same filesystem.
- `??=` creates a missing object once; `isAddressEqual` and `getAddress` compare and normalise addresses.
- A discriminated union on `type` narrows `http` and `edr-simulated` network configs.

```ts
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readdir, readFile, rename, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import type { network } from "hardhat";
import { configVariable } from "hardhat/config";
import { createHardhatRuntimeEnvironment } from "hardhat/hre";
import type { HardhatConfig } from "hardhat/types/config";
import hardhatToolboxViem from "@nomicfoundation/hardhat-toolbox-viem";
import { getAddress, isAddressEqual, type Address, type Hex } from "viem";
import { privateKeyToAddress } from "viem/accounts";

type Connection = Awaited<ReturnType<typeof network.create>>;

export type AddressBook = Record<string, Record<string, string>>;

export interface NetworkSummary {
  name: string;
  type: "http" | "edr-simulated";
  host?: string;
  deployer?: Address;
}

export interface DeployParams {
  dripAmount: bigint;
}

export type StepAction = "deployed" | "reused" | "wired" | "unchanged";

export interface DeployReport {
  chainId: number;
  steps: { name: "RewardToken1250" | "Faucet1250" | "setMinter"; action: StepAction }[];
  addresses: { RewardToken1250: Address; Faucet1250: Address };
}

export async function describeNetwork(config: HardhatConfig, name: string): Promise<NetworkSummary> {
  const found = config.networks[name];
  if (found === undefined) {
    throw new Error(`unknown network: ${name}`);
  }
  const summary: NetworkSummary = { name, type: found.type };
  if (found.type === "http") {
    summary.host = new URL(await found.url.getUrl()).host;
  }
  const first = Array.isArray(found.accounts) ? found.accounts[0] : undefined;
  if (first !== undefined) {
    const key = "privateKey" in first ? first.privateKey : first;
    summary.deployer = privateKeyToAddress((await key.getHexString()) as Hex);
  }
  return summary;
}

export async function loadAddressBook(path: string): Promise<AddressBook> {
  let text: string;
  try {
    text = await readFile(path, "utf8");
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") {
      return {};
    }
    throw error;
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    throw new Error(`corrupt address book: ${path}`);
  }
  const isRecord = (value: unknown): value is Record<string, unknown> =>
    typeof value === "object" && value !== null && !Array.isArray(value);
  if (!isRecord(parsed)) {
    throw new Error(`corrupt address book: ${path}`);
  }
  for (const entry of Object.values(parsed)) {
    if (!isRecord(entry) || !Object.values(entry).every((address) => typeof address === "string")) {
      throw new Error(`corrupt address book: ${path}`);
    }
  }
  return parsed as AddressBook;
}

export async function saveAddressBook(path: string, book: AddressBook): Promise<void> {
  const sorted: AddressBook = {};
  for (const chainId of Object.keys(book)) {
    sorted[chainId] = Object.fromEntries(Object.entries(book[chainId]).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)));
  }
  await mkdir(dirname(path), { recursive: true });
  const temporary = `${path}.tmp`;
  await writeFile(temporary, `${JSON.stringify(sorted, null, 2)}\n`);
  await rename(temporary, path);
}

export async function deployAll(conn: Connection, bookPath: string, params: DeployParams): Promise<DeployReport> {
  const { viem } = conn;
  const publicClient = await viem.getPublicClient();
  const [deployer] = await viem.getWalletClients();
  const chainId = await publicClient.getChainId();
  const book = await loadAddressBook(bookPath);
  const entry = (book[String(chainId)] ??= {});
  const steps: DeployReport["steps"] = [];

  const hasCode = async (address: string | undefined): Promise<boolean> => {
    if (address === undefined) {
      return false;
    }
    const code = await publicClient.getCode({ address: address as Address });
    return code !== undefined && code !== "0x";
  };

  let token: Awaited<ReturnType<typeof viem.getContractAt<"RewardToken1250">>>;
  if (await hasCode(entry.RewardToken1250)) {
    token = await viem.getContractAt("RewardToken1250", entry.RewardToken1250 as Address);
    steps.push({ name: "RewardToken1250", action: "reused" });
  } else {
    token = await viem.deployContract("RewardToken1250", [deployer.account.address]);
    entry.RewardToken1250 = getAddress(token.address);
    await saveAddressBook(bookPath, book);
    steps.push({ name: "RewardToken1250", action: "deployed" });
  }

  let faucet: Awaited<ReturnType<typeof viem.getContractAt<"Faucet1250">>> | undefined;
  if (await hasCode(entry.Faucet1250)) {
    const existing = await viem.getContractAt("Faucet1250", entry.Faucet1250 as Address);
    const sameToken = isAddressEqual(await existing.read.token(), token.address);
    if (sameToken && (await existing.read.dripAmount()) === params.dripAmount) {
      faucet = existing;
    }
  }
  if (faucet === undefined) {
    faucet = await viem.deployContract("Faucet1250", [token.address, params.dripAmount]);
    entry.Faucet1250 = getAddress(faucet.address);
    await saveAddressBook(bookPath, book);
    steps.push({ name: "Faucet1250", action: "deployed" });
  } else {
    steps.push({ name: "Faucet1250", action: "reused" });
  }

  if (isAddressEqual(await token.read.minter(), faucet.address)) {
    steps.push({ name: "setMinter", action: "unchanged" });
  } else {
    const hash = await token.write.setMinter([faucet.address]);
    await publicClient.waitForTransactionReceipt({ hash });
    steps.push({ name: "setMinter", action: "wired" });
  }
  return {
    chainId,
    steps,
    addresses: { RewardToken1250: getAddress(token.address), Faucet1250: getAddress(faucet.address) },
  };
}

const PROJECT_ROOT = new URL("../../", import.meta.url).pathname;
/** The well-known private key of Hardhat's test account 0 (public and worthless, never a real key); the tests provide it as an env var. */
const TEST_KEY = "0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80";
const TEST_DEPLOYER: Address = "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266";
const FAKE_API_KEY = "k3y-9f8e7d6c5b4a";

/** Builds a Hardhat runtime environment from an in-memory config whose secrets are configuration variables. */
async function createHre() {
  return createHardhatRuntimeEnvironment(
    {
      plugins: [hardhatToolboxViem],
      paths: { sources: "./contracts" },
      solidity: { version: "0.8.33" },
      networks: {
        staging: {
          type: "edr-simulated",
          chainType: "l1",
          accounts: [{ privateKey: configVariable("DEPLOYER_KEY"), balance: "1000000000000000000000" }],
        },
        sepolia: {
          type: "http",
          url: configVariable("SEPOLIA_API_KEY", { format: "https://eth-sepolia.g.alchemy.com/v2/{variable}" }),
          accounts: [configVariable("DEPLOYER_KEY")],
        },
        ops: { type: "http", url: configVariable("OPS_RPC_URL"), accounts: "remote" },
      },
    },
    {},
    PROJECT_ROOT,
  );
}

/** Runs `body` with these environment variables set (`undefined` removes one), then restores the old values. */
async function withEnv<T>(values: Record<string, string | undefined>, body: () => Promise<T>): Promise<T> {
  const saved = Object.fromEntries(Object.keys(values).map((key) => [key, process.env[key]]));
  for (const [key, value] of Object.entries(values)) {
    if (value === undefined) delete process.env[key];
    else process.env[key] = value;
  }
  try {
    return await body();
  } finally {
    for (const [key, value] of Object.entries(saved)) {
      if (value === undefined) delete process.env[key];
      else process.env[key] = value;
    }
  }
}

async function withTempDir<T>(body: (dir: string) => Promise<T>): Promise<T> {
  const dir = await mkdtemp(join(tmpdir(), "address-book-"));
  try {
    return await body(dir);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}

async function deployScenario(body: (ctx: { hre: Awaited<ReturnType<typeof createHre>>; conn: Connection; bookPath: string }) => Promise<void>) {
  await withTempDir((dir) =>
    withEnv({ DEPLOYER_KEY: TEST_KEY }, async () => {
      const hre = await createHre();
      const conn = (await hre.network.create("staging")) as unknown as Connection;
      await body({ hre, conn, bookPath: join(dir, "deployments", "addresses.json") });
    }),
  );
}

const ENV = { DEPLOYER_KEY: TEST_KEY, SEPOLIA_API_KEY: FAKE_API_KEY, OPS_RPC_URL: "https://rpc.ops.example:8545/v1/private-path?token=abc" };
```

Full tested solution: [`ts/src/solutions/p1250_deploy_script_with_config_variables.ts`](../ts/src/solutions/p1250_deploy_script_with_config_variables.ts)

</details>
