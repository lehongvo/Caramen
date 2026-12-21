# Solidity / EVM smart-contract jobs, December 2026 (for a 2027-2028 job search)

Date of measurement: 2026-12-21. Author: research agent "solidity_jobs_2026b". Language: English.
Scope: Solidity/EVM demand, compared with Rust-on-Solana and generic Rust measured the same way.
Not covered here (other agents): jobs.solana.com.

---

## 1. Method and limits

### 1.1 What was measured, and how it can be repeated

| Source | How it was read | Date | Keywords / filters |
|---|---|---|---|
| web3.career | `curl -A 'Mozilla/5.0'` on tag listing pages `/solidity-jobs`, `/smart-contract-jobs`, `/hardhat-jobs`, `/ethereum-jobs`, `/evm-jobs`, `/defi-jobs`, `/rust-jobs`, `/solana-jobs`, `/security-jobs`, `/junior-jobs`, `/entry-level-jobs`, `/dev-jobs`, `/engineer-jobs`, `/blockchain-jobs`, `?page=N`. Each row has an exact `datetime`. I crawled each tag until two consecutive pages were older than the cut-off, then opened every job detail page dated within 60 days (646 postings, 645 with readable text) and ran regexes on title + description. | 2026-12-21 | Regexes: `\bsolidity\b`, `\brust\b`, `\bsolana\b`, etc. (full list in section 3). "EVM family" = Solidity or Vyper or `\bevm\b` or Foundry or Hardhat or ERC-20/721/1155. |
| Employer ATS boards | Greenhouse `boards-api.greenhouse.io/v1/boards/<slug>/jobs?content=true`, Lever `api.lever.co/v0/postings/<slug>?mode=json` and `api.eu.lever.co` (Aave), Ashby `api.ashbyhq.com/posting-api/job-board/<slug>`, Recruitee `<slug>.recruitee.com/api/offers/` (Tether). I tried about 520 candidate slugs, then verified identity by reading titles (about 20 slug collisions with non-crypto companies were discarded, e.g. Safe = Safe Software, Cantina = a video-AI company, Tempo = hardware, Skip = robotics, Stable/Plasma/Relay/Gelato/Compound/Mantle...). **71 verified crypto employer boards, 2,349 live postings, 817 with engineering-type titles.** Posting dates are the ATS `publishedAt` / `first_published` / `createdAt` (can be stale if re-listed). | 2026-12-21 | Same regexes on title + description. "Engineering-type" = title matches engineer/developer/researcher/architect/security/protocol etc. and not sales/solutions/support/DevRel/marketing. |
| Ashby GraphQL (public job-board endpoint) | `POST https://jobs.ashbyhq.com/api/non-user-graphql?op=ApiJobBoardWithTeams` for boards whose posting API is disabled. Used for Chainlink Labs (titles only). It rate-limits (HTTP 429) quickly. | 2026-12-21 | titles only |
| cryptocurrencyjobs.co | `curl` on `/solidity/`, `/rust/`, `/solana/`, `/engineering/` | 2026-12-21 | headline count and the age label of the first 50 rows |
| cryptojobslist.com | `curl` and WebFetch return HTTP 403. A real browser (Playwright) loads `/solidity` but shows only the 10 latest jobs, no count. | 2026-12-21 | titles only |
| Upwork | `curl` blocked; a real browser loads `https://www.upwork.com/nx/search/jobs/?q=<query>&sort=recency` without login. I read the experience-level facets (their sum is the match count) and extracted 40 tiles (title, posted, rate, level, 260-char description, skill tags). | 2026-12-21 | queries: solidity (4 pages), rust, solana, smart contract |
| DefiLlama APIs | `api.llama.fi/v2/historicalChainTvl[/<chain>]`, `api.llama.fi/protocol/<slug>`, `stablecoins.llama.fi/stablecoincharts/all`, `stablecoins.llama.fi/stablecoins` | 2026-12-21 | monthly samples |
| News and docs | Pages opened with WebFetch are listed in section 5. | | |

### 1.2 Limits you should know about

1. **Tag totals on boards are archives, not live jobs.** web3.career says "3,164 Solidity Jobs in Dec 2026", but page 200 of that list is a 5-year-old posting, and only 24 of those rows are dated within the last 30 days. cryptocurrencyjobs.co says "804 Solidity jobs" but the first 50 rows have a median age of 315 days. Anyone who reads the headline number will overestimate current demand about 30-fold.
2. **Keyword hits are "mentions", not "requirements".** A posting that lists "Solidity, Rust, or Move" counts as a Solidity mention. I give strict counts (title or hands-on requirement) where I could.
3. **Coverage gaps.** Many core EVM employers have no readable public board: Lido, Euler, Pendle, Flashbots, Safe{Wallet}, Zellic, Cyfrin, Sherlock, Base (inside Coinbase's board), Circle (custom Phenom-style site `careers.circle.com`). Chainlink Labs is on Ashby but only titles were readable. `chain.link/careers`, `lido.fi/careers`, `safe.global/careers`, `euler.finance/careers`, `pendle.finance/careers` returned 404. Trail of Bits (6 open roles), Certora (4), Cantina (3) were read from their own pages.
4. **web3.career bias.** My 14-tag union may miss Solidity jobs that carry none of those tags. A check against the `blockchain-jobs` tag (141 extra postings within 60 days) found 0 additional Solidity or Rust mentions, so the union looks saturated for these keywords.
5. **Duplicates.** web3.career repeats postings (Keyrock appears 7 times in the Solidity set; 11 identical Upwork ads). I report both postings and distinct employers.
6. **Salary figures** below are only employer-published ones (ATS compensation fields, Upwork client ranges, cryptojobslist listing text). web3.career "estimated" salaries are marked with an estimate star and I did not use them.
7. **Projections** are labelled "PROJECTION". Everything else is a fact about postings or data as read on 2026-12-21.

---

## 2. Key findings

### F1. Live Solidity/EVM demand is real but small, and roughly the same size as Rust-in-crypto, not "many times larger"

Same-method comparison (last 30 days, web3.career union of 14 tag listings, n = 421 dated postings with description text):

| Measure | Solidity mention | EVM family | Rust mention | Solana mention | Rust AND Solana |
|---|---|---|---|---|---|
| web3.career, last 30 days (n=421) | **24** (5.7%) | 46 | **45** | 39 | **9** |
| web3.career, last 60 days (n=646) | 45 | 74 | 86 | 69 | 18 |
| 71 employer ATS boards, all live postings (n=2,349) | **39** | 84 (Solidity or EVM) | **127** | 50 | **11** |
| ... only engineering-type titles (n=817) | 30 | 54 | 101 | 26 | 10 |
| Upwork search match counts (sum of experience facets) | **144** (q=solidity), 152 (q="smart contract") | n/a | **61** (q=rust; includes the game "Rust") | **25** (q=solana) | n/a |

Reading:
- On web3.career, fresh Solidity postings are about 5-6 per week (24 in 30 days; 21 distinct employers). Rust is about 1.9x Solidity; EVM-family (Solidity/Vyper/EVM/Foundry/Hardhat/ERC-20...) is about equal to Rust. Rust AND Solana together is the smallest (9 in 30 days), about 0.4x of Solidity.
- In the ATS sample Rust is about 3.3x Solidity (127 vs 39), but that is driven by exchanges: OKX 13 Rust mentions, Kraken 23 (2 titled "Rust"), Tether 9, Binance 6, Blockchain.com 7. Only 7 ATS postings have "Rust" in the title: Blockchain.com, Bybit, Kraken x2, OKX, Polygon Labs, QuickNode. Solidity or smart-contract in the title: 4 (Uniswap Labs, ether.fi, Aave Labs, CertiK).
- Upwork is the one channel where Solidity clearly dominates: 144 vs 61 (Rust) vs 25 (Solana), about 5.8 : 2.4 : 1 against Solana. Much of that is low-quality or duplicated ads (F8).
- So the ratio the learner asked about is: **smart-contract-level work in Solidity has about 2.5-3.5x more postings than Rust-on-Solana contract work on boards and ATS, about 6x on Upwork; but generic Rust (exchanges, nodes, infra) is as large as or larger than Solidity.** Rust is not a niche; Rust-on-Solana is the niche.

Sources: web3.career tag pages (section 5.1), ATS endpoints (5.2), Upwork (5.4).

### F2. The market is smaller and weaker than in 2025; the "many Solidity jobs" impression comes from archive counts

- Tag totals (all-time archive): web3.career Solidity 3,164, Rust 3,478, Solana 3,531, Hardhat 491, "Smart Contract" 921. Dated within the last 30 days: solidity-jobs 24, smart-contract-jobs 9, hardhat-jobs 3, evm-jobs 1, rust-jobs 45, solana-jobs 48, ethereum-jobs 38, defi-jobs 62, security-jobs 53, junior-jobs 7, entry-level-jobs 21.
- cryptocurrencyjobs.co: headline totals Solidity 804, Rust 539, Solana 274; of the first 50 rows, only 1 Solidity, 2 Rust and 0 Solana rows are 30 days old or newer (median age 315, 147 and 378 days).
- Market context from third parties: CoinGecko (citing CoinDesk/Up Top) says job-board postings fell about 80% year over year in January 2026 (6.5 per day); FA Magazine (2026-05-07) says crypto postings were down 25% from November per the Blockchain Association; H1 2026 layoffs reported at Gemini, Crypto.com, Algorand, OP Labs, PIP Labs, Messari (CoinGecko).
- Activity is also lower on-chain: DeFi TVL (DefiLlama) went from $156.5B (mid-Sep 2025) and $115.1B (mid-Dec 2025) to $56.9B (mid-Dec 2026), about -51% in 12 months; Ethereum TVL $67.4B to $30.8B (-54%). The Block (2026-05-13) puts it at about $160 billion in October 2025 falling to about $83 billion. Solana TVL fell as much (-55%: $8.65B to $3.90B), so Solana is not a safe haven.
- Stablecoin supply (DefiLlama) is flat to down: $305.2B (2025-12-21), a peak of about $311B (May 2026), $279.1B (2026-12-21), -8.6% over 12 months. USDT $170.0B, USDC $69.3B.

Sources: 5.1, 5.5, CoinGecko hiring article, FA Magazine, The Block (5.6).

### F3. The big EVM protocol labs list almost no Solidity engineering jobs right now

Live ATS boards, 2026-12-21 (titles read, descriptions read where available):

| Employer | Open postings | Solidity/smart-contract engineering roles | Notes |
|---|---|---|---|
| Uniswap Labs | 6 | 1 | "Senior Smart Contract Engineer" |
| Aave Labs | 15 | 1 (+ "Protocol Security Researcher") | "Staff Smart Contract Engineer" (ATS date 2023-10-24, re-listed) |
| Morpho | 12 | 1 | "Senior Protocol Engineer" (2026-11-27) |
| Chainlink Labs | 20 | 0 | titles: Data Platform Engineer, SRE Connectivity, Software Engineer Data, Security Engineer Product Security, and 5 "Banking & Capital Markets" sales/product roles |
| OP Labs (Optimism) | 4 | 0 | PM, solutions, BD, sales engineer |
| Offchain Labs (Arbitrum) | 9 | 0 | Security Engineer, Offensive Security, SRE, TPM; rest finance/admin |
| Polygon Labs | 7 | 0 | "Senior Rust Engineer" (2026-11-27), Platform, AI Platform, FDE Payments |
| Coinbase (incl. Base) | 221 | 0 explicit | "Staff Blockchain Security Engineer" (2026-12-10) and product/TPM roles |
| Securitize | 9 | 0 | legal/finance/ops |
| Paxos | 26 | 0 Solidity | "Staff Software Engineer, Blockchain" (Go/Java/Rust; "8+ years") |
| Ondo Finance | 21 | 1 | "Blockchain Engineer" (2026-11-25) |
| ether.fi | 13 | 3 | Smart Contract Lead, Senior Blockchain Engineer, (Nonce) Blockchain Engineer |
| Rain | 46 | 2 | "Software Engineer - EVM" (2026-01-15), "Senior Blockchain Security Engineer" |
| Gauntlet | 6 | 0 pure (1 early-career with Solidity preferred) | |
| Eigen Labs, Symbiotic | 1 each | 0 | single "talent pool" / general-interest entries |

All 71 ATS boards together yield only **30 engineering-titled postings that mention Solidity** (39 including non-engineering titles), from 20 employers. Where they exist, these roles are senior and well paid (employer-posted): Uniswap Labs "$226K - $282K"; ether.fi Smart Contract Lead "$240K - $300K"; Rain Software Engineer - EVM "$200K - $280K"; Rain Senior Blockchain Security Engineer "$200K - $260K"; Paxos Staff SWE Blockchain "$240,000 - $274,950".

Sources: 5.2 (ATS), Ashby GraphQL for Chainlink Labs.

### F4. Who actually posts Solidity jobs: DeFi vault/lending teams, stablecoin/RWA companies, and TradFi (banks, DTCC, consultancies, staffing agencies)

web3.career, last 60 days, 45 Solidity-mentioning postings from **35 distinct employers**. Groups (my classification from employer names):
- Crypto-native product/protocol teams: ether.fi (4 postings), KOR Protocol, Fomo, Fun (2), PriorMarket, Ihsan, CoinList, Gauntlet, Veda, Rain, Alpaca (2), Circle, Zama, Mysten Labs, Animoca, Bitpanda, FalconX, BNB Chain.
- TradFi, consultancies and staffing: BNY, Citi, FTI Consulting, eClerx, Piper Companies, Versana, Delta System & Software (2), Augmented, Plexus Resource Solutions, Archer, Gazelle Global (recruiter for "a global financial services organisation"), UBK Labs.
- Quant/market-making interns: Keyrock (7 postings, Solidity is "nice to have").
- That is roughly one quarter of postings from banks/consultancies/staffing firms (12 of 45 in my reading), a clear change from 2023-era protocol-only demand.

Direct TradFi evidence:
- Goldman Sachs (cryptojobslist, listed 2026-12-19, VP-level digital-assets tokenization engineering role): "preferably spanning Canton/Daml and EVM technologies such as Solidity and Rust". https://cryptojobslist.com/jobs/gbm-public-dept-new-york-vice-new-york-ny-united-states-at-goldman-sachs
- BNY (2026-11-24) and Archer (2026-11-28), same text: "Strong proficiency in Solidity and the EVM, including storage, delegatecall, proxies, signatures, gas behavior, and transaction lifecycle." https://web3.career/blockchain-security-engineer-smart-contract-bny/156461 and https://web3.career/blockchain-security-engineer-smart-contract-archer/156563
- Citi (2026-11-20): "Perform manual and automated source code reviews of smart contracts written in Solidity, Rust, Go, or Vyper" https://web3.career/senior-offensive-security-pentester-crypto-and-digital-assets-senior-vice-president-citi/156402
- DTCC (2026-12-08), note it is Rust, not Solidity: "the Rust Smart Contract Engineer will design, develop and maintain production-grade smart contracts for the Stellar blockchain using the Soroban framework and for Solana"; "4+ years of professional software engineering experience"; "2+ years of hands-on Rust development experience". https://web3.career/software-engineer-smart-contracts-digital-assets-thedepositorytrust-amp-clearingcorporation-dtcc/156726
- Morgan Stanley (Yahoo Finance, February 2026): "proficiency in four distinct blockchains, including Ethereum, Polygon, Hyperledger, and Canton". https://finance.yahoo.com/news/morgan-stanley-seeks-crypto-talent-142159694.html
- FA Magazine (2026-05-07): bank crypto jobs need "some traditional finance, or 'tradfi,' already in the mix"; the article is about bank crypto hiring in general, not Solidity specifically. https://www.fa-mag.com/news/wall-street-firms-post-dozens-of-crypto-jobs--with-a-catch-86917.html

### F5. What a typical Solidity posting asks for (60-day web3.career set n=45; 39 ATS postings; table in section 3)

Core pattern in the better postings (CoinList, Gazelle, PriorMarket, Rain, KOR, ether.fi, Uniswap, Morpho, Ondo):
- Solidity itself plus "EVM from the inside" (storage layout, gas, calldata vs memory, ABI encoding).
- Foundry first (22% of postings, vs Hardhat 9%); fuzzing and invariant tests; external audits; upgrade patterns; access control; oracles; multisig/timelock operations.
- Domain: lending/vaults (Morpho, ether.fi, Gauntlet), tokenised securities and permissioned tokens (Gazelle: ERC-3643 and ERC-1400; CoinList: adapters for Ondo/Centrifuge), stablecoin payments (KOR, Rain, Ihsan), intents/solvers (Fomo).
- Rust appears as a co-skill in 58% of Solidity-mentioning web3.career postings (54% of ATS ones), usually as an alternative ("Solidity, Rust, or Move"; "Solidity or Rust") or for Solana/Stellar work; Rust client tooling (reth/revm/alloy) appears in only 1 of 45.
- Backend/ops skills are part of the job: TypeScript/JavaScript 29% (ATS 41%), Go 24%, signing and monitoring, "indexers, solvers, keepers".

### F6. Seniority: very few real junior Solidity slots; juniors are asked for backend/data plus "blockchain fundamentals"

Measured on the first union (506 postings dated within 60 days, 296 with engineering-type titles; titles classed by words):
- All engineering-titled postings: 54% senior/staff/lead/principal/architect, 39% unspecified, 8% junior/intern/entry.
- Solidity-mentioning engineering-titled postings (n=39): 41% senior+, 38% unspecified, 21% junior/intern/entry. But **none of the junior/intern-titled ones requires writing production Solidity** (7 by a strict title match: 6 Keyrock intern roles, which ask only for "Ability to read Solidity, contract interfaces and event logs", and Gauntlet's early-career role, which lists Solidity among several acceptable blockchain backgrounds). Zero posting in the 60-day set is an entry-level job where Solidity is a hard requirement.
- Minimum years stated (heuristic regex, n=45 Solidity-mentioning): no minimum 24; at most 2 years 3; 3-4 years 8; 5+ years 10. Among those that state one, 48% say 5+.
- Verbatim examples: Uniswap Labs "4+ years of experience building and releasing production grade Solidity contracts" (https://jobs.ashbyhq.com/uniswap/9a047e27-54dd-44df-9c0c-4ca6bc2d57bf); Ondo "5+ years of software engineering experience. 3+ years in blockchain engineering" (https://job-boards.greenhouse.io/ondofinance/jobs/4521614009); Morpho "5+ years designing and building complex software systems" and "2+ years of smart contract development on contracts securing significant TVL" (https://jobs.ashbyhq.com/morpho/4d0d5b42-caca-47cc-8131-12cccd5691a5); CoinList "over 7 years of professional working experience, including at least 2 years of writing Solidity that reached production" (https://web3.career/senior-smart-contract-engineer-coinlist/155815); Gazelle "3+ years of production Solidity development experience" (https://web3.career/senior-solidity-developer-blockchain-tokenisation-gazelleglobal/156906); Rain "2–10+ years of engineering experience; compensation will be calibrated accordingly" (https://jobs.ashbyhq.com/rain/2e5bcf13-fadd-4b4f-a079-1535b9615aa5).
- What juniors are asked for:
  - Gauntlet Software Engineer (Early Career), 2026-12-17: "Hands-on experience with blockchain infrastructure, smart contracts, Solidity, the EVM, or non-EVM ecosystems such as Solana"; "Meaningful open-source contributions, hackathon projects, published research" (https://jobs.lever.co/gauntlet/2e8b0930-3890-444d-8bce-ff30228f9565).
  - Circle Software Engineer II, Blockchain (2026-11-23): "0-4+ years of backend software development experience, ideally using Golang"; preferred: "Experience with Solidity, Rust, or Move for smart contract or blockchain development. Experience using AI tools for coding, testing, and troubleshooting." (https://web3.career/software-engineer-ii-blockchain-circle/156450).
  - CoW DAO Junior Software/Data Engineer (2026-12-18): Python, SQL, dbt, ClickHouse; "Rust services and Kubernetes (you will read more than you write at first, with room to grow)"; "AI-native, engineering-rigorous" (https://web3.career/junior-software-data-engineer-cowdao/156976).
  - Keyrock DeFi Quant intern (2026-12-08): "Ability to read Solidity, contract interfaces and event logs. Exposure to Rust or another systems programming language." (https://web3.career/defi-quant-trader-intern-digital-assets-market-making-brussels-keyrock/156758).
  - Certora Senior Formal Verification Researcher (feed dated 2026-02-17): "Outstanding junior candidates will also be considered." (https://careers.certora.com/jobs/7247534-senior-formal-verification-researcher-est-to-gmt-4).
- Supply side: Solidity Developer Survey 2025 (published 2026-04-15, 1,095 respondents): "Half of all respondents have two years or less of Solidity experience." Upwork q=solidity facets: Entry 7, Intermediate 48, Expert 89 (5% / 33% / 62%). Many beginners compete for few junior slots.

### F7. Tooling: Foundry is the default; Hardhat is common in tutorials/legacy, viem is rising; Yul and Vyper are not hiring requirements

- Solidity Developer Survey 2025: Foundry is the most used primary framework at 57% (51% in 2024); Hardhat 33% combined (v3 18%, v2 15%); ethers.js 70%, viem 39%, wagmi 33%. https://www.soliditylang.org/blog/2026/04/15/solidity-developer-survey-2025-results/
- Postings: Foundry/forge in 10 of 45 web3.career postings (22%) and 8 of 39 ATS postings (21%); Hardhat 4 (9%) and 2 (5%). Typical phrasing: Gazelle "Strong experience with Foundry or Hardhat"; CoinList "Foundry (preferred) or Hardhat, fork tests, fuzzing and invariants"; KOR "You will work in Solidity with Hardhat or Foundry, connect contracts to backend services through Ethers or Web3"; Rain EVM "Experience with development frameworks such as Hardhat or Foundry".
- Yul/assembly: 0 of 45 web3.career postings and 1 of 39 ATS postings (Superstate, 2024-11-12: "Solidity or Yul Foundry"). Vyper: 1 of 45 (Citi list "Solidity, Rust, Go, or Vyper"). Truffle: 1 ATS posting (stale).

### F8. Upwork: plenty of volume, thin quality; a minority of ads are real contract-development jobs

I read the 40 newest results for q=solidity (4 pages, 2026-12-21; tile text and skill tags). Classification (mine):
- 11 listings are concrete Solidity/EVM build jobs (10 distinct texts; one ad is posted twice).
- 7 are vague "blockchain expert / CTO / lead / architect" ads (two are the same L1-Rust company).
- 12 are near-identical templated ads ("We are looking for an experienced Web3/Blockchain Engineer to help us build decentralized applications and smart contracts. You should have hands-on experience with Ethereum or other EVM-compatible chains, Solidity, and Web3 tools.") with unrelated skill tags (AutoCAD, C++, Creative Writing, PHP). Spam-like.
- 10 are other web3 work (frontend, backend in Python/Rust, Solana Anchor, ZK prototype, forensics, a non-job "cash out SOL" request).

The 11 concrete ones (rates are client-posted hourly ranges; fixed price where stated):

| # | Title | Rate / level | What they ask for |
|---|---|---|---|
| 1 | Looking for Blockchain Engineers | $70-90/h | RWA tokenization platform, 3 senior engineers |
| 2 | Lead Blockchain Engineer (syndicated loan platform) | $91-117/h, Expert | blockchain and digital-asset integrations; Solidity, Golang, Node.js |
| 3 | Senior Solidity / Protocol Engineer - DeFi Liquidation Auction Protocol | $80-120/h, Expert | Hardhat, DeFi, cryptography |
| 4 | Web3 Automated Sniper Bot Prototype | fixed price, Intermediate | browser extension, AES-256-GCM key encryption, pre-execution simulation; Solidity, React, Next.js |
| 5 | Lead Blockchain Engineer (RWA tokenization) | $90-120/h (labelled "Entry Level") | smart contracts, tokenization infra; Solidity, Golang, Rust |
| 6 | Blockchain Developer Specialist | fixed price (labelled "Entry Level") | "a senior Solidity engineer to build out the core contracts for a payments product launching on an L2 ... batch payout logic, balance handling, and disclosure controls" |
| 7 | Blockchain Development Talent | $60-110/h, Expert | same text as 6 |
| 8 | Core web3 developer | $50-90/h, Expert | "privacy-focused stablecoin payment protocol and need a senior Solidity engineer to ship our Phase 1 MVP ... If you've shipped production EVM contracts" |
| 9 | Blockchain Developer for Multi-Chain DeFi Protocol | $60-100/h, Expert | in-game assets as collateral for loans, an EVM-compatible architecture |
| 10 | Blockchain & Full Stack Developer | $40-60/h, Intermediate | NFT minting and staking platform; Solidity, React, Web3 |
| 11 | Senior Smart Contract Developer | $40-60/h, Expert | design, deploy and maintain contracts; Solidity, Ethereum, Node.js |

Other visible items: "Senior Solana Rust / Anchor Engineer" (fixed price, Expert: "production SPL token vesting, locked-governance staking, and secondary OTC allocation protocol on Solana"); "Blockchain Lead (Rust / L1) Europe" $76-102/h and "Lead Blockchain Architect (Rust / L1)" $73-97/h (same company, tags include Solidity/Vyper/Golang); "Cryptographic engineer: building blockchain prototype" (fixed, ZK circuits for MACI-style voting, Rust/TypeScript); "Fullstack Developer (Web3 / Finance)" $12-20/h whose client says its take-home must be done "without AI tools".

What clients ask for: finished MVP contracts for payments/stablecoin/RWA products, DeFi (liquidations, lending against game assets), NFT/staking; plus off-chain code (Node, Go, React); they price senior work at roughly $40-120/h, templated spam at $12-59/h. The "Entry Level" label is not reliable (senior RWA and payments jobs carry it). Foundry is not named in any of the 40 snippets or tags I extracted; Hardhat appears once. Direct URLs I could capture before the page changed: https://www.upwork.com/jobs/Web-developer_~022134506648397228164/ and https://www.upwork.com/jobs/Fullstack-Developer-Web3-Finance_~022134606035338274312/. Search pages: https://www.upwork.com/nx/search/jobs/?q=solidity&sort=recency&page=1 to page=4 (contents change daily).

### F9. Security and audit work: demand is concentrated in in-house security roles; the audit-contest and audit-boutique market is contracting and automating

Facts:
- Share of Solidity-mentioning postings with a security/audit-type title: web3.career 60 days 7 of 45 (16%); 30 days 5 of 24 (21%); ATS 10 of 39 (26%), 10 of 30 engineering-titled (33%). Examples: Alpaca "Digital Assets Security Engineer"; Rain "Senior Blockchain Security Engineer"; Archer/BNY "Blockchain Security Engineer (Smart Contract)"; Citi "Senior Offensive Security Pentester Crypto and Digital Assets"; Mysten Labs "Security Engineer".
- Rain Senior Blockchain Security Engineer (2026-11-17) asks to "Review smart contract changes and upgrades before they ship, across Solidity (EVM), Rust (Solana), and Soroban (Stellar)", "triage findings from audits, our AI red team, and our bug bounty", and to "Build the tools that make this repeatable: fuzzing and invariant tests" and wants "Formal verification or contract static analysis (Certora, Halmos, Slither, or similar)". https://jobs.ashbyhq.com/rain/aa39ee38-a16f-4538-9137-fa517c66fd6b
- Audit firms hire little: Trail of Bits shows 6 open roles (3 Application Security, 1 Research & Engineering, 2 go-to-market) at https://trailofbits.com/careers/; Certora's feed has 4 roles, only 1 technical (formal verification researcher); OpenZeppelin has 9 postings (1 "Blockchain Security Researcher" with a 2021 first-published date, "Senior Protocol Engineer - Midnight" and "Solutions Architect Lead, Open Source" both dated 2026-12-16, and sales roles); CertiK's Solidity-related postings are dated 2025.
- Cantina's careers page now sells AI security products (banner "Introducing open weights model Apex Flash-1"; "We build, and ship, with agents") and lists 3 roles: "Forward Deployed Security Engineer (Apex)", "Staff Product Security Engineer", "Technical Product Marketing Manager". https://www.cantina.security/careers
- Code4rena announced on 2026-05-13 that it is winding down; Immunefi takes over its bounty customers and researchers. The Block gives no stated reason. https://www.theblock.co/news/regulation/2026-05-13-immufefi-absorb-code4rena-bug-bounty-customers-shutdown-decision-401179
- AI is entering the work: Paradigm/OpenAI EVMbench (2026-02-18): "top models were only able to exploit less than 20% of the critical, fund-draining Code4rena bugs"; "Today, GPT-5.3-Codex exploits over 70%." https://www.paradigm.xyz/2026/02/evmbench
- Losses: Hacken Q3 2026 (via Cointelegraph): $1.18 billion across 107 incidents; 77% (about $906 million) from suppliers, developer tools, unapplied patches and other components outside standard audit scope; smart-contract exploits $228 million across 71 incidents. https://cointelegraph.com/news/bitget-liquid-exploits-push-crypto-hacks-near-12b-q3 . CryptoRank (via Yellow, through late September): $2.2 billion across 288 attacks in 2026; the same article says smart-contract exploits were a falling share of total losses and cites DefiLlama: protocols with formal verification and at least two audits had about 70% fewer successful exploits per dollar of TVL. https://yellow.com/news/crypto-hacks-up-defi-exploits-down

### F10. Stablecoins and tokenization: the best-supported growth area for Solidity jobs, though supply growth stalled in 2026

- GENIUS Act: the OCC issued its final rule on 2026-10-21; the law takes effect on 2027-01-18 (Decrypt). The rule covers bank subsidiaries, federally approved nonbank issuers, some state-qualified issuers and foreign issuers; AML/BSA rules come in a separate rulemaking. https://decrypt.co/381502/occ-finalizes-genius-act-stablecoin-rules-ahead-of-january-deadline
- Hiring weight (Tiger Research via CoinGecko, H1 2026, 2,932 active postings): stablecoins/payments 392 postings (13.4%; Tether 224, Ripple 104) vs centralized exchanges 904 (30.8%). https://www.coingecko.com/learn/crypto-hiring-trends-h1-2026
- In my Solidity-mentioning sets, "stablecoin" appears in 31% (web3.career) / 21% (ATS), and "RWA/tokeniz*" in 38% / 26%. Gazelle: "Implement permissioned token standards, including ERC-3643 and ERC-1400."; CoinList: build "smart contracts to integrate with different asset providers (Ondo, Centrifuge, etc.)"; Ondo: "global leader in tokenized treasuries, tokenized stocks and ETFs".
- Tokenized RWA on-chain value: about $33.5 billion as of 2026-07-08 (rwa.xyz figure as reported by CryptoBriefing and republished on KuCoin; not independently verified). https://www.kucoin.com/news/flash/tokenized-real-world-assets-surpass-33-5-billion-in-on-chain-value
- Caveat: stablecoin supply is 8.6% lower than a year ago (F2), and DefiLlama's own RWA TVL category is only $2.2B (a narrower definition).

### F11. Account abstraction, intents, restaking, L2s and AI agents: standards are real, but they show up in few postings; restaking and L2 headcount are shrinking

| Trend | Evidence on adoption | Evidence in postings (45 web3.career / 39 ATS Solidity-mentioning) |
|---|---|---|
| Account abstraction / EIP-7702 smart wallets | Spark Money (single vendor, unverified): by September 2026 "over 27 million delegated accounts", "more than 7 million set-code transactions", "nearly 7,000 unique delegate contracts"; "Most production wallets now use EIP-7702 delegations pointing to ERC-4337-compatible implementations." arXiv 2512.12174 (Dec 2025): "2–3 million delegations per day" and delegations are "extreme centralization" of delegate contracts | 3 of 45 and 1 of 39 (CoinList lists "Account abstraction (ERC-4337): smart accounts, paymasters, bundlers"; KOR: "Exposure to account abstraction, intents, or agent identity standards") |
| Intents / cross-chain | ERC-7683 is still "Draft" (created 2024-04-11) | intents/solvers 4 of 45 (Fomo "solver and intent-based routing"); cross-chain/bridge/messaging 20 of 45 and 11 of 39 (Gazelle "Develop cross-chain messaging solutions") |
| Restaking | EigenCloud TVL $12.95B (2025-12-15) to $2.92B (2026-12-15), -77% (DefiLlama) | 0 of 45; Eigen Labs board has 1 general-interest entry; Symbiotic 1 |
| L2 / rollups | TVL mid-Dec 2025 to mid-Dec 2026: Base $4.37B to $3.71B (-15%), Arbitrum $2.90B to $1.04B (-64%), Polygon $1.17B to $0.60B (-49%), OP Mainnet $0.29B to $0.35B; OP Labs among H1 2026 layoffs (CoinGecko) | L2 words appear in 29% of postings but mostly as deployment targets (Base for PriorMarket/Ihsan, Avalanche for Gazelle); L2 employers (OP Labs, Offchain Labs, Polygon Labs) list zero Solidity roles; their engineering hiring is Rust/Go/infra |
| Lending / vaults / curators | Morpho Blue TVL $5.65B to $8.23B (+46%) while Aave V3 $31.3B to $12.1B (-62%) and Lido $27.0B to $13.4B (-51%) | lending/liquidation 27% (web3.career) and 36% (ATS); vault/ERC-4626 20% and 23%; Morpho, ether.fi, Gauntlet, Veda hire for it |
| AI agents with wallets | x402: Polygon docs "x402 is live", Polygon agentic wallets "give it a smart session on an agentic wallet"; ERC-8004 "Trustless Agents" is Draft (created 2025-08-13) with identity, reputation, validation registries | explicit mentions are rare: Rain describes itself as a stablecoin platform for "developers, and AI agents"; KOR "agent identity standards". Far more common: postings that expect engineers to use AI tools (see below) |

Postings that expect daily AI-tool use: 7 distinct Solidity-mentioning postings (16%): Gauntlet ("Use LLMs, agents and modern engineering tools effectively"), Circle ("Experience using AI tools for coding, testing, and troubleshooting"), CoinList ("You're AI-fluent"), Global Settlement Network ("Daily use of AI coding tools (Claude Code, Cursor, or similar)"), ether.fi x2 ("You use AI tools heavily and reliably to review code, investigate issues, and automate operational work"), Veda. CoinGecko (citing CryptoJobsList) reports the share of all crypto postings mentioning AI skills rose from 23% (early 2025) to 53.1% (March 2026). Solidity survey: 88% of respondents use AI tools at least monthly, 58% daily.

### F12. Chain-level picture for the learner: Solana is not stronger on demand evidence in 2026

- Developer-share claims that Solana overtook Ethereum are from 2024 data (Electric Capital figures quoted by KuCoin/Phemex news items: Solana 22% vs Ethereum 16% of new developers). I could not open a 2026 Electric Capital report.
- Postings measured today: Solana mention 39 vs Solidity mention 24 in 30 days on web3.career (but only 9 of the 39 are Rust AND Solana, and 13 of the 45 Solidity postings also mention Solana), and 50 vs 39 in ATS (11 Rust AND Solana). Upwork: 25 Solana vs 144 Solidity.
- TradFi uses both: DTCC hires Rust smart-contract engineers for Stellar Soroban and Solana; Goldman and BNY ask for Solidity/EVM; Rain's security role spans Solidity, Rust (Solana) and Soroban.

---

## 3. Skill-frequency table

Denominators: **W** = web3.career Solidity-mentioning postings dated within 60 days (n=45, 35 employers, dates 2026-10-22 to 2026-12-19). **A** = Solidity-mentioning postings on the 71 verified ATS boards (n=39; includes 4 stale CertiK/OpenZeppelin/Superstate/Aave entries). Counts are keyword hits in title + description; "share" is of that denominator. Regexes are in the working notes (scratchpad `sol/`), the main ones are reproduced in the Share column footnotes below the table.

| Skill | W count (share) | A count (share) | Sample quotes (straight quotes, verbatim) and URLs |
|---|---|---|---|
| Foundry / forge | 10 (22%) | 8 (21%) | "Foundry (preferred) or Hardhat, fork tests, fuzzing and invariants" - CoinList https://web3.career/senior-smart-contract-engineer-coinlist/155815 ; "Fluent with Foundry, fuzzing and invariant testing, transaction simulation" - Rain https://web3.career/senior-blockchain-security-engineer-rain/156304 ; "Experience with development tools like Foundry and Hardhat" - ether.fi https://jobs.ashbyhq.com/ether.fi/135a1e14-242b-4100-9903-68e1d70d6368 |
| Hardhat | 4 (9%) | 2 (5%) | "Strong experience with Foundry or Hardhat." - Gazelle https://web3.career/senior-solidity-developer-blockchain-tokenisation-gazelleglobal/156906 ; "Experience with development frameworks such as Hardhat or Foundry" - Rain https://jobs.ashbyhq.com/rain/2e5bcf13-fadd-4b4f-a079-1535b9615aa5 |
| Yul / assembly | 0 | 1 (3%) | "Solidity or Yul Foundry" - Superstate (2024) https://jobs.lever.co/superstate/381b3714-9e17-4190-973c-20f01bfadbb9 |
| Gas optimization / gas mechanics | 7 (16%) | 3 (8%) | "Strong understanding of EVM architecture and gas optimisation." - Gazelle (URL above); "Storage layout and packing, gas mechanics, memory versus calldata versus storage, ABI encoding" - CoinList (URL above); "optimized for gas consumption" - ether.fi (URL above) |
| Upgradeable proxies (UUPS / transparent / diamond / delegatecall) | 9 (20%) | 2 (5%) | "Strong proficiency in Solidity and the EVM, including storage, delegatecall, proxies, signatures, gas behavior" - BNY https://web3.career/blockchain-security-engineer-smart-contract-bny/156461 ; "Familiarity with upgradeable contract patterns and proxy architectures" - Rain EVM (URL above); "Proxies and upgradeability, role-based access control" - CoinList. UUPS, transparent and diamond are never named. |
| ERC-4337 / EIP-7702 / account abstraction | 3 (7%) | 1 (3%) | "Account abstraction (ERC-4337): smart accounts, paymasters, bundlers" - CoinList (URL above); "Exposure to account abstraction, intents, or agent identity standards" - KOR https://web3.career/senior-smart-contract-engineer-kor-protocol/156733 |
| ERC-20 / 721 / 1155 | 5 (11%) | 2 (5%) | "ERC-20, ERC-721, ERC-1155, stablecoins, multisig" - Archer https://web3.career/blockchain-security-engineer-smart-contract-archer/156563 ; "Strong knowledge of ERC-20 and relevant token extensions" - Ihsan https://web3.career/senior-smart-contract-engineer-ihsan-gold-token-ihsan/155626 |
| ERC-4626 / vaults | 9 (20%) | 9 (23%) | "DeFi protocol depth: lending, AMMs, vaults (ERC-4626), staking and reward accounting" - CoinList; "Nonce is the team behind ether.fi's DeFi yield vaults" - https://jobs.ashbyhq.com/ether.fi/ea61396e-dd07-42a5-9173-8b58ba5bb9ec |
| Permissioned / RWA standards (ERC-3643, ERC-1400) | 3 (7%) | 1 (3%) | "Implement permissioned token standards, including ERC-3643 and ERC-1400." - Gazelle (URL above) |
| Permit / EIP-712 / signature replay | 5 (11%) | 0 | "signature verification and replay protection (EIP-712)" - CoinList; "permit and approval abuse, rounding, griefing" - PriorMarket https://web3.career/staff-protocol-engineer-smart-contracts-priormarket/156416 ; "Implement an EIP-712 voucher schema counterparties can sign" - Alpaca https://web3.career/senior-software-engineer-onchain-architect-multimodal-clearing-alpaca/156652 |
| Oracles | 15 (33%) | 8 (21%) | "oracle or price-manipulation defenses" - CoinList; "Research and design lending mechanisms, liquidation systems and oracle integrations from first principles" - Morpho (URL above) |
| AMM / DEX math | 11 (24%) | 11 (28%) | "Experience implementing complex math in Solidity" (nice to have) - Uniswap Labs (URL above); "Strong grasp of DeFi primitives: AMMs, aggregators, MEV" - Fomo https://web3.career/staff-protocol-engineer-fomo/156222 |
| Lending / liquidation | 12 (27%) | 14 (36%) | "Write prototypes and production Solidity, and take contracts through the audit cycle" - Morpho (URL above); "DeFi liquidation auction protocol" - Upwork job #3 |
| Perps / derivatives | 1 (2%) | 2 (5%) | no Solidity posting asks for perp math; perps appear in exchange Rust jobs (OKX "order book design, margin systems, liquidation and ADL") |
| Cross-chain messaging / bridges | 20 (44%) | 11 (28%) | "Develop cross-chain messaging solutions." - Gazelle; "novel DeFi interoperability and bridging solutions" - Ondo https://job-boards.greenhouse.io/ondofinance/jobs/4521614009 ; "Strong understanding of upgrade patterns, access control, oracle and risks, cross-chain messaging" - ether.fi https://jobs.ashbyhq.com/ether.fi/1de21faf-5280-4565-9d81-eb8d21f0e0a3 |
| Intents / solvers (ERC-7683) | 4 (9%) | 2 (5%) | "building cross-chain execution, including solver and intent-based routing" - Fomo (URL above) |
| L2 / rollup specifics | 13 (29%) | 11 (28%) | "It's Solidity, built with Foundry and OpenZeppelin ... escrow contract on Base" - PriorMarket; "Deploy and manage smart contracts across Avalanche C-Chain and Avalanche L1 networks" - Gazelle |
| Audits (working with auditors, own audits) | 18 (40%) | 12 (31%) | "Work with external auditors from scoping through fix verification" - ether.fi; "reviewed by external auditors, deployed, and holding user funds" - CoinList |
| Fuzzing / invariant tests | 12 (27%) | 5 (13%) | "Keep its invariants true and proven: the escrow always holds at least what's locked plus what's claimable" - PriorMarket; "fuzzing and invariant tests" - Rain/CoinList |
| Echidna / Medusa | 3 (7%) | 2 (5%) | "Experience with security testing tools such as Slither, Echidna or Mythril." - Gazelle; "Smart contract security review experience (Solidity or Rust) with tools such as Foundry, Slither, or Echidna" - Alpaca https://web3.career/digital-assets-security-engineer-alpaca/156591 |
| Slither / Mythril / Aderyn | 5 (11%) | 2 (5%) | same as above; Citi "Familiarity with security tools such as Slither, Mythril, Burp Suite Proxy" |
| Formal verification (Certora, Halmos, Kontrol) | 7 (16%) | 6 (15%) | "Formal verification or contract static analysis (Certora, Halmos, Slither, or similar)" - Rain (URL above); "Familiarity with security tooling like Foundry, Slither, Echidna, or formal verification" - Fomo |
| Vyper | 1 (2%) | 0 | "smart contracts written in Solidity, Rust, Go, or Vyper" - Citi |
| viem / ethers / web3.js / wagmi | 3 (7%) | 2 (5%) | "connect contracts to backend services through Ethers or Web3" - KOR; "Familiarity with blockchain libraries (ethers.js / viem / web3.js)" - Animoca https://web3.career/senior-software-engineer-animocabrands/156569 |
| TypeScript / JavaScript / Node | 13 (29%) | 16 (41%) | "Python and/or TypeScript experience preferred (for building tooling and automation)" - Ondo; "Core technologies: Solidity, TypeScript, EVM Base, Go, PostgreSQL, React Native, Rust" - Ihsan |
| Rust (any mention) | 26 (58%) | 21 (54%) | "Experience with Solidity, Rust, or Move for smart contract or blockchain development." - Circle (URL above); "Rust or Go experience, or familiarity with client internals (geth, reth)" - Fomo |
| alloy / reth / revm / geth | 1 (2%) | 0 | Fomo (above). Rust-client demand is in Rust-titled jobs instead (Circle Arc, Tempo, Base, Matter Labs; see `evm_2026.md`) |
| Solana / Anchor co-skill | 13 (29%) | 12 (31%) | "Deep understanding of the EVM, with production experience writing and shipping smart contracts in Solidity" next to "Experience with Solana or other non-EVM chains" - Fomo; "Hands-on experience with ... non-EVM ecosystems such as Solana" - Gauntlet |
| Go | 11 (24%) | 7 (18%) | "Strong programming ... Go, Java, Rust, C++" - Paxos; Rain/Ihsan list Go |
| OpenZeppelin | 2 (4%) | 2 (5%) | "Experience with OpenZeppelin libraries and smart contract upgrade patterns." - Gazelle |
| MEV / front-running | 9 (20%) | 7 (18%) | "You ask what a flash loan, an MEV bot, or a malicious token does to your code" - CoinList |
| Multisig / timelock / key management | 16 (36%) | 6 (15%) | "multisig structure, signer workflows, calldata and transaction hash verification, and timelock usage" - ether.fi Senior Blockchain Engineer (URL above) |
| Stablecoin | 14 (31%) | 8 (21%) | "stablecoin settlement" - KOR; "privacy-focused stablecoin payment protocol" - Upwork #8 |
| RWA / tokenization | 17 (38%) | 10 (26%) | "Experience with tokenised securities, real-world assets (RWA) or permissioned token standards." - Gazelle |
| AI-tool use expected (strict reading) | 7 distinct postings (16%) | not counted (regex hits boilerplate) | see F11 for quotes and URLs |

Regex notes: Foundry = `\bfoundry\b|\bforge\b`; proxies = `upgradeab|\bproxy\b|\bproxies\b|\buups\b|diamond (pattern|standard)|eip-?2535|delegatecall`; AA = `account abstraction|erc-?4337|eip-?4337|\b4337\b|eip-?7702|\b7702\b|paymaster|bundler|smart account`; formal verification = `formal verification|certora|halmos|kontrol|formal methods`. "Audits" is the broadest and includes "audit cycle", "auditors", "contract audits".

Cross-check on seniority of the same sample (F6) and on security share (F9).

---

## 4. Implications for the course (ranked by strength of evidence)

The course is a Rust course. Rust is the second language in 54-58% of Solidity-mentioning postings and the main language in exchange/node/infra jobs, so the course helps both targets. It cannot teach Solidity by itself; the learner said they want Foundry + Hardhat, and the evidence supports that choice (Foundry first, Hardhat second). Items below are Rust problem ideas that exercise the same ideas Solidity postings ask for. "Evidence" refers to findings above.

Ranked topics:

1. **Fixed-point DeFi math and invariants in Rust** (WAD/RAY mulDiv with explicit rounding direction, constant-product swap with fee, lending utilization curve, health factor and liquidation threshold, ERC-4626 share/asset conversion and donation/inflation attack; then write the invariants as `proptest` properties and run them against a reference model). Evidence: lending/liquidation 27-36% and AMM 24-28% of postings, invariants/fuzzing 13-27%, Uniswap "complex math in Solidity", Morpho liquidations and oracles, PriorMarket escrow invariant. Mirrors Foundry fuzz/invariant tests in Rust.
2. **Mini-EVM and EVM data-layout toolbox in Rust** (stack machine with opcode gas table; storage-slot packing calculator; ABI encode/decode of calldata and logs; function-selector dispatcher; keccak-based mapping slot derivation). Evidence: CoinList "storage layout and packing, gas mechanics, memory versus calldata versus storage, ABI encoding"; BNY/Archer "storage, delegatecall, proxies, signatures, gas behavior"; Gazelle "gas optimisation". Ties directly to reading Foundry traces.
3. **Upgradeability and access-control state machines** (EIP-1967 slot reader, storage-layout collision detector between two contract versions, UUPS upgrade-authorization model, role/timelock/multisig execution queue with delay and replay protection). Evidence: proxies 20% (W), multisig/timelock 36% (W), ether.fi "multisig structure, signer workflows, calldata and transaction hash verification, and timelock usage", Rain "who can upgrade, pause, or move what".
4. **Signatures and typed data** (EIP-712 domain separator and struct hash, permit nonce/deadline replay protection, secp256k1 recovery, EIP-7702 authorization tuple (type 0x04) decode, ERC-4337 UserOperation hash). Evidence: EIP-712 11% (W) and Alpaca "EIP-712 voucher schema"; AA only 7% so keep it small. (Level 08 already has 7702 items.)
5. **Tokenized-securities and stablecoin rules** (ERC-3643-style permissioned transfer with identity registry and compliance checks; ERC-1400 partitions; mint/burn with a reserve invariant (supply never exceeds allocated gold, as in the Ihsan gold token); issuer role separation; GENIUS-style redemption and reserve checks in a ledger). Evidence: RWA 26-38% and stablecoin 21-31% of postings; GENIUS Act effective 2027-01-18. Already partly in level 03/04 (0231, 0233, 0339); extend with property tests.
6. **Security review drills** (find the bug in a short Rust model of a vulnerable contract: reentrancy via call-before-effect, rounding in the wrong direction, oracle spot-price manipulation, signature replay, unchecked external call result; "audit finding writer" exercise: severity, exploit path, fix). Evidence: security-titled postings 16-33%; 40% mention audits; Rain's tasks (triage findings, fuzzing and invariants, simulate upgrades before signing).
7. **Cross-chain message and intent settlement** (Merkle-proof inclusion of a message, nonce/replay protection, rate-limit bucket like CCIP, ERC-7683 order resolution and solver fill check). Evidence: cross-chain 28-44% of postings, intents 5-9% (low but standard still Draft). Keep to 2 problems.
8. **Off-chain EVM companions in Rust** (alloy provider + `sol!` ABI bindings, event indexer with reorg handling, revm fork simulation of a transaction before signing, a keeper/relayer loop). Evidence: Fomo "execution bots, relayers, solvers, keepers, or indexers"; Alpaca "Authored services next to contracts (indexers, signers, solvers)"; Circle/Base/Tempo Rust client roles. Only 1 of 45 Solidity postings names alloy/reth/revm, so this is for the Rust-EVM path rather than for Solidity jobs.
9. **Solidity-side practice outside the Rust crate** (not Rust, but the evidence is strong): a Foundry track (unit, fuzz, invariant, fork tests, gas snapshots, `forge coverage`), a Hardhat v3 track (TypeScript tests, viem/ethers), OpenZeppelin upgradeable contracts, one ERC-4626 vault, one ERC-3643-style token, and one audited-style write-up. Foundry 57% primary and Hardhat 33% (Solidity survey); Foundry 22% vs Hardhat 9% of postings; viem 39% and ethers 70%.
10. **Interview-style add-ons** (level 11): take-home with AI tools allowed and live explanation; "review this contract" rounds. Evidence: Upwork client "without AI tools" take-home; 16% of Solidity postings expect AI-tool fluency; Rain uses "AI red team" findings in triage.

De-prioritised by evidence: Yul/assembly (0 of 45 postings), Vyper (1), restaking/AVS (0), perps math in Solidity (1; exchange Rust roles use it instead), ERC-4337 bundler internals (3 of 45), Diamond/EIP-2535 (0).

Job-search implications (facts first, PROJECTION marked):
- Facts: junior Solidity-required slots are essentially absent in the 60-day sample; juniors are hired for backend/data/quant roles where Solidity is a plus; half of Solidity-survey respondents have two years or less experience; 48% of postings that state a minimum want 5+ years. Public portfolio signals asked for: "hackathon projects, published research", "Public work: deployed contracts, repos, audits, or technical writing" (KOR), "audit contest placings, or bug bounty payouts" (Rain).
- PROJECTION (2027-2028): the best-supported entry path is a combined profile (Rust backend/infra or Go/TypeScript + Foundry-tested contracts + one security write-up) aimed at stablecoin/tokenization/payments employers (Circle, Paxos, Ondo, Rain, Alpaca, KOR-type startups) and at banks' digital-asset teams that started posting in 2026; the GENIUS Act start date (2027-01-18) and the OCC rule make compliance-aware token design a probable growth area. Pure DeFi protocol roles (Uniswap, Aave, Morpho) will stay few and senior unless TVL recovers (it halved in 2026). Audit-firm and contest work is shrinking and automating (F9), so in-house security roles at issuers and banks are the more plausible target than boutique auditing. These are inferences from the 2026 data, not third-party forecasts.

---

## 5. Sources (all opened on 2026-12-21 unless noted)

### 5.1 Job boards
- web3.career tag listings (HTML via curl): https://web3.career/solidity-jobs , /smart-contract-jobs , /hardhat-jobs , /ethereum-jobs , /evm-jobs , /defi-jobs , /rust-jobs , /solana-jobs , /security-jobs , /junior-jobs , /entry-level-jobs , /dev-jobs , /engineer-jobs , /blockchain-jobs (each `?page=N`); detail pages referenced inline. `/foundry-jobs` returned 404.
- web3.career company pages used for "last posted" checks (e.g. https://web3.career/web3-companies/chainlink newest 2024-08-08; /aave newest 2022-10-08; /gnosis newest 2024-05-22; /lido newest 2026-07-23; /flashbots newest 2026-06-30; /morpho newest 2026-09-05).
- https://cryptocurrencyjobs.co/solidity/ , /rust/ , /solana/ , /engineering/ (`/smart-contract/` returned 404).
- https://cryptojobslist.com/solidity (via browser; curl and WebFetch got 403). Goldman Sachs listing: https://cryptojobslist.com/jobs/gbm-public-dept-new-york-vice-new-york-ny-united-states-at-goldman-sachs . Other latest-ten titles on that page: Ritual (three roles), Polygon Labs Senior Rust Engineer, Rain Backend Engineer, 0x Senior Smart Contract Engineer ("175k-280k/year" as displayed), Sky Mavis Web3 Security Engineer, Ritual Smart Contract Engineer ("120k-150k/year"), Crossmint Engineering Lead, Wallets (NYC) ("225k-250k/year"), CertiK Solidity Compiler Frontend Engineer ("140k-220k/year").
- Upwork: https://www.upwork.com/nx/search/jobs/?q=solidity&sort=recency (pages 1-4), ?q=rust, ?q=solana, ?q=smart%20contract (all `&sort=recency`).

### 5.2 Employer career pages and ATS endpoints
- Uniswap Labs https://jobs.ashbyhq.com/uniswap ; Morpho https://jobs.ashbyhq.com/morpho ; ether.fi https://jobs.ashbyhq.com/ether.fi ; Rain https://jobs.ashbyhq.com/rain ; Paxos https://jobs.ashbyhq.com/paxos ; Polygon Labs https://jobs.ashbyhq.com/polygon-labs ; OP Labs https://jobs.ashbyhq.com/oplabs ; Alchemy, Phantom, Keyrock, Kamino, Codex, Brale, Consensys (ashby), Eigen Labs, Symbiotic, LayerZero Labs, Paradigm, Matter Labs, Ava Labs, Mysten Labs, QuickNode, Turnkey, Ledger, TRM Labs, Kraken (slug `Payward`), Polymarket, Kalshi (Ashby posting API `https://api.ashbyhq.com/posting-api/job-board/<slug>`).
- Greenhouse (`https://boards-api.greenhouse.io/v1/boards/<slug>/jobs?content=true`): coinbase, openzeppelin, consensys, securitize, ondofinance, gemini, fireblocks, blockchain, bitgo, alpaca, binance, okx, bybit, ripple, kalshi, plume, figure, bitpanda, flowdesk, aptoslabs, jumpcrypto.
- Lever: https://api.lever.co/v0/postings/<slug>?mode=json for offchainlabs, gauntlet, 1inch, anchorage, superstate, centrifuge, arbitrumfoundation, crypto, certik, merklescience; EU endpoint https://api.eu.lever.co/v0/postings/aavelabs ; Recruitee https://tether.recruitee.com/api/offers/ .
- Chainlink Labs open roles page https://chainlinklabs.com/open-roles (embeds Ashby `chainlink-labs`); titles from `https://jobs.ashbyhq.com/api/non-user-graphql?op=ApiJobBoardWithTeams`.
- Trail of Bits https://trailofbits.com/careers/ ; Cantina https://www.cantina.security/careers ; Certora feed https://careers.certora.com/jobs.rss.
- Postings quoted: https://jobs.ashbyhq.com/uniswap/9a047e27-54dd-44df-9c0c-4ca6bc2d57bf ; https://jobs.ashbyhq.com/morpho/4d0d5b42-caca-47cc-8131-12cccd5691a5 ; https://job-boards.greenhouse.io/ondofinance/jobs/4521614009 ; https://jobs.ashbyhq.com/rain/2e5bcf13-fadd-4b4f-a079-1535b9615aa5 ; https://jobs.ashbyhq.com/rain/aa39ee38-a16f-4538-9137-fa517c66fd6b ; https://jobs.ashbyhq.com/ether.fi/135a1e14-242b-4100-9903-68e1d70d6368 ; https://jobs.ashbyhq.com/ether.fi/1de21faf-5280-4565-9d81-eb8d21f0e0a3 ; https://jobs.ashbyhq.com/ether.fi/ea61396e-dd07-42a5-9173-8b58ba5bb9ec ; https://jobs.lever.co/gauntlet/2e8b0930-3890-444d-8bce-ff30228f9565 ; https://jobs.ashbyhq.com/paxos/1e3d91f2-ac26-4377-a2ab-f69acb8fb4a4 ; https://jobs.eu.lever.co/aavelabs/a3f47e26-ab0a-403d-8e59-ca2d7e5b4fe7 ; https://jobs.lever.co/superstate/381b3714-9e17-4190-973c-20f01bfadbb9 ; https://careers.certora.com/jobs/7247534-senior-formal-verification-researcher-est-to-gmt-4 ; https://jobs.ashbyhq.com/Keyrock/d2d0a311-b102-4fda-b537-1a8e926b55c7
- web3.career postings quoted: Gazelle https://web3.career/senior-solidity-developer-blockchain-tokenisation-gazelleglobal/156906 ; CoinList https://web3.career/senior-smart-contract-engineer-coinlist/155815 ; KOR https://web3.career/senior-smart-contract-engineer-kor-protocol/156733 ; PriorMarket https://web3.career/staff-protocol-engineer-smart-contracts-priormarket/156416 ; Fomo https://web3.career/staff-protocol-engineer-fomo/156222 ; Ihsan https://web3.career/senior-smart-contract-engineer-ihsan-gold-token-ihsan/155626 ; Alpaca https://web3.career/digital-assets-security-engineer-alpaca/156591 and https://web3.career/senior-software-engineer-onchain-architect-multimodal-clearing-alpaca/156652 ; Circle https://web3.career/software-engineer-ii-blockchain-circle/156450 ; CoW DAO https://web3.career/junior-software-data-engineer-cowdao/156976 ; Rain https://web3.career/senior-blockchain-security-engineer-rain/156304 ; BNY, Archer, Citi, DTCC, Animoca URLs inline above.

### 5.3 Data APIs
- https://stablecoins.llama.fi/stablecoincharts/all and https://stablecoins.llama.fi/stablecoins?includePrices=false
- https://api.llama.fi/v2/historicalChainTvl and /v2/historicalChainTvl/{Ethereum,Base,Arbitrum,OP%20Mainnet,Solana,Polygon,Tron,BSC}
- https://api.llama.fi/protocol/{eigenlayer,aave-v3,lido,morpho-v1,ethena-usde,sky-lending} and https://api.llama.fi/protocols (category totals)

### 5.4 Surveys, news, standards
- Solidity Developer Survey 2025 (published 2026-04-15): https://www.soliditylang.org/blog/2026/04/15/solidity-developer-survey-2025-results/
- OCC final rule, GENIUS Act: https://decrypt.co/381502/occ-finalizes-genius-act-stablecoin-rules-ahead-of-january-deadline
- Crypto hiring (Tiger Research, CoinDesk, CryptoJobsList data): https://www.coingecko.com/learn/crypto-hiring-trends-h1-2026
- Wall Street crypto jobs: https://www.fa-mag.com/news/wall-street-firms-post-dozens-of-crypto-jobs--with-a-catch-86917.html ; Morgan Stanley: https://finance.yahoo.com/news/morgan-stanley-seeks-crypto-talent-142159694.html
- Code4rena wind-down: https://www.theblock.co/news/regulation/2026-05-13-immufefi-absorb-code4rena-bug-bounty-customers-shutdown-decision-401179
- EVMbench: https://www.paradigm.xyz/2026/02/evmbench
- Hacken Q3 2026 via Cointelegraph: https://cointelegraph.com/news/bitget-liquid-exploits-push-crypto-hacks-near-12b-q3 ; CryptoRank/DefiLlama via Yellow: https://yellow.com/news/crypto-hacks-up-defi-exploits-down
- RWA value: https://www.kucoin.com/news/flash/tokenized-real-world-assets-surpass-33-5-billion-in-on-chain-value
- EIP-7702 adoption: https://www.spark.money/research/ethereum-eip-7702-code-delegation-wallets ; https://arxiv.org/html/2512.12174
- Standards: https://eips.ethereum.org/EIPS/eip-7683 (Draft) ; https://eips.ethereum.org/EIPS/eip-8004 (Draft) ; Polygon agentic wallets https://docs.polygon.technology/wallets/agentic-wallets
- Developer share (2024 data, 2026 article): https://www.kucoin.com/news/flash/2026-crypto-hiring-market-slows-down-solana-challenges-ethereum-talent-dominance

### 5.5 Could not open or verify
- https://cryptojobslist.com tag counts (403 for scripts; browser shows only ten latest); https://bex.co/blog/2026/03/09/solana-developer-exodus-ethereum-svm-talent-war/ (HTTP 410); Citi digital-assets posting https://jobs.citi.com/job/london/blockchain-software-developer-digital-assets-platform/287/98718014192 (404); chain.link/careers, lido.fi/careers, safe.global/careers, euler.finance/careers, pendle.finance/careers, cyfrin.io/careers, sherlock.xyz/careers (404); Zellic careers (Notion page needs JavaScript); the `gnosis.jobs.personio.com` XML feed (it returned 3 entries, one of them clearly an unrelated company, so I did not use it and could not confirm any Gnosis opening); rwa.xyz and Electric Capital 2026 developer report (not read; only secondary mentions).
