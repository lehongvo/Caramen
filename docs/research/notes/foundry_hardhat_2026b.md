# Foundry and Hardhat in December 2026: how a Solidity course should teach both

Date of research: 2026-12-21. Machine: macOS, Node v25.9.0, npm 11.12.1, pnpm 9.15.9, Foundry forge 1.5.1-stable.
All numbers below were computed or run during this session unless a source URL says otherwise.

## 1. Method and limits

**Postings (question 1 and 4).**

- Source A, aggregator: web3.career category "solidity-jobs" (`https://web3.career/solidity-jobs?page=N`). I read list pages 1-60 (894 job links, about 15 per page, crawled in December 2026) and opened every job page. Each page carries a JSON-LD block with `datePosted` and the full description. A posting counts as "Solidity-mentioning" when the word `solidity` (word boundary, case-insensitive) is in the title or description. All 894 did.
- Source B, ATS boards: Greenhouse (`boards-api.greenhouse.io/v1/boards/<slug>/jobs?content=true`), Lever (`api.lever.co/v0/postings/<slug>?mode=json`) and Ashby (`api.ashbyhq.com/posting-api/job-board/<slug>`). I probed about 700 company slugs, found 109 boards at 102 companies (Coinbase, OKX, Binance, Ripple, Circle, Paxos, Uniswap, 0x, Morpho, OpenZeppelin, Consensys, Safe, Ondo, Securitize, Alpaca, Keyrock, Matter Labs, Polygon Labs, Wormhole Labs and others) and read 5,232 postings.
- Duplicates: after merging A and B I removed near-duplicates (more than 50% of 6-word shingles shared with an earlier posting and Jaccard above 0.35). 240 were removed; most are staffing-agency copies of one Citi job text and one company posting the same text for many cities. Result: **618 unique Solidity-mentioning postings from 434 organisations** (607 from web3.career, 11 from ATS boards), dated 2021-01-05 to 2026-12-18; 234 of the engineering-title ones are dated 2026.
- Keywords (case-insensitive, word boundaries): Foundry = `foundry`, `forge-std`, `forge test/script`; Hardhat = `hardhat`; Truffle, Brownie, Remix, Ganache; Slither/Echidna/Medusa/Halmos/Certora/Mythril; `fuzz*`/`invariant*`; ethers/viem/wagmi/web3.js/web3.py; TypeScript/JavaScript/Node/React; `fork*`; `deploy*`. A hit means the tool is named in the text, not that it is required. Quotes were re-checked programmatically against the downloaded text.
- Subsets: ENG = title looks like an engineering role (engineer, developer, architect, security, protocol and so on, excluding product, recruiting, marketing, DevRel and sales); CORE = ENG and "solidity", "smart contract" or "evm" in the title (90 postings, the closest match to the learner's target); "last 90 days" = dated 2026-09-22 or later.
- Hacker News "Who is hiring" (Jul-Dec 2026): only 2 comments mention Solidity, so it was dropped. RemoteOK API returned no Solidity jobs. cryptocurrencyjobs.co is rendered with JavaScript, cryptojobslist.com returns 403, Getro boards expose only about 16 Solidity-tagged jobs. None of them are in the counts.
- The counting scripts and raw dumps were temporary and are not kept.

**Limits.**

- web3.career over-represents staffing agencies and banks (Citi, Mastercard, BNY, Infosys-type vendors) and under-represents protocol teams that hire by referral. Dates are `datePosted` of the listing and a listing can be a repost. The 60-page crawl is a slice of a bigger list, not the whole market.
- Counts of the last 90 days are small (n=39 ENG) and shift by a few postings; treat percentages there as direction only.
- The ATS slug probe misses companies whose slug I did not guess (for example Chainlink Labs, Aave Labs, Lido and Kraken do not appear in the harvested set).
- Survey data are self-selected learners (see finding 2). 2026 survey results do not exist yet (the Solidity team expects its next survey in November or December 2026; none published as of 2026-12-21).
- The spike ran on one macOS arm64 machine. Linux and Windows were not tested.
- Not tested: `hardhat verify` against a real explorer (needs an API key), Sepolia deployment, `forge coverage`, `forge test --gas-report`, Hardhat Mocha+ethers toolbox, coverage with an npm forge-std.

## 2. Key findings

### F1. Demand: tools are named in about one posting in four; Foundry and Hardhat are almost always listed together

Counts for the 618 unique Solidity-mentioning postings (method in section 1):

| Subset | n | Foundry | Hardhat | both | Foundry only | Hardhat only | either | neither |
|---|---|---|---|---|---|---|---|---|
| all | 618 | 127 (20.6%) | 117 (18.9%) | 96 (15.5%) | 31 (5.0%) | 21 (3.4%) | 148 (23.9%) | 470 (76.1%) |
| engineering titles | 539 | 121 (22.4%) | 110 (20.4%) | 91 (16.9%) | 30 (5.6%) | 19 (3.5%) | 140 (26.0%) | 399 (74.0%) |
| CORE (solidity / smart contract / evm in title) | 90 | 44 (48.9%) | 40 (44.4%) | 36 (40.0%) | 8 (8.9%) | 4 (4.4%) | 48 (53.3%) | 42 (46.7%) |
| CORE dated 2026 | 29 | 17 (58.6%) | 15 (51.7%) | 15 (51.7%) | 2 (6.9%) | 0 | 17 (58.6%) | 12 (41.4%) |
| engineering, dated 2026 | 234 | 54 (23.1%) | 47 (20.1%) | 42 (17.9%) | 12 (5.1%) | 5 (2.1%) | 59 (25.2%) | 175 (74.8%) |
| engineering, last 90 days | 39 | 10 (25.6%) | 4 (10.3%) | 4 (10.3%) | 6 (15.4%) | 0 | 10 (25.6%) | 29 (74.4%) |

- 96 of 127 Foundry mentions also name Hardhat. The usual form is an either/or list: "Strong experience with Foundry or Hardhat." (Gazelle Global, 2026-12-16, https://web3.career/senior-solidity-developer-blockchain-tokenisation-gazelleglobal/156906), "Experience with smart contract development frameworks such as Hardhat, Foundry, or similar toolchains." (Mastercard, 2026-09-10, https://web3.career/senior-software-engineer-blockchain-mastercard/154000).
- Posting by posting, Foundry is named alone more often than Hardhat is (31 vs 21 overall; 8 vs 4 in CORE). In the 2026-Q4 slice of engineering postings (n=36) Foundry is named in 9 and Hardhat in 4; Q3 was 16 vs 15 (n=64). Small numbers, but the direction matches finding 2.
- Truffle is still named in 41 of 618 postings (10 of 90 in CORE), mostly in recycled staffing text ("testing frameworks (Hardhat, Foundry, Truffle)"). The 2025 survey found one Truffle user. Do not teach it.
- Nobody in the 618 names "Hardhat 3", "hardhat-deploy", `forge script` or Hardhat Ignition (one "ignition" hit is Fuel Ignition, a blockchain). Employers say "deployment pipelines", "deployment tooling" and "deployment rehearsals", not a tool.
- The big protocol teams that publish on their own ATS often name neither tool: Uniswap Labs (2026-03-18, https://jobs.ashbyhq.com/uniswap/9a047e27-54dd-44df-9c0c-4ca6bc2d57bf): "4+ years of experience building and releasing production grade Solidity contracts" and "A deep understanding of the Ethereum Virtual Machine". 0x (2026-12-10, https://jobs.ashbyhq.com/0x/2e757d9e-0ecc-4720-a505-c632360fe54f): "Expert-level Solidity, with complex contract systems you designed, deployed to mainnet and kept running securely in production." Across all 5,232 ATS postings only 29 mention Solidity (0.55%), 6 name Foundry, 1 names Hardhat.
- Projection (not a fact): Foundry named alone becomes the default in new postings, with "Foundry or Hardhat" kept as the safe wording; Hardhat-only postings stay rare.

### F2. Surveys: Foundry first, Hardhat about a third, Hardhat 3 already larger than Hardhat 2

Solidity Developer Survey, official results on soliditylang.org:

| Year (fieldwork) | Responses | Foundry | Hardhat | Others | Source |
|---|---|---|---|---|---|
| 2022 | n/a here | about 30% | about 75% ("roughly 75%") | | quoted in the 2024 post |
| 2023 | n/a here | 32% | | | quoted in the 2024 post |
| 2024 (published 2025-04-25) | 684 | 51.1% (first place) | 32.9% | Remix 8%, Truffle 2.4%, Wake 2.1%, Ape/Brownie/Dapp 0.6% each | https://soliditylang.org/blog/2025/04/25/solidity-developer-survey-2024-results/ |
| 2025 (published 2026-04-15) | 1,095 usable, 87 countries; framework question n=828 | 57% primary framework | 33% combined: v3 18%, v2 15% | Remix 41% as a secondary tool, Truffle one user | https://www.soliditylang.org/blog/2026/04/15/solidity-developer-survey-2025-results/ and https://soliditylang.org/survey-2025/ |

- The 2025 interactive report gives per-framework counts: Foundry 467, Hardhat v3 145, Hardhat v2 126, Remix 62. It also reports: "Foundry has the highest share of expert users (38%)", "Hardhat v3 has the highest share of intermediate users (47%)", "Remix users are predominantly beginners (60%)".
- SDK shares in 2025: ethers.js 70%, viem 39%, wagmi 33% ("ethers.js is the most used Ethereum SDK (70%), followed by viem (39%) and wagmi (33%)"). So a TypeScript test layer in a course should show viem (Hardhat 3 default) and the learner will meet ethers in the wild.
- Bias: 70% smart-contract developers, 12% auditors, 18% students; half have two years or less of Solidity; top countries India (205), Nigeria (148), United States (83). It describes the Solidity community, not hiring managers.
- npm weekly downloads (week 2026-12-13 to 12-19, api.npmjs.org): hardhat 525,285; @nomicfoundation/hardhat-ethers 225,593; hardhat-toolbox (Hardhat 2 ethers toolbox) 117,959; hardhat-viem 47,714; hardhat-toolbox-viem 20,638; hardhat-foundry 19,306; forge-std 2,646 (Foundry itself is not on npm). Downloads include CI and Hardhat 2 projects, so they show installed base, not new choices.
- GitHub stars (2026-12-21): foundry-rs/foundry 10,814; NomicFoundation/hardhat 8,532.

### F3. Hardhat 3 facts (docs read on hardhat.org, versions from the npm registry)

**Releases (`npm view hardhat version time --json`).** First 3.x prerelease `3.0.0-next.0` on 2025-02-20; `3.0.0` on 2025-08-13; `3.1.0` on 2025-12-10; `3.25.0` (latest) on 2026-12-09. The registry lists 66 stable 3.x releases from 3.0.0 to 3.25.0, one every one to three weeks in autumn 2026 (3.20.0 on 2026-10-15, 3.21.0 on 10-22, 3.22.0 on 11-12, 3.23.0 on 11-26, 3.24.0 on 12-01, 3.25.0 on 12-09). Hardhat 2 still receives patches (2.29.2 on 2026-11-11, 2.30.0 on 2026-11-24, tagged `hh2`).
- Hardhat 2 end of life (https://hardhat.org/docs/reference/hardhat-2-end-of-life, fetched as `.md`): "the earlier of the Hegota mainnet activation or the 1st of June 2027"; Hardhat 2 "will be upgraded to support the Glamsterdam hardfork" but not Hegota. The page says "Hardhat 3 is stable and production ready" and that it "has spent the last 9 months in beta". Projection: by mid-2027 any Hardhat job is a Hardhat 3 job or a migration job.
- Companion packages (npm `latest`): `@nomicfoundation/hardhat-toolbox-viem` 5.0.7 (2026-06-04), `hardhat-toolbox-mocha-ethers` 4.0.0, `hardhat-viem` 3.1.1, `hardhat-ignition` 3.1.11, `hardhat-node-test-runner` 3.1.3, `hardhat-foundry` 3.0.5. The viem toolbox depends on hardhat ^3.8.0, viem ^2.47.6, ignition, verify, keystore, network-helpers, viem-assertions and node-test-runner.
- Engine: Hardhat's package.json declares no `engines`. The docs say: "Hardhat 3 launched with support for Node.js `v22.13.0` or greater. Hardhat 3 will support all subsequent even major versions of Node.js as long as they're maintained by the Node.js team" (https://hardhat.org/docs/reference/nodejs-support) and the getting-started page asks for "Node.js v22.13.0 or later". Checked: Node 20.19.2 prints "ERROR: You are using Node.js 20.19.2 which is not supported by Hardhat. Please upgrade to Node.js 22.13.0 or later."; Node 22.14.0 and 25.9.0 both ran the full test suite (25 is an odd major, so unsupported on paper but it worked).
- Runtime: EDR, the Rust Ethereum Development Runtime, pulled in as `@nomicfoundation/edr` 0.27.2 with a native binary per platform (24 MB for darwin-arm64). Solidity tests and TypeScript tests both run in-process; no `anvil` needed.
- Init: `npx hardhat --init` is interactive; non-interactive needs `--template`. Templates: `node-test-runner-viem`, `mocha-ethers`, `minimal`. `npx hardhat --init --template node-test-runner-viem` created `contracts/Counter.sol`, `contracts/Counter.t.sol`, `test/Counter.ts`, `ignition/modules/Counter.ts`, `scripts/send-op-tx.ts`, `hardhat.config.ts`, plus `AGENTS.md`, a `CLAUDE.md` link and a `.agents/skills` folder for AI coding agents. It installs forge-std from GitHub (`forge-std@github:foundry-rs/forge-std#v1.17.0`), `typescript ~6.0.3`, `@types/node ^22`, solc 0.8.39 (evm target osaka).
- Solidity tests: any `.sol` under `test/`, or any `.t.sol` under the sources directory; a contract with a `test*` function is a test contract; `setUp()` runs first; fuzz tests take arguments; `invariant_*` works; forge-std `Test`, `vm` cheatcodes, `--grep`, `forge-config:` inline config, Test Profiles (`--test-profile`), `isolate` mode, fork cheatcodes (`vm.createSelectFork`) all ran in the course spike without any plugin. Run: `npx hardhat test solidity`.
- Unsupported cheatcodes (https://hardhat.org/docs/reference/cheatcodes/unsupported-cheatcodes): `breakpoint`; the EIP-7702 trio `attachDelegation`, `signAndAttachDelegation`, `signDelegation`; `eip712HashStruct`, `eip712HashType`; `foundryVersionAtLeast`, `foundryVersionCmp`, `getFoundryVersion`; `createWallet`, `deriveKey`, `getWallets`, `rememberKey`, `rememberKeys`; and the scripting set `broadcast`, `startBroadcast`, `stopBroadcast`, `deployCode`, `getDeployment(s)`, `getBroadcast(s)`, `attachBlob`. So **Foundry scripts (`forge script`) do not run under Hardhat**; the Hardhat docs say it "doesn't have a direct equivalent of `forge script`" and recommend Ignition plus tasks.
- TypeScript tests: the testing guide (https://hardhat.org/docs/guides/testing) lists "tests in TypeScript using `node:test` and viem" as the main route (generated by the `node-test-runner-viem` template); Mocha with ethers is the alternative template (`mocha-ethers`, not run). `network.create()` gives `{ viem, networkHelpers }`; `viem.deployContract`, `viem.assertions.emitWithArgs`, `revertWithCustomError`, `networkHelpers.time.increase`. Artifacts are typed (generated `artifacts/artifacts.d.ts`), `tsc --noEmit` passed with TypeScript 7.1.2.
- Multichain and OP: chain types `l1`, `op`, `generic` (https://hardhat.org/docs/explanations/multichain-support). Config `networks.hardhatOp = { type: "edr-simulated", chainType: "op" }`. Verified: `npx hardhat test solidity --chain-type op` passed and a TypeScript test using `publicClient.estimateL1Gas` on the `op` chain passed.
- Ignition: `npx hardhat ignition deploy ignition/modules/Counter.ts` deployed on the in-process network (`m.contract`, `m.call`); other subcommands: `deployments`, `status`, `visualize`, `verify`, `wipe`. Add `--network sepolia` for a real network (not run, needs funds).
- Config variables and keystore: `configVariable("SEPOLIA_RPC_URL")` is lazy and reads the environment first; `npx hardhat keystore set [--dev] KEY` stores an encrypted value (scrypt + AES-GCM-SIV, file under `~/Library/Preferences/hardhat-nodejs/` on macOS); `--dev` skips the password. Verified with a throwaway HOME. If a variable is missing the error is `HHE50002: Key "MAINNET_RPC_URL" not found in the development keystore. Run "npx hardhat keystore set MAINNET_RPC_URL --dev" to set it.`
- Coverage and gas: `npx hardhat test --coverage` (works for Solidity and TypeScript tests, writes `coverage/html`), `--gas-stats`, `--gas-stats-json <path>`. Verified; coverage took 45 s against 3.5 s for a plain run and listed every forge-std file under `lib/` as 0% noise.
- Verification: `hardhat verify etherscan|blockscout|sourcify`, `hardhat ignition verify` (documented at https://hardhat.org/docs/guides/smart-contract-verification, not run; needs an explorer API key).
- Other tasks seen in `npx hardhat --help`: `node` (anvil-like), `console`, `run` (scripts), `flatten`, `clean`, `utils abi|constants|convert|fetch|hash|rpc|tx` (a cast-like set).
- Forking: TypeScript network `forking: { url: configVariable("MAINNET_RPC_URL") }` (verified: USDC `symbol()` and `totalSupply()` read on a mainnet fork) and Solidity `vm.createSelectFork(vm.envString("MAINNET_RPC_URL"))` (verified under both `forge test` and `hardhat test solidity`).
- Install cost: see appendix.

### F4. Coexistence of Foundry and Hardhat 3 in one directory works; proven with a spike and with the course's own Solidity project

Short answer: yes. One `foundry.toml`, one `hardhat.config.ts`, one `remappings.txt`, one `src/`, one `test/`, one `lib/forge-std`. Both tools build the same `src/` and run the same `test/*.t.sol`.

The facts that make it work (all verified):

1. `remappings.txt` is read by both tools. Content used: `forge-std/=lib/forge-std/src/`. Without it Hardhat stops with `Error HHE902: There was an error while resolving the import "forge-std/Test.sol" from "./test/Counter.t.sol": The package "forge-std" is not installed. The file importing this package is inside a Foundry project (foundry.toml detected), and you may need to install the "@nomicfoundation/hardhat-foundry" plugin.` Alternatives that also passed: (a) `@nomicfoundation/hardhat-foundry` plugin (no remappings.txt, it asks `forge`); (b) forge-std from npm (`github:foundry-rs/forge-std#v1.18.0`): Hardhat resolves it with no remapping at all, but Foundry then needs `forge-std/=node_modules/forge-std/src/` in `remappings.txt` (forge alone fails with "Source "forge-std/Test.sol" not found").
2. `paths.sources = "./src"` in `hardhat.config.ts` (Hardhat default is `contracts/`, Foundry default is `src/`). Documented in the migration guide: https://hardhat.org/docs/migrate-from-foundry.
3. Hardhat treats every `.sol` under `test/` as a test file and any `.t.sol` under the sources directory; Foundry treats test contracts in any file under `test/` (and, as the course relies on, in `src/` too). A single `test/Counter.t.sol` ran under both tools: forge 4/4, Hardhat 4/4.
4. Build outputs do not collide: Foundry writes `out/` and `cache/solidity-files-cache.json`; Hardhat writes `artifacts/` and `cache/compile-cache.json`. Alternating `forge build`, `hardhat build`, `forge test`, `hardhat test` on a shared `cache/` worked.
5. TypeScript tests can live in `test/` next to Solidity tests, or apart: `paths.tests = { solidity: "./test", nodejs: "./integration" }` worked (`npx hardhat test nodejs` ran 3/3, `forge test` ignored the `.ts` files).

**Spike result (details in the appendix):** `hh_spike/minimal/` has one contract (`src/Counter.sol`), one Foundry test (`test/Counter.t.sol`, 4 tests), one Hardhat-style Solidity test without forge-std (`test/CounterHardhat.t.sol`, 2 tests), one Hardhat TypeScript test with viem (`integration/Counter.ts`, 3 tests). `npm test` = `forge test && hardhat test`: forge 6/6, Hardhat 9 passing (6 Solidity, 3 node:test), `tsc --noEmit` clean. Also verified with solc 0.9.0 (released 2026-12-08, https://soliditylang.org/blog/2026/12/08/solidity-0.9.0-release-announcement): both tools compile and pass.

**Test on the course's real project.** I copied `level_08_evm_solidity/solidity/` (read-only copy, repository untouched) to `hh_spike/level8_copy/` and added Hardhat:

- `forge test --match-path 'src/solutions/*'`: 302 tests pass (27 suites).
- Hardhat compiles one variant (25 files) with solc 0.8.33 in about 5 s from an empty `artifacts/` and `cache/` (solc already downloaded).
- The course's tests are embedded in `src/**/pNNNN_*.sol` (not `.t.sol`), so `hardhat test solidity` finds **0 tests** there. Copying the 25 solution files into `test/` makes Hardhat run them: **277 pass, 1 fails**. The failure is `BatchExecutor0742Test#setUp()`: "Cheatcode 'signAndAttachDelegation(address,uint256)' is not supported by Hardhat." That one setUp stands for 25 tests (302 - 277 = 25). So 24 of 25 problem files run unchanged on Hardhat 3, including the `invariant_` tests of 0729, 0732 and 0749.
- Name clash: `src/practice` and `src/solutions` define identical contract names (for example `PaymentToken`), so `viem.deployContract("PaymentToken")` fails with `HHE1001: There are multiple artifacts for contract "PaymentToken", please use a fully qualified name.` Two fixes passed: full names (`"src/solutions/p0729_erc20_from_scratch.sol:PaymentToken"`), or a one-line switch in the config, `paths.sources = ./src/${process.env.VARIANT === "solutions" ? "solutions" : "practice"}`, after which bare names work and the same TypeScript test runs against stubs (fails with "Write your solution here") or solutions (passes). With `VARIANT=solutions` the five TypeScript tests of finding 5 (0729 twice, 0730, 0739, 0742) pass together in about 1.8 s.

### F5. What the same course contracts look like in Hardhat TypeScript (validated on the real 0729, 0730, 0739, 0741, 0742 solutions)

All of these ran green in `hh_spike/level8_copy/` against the reference solutions:

| Problem | Hardhat artefact | Result |
|---|---|---|
| 0729 ERC-20 | `viem.deployContract(FQN, [1_000_000n])`, `transfer`, `balanceOf` | pass |
| 0730 permit (EIP-2612) | wallet client `signTypedData`, `parseSignature`, a relayer account submits `permit`, `networkHelpers.time.increase(7200)` then the deadline check fails | pass |
| 0739 Merkle airdrop | `@openzeppelin/merkle-tree` `StandardMerkleTree.of(...)`, `getProof`, `claim`, second claim reverts `AlreadyClaimed` | pass |
| 0741 UUPS vault | Ignition module: `m.contract(impl)`, `m.encodeFunctionCall(impl, "initialize", [owner, 1000n])`, `m.contract(UupsProxy, [impl, initData])`, `m.contractAt(...)` | deployed |
| 0742 EIP-7702 batch executor | `privateKeyToAccount`, `eoa.signAuthorization({ contractAddress, chainId, nonce })`, sponsor sends a type-4 transaction with `authorizationList`, `getCode` equals `0xef0100<delegate>`, EOA signs the EIP-712 `Batch`, sponsor calls `executeSigned` | pass (the case Foundry-cheatcode tests cannot run on Hardhat) |

### F6. What employers say each tool is for (quotes from postings; dates and URLs in section 3)

- **Unit, fuzz, invariant tests: Foundry.** "Foundry (preferred) or Hardhat, fork tests, fuzzing and invariants" (CoinList, 2026-10-27). "Fluent with Foundry, fuzzing and invariant testing, transaction simulation, and reading chain state directly" (Rain, 2026-11-17). "Strong testing discipline that includes invariant and fuzz testing as a default" (Galaxy, 2026-06-10). "unit testing, fork testing, fuzzing, invariant testing (Foundry invariants or Echidna)" and "Foundry (preferred) or Hardhat" (Paxos Labs, 2025-11-13, still on the Ashby board). In CORE, 24 of 90 postings (26.7%) mention fuzz or invariant testing and 12 of those put Foundry in the same posting.
- **TypeScript integration tests and off-chain code: Hardhat or viem/ethers, but named mainly in full-stack or backend roles.** "Write automated unit, integration, fork, and end-to-end tests for smart contracts and blockchain workflows" (DX Blockchain Group, 2026-07-28). "You will work in Solidity with Hardhat or Foundry, connect contracts to backend services through Ethers or Web3" (KOR Protocol, 2026-12-08). "Strong command of TypeScript for backend development, API integration, and building off-chain indexing services." and "Hands-on experience with modern Web3 development tooling such as Foundry or Hardhat, and integration libraries such as Viem or Ethers.js." (Bullish, 2026-06-16). In CORE only 14 of 90 (15.6%) name ethers/viem/wagmi/web3.js; in all postings 95 of 618 (15.4%).
- **Deployment scripts: asked for as a duty, never by tool.** "spec, contracts, tests, deployment tooling, monitoring, runbooks, and the off-chain integrations that make contracts operable in production" (Galaxy, 2026-06-11). "design, Solidity, tests, deployment and the move from one version to the next" (PriorMarket, 2026-11-21). "deployment rehearsals on testnets" (CoinList). "Understanding of secure deployment controls, including reproducible builds, bytecode verification, role segregation, multisignature administration" (BNY, 2026-11-23). In CORE, 63 of 90 (70%) contain the word "deploy".
- **Forking mainnet: rare in text, but asked by the best-paid roles.** "you think in threat models and test against real chain state, not just unit tests" (0x, 2026-12-10). Only 7 of 618 postings contain the word "fork" ("fork tests", "fork testing").
- **Frontends with viem/wagmi: full-stack roles only.** "Ethereum SDKs—ethers, viem, wagmi, rainbowkit." (Paxos Labs, 2026-02-16). "Web3 libraries (ethers.js, viem, wagmi)" (Fuel Labs, 2026-01-08). "used wagmi hooks for smart contract integrations" (Improbable, 2026-01-27; the same posting asks for "strong hands-on skills with the blockchain development framework Foundry").
- **Security tooling next to Foundry.** "Strong experience with Foundry or Hardhat. Experience with security testing tools such as Slither, Echidna or Mythril." (Gazelle Global, 2026-12-16). "Smart contract security review experience (Solidity or Rust) with tools such as Foundry, Slither, or Echidna" (Alpaca, 2026-12-01). "Smart Contracts (EVM): Solidity, Vyper, Foundry, Certora" (Kiln, 2026-02-03). Security tools (Slither, Echidna, Medusa, Halmos, Certora, Mythril) appear in 31.1% of CORE postings.

### F7. Problems hit during the spike (all of them)

1. `npx hardhat --init` in a non-interactive shell: `Error HHE11: You are trying to initialize a project but you are not in an interactive shell.` Fix: add `--template node-test-runner-viem`.
2. Foundry project plus Hardhat: `HHE902` on `forge-std/Test.sol` until `remappings.txt` exists (finding 4).
3. Same contract names in `src/practice` and `src/solutions`: `HHE1001` (finding 4).
4. Hardhat does not discover tests embedded in non-`.t.sol` files under `src/`. The course puts contract and tests in one file, so `hardhat test solidity` ran 0 tests on `src/` until files were placed in `test/`.
5. `signAndAttachDelegation` unsupported (problem 0742 `setUp` fails); the TypeScript route works.
6. Fork network with a pinned block (`blockNumber: 26_600_000`) on the free `https://ethereum-rpc.publicnode.com` returned 403 Forbidden; without the pin it worked. Free RPCs are not archive nodes.
7. A config variable with no value makes the fork test throw HHE50002 (message in finding 3) as soon as the network is created, so a fork test in the default test folder breaks `hardhat test` for everyone without an RPC URL. Same for a `forge test` that calls `vm.envString`. Keep fork tests in their own folder or profile.
8. Hardhat compiles every file under `src/`, including stubs, and prints so many solc warnings ("Unreachable code", "Unused function parameter", "There are more than 256 warnings") that real errors scroll away; I found no config option to silence them. The `VARIANT` switch compiles half as many files.
9. `hardhat test --coverage` lists forge-std files under `lib/` at 0% and took 45 s (3.5 s without).
10. `npm audit` reports 12 high-severity findings, all through `zod` (`GHSA-mrhx-c7xc-m3w5`, "Zod can exhaust memory while validating oversized constrained collections", range <4.6.6) in `hardhat` and its plugins. Dev dependency only; note it so the learner does not "fix" it with `npm audit fix --force`.
11. Version drift between the template and a plain install: the template pins `typescript ~6.0.3`, `@types/node ^22`, solc 0.8.39 and forge-std v1.17.0; a plain `npm i -D` took TypeScript 7.1.2, `@types/node` 26.6.12, and `forge init` took forge-std v1.18.0. All combinations passed; a course should commit a lockfile.
12. The learner's Foundry is 1.5.1-stable (built 2025-12-22) while the latest stable on GitHub is v1.11.0 (2026-12-17). Everything in the spike worked on 1.5.1, but `foundryup` is advised.
13. My own slips, no effect on results: `npm pkg set private=true` wrote the string "true" (use `--json`); I forgot the constructor argument of `PaymentToken(uint256)` in the first TypeScript test ("function was called with incorrect parameters"); an unquoted `?` in a GitHub API URL was expanded by zsh; a stale `out/` after moving a test file made `forge script` complain about artifacts "built from source files that no longer exist" until `forge clean`.
14. Docs inconsistency to watch: the migration guide spells the Solidity fork setting `test.solidity.fork`, the forking guide `test.solidity.forking.url`. I used the cheatcode route (`vm.createSelectFork`) instead of either config key.

### F8. Recommendation in one paragraph

Keep Foundry as the main track (it is what the survey and the strongest postings name, and all 25 problems and 302 tests already use it). Add Hardhat 3 as a thin second layer sharing `src/`, `lib/` and `remappings.txt`, with TypeScript (viem, `node:test`) tests and Ignition modules for eight companion tasks (nine existing problems). Do not duplicate Foundry unit tests in Hardhat: 24 of 25 problem files already pass unchanged on the Hardhat Solidity runner, so that adds no skill. Details in section 4.

## 3. Skill-frequency table

Counts over the 618 unique postings (ALL) and the 90 CORE postings. Percent in brackets. Tool-flag definitions in section 1.

| Skill | ALL (618) | CORE (90) | Sample quotes (date, URL) |
|---|---|---|---|
| Foundry | 127 (20.6%) | 44 (48.9%) | "Strong experience with Foundry or Hardhat." (Gazelle Global, 2026-12-16, https://web3.career/senior-solidity-developer-blockchain-tokenisation-gazelleglobal/156906); "Solidity, built with Foundry and OpenZeppelin" (PriorMarket, 2026-11-21, https://web3.career/staff-protocol-engineer-smart-contracts-priormarket/156416); "Smart Contracts (EVM): Solidity, Vyper, Foundry, Certora" (Kiln, 2026-02-03, https://web3.career/senior-protocol-security-engineer-kiln/144505) |
| Hardhat | 117 (18.9%) | 40 (44.4%) | "You will work in Solidity with Hardhat or Foundry, connect contracts to backend services through Ethers or Web3" (KOR Protocol, 2026-12-08, https://web3.career/senior-smart-contract-engineer-kor-protocol/156733); "Proficiency with Hardhat and Foundry with Solidity" (Hallmark Global Solutions, 2026-07-13, https://web3.career/blockchain-smart-contract-engineer-hallmarkglobalsolutionsltd/151333); "Write the test suite — hardhat / foundry + property-based fuzzing." (Crebit, 2026-08-05, https://web3.career/smart-contract-engineer-crebit/152322) |
| Foundry or Hardhat, either | 148 (23.9%) | 48 (53.3%) | "Experience using Foundry, Hardhat, or another professional smart contract development and testing framework" (DX Blockchain Group, 2026-07-28, https://web3.career/blockchain-developer-dxblockchaingroupfzco/152029) |
| Both named | 96 (15.5%) | 36 (40.0%) | "Fluency in the modern toolchains on both chains: Foundry, Hardhat, Slither, Echidna on the EVM side" (Galaxy, 2026-06-10, https://web3.career/senior-smart-contract-engineer-galaxy/150338) |
| Neither named | 470 (76.1%) | 42 (46.7%) | "Expert-level Solidity, with complex contract systems you designed, deployed to mainnet and kept running securely in production." (0x, 2026-12-10, https://jobs.ashbyhq.com/0x/2e757d9e-0ecc-4720-a505-c632360fe54f) |
| Truffle (legacy) | 41 | 10 | "Test scenarios involving chain reorganizations, gas spikes, network latency, and failed attestations using tools like Hardhat, Foundry, or Truffle." (Largeton Group, 2026-05-07, https://web3.career/blockchain-qa-engineer-largetongroup/149259) |
| Fuzz or invariant testing | 55 (8.9%) | 24 (26.7%) | "Fluent with Foundry, fuzzing and invariant testing, transaction simulation, and reading chain state directly" (Rain, 2026-11-17, https://web3.career/senior-blockchain-security-engineer-rain/156304); "Strong testing discipline that includes invariant and fuzz testing as a default" (Galaxy, 2026-06-10, URL above) |
| Foundry and fuzz/invariant in one posting | 20 | 12 | "Foundry (preferred) or Hardhat, fork tests, fuzzing and invariants" (CoinList, 2026-10-27, https://web3.career/senior-smart-contract-engineer-coinlist/155815) |
| Security tools (Slither, Echidna, Medusa, Halmos, Certora, Mythril) | 67 (10.8%) | 28 (31.1%) | "Experience with security testing tools such as Slither, Echidna or Mythril." (Gazelle Global, URL above); "Experience with smart contract development tools such as Foundry (preferred) or Hardhat." (Paxos Labs, 2025-11-13, https://jobs.ashbyhq.com/PaxosLabs/c898bc47-a0c7-49c4-9d89-5953b88e16e2) |
| Word "fork" (fork tests, real chain state) | 7 (1.1%) | 3 (3.3%) | "you think in threat models and test against real chain state, not just unit tests" (0x, 2026-12-10, URL above); "Write automated unit, integration, fork, and end-to-end tests" (DX Blockchain Group, URL above) |
| ethers / viem / wagmi / web3.js | 95 (15.4%) | 14 (15.6%) | "Hands-on experience with modern Web3 development tooling such as Foundry or Hardhat, and integration libraries such as Viem or Ethers.js." (Bullish, 2026-06-16, https://web3.career/senior-engineer-custody-engineering-tokenization-bullish/150575); "Ethereum SDKs—ethers, viem, wagmi, rainbowkit." (Paxos Labs, 2026-02-16, https://jobs.ashbyhq.com/PaxosLabs/5caa6fbf-3f7c-4b67-88cf-653db51fdf2b) |
| TypeScript / JavaScript / Node / React | 289 (46.8%) | 32 (35.6%) | "Strong command of TypeScript for backend development, API integration, and building off-chain indexing services." (Bullish, URL above); "used wagmi hooks for smart contract integrations" (Improbable, 2026-01-27, https://web3.career/senior-web3-product-engineer-improbable/143913) |
| Deployment (word "deploy") | 321 (51.9%) | 63 (70.0%) | "spec, contracts, tests, deployment tooling, monitoring, runbooks, and the off-chain integrations that make contracts operable in production" (Galaxy, 2026-06-11, https://web3.career/member-of-technical-staff-smart-contract-galaxy/150394); "deployment rehearsals on testnets" (CoinList, URL above) |
| Audit / security review | 194 (31.4%) | 51 (56.7%) | "Smart contract security review experience (Solidity or Rust) with tools such as Foundry, Slither, or Echidna" (Alpaca, 2026-12-01, https://web3.career/digital-assets-security-engineer-alpaca/156591) |
| Gas optimisation | 73 (11.8%) | 28 (31.1%) | "Deep gas and bytecode optimization, and the judgment to weigh it against security, readability and features." (0x, URL above; the sentence is in the same posting) |
| Upgradeable / proxy | 48 | 19 | CORE postings name upgrade patterns, UUPS and proxies |
| ERC-20/721/1155/4626/3643/7540 | 85 | 20 | |
| EIP-712 / permit / signatures | 59 | 14 | |
| Account abstraction / 4337 / 7702 | 21 | 9 | |
| RWA / tokenisation | 160 | 21 | "smart contracts that support tokenised securities and integrations with major stock exchanges on the Avalanche blockchain network" (Gazelle Global, 2026-12-16, URL above) |
| OpenZeppelin | 28 | 11 | |
| The Graph / subgraph | 32 | 4 | |
| Rust | 269 (43.5%) | 25 (27.8%) | Solidity-tagged lists mix EVM and Solana roles |
| Solana / Anchor | 125 (20.2%) | 14 (15.6%) | |

Rows without a quote (upgradeable/proxy, ERC standards, EIP-712, account abstraction, OpenZeppelin, The Graph) are keyword counts only; keyword definitions are regexes over title plus description (for example upgradeable = `upgradeab|proxy|proxies|uups`).

## 4. Implications for the course

Evidence-based decisions, ranked. Items marked (validated) ran green in the spike; items marked (untested) did not run.

### 4.1 Decisions

1. **Keep Foundry as the primary test and script tool for all 25 problems.** Reasons: 57% primary framework in the 2025 survey, and Foundry alone is named in 8 CORE postings against 4 for Hardhat alone; fuzz and invariant testing (26.7% of CORE) is a Foundry skill in the postings; tests are already embedded in the problem files.
2. **Add Hardhat 3 as a second layer, not a second curriculum.** "Foundry or Hardhat" is how employers write it (96 of 127 Foundry mentions also name Hardhat), so a learner needs working proof of both, not depth in both. A learner who can show Foundry tests plus a Hardhat 3 TypeScript/Ignition project matches the tooling wording of 53% of CORE postings; the other 47% name no tool.
3. **Do not re-test the 25 problems twice.** Hardhat's Solidity runner passed the course's tests unchanged on 24 of 25 files, so running the same Solidity tests under Hardhat teaches nothing. Spend the Hardhat effort where it differs: TypeScript integration tests, off-chain signing, Ignition, config variables, forking, OP chain type.
4. **Learn Hardhat 3, skip Hardhat 2 and Truffle.** Hardhat 2 ends at Hegota or 2027-06-01 (whichever is first); 2025 survey has v3 (18%) above v2 (15%). Truffle: one user in the survey, still 10 of 90 CORE postings only through recycled text. (Projection: Hardhat 2 knowledge matters only for reading old repos.)
5. **Pin versions and commit a lockfile.** Hardhat ships a minor release every one to three weeks. Spike versions: hardhat 3.25.0, `@nomicfoundation/hardhat-toolbox-viem` 5.0.7, viem 2.58.14, TypeScript 7.1.2 (template says `~6.0.3`), `@types/node` 26.6.12, forge-std v1.18.0, solc 0.8.33 (course) and 0.8.39 (Hardhat template default; 0.9.0 also worked). Node must be 22.13 or later (even majors; 25.9.0 worked).

### 4.2 Which problems get a Hardhat companion (ranked by evidence and by what the spike proved)

| Rank | Problem | Hardhat deliverable (new, optional, in `integration/` or `ignition/`) | Evidence it matches the market | Status |
|---|---|---|---|---|
| 1 | 0730 permit | TypeScript: sign EIP-712 `Permit` with a viem wallet client, a relayer submits it, `networkHelpers.time.increase` past the deadline, assert revert | EIP-712/permit/signatures in 14 of 90 CORE; Bullish "integration libraries such as Viem or Ethers.js" | validated |
| 2 | 0742 EIP-7702 batch executor | TypeScript: `signAuthorization`, sponsor sends a type-4 transaction, assert `getCode` is `0xef0100<delegate>`, EIP-712 batch signed off-chain and relayed | AA / 4337 / 7702 in 9 of 90 CORE; Hardhat has no 7702 cheatcodes, so TypeScript is the only way to test 7702 on Hardhat today | validated |
| 3 | 0741 UUPS vault | Ignition module (implementation, proxy with `encodeFunctionCall` initializer data, `contractAt`), then a TypeScript upgrade test V1 to V2 with `upgradeToAndCall` | "upgrade patterns" in 19 of 90 CORE; "deployment rehearsals on testnets" (CoinList) | module validated; upgrade test untested |
| 4 | 0739 Merkle airdrop | TypeScript: build the tree off-chain with `@openzeppelin/merkle-tree`, claim with a proof, second claim reverts `AlreadyClaimed` | classic take-home; off-chain plus on-chain pairing | validated |
| 5 | 0729 ERC-20 | Ignition module with constructor parameter (initial supply) plus TypeScript multi-wallet flow (approve, transferFrom, `getContractEvents` log reading) | ERC standards in 20 of 90 CORE; the "connect contracts to backend services" duty (KOR Protocol) | deploy and transfer validated; events untested |
| 6 | 0737 ERC-7683 intent | TypeScript filler script: maker signs the EIP-712 order, a second wallet fills it, assert settlement | intent and solver work is named by PriorMarket (2026-11-21, "Cross-chain infrastructure: bridges, intents or solver networks.") and Fomo (2026-11-13, "solver and intent-based routing") | untested (same primitives as ranks 1-2) |
| 7 | 0746 TWAP oracle or 0748 lending | One mainnet-fork test of a real price source, in Solidity (`vm.createSelectFork`) and in TypeScript (`forking` network), kept in its own folder and excluded from the default run | 0x "test against real chain state"; CoinList and Paxos "fork tests" | generic fork validated (USDC), problem-specific untested |
| 8 | 0727 events | TypeScript: filter indexed topics with `getContractEvents` and `args` | event reading in indexers (The Graph / indexers in 31 of 618) | untested |

Stay Foundry-only, no Hardhat layer: 0726, 0728, 0731, 0732 (handler invariants), 0733, 0734, 0735, 0736, 0738, 0740, 0743, 0744, 0745, 0747, 0749 (it teaches Foundry fuzz and invariant authoring and mutation testing), 0750 (exploit tests with Foundry). 0740 may add one `--gas-stats` run against the same contract to compare with Foundry's gas output (untested for the Foundry side).

For deployments: pair `forge script` (Foundry, validated on a spike `Counter`: "Script ran successfully") with an Ignition module for 0729 and 0741. Hardhat has no `forge script` equivalent; one-off admin actions use `hardhat run scripts/x.ts` or a task.

### 4.3 How a learner runs both with one command each

Layout inside `level_08_evm_solidity/solidity/` (nothing else moves):

```text
foundry.toml          (unchanged)
remappings.txt        forge-std/=lib/forge-std/src/
hardhat.config.ts     paths.sources = ./src/${VARIANT}, tests.nodejs = ./integration
package.json          type=module, scripts below, devDependencies pinned
package-lock.json
integration/*.ts      TypeScript tests (viem, node:test)
ignition/modules/*.ts deployment modules
```

Commands (all run in `solidity/`):

```bash
forge test --match-path 'src/practice/p0730_erc20_permit_eip2612.sol' -vv   # Foundry, existing
npx hardhat test nodejs integration/p0730_permit.ts                         # Hardhat TypeScript, new
VARIANT=solutions npx hardhat test nodejs integration/p0730_permit.ts      # same test on the reference solution
npx hardhat ignition deploy ignition/modules/UupsVault.ts                  # deployment
```

`package.json` scripts: `"test:forge": "forge test --match-path 'src/practice/*'"`, `"test:hardhat": "hardhat test nodejs"`, `"test": "npm run test:forge && npm run test:hardhat"`, and a solutions check `"test:solutions": "forge test --match-path 'src/solutions/*' && VARIANT=solutions hardhat test nodejs"`. Add to `.gitignore`: `node_modules/`, `artifacts/`, `coverage/` (`cache/` and `out/` are already there). The `VARIANT` switch and the shared `remappings.txt` were both validated; the exact config used is in the appendix. The course folder has no `test/` directory today, so the appendix config points `tests.solidity` at an empty `test/none` folder to stop Hardhat from looking for Solidity tests.

Course tooling impact: `tools/progress.py` and `tools/check.py` call `forge test --match-path` over `src/practice/*` or `src/solutions/*`; an optional `hardhat test nodejs` step could be added behind a check that `node_modules` exists. I did not modify them. Prerequisite text: Node 22.13 or later; first install about 36 s cold and 272 MB.

### 4.4 What this means for the number of problems

Eight companion tasks (rows 1-8 above, nine problems), five of them already proven, add no new problem numbers. Suggested placement: an optional "Hardhat companion" block at the end of each of the eight exercise files, so the 0701-0750 numbering in the spec stays unchanged. This is a suggestion; the spec owner decides.

### 4.5 Open risks

- Hardhat's weekly releases can move APIs; pin and re-run the spike when the course is built.
- Embedded Solidity tests are invisible to Hardhat's runner by design; if the course ever wants Hardhat to run them, they must move to `test/` or `*.t.sol`.
- Fork tests need an RPC URL; keep them out of the default run and give a no-key path (public RPC worked for latest-block forks only).

## 5. Sources

Official documentation (opened with curl as `.md`):
- https://hardhat.org/docs/getting-started (Node.js 22.13.0; `hardhat --init`; `--template node-test-runner-viem`)
- https://hardhat.org/docs/migrate-from-foundry (remappings, `paths.sources`, test discovery rule, `forge script` equivalent)
- https://hardhat.org/docs/reference/foundry-compatibility
- https://hardhat.org/docs/hardhat3/whats-new
- https://hardhat.org/docs/reference/hardhat-2-end-of-life
- https://hardhat.org/docs/reference/nodejs-support
- https://hardhat.org/docs/guides/testing and https://hardhat.org/docs/guides/testing/using-solidity
- https://hardhat.org/docs/guides/forking
- https://hardhat.org/docs/explanations/multichain-support
- https://hardhat.org/docs/guides/configuration-variables
- https://hardhat.org/docs/guides/smart-contract-verification
- https://hardhat.org/docs/guides/writing-contracts/remappings and /dependencies
- https://hardhat.org/docs/reference/cheatcodes/unsupported-cheatcodes
- https://hardhat.org/docs/reference/configuration
- https://hardhat.org/llms.txt (index of the docs)

Package registry and download data (queried 2026-12-21):
- `npm view hardhat version time --json`, `npm view hardhat dist-tags`, `npm view @nomicfoundation/hardhat-toolbox-viem version time dist-tags peerDependencies`, `hardhat-toolbox-mocha-ethers`, `hardhat-viem`, `hardhat-ignition`, `hardhat-foundry`, `hardhat-node-test-runner`, `@nomicfoundation/edr`
- https://api.npmjs.org/downloads/point/last-week/hardhat (and the other packages named in F2)
- https://api.github.com/repos/foundry-rs/foundry/releases (v1.11.0, 2026-12-17), https://api.github.com/repos/foundry-rs/forge-std/releases (v1.18.0, 2026-12-11), repo star counts from https://api.github.com/repos/foundry-rs/foundry and /NomicFoundation/hardhat

Surveys and Solidity releases:
- https://www.soliditylang.org/blog/2026/04/15/solidity-developer-survey-2025-results/
- https://soliditylang.org/survey-2025/ (interactive report, framework counts)
- https://soliditylang.org/blog/2025/04/25/solidity-developer-survey-2024-results/
- https://soliditylang.org/blog/2026/12/08/solidity-0.9.0-release-announcement (0.9.0 breaking release; "We do not expect more 0.8.x releases"; pragmas `^0.8.0` exclude 0.9.0)

Job data:
- https://web3.career/solidity-jobs (pages 1-60 and 894 job pages; individual posting URLs are in each quote above and in `solidity_postings_dedup.csv`)
- ATS APIs: https://boards-api.greenhouse.io/v1/boards/<slug>/jobs?content=true, https://api.lever.co/v0/postings/<slug>?mode=json, https://api.ashbyhq.com/posting-api/job-board/<slug>
- Postings quoted: Gazelle Global https://web3.career/senior-solidity-developer-blockchain-tokenisation-gazelleglobal/156906; KOR Protocol https://web3.career/senior-smart-contract-engineer-kor-protocol/156733; Alpaca https://web3.career/digital-assets-security-engineer-alpaca/156591; PriorMarket https://web3.career/staff-protocol-engineer-smart-contracts-priormarket/156416; Rain https://web3.career/senior-blockchain-security-engineer-rain/156304; CoinList https://web3.career/senior-smart-contract-engineer-coinlist/155815; Mastercard https://web3.career/senior-software-engineer-blockchain-mastercard/154000; Crebit https://web3.career/smart-contract-engineer-crebit/152322; DX Blockchain Group https://web3.career/blockchain-developer-dxblockchaingroupfzco/152029; Bullish https://web3.career/senior-engineer-custody-engineering-tokenization-bullish/150575; Galaxy https://web3.career/senior-smart-contract-engineer-galaxy/150338 and https://web3.career/member-of-technical-staff-smart-contract-galaxy/150394; Kiln https://web3.career/senior-protocol-security-engineer-kiln/144505; Hallmark Global Solutions https://web3.career/blockchain-smart-contract-engineer-hallmarkglobalsolutionsltd/151333; Largeton Group https://web3.career/blockchain-qa-engineer-largetongroup/149259; BNY https://web3.career/blockchain-security-engineer-smart-contract-bny/156461; Improbable https://web3.career/senior-web3-product-engineer-improbable/143913; Fuel Labs https://web3.career/senior-web3-software-engineer-fuellabs/142474; Paxos Labs https://jobs.ashbyhq.com/PaxosLabs/c898bc47-a0c7-49c4-9d89-5953b88e16e2 and https://jobs.ashbyhq.com/PaxosLabs/5caa6fbf-3f7c-4b67-88cf-653db51fdf2b; Uniswap Labs https://jobs.ashbyhq.com/uniswap/9a047e27-54dd-44df-9c0c-4ca6bc2d57bf; 0x https://jobs.ashbyhq.com/0x/2e757d9e-0ecc-4720-a505-c632360fe54f; Mindlance https://web3.career/blockchain-engineer-digital-assets-tokenization-mindlance/152048

Spike (local): a temporary working folder (not kept) (`minimal/`, `course/`, `course_npm/`, `course_hf/`, `course_pnpm/`, `level8_copy/`, `sol09/`, `vanilla/`; logs `level8_hh_solidity.log`, `vanilla_init.log`).

## Appendix A. Spike record

**Versions.** Node v25.9.0 (also v22.14.0 passed, v20.19.2 rejected); npm 11.12.1; pnpm 9.15.9; forge 1.5.1-stable (commit b0a9dd9, built 2025-12-22); hardhat 3.25.0; `@nomicfoundation/hardhat-toolbox-viem` 5.0.7; viem 2.58.14; typescript 7.1.2; `@types/node` 26.6.12; `@nomicfoundation/edr` 0.27.2; forge-std v1.18.0 (lib, via `forge init`) and v1.17.0 (Hardhat template, npm); solc 0.8.33 (course), 0.8.39 (Hardhat template), 0.9.0 (checked).

**Exact commands for the minimal coexistence spike (`hh_spike/minimal/`).**

```bash
export PATH="$HOME/.foundry/bin:$PATH"
mkdir minimal && cd minimal
forge init --no-git --force --empty .            # lib/forge-std v1.18.0 via git clone; 4.4 s
npm init -y && npm pkg set type=module
npm install --save-dev hardhat @nomicfoundation/hardhat-toolbox-viem viem @types/node typescript
echo 'forge-std/=lib/forge-std/src/' > remappings.txt
# foundry.toml:  [profile.default] src="src" out="out" libs=["lib"] solc_version="0.8.33"
# hardhat.config.ts:
#   import hardhatToolboxViem from "@nomicfoundation/hardhat-toolbox-viem";
#   import { defineConfig } from "hardhat/config";
#   export default defineConfig({
#     plugins: [hardhatToolboxViem],
#     paths: { sources: "./src", tests: { solidity: "./test", nodejs: "./integration" } },
#     solidity: { version: "0.8.33" },
#   });
# src/Counter.sol            (inc, incBy with custom error ZeroIncrement, event Increment)
# test/Counter.t.sol         (forge-std Test: expectRevert, expectEmit, fuzz with bound)   -> Foundry test
# test/CounterHardhat.t.sol  (no forge-std, plain require, setUp, fuzz)                    -> Hardhat Solidity test
# integration/Counter.ts     (network.create(), viem.deployContract, viem.assertions)      -> Hardhat TypeScript test
npm pkg set scripts.test="forge test && hardhat test"
forge test            # 6 tests passed
npx hardhat test      # 9 passing (6 solidity, 3 nodejs)
npx tsc --noEmit      # clean
```

**Times and sizes (this machine).**

| Step | Time | Size |
|---|---|---|
| `forge init --no-git --force --empty .` | 4.4 s | `lib/` 1.3 MB |
| `npm install` with an empty npm cache | about 36 s | node_modules about 270 MB (27,509 files), npm cache 243 MB |
| `npm install` with a warm cache | 23 s | same |
| `npx hardhat --init --template node-test-runner-viem` (empty dir, includes install of 141 packages) | 51 s | node_modules 264 MB |
| `pnpm install` (9.15.9) | 8 s | node_modules 255 MB |
| first `hardhat test` in the vanilla template (downloads solc 0.8.39, native and WASM) | 17 s | |
| `hardhat build` warm, `minimal/` (3 files) | 2.1 s | `artifacts/` 15 MB |
| `hardhat test` warm, `minimal/` (9 tests) | 1.8 s | |
| `forge test` warm, `minimal/` (6 tests) | 0.3 s | |
| `hardhat build` of one course variant (25 files, empty `artifacts/` and `cache/`) | 4.9 to 5.6 s | |
| `hardhat test solidity` on the 25 course solution files copied into `test/` | not timed | 277 pass, 1 setUp fails |
| `hardhat test --coverage` | 45 s | |
| `@nomicfoundation/edr-darwin-arm64` | | 24 MB |
| `viem` | | 64 MB |

**Variants that all passed `forge test` and `hardhat test`.**

| Variant | Directory | What differs |
|---|---|---|
| `lib/forge-std` + `remappings.txt` | `course/`, `minimal/` | the recommended one; same as the course's current `lib/forge-std` |
| npm forge-std | `course_npm/` | `forge-std@github:foundry-rs/forge-std#v1.18.0`; remapping needed only for forge |
| hardhat-foundry plugin | `course_hf/` | no `remappings.txt`; `@nomicfoundation/hardhat-foundry` 3.0.5 in `plugins` |
| pnpm | `course_pnpm/` | `pnpm install`, `pnpm exec hardhat test`: 10 passing |
| solc 0.9.0 | `sol09/` | pragma `^0.9.0`, `foundry.toml` and Hardhat `solidity.version` 0.9.0: forge 4/4, Hardhat 7 passing |

**The course-project switch (validated in `level8_copy/hardhat.config.ts`).**

```ts
const variant = process.env.VARIANT === "solutions" ? "solutions" : "practice";
export default defineConfig({
  plugins: [hardhatToolboxViem],
  paths: { sources: `./src/${variant}`, tests: { solidity: "./test/none", nodejs: "./test/ts" } },
  solidity: { version: "0.8.33" },
});
```

With `VARIANT=solutions`, `PaymentToken` test 2/2 pass (and the whole TypeScript folder, 5 tests, passes); with the default (practice stubs) the same test fails with the stub text "Write your solution here", which is what a learner sees before solving.

**Other checks.** `hardhat ignition deploy` on `Counter` (address `0x5FbDB2315678afecb367f032d93F642f64180aa3`); `forge script script/Deploy.s.sol` (local simulation, no RPC) deployed `Counter` and logged `Counter at 0x7FA9...1496 x = 5`; `hardhat keystore set --dev` with piped input, `list`, `path` verified in a throwaway HOME; fork tests passed in Hardhat TypeScript, Hardhat Solidity and Foundry; OP chain type passed in Hardhat Solidity and TypeScript.
