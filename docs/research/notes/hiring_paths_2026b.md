# How Solidity and Solana developers get hired in 2026, including Vietnam

Prepared 2026-12-21. Scope: interview process and take-homes, the security/contest path, portfolio expectations, the Vietnam market, remote and freelance work. This note adds to the earlier notes (evm_2026.md, infra_2026.md, interviews_2026.md, solana_2026.md and the 2026-12-19 job-market report). It does not repeat the take-homes already collected there (Bilinear, Scroll, Cow, IO, Kraken, Chainlink, Coinbase, UBC Solana ledger audit, Lemon.io vetting).

Labels used throughout: [FACT] opened and read by me; [SNIPPET] only a search-result snippet, page not opened; [VENDOR] marketing or prep-site claim; [PROJECTION] my inference for 2027-2028, not evidence.

---

## 1. Method and limits

What I did (all on 2026-12-21 unless stated):

1. Job counts across crypto employers. I probed about 170 company slugs on Greenhouse, Lever and Ashby (public JSON APIs). 93 boards were valid, 84 were non-empty, and I fetched every posting still live on them: 2,434 postings in total. Some boards keep stale postings alive (I saw live postings dated 2021, 2023, 2024 and 2025 from OpenZeppelin and Ritual), so "live" does not mean "recent". I ran word-boundary regexes over title plus description; I re-ran the counts at the end after finding that a looser first regex over-counted "Foundry" (it also matches Microsoft Foundry). This is a sample of employers that publish on those three ATS vendors; it skews to US/EU firms and misses teams that use Workable, Notion, Teamtailor or Telegram. An earlier, smaller run (54 boards, 3,603 postings incl. non-crypto boards) was used only for the "mentions Vietnam" check.
2. Vietnam boards. VietnamWorks via its search API (works, but the index looks partial: "java" returned 31 hits, so treat zeros as weak evidence). Joboko (vn.joboko.com, page footer "updated 21/12/2026") read directly. LinkedIn via vn.linkedin.com search pages (headline counts are inflated by loose matching). TopDev was down (HTTP 503, homepage "TopDev tái định vị - Chào mừng bạn đến với Saramin"). ITviec, TopCV, Upwork, Coin98, Sotatek, Orochi returned HTTP 403 (Cloudflare) so only search snippets exist for them.
3. GitHub. I searched for public take-home repos with `language:Solidity` or `language:Rust`, name keywords and `created:>2025-01-01`. Repo dates are creation dates. Company attribution comes from the repo name or README written by the candidate, not from the company.
4. Security-platform pages, docs and company blogs, opened directly where they loaded.

Known limits:

- Blocked or unopened: TopDev, ITviec, TopCV, Upwork (snippets only), Cyfrin blog and CodeHawks (redirect/"We're making things better"), Contra, Braintrust, Toptal, Hashkey, Orochi, Sotatek, Bitkub, KardiaChain current postings.
- web3.career tag pages are noisy (the "solidity-jobs" and "solana-jobs" tags each list 75 rows over 5 pages, mostly non-developer roles), so I do not use them as counts of developer jobs.
- No salary figures are used as facts. The few salary numbers below are labelled by source type.
- Privacy: no learner name, email or project name was put in any query.

---

## 2. Key findings

### 2.1 Interview process and take-homes

**F1. Public take-homes from 2025-2026 cluster around gas-aware DeFi mechanics, checked by tests, a gas report and a short walkthrough. [FACT, candidate-published repos]**
I found 22 candidate repos from 2025-2026 (table in 2.1.1). The Solidity ones ask for: a pro-rata ETH dividend token (Hardhat, "Record a short Loom video"), a P2P lending matching engine with Aave ("4 tests + gas report", Foundry), an optimistic oracle with bonds and dispute escalation, a multi-hop Uniswap V3 flashswap with a fork test, an n-of-m ETH multisig, an ERC-20 minting app, a Compound-fork task, and a "find a tx.value/tx.data combination that does not revert" security challenge. The Solana ones ask for: a token-transfer indexer on Helius with a backfill and a dead-letter table, an Anchor vault (initialize/deposit/withdraw) plus a Node/React payment app on Devnet, and a Rust CLI crate.

**F2. Process shapes are visible in live 2026 postings. [FACT]**

- OpenZeppelin "Senior Protocol Engineer - Midnight" (Greenhouse, 2026-12-16, https://openzeppelin.com/careers/opening/?gh_jid=8236931003): "Recruiter interview (30-45 mins) Hiring Manager interview (45 mins) Team interview (45 mins) Leadership interview (30 mins) Paid, take-home technical work trial (Lasting up to 7 days) Reference checks"; target "~30 days from first call to offer"; the trial "tests your protocol and ZK depth ... and how you use AI on a codebase where a small error breaks soundness".
- Keyrock DeFi quant intern postings (Ashby, 2026-12-06/08, https://jobs.ashbyhq.com/Keyrock/d2d0a311-b102-4fda-b537-1a8e926b55c7): "Interview with Talent Acquisition representative / Interview with Hiring Manager / Recruitment Challenge". Keyrock's own candidate repo for a Solidity assessment appeared 2026-12-10 (https://github.com/keyrock-hireteam/assessment-solidity: "CoinVault", extend an Express API with ethers.js to read contract data).
- Theori (security firm, adjacent to web3) Ashby 2026-10-15: "30-min intro call with hiring manager / 60-min technical interview / Offer" (https://jobs.ashbyhq.com/Theori/2c46e7ae-256f-47f4-a460-de42c71f7f4a).
- OtterSec (security) application challenge on its careers page (copyright 2026, https://osec.io/careers/security-researcher): a deployed contract on Polygon Amoy; "Find a combination of tx.value and tx.data that does not result in a revert... Please use Foundry or similar tools to run local tests." Requirements: "We don't have formal experience requirements... strong foundation in computer science and feel comfortable with systems programming languages such as C, C++, or Rust."
- Kraken (2026-12-18, https://jobs.ashbyhq.com/kraken.com/1684f021-2d66-43fb-ae49-30feb46bbdab): "We may ask candidates to complete job-related skills or work-style assessments as part of our hiring process."

**F3. The only explicit grading rubric I found is a design-doc take-home. [FACT, candidate notes]**
The Paxos "Earn SDK Design Doc Challenge" and "Vault Manager Design Doc Challenge" notes (https://github.com/kdrendel99/paxos_takehome_notes, 2026-03-04) list "WHAT WE'RE LOOKING FOR": "The ability to reason through, question, and define requirements."; "The ability to conduct necessary research to clarify uncertainties."; "The ability to build using multiple domain knowledge across frontend / backend / smart contracts."; "A chance to simulate what it would be like to collaborate with this candidate". It also says "We are more interested in learning about your thought process than the final solution." For all other take-homes, "what is graded" is inferred from the task text (tests, gas report, fork test, PoC, walkthrough video), not from a published rubric.

**F4. Security take-homes ask for exploit reasoning and tooling, not just code. [FACT]**
The Olympix take-home repo (https://github.com/HenryLodge/Olympix-Take-Home, 2026-03-31) quotes the brief: "Look through DeFi exploits within the last 18 months / Pick one... / Architect a solution for a tool that would have prevented the exploit, and create a proof-of-concept" (example: the Bunni V2 rounding exploit). Lemon.io's Solana vetting (from earlier notes) and OtterSec above show the same pattern: find the bug, write a PoC.

**F5. Question banks: RareSkills' list is the most concrete, and it is mostly EVM-internals plus DeFi math. [FACT]**
https://rareskills.io/post/solidity-interview-questions (last updated Nov 12, 2026) is split Easy / Medium / Hard / Advanced. Examples I read: Easy "What is the check-effects-interaction pattern?", "What is reentrancy?"; Medium "What is a storage collision in a proxy contract?", "What is a signature replay attack?", "What is the difference between UUPS and the Transparent Upgradeable Proxy pattern?", "What is a fee-on-transfer token?", "How does Compound Finance calculate utilization?"; Hard "What is an inflation attack in ERC4626", "How many storage slots does this use? uint64[] x = [1,2,3,4,5] ?", "What is a common vulnerability with ecrecover?", "How does EIP1967 pick the storage slots", "What is the most amount of leverage that can be achieved in a borrow-swap-supply-collateral loop if the LTV is 75%?", "How does Curve StableSwap achieve concentrated liquidity?". Cyfrin's "top 10 Solidity interview questions", web3.career's question page, claveprep and CodeSubmit pages exist [SNIPPET/VENDOR]; I could not open the Cyfrin page. Solana prep sites say "Write or extend a small Anchor program with tests, or review one for missing checks. Take-homes are common." [VENDOR, heynatively/joinroundzero snippet].

**F6. Employer-side AI expectations are now explicit in the postings. [FACT]**
OpenZeppelin: "An AI-native workflow. Claude Code, Cursor, or equivalent is your daily driver... You hold AI output to the same standard as a colleague's pull request, and you verify it with tests, invariants, and fuzzing". Sky Mavis: "Sky Mavis is fast adopting GenAI solutions to 100x our engineers." Gauntlet early-career: "AI-native: You already build with LLMs and agents every day, and you know when to trust their output, when to check it, and when to write it yourself." Nethermind triager: "Proficiency with AI coding tools: hands-on experience with tools like Cursor, Claude Code". The common thread is verification (tests, invariants, fuzzing), not prompting.

#### 2.1.1 Take-home and interview write-up catalogue (2025-2026)

All GitHub, dates = repo creation, company = as named by the candidate unless marked.

| # | Date | Company (as labelled) | Task | Stack / what is checked | URL |
|---|------|----------------------|------|-------------------------|-----|
| 1 | 2026-12 | Keyrock | "CoinVault": Express API reading contract data with ethers.js | Node, ethers.js | https://github.com/keyrock-hireteam/assessment-solidity |
| 2 | 2026-08 (copies to 2026-09) | unnamed, "Tech interview smart contracts coding problem" | Mintable WETH-style ERC-20, ETH-backed mint/burn, gas-efficient pro-rata ETH dividends; "within 1 ~ 2 hours"; "Record a short Loom video" | Hardhat | https://github.com/pnyishar/Assessment_solidity |
| 3 | 2025-10-17 | Polymarket | Optimistic oracle: USDC bonds, dispute needing >2x stake, escalation, state machine | Solidity state machine | https://github.com/jim380/polymarket-takehome |
| 4 | 2025-11-17 | Superlend | Gas-efficient P2P lending matching engine with Aave integration, bucketed order queues | Foundry; 4 tests + gas report | https://github.com/TheSalade/superlend-takehome |
| 5 | 2025-04-15 | unnamed ("sc-takehome") | Multi-hop Uniswap V3 flashswap (exactOutput + callback) | Foundry fork test | https://github.com/rashadalh/sc-takehome |
| 6 | 2026-03-31 | Olympix | Pick a DeFi exploit from the last 18 months; design a tool that would have prevented it; PoC | Security tooling, PoC | https://github.com/HenryLodge/Olympix-Take-Home |
| 7 | 2025-05-02 | Nava | n-of-m ETH multisig with events and reentrancy protection | Foundry | https://github.com/blewater/nava-sce |
| 8 | 2025-12-01 | Teel | ERC-20 minting dApp | Foundry, OpenZeppelin, React, viem | https://github.com/SohZHong/token-minting-app-teel |
| 9 | 2026-03-04 | Paxos | Design-doc challenges over Veda-style vault contracts (Earn SDK, Vault Manager) | Written design; rubric quoted in F3 | https://github.com/kdrendel99/paxos_takehome_notes |
| 10 | 2026-12-18 | Helius | Solana token-transfer index: LaserStream + getBlock backfill + Postgres, design doc + reference implementation; candidate reports "Decoder vs. the RPC node's own jsonParsed parser: 40,879 transfers, 0 mismatches" | Rust/TS, Postgres, failure handling (missing_slots, dead-letter table) | https://github.com/SeanC66/helius-take-home |
| 11 | 2026-09-11 | Lightspark | Anchor vault (initialize/deposit/withdraw) + Node/React one-time-payment app on Devnet | Anchor, React | https://github.com/kant19801201behax5/web3-fullstack-take-home-assessment |
| 12 | 2026-06-24 | ChadWallet (Founding Engineer) | Solana social trading app (Privy, Jupiter, Supabase) | Full stack | https://github.com/herbhosman/chadwallet-takehome |
| 13 | 2025-06-26 | unnamed | Rust CLI crate for Solana (no README) | Rust | https://github.com/PorkHops/RustSolanaTakeHome |
| 14 | 2025-05-31 | unnamed | Solana web app | web | https://github.com/acharb/solana-takehome |
| 15 | 2025-09 | unnamed | AMM router interview question | Solidity | https://github.com/ConstellationCrypto/amm-router-interview-question |
| 16 | 2025-10 | COTI | Interview task | Solidity | https://github.com/matejdrazic/coti-interview |
| 17 | 2025-07 | DTCC | Interview task | Solidity | https://github.com/chanhosuh/dtcc-interview |
| 18 | 2026-03 | Mellus | Compound-fork contracts | Solidity | https://github.com/servernoj/mellus-take-home |
| 19 | 2026-11 | Euler Phi | Onchain publishing with Foundry; 80 tests (candidate's own) | Foundry | https://github.com/fireboss777/EulerPhiAssessment |
| 20 | 2026-10 | MarketNode | Web3 engineer assessment | mixed | https://github.com/bm010927-hub/marketnode-web3-engineer-assessment |
| 21 | 2025-09 | Cicada | Test task | Solidity | https://github.com/Nurnberg-Meistersinger/cicada-test-task |
| 22 | 2026-10 | unnamed | Interview task | Solidity | https://github.com/EgoInc/interview_task_solidity |

Plus the live employer pages: OpenZeppelin 7-day paid work trial and OtterSec challenge (F2). I did not re-open items 15-22 in depth; their task text is from repo descriptions. Older reference points (pre-2025, context only): MasterVentures 2-day staking take-home (2021), Cega careers repo 2-4 h time-boxed (2024), predexyo ETH/ERC20/WETH vault 1-2 h (2024).

### 2.2 Security path

**F7. Code4rena has closed, so one of the main "contest leaderboard to job" channels is gone. [FACT]**
https://code4rena.com/ now reads: "Code4rena is now closed. After 5 years of securing DeFi, Code4rena has closed its doors. Reports and competitor stats remain available." It lists 16,600+ registered wardens, 512 audits, 1,607 unique high-severity vulnerabilities. The Block (2026-05-13, https://www.theblock.co/news/regulation/2026-05-13-immufefi-absorb-code4rena-bug-bounty-customers-shutdown-decision-401179): "After careful consideration, we've made the decision to wind down Code4rena"; Immunefi is "stepping in to absorb its customers and security researchers".

**F8. Sherlock and Cantina are moving to invite-gated, AI-assisted models. [FACT]**

- Sherlock Audit Engine docs (https://docs.sherlock.xyz/audit-engine/for-participants.md): "Apply when applications are open, or wait for an invitation (Sherlock security specialists handpick; top security researchers may be contacted directly)"; "Sherlock uses the Issues Ratio (alongside other performance signals) when deciding on invites to future engagements". The docs path labels the contest-era Watson pages "audit-contests-deprecated-replaced-by-audit-engine", while sherlock.xyz still markets contests; I could not render the live contest list.
- Cantina (https://cantina.xyz/competitions, 2026-12-21): "Opportunities: All 54, Bounties 53, Competitions 1, Ended 145"; the largest listed competition was "Morpho Midnight Adapter $400,000 ... Ended on 3 Dec 2026"; 27,381 researchers. Docs (https://docs.cantina.xyz/researchers/resources.md): "Your score affects access to private opportunities"; reputation of 80 or more removes the POC requirement for medium/high findings in public competitions. Cantina now brands itself an "agentic security platform" (Apex AI pentest).
- CodeHawks First Flights are beginner contests with no money: "First Flights provide no monetary prizes but award participants experience points" (https://support.cyfrin.io/codehawks/what-is-a-codehawks-first-flight).

**F9. Firms say contest results are the resume, but the junior door is narrow and moving toward AI triage. [FACT unless noted]**

- Trail of Bits, EthCC post 2025-07-23 (https://blog.trailofbits.com/2025/07/23/inside-ethcc8-becoming-a-smart-contract-auditor/): "Practice, practice, practice: The best way to hone your skills is through public audit contests... Your performance on these public leaderboards becomes your resume in this highly meritocratic field."
- Patrick Collins (Cyfrin) [SNIPPET, https://medium.com/cyfrin/5-reasons-to-become-a-smart-contract-security-researcher-smart-contract-auditor-367d4acbe1b9]: "There is a lot of demand for smart contract security. However, there is very little demand for junior talent. This is why competitive audits are so important for people to gain skills."
- web3.career guide, updated 2026-05-28 [FACT but secondary, job-board content] (https://web3.career/learn-web3/how-to-become-a-smart-contract-auditor): "Most people land via a contest-rank-driven firm offer."; "A top-50 finish on Code4rena gets you a private-contest invite on Cantina."; "The market hires on demonstrated findings"; "a few smaller firms hire juniors" (it names Hacken, Cyfrin, SlowMist); "Most senior auditors in 2026 built their reputation through public contest history before any firm hired them."
- Nethermind "Web3 Security Triager (AuditAgent & AgentArena)", posted 2026-02-03, marked filled with 170 applications (https://cryptojobslist.com/jobs/web3-security-triager-auditagent-at-nethermind): "Proficiency in Solidity", "Proficiency with AI coding tools", "Ability to write PoC exploits"; nice to have "Prior participation in audit competitions (Code4rena, Sherlock, Immunefi, etc.)", "Experience with Solana / Rust smart contract security", "Familiarity with common security tools (Slither, Foundry, etc.)". This is the closest thing to an entry-level security job I found, and it is an AI-triage role.
- CertiK (Lever), "Blockchain Security Expert - Security Audit Track", 2025-11-17 (https://jobs.lever.co/certik/d3b215da-1367-4a98-9fcf-4a63249125da): "Can write and deploy smart contracts/blockchain infrastructure and write tests with frameworks."; "Familiar with classic attack vectors and vulnerabilities such as reentrancy, sandwich attacks, overflow/underflow"; "[Preferred] Prior hands-on security auditing experience."; "Design and execute security tests, including property-based testing and gas-related analysis". Its Chain Security Evaluation Track says "Prior experience in manual Web3 security auditing is preferred, but not required." Its Anti-Defect track asks "3+ years of work experience".
- Asymmetric Research Web3 Security Engineer (about one year old, https://web3.career/i/xQTOwQTM): "Willingness and aptitude to learn different web3 technology stacks written in Rust, Golang or C."; nice-to-have "Prior high ranking on bug bounty leaderboards, code audit contests, or CTF competitions."
- Cantina security researcher posting (builtin.com, undated, https://builtin.com/job/security-researcher/7255703): "Track record of high-impact bugs in bounties, audits, or competitions (e.g., Cantina, Paradigm CTF)"; "Familiarity with Ethereum security tooling: Foundry, Echidna, Slither, etc."; nice to have "Prior experience in formal audits (Spearbit, Zellic, Trail of Bits, etc.)".
- Sky Mavis Web3 Security Engineer, HCMC, onsite, 2026-03-06 (https://jobs.ashbyhq.com/skymavis/4b58a7cf-538a-44c7-908b-da8918348efb): "Experience: 2+ years in software engineering. Audited smart contracts."; "Strong knowledge of Solidity."
- OpenZeppelin's Greenhouse board on 2026-12-21 had 9 jobs and none was an auditor role. RareSkills and Bunzz postings valuing contest findings are [SNIPPET].

**F10. Solana security demand is real, but juniors cannot enter it by contest. [FACT]**
Immunefi (2026-11-12, https://immunefi.com/blog/research/2026-solana-hacks/): "At least 13 DeFi protocols built only on the network were hacked this year for a total of $347.4 million" (citing DefiLlama); "2026 saw a 2.3x increase in the overall number of hacks from 2025, with the median loss dropping from $811,000 to $402,000"; "6 in 10 critical vulnerabilities on Solana projects came after the first year"; Raydium cp-swap paid a $505,000 bounty. Immunefi also claims "92%+ of crypto's critical vulnerability disclosures already flow through Immunefi". Its Studio post (2026-11-18) says "AI has changed the bug reporting system: researchers lost bounties to duplicates", i.e. easy findings are being found by tools first.

### 2.3 Portfolio

**F11. Hiring managers who write publicly say tutorial projects do not count and that security literacy is the filter. [FACT]**
RareSkills "The blockchain developer shortage is not real" (https://rareskills.io/post/the-blockchain-developer-shortage-is-not-real, last updated Dec 10, 2026): "there is no shortage of developers... There is a shortage of qualified developers."; "Just because you put a smart contract on the mainnet, you are not automatically a smart contract developer."; "companies have a good reason to reject your application if the best you can do is show a few simple projects based on online courses."; "The same hacks happen over and over again because developers generally don't study this. This makes reputable hiring managers scared of hiring blockchain developers."
RareSkills tier list (https://rareskills.io/post/blockchain-job-tier-list, last updated Dec 10, 2026): "Ironically, there are more web2 programming jobs in web3 than Solidity or blockchain roles."; "Reputable blockchain companies want to see you know how to write production grade code, regardless of if it is solidity, rust, vyper..."; a cryptography, distributed-systems, systems-programming or security background "will count for a lot more than working on traditional full stack applications"; "You can start making open source contributions tomorrow (hint: start with the documentation)."

**F12. Early-career postings define a portfolio as "something substantial" plus public interest in DeFi. [FACT]**
Gauntlet "Software Engineer (Early Career)", Lever, 2026-12-17 (https://jobs.lever.co/gauntlet/2e8b0930-3890-444d-8bce-ff30228f9565): "Typically 0-2 years of professional experience, supported by strong internships, research experience, or substantial independent technical projects."; "Evidence of technical achievement: You've built something substantial beyond standard academic coursework. This might include full-stack applications, distributed systems, developer tools, infrastructure projects, blockchain applications, or meaningful open-source contributions."; "Demonstrable interest in crypto and DeFi". Its "Quant Developer (Early Career)" twin was posted 2026-12-10. Both accept Python, TypeScript, Go, Rust, Java or C++, not Solidity specifically.
OpenZeppelin lists "Open-source contributions to blockchain protocols, compilers, or cryptography libraries" as a nice-to-have (2026-12-16 posting above).

**F13. Senior EVM postings still say "shipped to mainnet" and "audit cycle". [FACT]**
Uniswap Senior Smart Contract Engineer, 2026-03-18 (https://jobs.ashbyhq.com/uniswap/9a047e27-54dd-44df-9c0c-4ca6bc2d57bf): "4+ years of experience building and releasing production grade Solidity contracts", "A deep understanding of the Ethereum Virtual Machine", "Prior experience deploying complex smart contract systems to the Ethereum mainnet". Morpho Senior Protocol Engineer, 2026-11-27 (https://jobs.ashbyhq.com/morpho/4d0d5b42-caca-47cc-8131-12cccd5691a5): "5+ years designing and building complex software systems", "2+ years of smart contract development on contracts securing significant TVL", "take contracts through the audit cycle". OpenZeppelin (Rust protocol): "5+ years of software engineering, with 2+ years of protocol-level Rust blockchain work."

**F14. Portfolio advice from portfolio-guide sites is consistent but low quality as evidence. [VENDOR]**
gm.careers, definitivetalent.xyz, dev.to and Cyfrin guides (search summaries only) repeat: NatSpec and events, access control, negative tests, invariant/fuzz tests, testnet or mainnet deployments, and a security write-up. I did not open them and I do not reuse any percentages they quote. Superteam's "Building Proof of Work" talent playbook page returned 404, so I cannot quote it.

### 2.4 Vietnam

**F15. I found very few open Solidity/Solana/blockchain-Rust developer postings in Vietnam on 2026-12-21. Counting method below. [FACT, with coverage gaps]**

Count, as of 2026-12-21:

| Source | Query | Result |
|--------|-------|--------|
| Joboko | "solidity" | 0 jobs |
| Joboko | "blockchain" | 29 jobs (Hanoi 12, HCMC 11 per its location facet); about 3 are developer roles, the rest are sales, BA, PM, ops, legal, SOC or DBA |
| Joboko | "solana" | 1 (a spam post "SOLANA TUYỂN DỤNG PHỤC VỤ TIP CAO") |
| Joboko | "rust" | 1 (not blockchain) |
| Joboko | "web3" | 1 (customer service) |
| VietnamWorks API | "blockchain" | 1 (Loyalversal/Alixpay "Junior/Middle Fullstack Developer", HCMC, posted 2026-12-03, expires 2027-01-02, skills "Typescript, Node.js, React, SQL, Blockchain"; "Có từ 1 năm kinh nghiệm làm việc thực tế với vai trò developer." ) |
| VietnamWorks API | "solidity", "smart contract", "solana", "web3" | 0 each (index looks partial) |
| Ashby API, Sky Mavis | all postings | 5 total; 1 relevant (Web3 Security Engineer, HCMC, 2026-03-06) |
| ATS scan (54 boards, 3,603 postings) | mentions "Vietnam" | 9 postings: Binance x3 non-dev, CertiK BD x1, Sky Mavis x5; only the Sky Mavis security role is Solidity |
| LinkedIn (vn.linkedin.com) | "Solidity" in Vietnam | headline "483 jobs", but only about 5 of the first 60 cards are blockchain-related (TCEX tokenization roles, Harmonix SWE, Vina Aspire Web3 Security, Zinza "Fullstack JS-Blockchain", Sky Mavis legal) |
| LinkedIn | "Blockchain Developer" in Vietnam | headline "191 jobs", first 60 mostly generic backend; relevant: Binance "Fullstack Engineer - Square (APAC Remote)", Rune Software "Senior Software Engineer (Rust & Java)", GoTymeX "Backend Engineer - Crypto and Payments", StraitsX backend, Hex Trust DevOps |
| TopDev | n/a | site down (503) |
| ITviec | n/a | 403; snippets only |

Total confirmed open postings that are plausibly developer or security roles with a smart-contract or blockchain dimension: 4 (Varmeta, Techcom Securities, Sky Mavis, Loyalversal), of which 2 name Solidity.

**F16. The open postings that exist are senior, onsite, and name both Foundry and Hardhat. [FACT]**

- Varmeta (Hanoi), "[Remote |Vietnam] Senior Smart Contract Engineer (Blockchain Protocol)", 4-10 years, deadline 05/01/2027 (https://vn.joboko.com/viec-lam-remote-vietnam-senior-smart-contract-engineer-blockchain-protocol-xvi6873177): "Strong proficiency in blockchain-related programming languages (e.g., Solidity, Rust, Move, or similar)", "Familiarity with Web3 tooling and frameworks, such as Hardhat, Foundry, Truffle", "smart contract auditing, threat modeling, gas optimization, and mitigation of common vulnerabilities (e.g., re-entrancy, overflow, access control issues)". The title says remote but the description says "full-time, on-site role in Hanoi". Varmeta is described there as a Hedera Foundation SEA partner working with Solana, Aptos and Cardano foundations, with clients including Bitkub.
- Techcom Securities (TCBS), "BLOCKCHAIN SOFTWARE ENGINEER (Senior/Expert)", 4-10 years, deadline 21/12/2026 (https://vn.joboko.com/viec-lam-blockchain-software-engineer-senior-expert-xvi6786975): builds a "tokenization platform, hệ thống custody, hệ thống sàn giao dịch tài sản mã hóa"; the stack is Java-style backend (OOP/SOLID, JUnit, JMeter, Redis, RabbitMQ, microservices, HSM preferred); no Solidity named; "ứng viên được đào tạo, cung cấp các công cụ AI và kỳ vọng ứng dụng tốt AI".
- Sky Mavis Web3 Security Engineer, HCMC, onsite, 2026-03-06: "Experience: 2+ years in software engineering. Audited smart contracts."; "Strong knowledge of Solidity."; "Able to audit Solidity code. Familiarity with blockchain monitoring solutions."; nice to have "Python scripting", "Experience using LLMs".
- Closed or older: BEEVR (123job) "Smart Contract Engineer (Solidity/Rust)", Hanoi, deadline 11 Dec 2025, 30-40M VND: "Expert in Solidity, Hardhat, and Ethers.js.", "3+ years in Blockchain Development with a strong portfolio of deployed contracts.", "Familiarity with Rust/Solana is a big plus". Kyber (Joboko, 2024, expired) named "Foundry, Hardhat, OpenZeppelin".
- Snippet-only (not opened, date unknown): Bacoor Vietnam "Smart Contract Engineer (Blockchain, Solidity)" HCMC, 3+ years, "Foundry, Hardhat, Viem, and Ethers"; Fetch Technology Solidity Developer Hanoi "$7,000-$11,000" (LinkedIn snippet); Stably Tech Lead (Go, TypeScript, Solidity) HCMC; VaTek entry-level Blockchain Developer ("Experience in smart contract development using Solidity or Rust is a plus"); TopDev postings from Friendify AI ("TON and EVM... strong Solidity", deadline 31-12-2025), Cyclone Technology (Middle Blockchain Engineer, Solidity/NodeJS/EVM L2, deadline mid-2025), Meta Crew ("Solidity or Rust", deadline 02-06-2025), Hola Tech (30-11-2025), Nexsoft (Golang web3, 04-04-2026). All TopDev deadlines I saw were already past.

**F17. Vietnamese web3-native employers show no open smart-contract roles. [FACT, with gaps]**
Kyber's careers site (https://careers.kyberswap.com) lists Product Marketing Specialist, Product Growth Specialist and a Kipseli Backend Engineer (Golang, senior, trading); no smart-contract role. Coin98's web3.career page lists 8 jobs all about 5 years old. Viction's careers page is empty. Ancient8 had no live postings I could find (ITviec snippet says not hiring). Sky Mavis has 5 postings in total. Ninety Eight/Coin98, Orochi, Sotatek, Hashkey, Bitkub, KardiaChain current pages were blocked or stale, so absence there is "unverified", not "none".

**F18. Demand is shifting to regulated exchanges, tokenization and outsourcing, which want senior backend plus custody skills. [FACT for postings; regulatory facts per cited reports]**
Vietnam's crypto-asset pilot started under Resolution 05/2025 (Sept 2025) and the Ministry of Finance began accepting exchange license applications on 2026-01-20 (Decision 96/QD-BTC; tuoitre, https://news.tuoitre.vn/vietnam-launches-5-year-trial-licensing-for-crypto-asset-exchanges-103260121141134193.htm). By March 2026 the ministry reported seven applications with five complete (VIX Crypto Asset Exchange, Loc Phat, Vietnam Prosperity, Techcom Crypto Exchange (TCEX), Vietnam Digital Asset) [from search results, https://decrypt.co/343048/vietnam-pilot-five-licensed-crypto-exchanges and https://theblock.co/post/386543/vietnam-opens-crypto-exchange-licensing]. A capital requirement of VND 10 trillion and a 49 percent foreign ownership cap are reported by The Block. I found no report newer than 2026-03-30 and no confirmed licence, so licence status as of today is unverified. Joboko shows exchange-side hiring (TCEX, CAEX operations roles, TCBS blockchain engineer); I could not map "CAEX" to a named applicant.

**F19. Foreign firms do hire Vietnam-based remote engineers, but the Solidity ones are old. [FACT]**
web3.career "Vietnam" tag on 2026-12-21: 15 rows. Recent (6 months or less): Tether SOC Analyst (2 months), CertiK BD (4 months), Coinhako security interns (5 months), Tether "Bare Developer 100% Remote Worldwide (C/JavaScript)" (6 months). Solidity-tagged Vietnam rows were all 1 year or older, including Tether "Senior Blockchain Developer 100% Remote Vietnam" and "Technical Lead Wallets 100% remote Vietnam" (each about 1 year), Hex Trust Senior Engineer Blockchain (2 years), Sky Mavis Smart Contract Lead (1 year). Binance "APAC Remote" Greenhouse postings list Hong Kong, Singapore, Taiwan (sometimes Malaysia, Australia, NZ), not Vietnam; LinkedIn shows the Square role in Vietnam, so Vietnam eligibility for those is unverified. A location scan of remote or APAC engineering postings dated 2026-09 or later in my ATS sample (33 hits for a loose regex on Solidity, smart contract, Rust or Solana, which also catches "trust") found none that lists Vietnam; most list US, Canada, EMEA or a generic "Remote". Calling that "closed to Vietnam" would overstate it: most postings simply do not say, and few are Solidity or Solana developer roles (the Solidity-bearing ones are Injective "DeFi Protocol Engineer" and "Golang/Blockchain Engineer", both "Remote", 2026-11-18, and OpenZeppelin "Remote", 2026-12-16).

**F20. Salary data for Vietnam is thin and dated. [SNIPPET/old]**
BEEVR 30-40M VND (123job, closed); Fetch Technology "$7,000-$11,000" (LinkedIn snippet); ITviec's 2023-24 blog median for general developers (14M VND for 1-2 years, 28M for 3-4 years, 75M for 5-8 years) is dated and not blockchain-specific. I do not treat any of these as a 2027 benchmark.

### 2.5 Remote and freelance

**F21. Solana freelance buyers ask for shipped mainnet programs, not tutorials. [FACT for Lemon.io page, SNIPPET for Upwork]**

- Lemon.io Solana developer page (https://lemon.io/for-developers/solana-developer-jobs/, vendor claims): "2+ years shipping Solana programs to mainnet-beta, not just devnet"; "Anchor in depth, plus enough native Rust to know what Anchor hides."; interview covers "Solana account model, PDAs, CPI patterns, compute units, priority fees, common attack vectors" and a "security review of the interviewer's program" (finding "PDA collisions, missing signer checks, CPI-related exploits"). It states rates "$15-$95/hr" by seniority and "Time to first offer ~13 days" [VENDOR]. Typical projects named: agritech telemetry, SPL payments app, perps protocol, Token Extensions/cNFTs, DePIN.
- Upwork "Rust & anchor smart contract engineer" [SNIPPET, https://www.upwork.com/freelance-jobs/apply/Rust-anchor-smart-contract-engineer_~022113192534295788200/]: contract-to-hire, under 30 hrs/week, 1-3 months, "$70-$90/hr", about 66 days old; "I'm looking for a rust / anchor developer who has real experience building and maintaining solana programs. I'm not looking for someone whose experience is mainly tutorials."; duties "Designing accounts, PDAs, CPIs, and on-chain state", tests, reviewing contracts.

**F22. First paid Solidity work is small, fixed-price token, staking or NFT contracts. [SNIPPET]**
Upwork search snippets show: an ERC-20 meme token for "$300 fixed" described as "first of several projects"; staking projects; NFT contracts; and one 30+ hrs/week long-term audit-heavy project. Upwork's own hire page gives marketing ranges ($1,200-$2,500 token contract; $2,500-$5,000 DeFi module), which is not posting evidence. A dev.to post "Freelancing in Web3" (2025-06-16) recommends building in public, fixed price in stablecoins, "50% upfront or escrow", and a post-delivery bug-fix window [anecdote].

**F23. Superteam Earn shows build bounties are few and mixed with content tasks. [FACT]**
The Earn API on 2026-12-21 returned its default list of 8 open listings: 2 build tasks (MultiHopper "Build & Route Challenge", reward field up to 5,000 USDC; "Build an Autonomous Capital Agent on Solana", 500 USDC), the rest content or creator tasks, plus "Superteam UK Internships with Startups" (1,000 USDG). The API ignored type filters, so this is a weak datapoint.

**F24. Bootcamp "hiring pipeline" claims are unverified. [SNIPPET/VENDOR]**
Ackee School of Solana reports 344 graduates in 2025 and 142 graduates from 1,100 accepted in Season 8 (13 percent), with no placement figures; the page returned 404 on direct fetch. A KuCoin news flash says the Solana Foundation 2026 Online Tech Bootcamp offers "direct hiring from 10+ projects"; Metana markets a job guarantee. I found no independent placement data. Blockworks (via search summary) quotes an industry figure that crypto has too few entry-level jobs.

### 2.6 What the evidence does not show

- No evidence that any firm advertises "hire from the leaderboard" by name beyond the nice-to-have lines above and the Trail of Bits / web3.career statements. I could not open CodeHawks or the Cyfrin blog.
- No Contra, Braintrust or Toptal postings were verified.
- No evidence of junior (0-2 years) Solidity or Solana developer roles on the 84 ATS boards I read. Early-career postings found: Gauntlet SWE and Quant Developer (Early Career), CoW DAO "Junior Software/Data Engineer" (Ashby, 2026-12-15, https://jobs.ashbyhq.com/cow-dao/c4e8320d-9032-4777-84d5-95abc29f8ad8; I did not capture its requirements), Keyrock DeFi quant intern roles, Coinbase Security Engineer Intern, Bybit and Bitpanda interns.

---

## 3. Skill-frequency table

Method: regex over title plus description of 2,434 current postings from 84 non-empty Greenhouse/Lever/Ashby crypto boards, 2026-12-21. These count postings mentioning the term, not developer roles. Most hits come from non-developer or senior roles, so use the ranking, not the absolute numbers.

| Skill | Postings mentioning it (of 2,434) | Sample quote and URL |
|-------|-----------------------------------|----------------------|
| Smart contract (any) | 125 | OpenZeppelin, CertiK, Uniswap, Morpho postings above |
| Rust | 109 | "5+ years of software engineering, with 2+ years of protocol-level Rust blockchain work." https://openzeppelin.com/careers/opening/?gh_jid=8236931003 (2026-12-16) |
| EVM | 51 | "A deep understanding of the Ethereum Virtual Machine" https://jobs.ashbyhq.com/uniswap/9a047e27-54dd-44df-9c0c-4ca6bc2d57bf (2026-03-18) |
| Solana | 47 | Nethermind: "Experience with Solana / Rust smart contract security" https://cryptojobslist.com/jobs/web3-security-triager-auditagent-at-nethermind (2026-02-03) |
| Contest / bounty terms (Code4rena, Sherlock, Cantina, bug bounty) | 46 (includes generic "bug bounty" in security postings) | "Prior high ranking on bug bounty leaderboards, code audit contests, or CTF competitions." https://web3.career/i/xQTOwQTM (about 1 year old) |
| Solidity | 31 (17 have engineer, developer or researcher titles; 6 of those are dated 2021-2025: Ritual x4, OpenZeppelin 2021, CertiK Solidity Compiler Frontend Engineer 2025-10; the 11 from 2026 are Uniswap, Morpho, Injective x2, Mysten x2, Sky Mavis, Keyrock intern x2, OKX Web3 Big Data, FalconX Security DevOps, where the last two only mention it) | "4+ years of experience building and releasing production grade Solidity contracts" Uniswap, 2026-03-18; "Strong knowledge of Solidity." Sky Mavis, 2026-03-06 |
| Formal verification / Halmos / Certora | 22 | OpenZeppelin researcher posting [SNIPPET]: "Experience with formal verification, invariant testing, or advanced fuzzing tools (Echidna, Foundry, Halmos, Certora)" |
| Foundry (framework) | 9 hits, of which 1 is "Microsoft Foundry" (false positive), 2 are Paradigm AI postings linking the foundry-rs repo, 3 are Ritual postings from 2024-2025, 1 is OpenZeppelin 2021, and 2 are Keyrock 2026-12-06 intern "Nice-to-Haves: Familiarity with Rust, Solidity, Foundry" | Vietnam: "Familiarity with Web3 tooling and frameworks, such as Hardhat, Foundry, Truffle" Varmeta, deadline 05/01/2027 |
| Fuzz / invariant | 15 | "you verify it with tests, invariants, and fuzzing" OpenZeppelin, 2026-12-16; CertiK: "property-based testing and gas-related analysis" (2025-11-17) |
| viem / ethers / wagmi | 11 | Bacoor [SNIPPET]: "Foundry, Hardhat, Viem, and Ethers"; BEEVR: "Expert in Solidity, Hardhat, and Ethers.js." |
| OpenZeppelin (library or firm) | 9 | Kyber 2024 (expired): "Foundry, Hardhat, OpenZeppelin" |
| Cairo | 3 | not a priority |
| Move | 2 under the first, looser regex (not reproduced with a stricter one) | Varmeta lists Move as an example language; Softly LLC remote Rust/Sui Move [SNIPPET] |
| Echidna / Medusa | 1 | CertiK and Cantina name Echidna/Slither |
| Hardhat | 0 on the ATS boards | but named by Varmeta, BEEVR, Bacoor (Vietnam) and the pnyishar take-home; ATS boards are US/EU-skewed and name tooling rarely |
| Truffle | 0 on the ATS boards | Varmeta lists it |
| AI coding tools | noisy (792 matches on broad "AI/LLM" terms) | Gauntlet, OpenZeppelin, Nethermind, Sky Mavis quotes in F6; Binance and Block add AI-in-hiring notices |

Reading the table: Rust appears more often than Solidity because many of those postings are exchange, infra or non-chain backend roles. On Vietnam boards the pattern flips: Solidity and EVM tools are named; Rust and Solana are "a big plus" or "Solidity or Rust".

---

## 4. Implications for the course

Ranked by how much independent evidence supports each. These are my recommendations from the evidence; where I extrapolate to 2027-2028 it is marked [PROJECTION].

1. **DeFi arithmetic and rounding as Rust practice problems (strongest support).** Evidence: RareSkills question list (ERC-4626 inflation attack, Compound utilization and kink, TWAP, LTV leverage loop, fixed-point), take-homes #2-#5 (dividend accumulator, matching engine, flashswap math), Olympix (Bunni rounding exploit), Immunefi data (rounding and math bugs are recurrent). Problem ideas: mulDiv with explicit rounding direction and overflow checks; reward-per-share accumulator and a proptest showing no dust loss; ERC-4626 share/asset conversion plus a donation-attack counterexample; constant-product swap with fee-on-transfer; utilization and kink interest-rate model; TWAP over a ring buffer; leveraged-loop max leverage (geometric series).
2. **EVM internals as byte-level Rust exercises.** Evidence: RareSkills Hard section (storage slot packing, EIP-1967 slots, calldata layout, function selectors, ecrecover pitfalls, abi.encodePacked collisions, EIP-1559 basefee). Problem ideas: compute storage slot layout for a struct and dynamic array; ABI-encode/decode a dynamic uint128[] by hand; derive function selectors with keccak; EIP-1559 basefee update; signature replay with nonce and domain separator; RLP encode/decode.
3. **Rust-side tests that mimic Foundry practice (invariants, fuzz, gas-like cost counters).** Evidence: Foundry is the stated tool in take-homes #4, #5, #7, #8, #19 and OtterSec, Hardhat in #2; the ATS postings name tooling rarely (Foundry 9 hits, Hardhat 0, many stale or not EVM); OpenZeppelin "tests, invariants, and fuzzing"; CertiK "property-based testing and gas-related analysis"; Superlend "4 tests + gas report". Problem ideas: every DeFi-math problem gets a proptest invariant and a step or operation counter; add a short "read a Foundry test and port it" exercise so the learner can read both Foundry and Hardhat code (Varmeta lists both; BEEVR and the dividend take-home use Hardhat).
4. **State machines and access control as small modelled systems.** Evidence: Polymarket optimistic oracle, Nava multisig, ERC-3643/1400 RWA mentions in the earlier report. Problem ideas: bond/dispute/escalation state machine with illegal-transition tests; n-of-m multisig with replay protection; role-based permission checks; timelock queue.
5. **Solana account-model validation in Rust.** Evidence: Lemon.io interview topics, Neodyme/Zellic pitfalls (earlier notes), Immunefi's $347.4M figure, Upwork "PDAs, CPIs". Problem ideas: PDA seed collision detection; missing signer/owner/discriminator checks as a validator over a mock account list; CPI privilege escalation; compute-unit budgeting; zero-copy vs borsh layout. Keep Pinocchio, Mollusk and LiteSVM from the earlier notes.
6. **Indexer and ledger problems (Helius, Bilinear, UBC audit-a-Solana-ledger).** Evidence: take-homes #10 and the earlier notes. Problem ideas: decode token transfers from raw instructions; backfill with gap detection and a dead-letter queue; reconcile an indexer against a reference parser (0 mismatches check); reorg and finality handling.
7. **Audit-reading problems.** Evidence: Olympix, OtterSec, Lemon.io security review, CertiK "reentrancy, sandwich attacks, overflow/underflow", Trail of Bits advice (Ethernaut, Damn Vulnerable DeFi, Echidna/Medusa, Slither). Problem ideas: a short vulnerable contract plus a failing proptest as the PoC; "find the missing check" in a 40-line Anchor handler; write a one-page finding in the Cantina/Sherlock severity style.
8. **Design-doc and walkthrough skills.** Evidence: Paxos rubric (F3), OpenZeppelin 7-day paid trial, Loom walkthrough in take-home #2. Add a short written-design prompt to each level capstone: state requirements, name uncertainties, explain trade-offs.
9. **AI-verification habits.** Evidence: OpenZeppelin, Gauntlet, Nethermind, Sky Mavis (F6). Problem idea: review an AI-generated implementation that contains a subtle rounding or ownership bug and write the test that exposes it.
10. **Portfolio checklist for the learner.** Evidence: RareSkills (tutorial clones do not count), Gauntlet ("something substantial beyond standard academic coursework"), Trail of Bits (public performance is the resume). Concrete outputs that fit this course: two or three public repos with tests and a README of design decisions (an ERC-4626-style vault model, an indexer, a Solana account validator), plus documentation or tooling pull requests.

Vietnam-specific notes for planning (facts above, advice here):

- The Vietnamese market that is visible today is senior, mostly Hanoi or HCMC onsite, and Java/Go/TypeScript-heavy on the exchange and tokenization side. [PROJECTION] A 2027-2028 junior route is more likely through (a) remote roles at foreign firms that accept Vietnam-based staff, (b) Vietnamese outsourcing shops (Varmeta-type firms, Sotatek and similar, not verified), or (c) security-adjacent roles (Sky Mavis-type), than through junior Solidity postings on local boards. This is an inference, not a measured trend.
- A learner with strong Rust, Foundry-style testing and a few public repos matches the "or equivalent demonstrable technical ability" lines, but evidence of any firm hiring a junior with only those is absent from my sample.
- Keep both Foundry and Hardhat literacy: Varmeta, BEEVR and Bacoor all name Hardhat; the Western take-homes and OtterSec name Foundry (the ATS postings themselves rarely name either).

[PROJECTION] items summarised: the contest-to-job channel narrows after Code4rena's closure and invite-gated Sherlock/Cantina; entry-level security work moves to AI-triage roles; Solana-security demand stays high given the 2026 loss data; Vietnam exchange and tokenization hiring grows if licences are actually issued. None of these is measured here.

---

## 5. Sources list

Take-home repos (GitHub): see table 2.1.1 (22 URLs).

Interview process and requirements (opened):
- https://openzeppelin.com/careers/opening/?gh_jid=8236931003 (Senior Protocol Engineer - Midnight, 2026-12-16)
- https://jobs.ashbyhq.com/Keyrock/d2d0a311-b102-4fda-b537-1a8e926b55c7 (Keyrock DeFi quant intern, 2026-12-06)
- https://jobs.ashbyhq.com/Theori/2c46e7ae-256f-47f4-a460-de42c71f7f4a (Theori, 2026-10-15)
- https://jobs.ashbyhq.com/kraken.com/1684f021-2d66-43fb-ae49-30feb46bbdab (Kraken Rust, 2026-12-18)
- https://osec.io/careers/security-researcher (OtterSec challenge)
- https://jobs.lever.co/gauntlet/2e8b0930-3890-444d-8bce-ff30228f9565 (Gauntlet Software Engineer Early Career, 2026-12-17); https://jobs.lever.co/gauntlet/978063ac-f71a-4bfa-973a-4de0c65ec344 (Quant Developer Early Career, 2026-12-10)
- https://jobs.ashbyhq.com/cow-dao/c4e8320d-9032-4777-84d5-95abc29f8ad8 (CoW DAO Junior Software/Data Engineer, 2026-12-15; requirements not read)
- https://jobs.ashbyhq.com/uniswap/9a047e27-54dd-44df-9c0c-4ca6bc2d57bf (Uniswap, 2026-03-18)
- https://jobs.ashbyhq.com/morpho/4d0d5b42-caca-47cc-8131-12cccd5691a5 (Morpho, 2026-11-27)
- https://jobs.lever.co/certik/d3b215da-1367-4a98-9fcf-4a63249125da (CertiK, 2025-11-17)
- https://cryptojobslist.com/jobs/web3-security-triager-auditagent-at-nethermind (2026-02-03)
- https://web3.career/i/xQTOwQTM (Asymmetric Research)
- https://builtin.com/job/security-researcher/7255703 (Cantina security researcher, undated)
- https://jobs.ashbyhq.com/skymavis/4b58a7cf-538a-44c7-908b-da8918348efb (Sky Mavis Web3 Security Engineer, 2026-03-06)
- https://rareskills.io/post/solidity-interview-questions (updated Nov 12, 2026)

Security ecosystem (opened):
- https://code4rena.com/
- https://www.theblock.co/news/regulation/2026-05-13-immufefi-absorb-code4rena-bug-bounty-customers-shutdown-decision-401179
- https://docs.sherlock.xyz/audit-engine/for-participants.md
- https://cantina.xyz/competitions ; https://docs.cantina.xyz/researchers/resources.md
- https://support.cyfrin.io/codehawks/what-is-a-codehawks-first-flight
- https://blog.trailofbits.com/2025/07/23/inside-ethcc8-becoming-a-smart-contract-auditor/
- https://web3.career/learn-web3/how-to-become-a-smart-contract-auditor (updated 2026-05-28; secondary)
- https://immunefi.com/blog/research/2026-solana-hacks/ (2026-11-12)
- Snippet only: https://medium.com/cyfrin/5-reasons-to-become-a-smart-contract-security-researcher-smart-contract-auditor-367d4acbe1b9

Portfolio (opened):
- https://rareskills.io/post/the-blockchain-developer-shortage-is-not-real (updated Dec 10, 2026)
- https://rareskills.io/post/blockchain-job-tier-list (updated Dec 10, 2026)
- Not opened or 404: gm.careers portfolio guide, definitivetalent.xyz, Superteam "Building Proof of Work"

Vietnam:
- https://vn.joboko.com (search pages for "blockchain", "solidity", "solana", "rust", "web3", 2026-12-21)
- https://vn.joboko.com/viec-lam-remote-vietnam-senior-smart-contract-engineer-blockchain-protocol-xvi6873177 (Varmeta)
- https://vn.joboko.com/viec-lam-blockchain-software-engineer-senior-expert-xvi6786975 (Techcom Securities)
- https://www.vietnamworks.com/junior-middle-fullstack-developer-1796287063674379830-2138360-jv (Loyalversal)
- VietnamWorks search API (ms.vietnamworks.com/job-search/v1.0/search)
- vn.linkedin.com job-search pages for "Solidity" and "Blockchain Developer" in Vietnam (2026-12-21)
- https://careers.kyberswap.com
- web3.career Vietnam, Coin98 and Sky Mavis pages (2026-12-21)
- https://news.tuoitre.vn/vietnam-launches-5-year-trial-licensing-for-crypto-asset-exchanges-103260121141134193.htm
- https://decrypt.co/343048/vietnam-pilot-five-licensed-crypto-exchanges ; https://theblock.co/post/386543/vietnam-opens-crypto-exchange-licensing (via search results)
- Snippet only: TopDev, ITviec, 123job (BEEVR), LinkedIn snippets for Bacoor, Fetch Technology, Stably, VaTek

Freelance and remote:
- https://lemon.io/for-developers/solana-developer-jobs/ (vendor)
- https://www.upwork.com/freelance-jobs/apply/Rust-anchor-smart-contract-engineer_~022113192534295788200/ (snippet)
- Superteam Earn API (2026-12-21)
- Ackee School of Solana recap (snippet; 404 on direct fetch); KuCoin flash on the Solana Foundation 2026 Online Tech Bootcamp (snippet)
