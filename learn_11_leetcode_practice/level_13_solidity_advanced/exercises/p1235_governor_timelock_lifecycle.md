# Problem 1235: A Governor and a Timelock: Propose, Vote, Queue, Execute

- **Difficulty:** Hard
- **Topics:** on-chain governance, `ERC20Votes` checkpoints, snapshot voting weight, quorum, proposal state machine, `TimelockController` batches, CEI around external calls
- **Source:** Original · [OpenZeppelin Contracts: Governor and TimelockController](https://docs.openzeppelin.com/contracts/5.x/api/governance#TimelockController), [OpenZeppelin: How to set up on-chain governance](https://docs.openzeppelin.com/contracts/5.x/governance), [ERC-5805: Voting with delegation](https://eips.ethereum.org/EIPS/eip-5805)

## Real-world context

**From job descriptions:** a security engineering role that includes the duty to "Review smart contract changes and upgrades before they ship" ([Rain: Senior Blockchain Security Engineer](https://jobs.ashbyhq.com/rain/aa39ee38-a16f-4538-9137-fa517c66fd6b)).

In a DAO the change that ships is a passed proposal, and the timelock between the vote and the execution is the
window in which a reviewer or a guardian can still object. In audits and interviews you are asked to walk through
this lifecycle and to say which step uses which clock and which snapshot.

## Problem

A token (`GovToken1235`, an OpenZeppelin `ERC20Votes`) records voting power in checkpoints per block. A governor
turns token votes into actions, and a `TimelockController` (given, OpenZeppelin) executes them after a delay. The
governor is the timelock's only proposer and only executor; the timelock is the owner of the `Treasury1235` that the
proposals change. In production you would use OpenZeppelin's `Governor`; here you write the core of one, so that every
rule is explicit. Complete `MiniGovernor1235`.

The governor measures time in **blocks** (`clock()`, given: `block.number`). The settings are given immutables:
`votingDelay` and `votingPeriod` in blocks, `proposalThreshold` in votes and `quorumPercent` (a whole number out of
100). A proposal is a batch of actions `(targets, values, calldatas)` plus a description. Votes are `0` against,
`1` for and `2` abstain (constants `AGAINST`, `FOR`, `ABSTAIN`).

- `hashProposal(targets, values, calldatas, descriptionHash) public pure returns (uint256)`:
  `uint256(keccak256(abi.encode(targets, values, calldatas, descriptionHash)))`, the id OpenZeppelin uses.
- `quorum(uint256 timepoint) public view returns (uint256)`: `token.getPastTotalSupply(timepoint) * quorumPercent / 100`.
- `propose(address[] memory targets, uint256[] memory values, bytes[] memory calldatas, string memory description)
  public returns (uint256 proposalId)`, checks in this order:
  1. revert with `InvalidProposalLength(targets.length, calldatas.length, values.length)` when `targets` is empty or
     the three arrays differ in length;
  2. the proposer's votes are `token.getPastVotes(msg.sender, clock() - 1)`; revert with
     `ProposerBelowThreshold(votes, proposalThreshold)` when they are below the threshold;
  3. `proposalId = hashProposal(..., keccak256(bytes(description)))`; revert with `ProposalAlreadyExists(proposalId)`
     when it exists (a canceled proposal still exists).

  Then store the proposal: `proposer`, `snapshot = clock() + votingDelay`, `deadline = snapshot + votingPeriod` and a
  copy of the three arrays. `emit ProposalCreated(proposalId, msg.sender, snapshot, deadline)`.
- `state(uint256 proposalId) public view returns (IGovernor.ProposalState)`, first match wins:
  1. unknown proposal: revert with `UnknownProposal(proposalId)`;
  2. `canceled`: `Canceled`; `executed`: `Executed`;
  3. `clock() <= snapshot`: `Pending`; `clock() <= deadline`: `Active`;
  4. quorum **not** reached or `forVotes <= againstVotes`: `Defeated`. Quorum is reached when
     `forVotes + abstainVotes >= quorum(snapshot)`: abstentions count towards it, votes against do not;
  5. `eta == 0`: `Succeeded`, otherwise `Queued`. (`Expired` is never returned.)
- `castVote(uint256 proposalId, uint8 support) public returns (uint256 weight)`, checks in this order: the state must
  be `Active` (else `ProposalNotActive(proposalId, state)`); `support <= 2` (else `InvalidSupport(support)`); the
  caller has not voted on it (else `AlreadyVoted(proposalId, msg.sender)`). The weight is
  `token.getPastVotes(msg.sender, snapshot)`, **not** the current balance. Add it to the matching tally, mark the
  caller as voted and `emit VoteCast(msg.sender, proposalId, support, weight)`. A voter with weight 0 may vote.
- `queue(uint256 proposalId) external returns (uint256 eta)`: the state must be `Succeeded` (else
  `ProposalNotSucceeded(proposalId, state)`). Schedule the actions with
  `timelock.scheduleBatch(targets, values, calldatas, bytes32(0), bytes32(proposalId), timelock.getMinDelay())`,
  store `eta = block.timestamp + timelock.getMinDelay()` and `emit ProposalQueued(proposalId, eta)`.
- `execute(uint256 proposalId) external`: the state must be `Queued` (else `ProposalNotQueued(proposalId, state)`).
  Mark the proposal executed and `emit ProposalExecuted(proposalId)` **before** calling
  `timelock.executeBatch(targets, values, calldatas, bytes32(0), bytes32(proposalId))`. If the timelock reverts (the
  delay has not passed, or an action fails) everything reverts and the proposal stays `Queued`.
- `cancel(uint256 proposalId) external`, checks in this order: `state(proposalId)` (unknown ids revert there); the
  caller must be the proposer (else `NotProposer(msg.sender)`); the state must be `Pending` (else
  `ProposalNotPending(proposalId, state)`). Mark it canceled and `emit ProposalCanceled(proposalId)`.

The errors, the events, the tallies, the settings and the read helpers are given.

## Examples

```text
supply 1_000_000 tokens, quorumPercent 4 (quorum 40_000), votingDelay 10, votingPeriod 50, timelock delay 2 days
alice (400_000 votes) proposes at block B            -> snapshot B+10, deadline B+60, state Pending
block B+10: Pending     block B+11: Active           block B+60: Active     block B+61 (votes counted): Succeeded
frank 25_000 for, grace 15_000 abstain               -> 40_000 >= 40_000: quorum reached, Succeeded
frank 25_000 for, grace 15_000 against               -> quorum counts 25_000 only: Defeated
queue, then execute at once                          -> revert TimelockUnexpectedOperationState(operation id, 0x...04)
queue, warp 2 days, execute                          -> the treasury changes; state Executed
alice transfers her tokens after the snapshot         -> her vote still weighs 400_000
```

## Constraints

- `getPastVotes` and `getPastTotalSupply` only accept timepoints that already ended (`< clock()`).
- The proposer-only cancel is allowed only while the proposal is `Pending`: voters may already rely on it afterwards.
- Do not call the timelock before the proposal's `executed` flag is set.

## Hints

1. Copy the arrays into storage one element at a time, or assign the memory arrays to the storage arrays of the
   proposal (`p.targets = targets;` works for `address[]`, `uint256[]` and `bytes[]`).
2. A proposal is unknown exactly when its `snapshot` is 0, because a stored snapshot is always at least
   `clock() + votingDelay`.
3. Write `state` first: `castVote`, `queue`, `execute` and `cancel` all start from it.

## Starter code

Write your code in [`solidity/src/practice/p1235_governor_timelock_lifecycle.sol`](../solidity/src/practice/p1235_governor_timelock_lifecycle.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1235_governor_timelock_lifecycle.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {ERC20Votes} from "@openzeppelin/contracts/token/ERC20/extensions/ERC20Votes.sol";
import {EIP712} from "@openzeppelin/contracts/utils/cryptography/EIP712.sol";
import {Ownable} from "@openzeppelin/contracts/access/Ownable.sol";
import {IAccessControl} from "@openzeppelin/contracts/access/IAccessControl.sol";
import {IGovernor} from "@openzeppelin/contracts/governance/IGovernor.sol";
import {IVotes} from "@openzeppelin/contracts/governance/utils/IVotes.sol";
import {TimelockController} from "@openzeppelin/contracts/governance/TimelockController.sol";

contract GovToken1235 is ERC20, ERC20Votes {
    constructor() ERC20("Governance", "GOV") EIP712("Governance", "1") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }

    function _update(address from, address to, uint256 value) internal override(ERC20, ERC20Votes) {
        super._update(from, to, value);
    }
}

/// The contract the DAO controls: only its owner, the timelock, may change it.
contract Treasury1235 is Ownable {
    error InsufficientFunds(uint256 requested, uint256 available);
    error TransferFailed(address to);

    uint16 public feeBps;

    constructor(address owner_) Ownable(owner_) {}

    receive() external payable {}

    function setFeeBps(uint16 newFeeBps) external onlyOwner {
        feeBps = newFeeBps;
    }

    function pay(address payable to, uint256 amount) external onlyOwner {
        if (amount > address(this).balance) revert InsufficientFunds(amount, address(this).balance);
        (bool ok,) = to.call{value: amount}("");
        if (!ok) revert TransferFailed(to);
    }
}

contract MiniGovernor1235 {
    error InvalidProposalLength(uint256 targets, uint256 calldatas, uint256 values);
    error ProposerBelowThreshold(uint256 votes, uint256 threshold);
    error ProposalAlreadyExists(uint256 proposalId);
    error UnknownProposal(uint256 proposalId);
    error ProposalNotActive(uint256 proposalId, IGovernor.ProposalState current);
    error InvalidSupport(uint8 support);
    error AlreadyVoted(uint256 proposalId, address voter);
    error ProposalNotSucceeded(uint256 proposalId, IGovernor.ProposalState current);
    error ProposalNotQueued(uint256 proposalId, IGovernor.ProposalState current);
    error NotProposer(address caller);
    error ProposalNotPending(uint256 proposalId, IGovernor.ProposalState current);

    event ProposalCreated(uint256 indexed proposalId, address indexed proposer, uint256 snapshot, uint256 deadline);
    event VoteCast(address indexed voter, uint256 indexed proposalId, uint8 support, uint256 weight);
    event ProposalQueued(uint256 indexed proposalId, uint256 eta);
    event ProposalExecuted(uint256 indexed proposalId);
    event ProposalCanceled(uint256 indexed proposalId);

    uint8 public constant AGAINST = 0;
    uint8 public constant FOR = 1;
    uint8 public constant ABSTAIN = 2;

    struct Proposal {
        address proposer;
        uint256 snapshot;
        uint256 deadline;
        uint256 eta;
        bool canceled;
        bool executed;
        uint256 againstVotes;
        uint256 forVotes;
        uint256 abstainVotes;
        address[] targets;
        uint256[] values;
        bytes[] calldatas;
        mapping(address => bool) hasVoted;
    }

    IVotes public immutable token;
    TimelockController public immutable timelock;
    uint256 public immutable votingDelay;
    uint256 public immutable votingPeriod;
    uint256 public immutable proposalThreshold;
    uint256 public immutable quorumPercent;

    mapping(uint256 => Proposal) private _proposals;

    constructor(
        IVotes token_,
        TimelockController timelock_,
        uint256 votingDelay_,
        uint256 votingPeriod_,
        uint256 proposalThreshold_,
        uint256 quorumPercent_
    ) {
        token = token_;
        timelock = timelock_;
        votingDelay = votingDelay_;
        votingPeriod = votingPeriod_;
        proposalThreshold = proposalThreshold_;
        quorumPercent = quorumPercent_;
    }

    function clock() public view returns (uint256) {
        return block.number;
    }

    function proposalProposer(uint256 proposalId) external view returns (address) {
        return _proposals[proposalId].proposer;
    }

    function proposalSnapshot(uint256 proposalId) external view returns (uint256) {
        return _proposals[proposalId].snapshot;
    }

    function proposalDeadline(uint256 proposalId) external view returns (uint256) {
        return _proposals[proposalId].deadline;
    }

    function proposalEta(uint256 proposalId) external view returns (uint256) {
        return _proposals[proposalId].eta;
    }

    function proposalVotes(uint256 proposalId)
        external
        view
        returns (uint256 againstVotes, uint256 forVotes, uint256 abstainVotes)
    {
        Proposal storage p = _proposals[proposalId];
        return (p.againstVotes, p.forVotes, p.abstainVotes);
    }

    function hasVoted(uint256 proposalId, address account) external view returns (bool) {
        return _proposals[proposalId].hasVoted[account];
    }

    function hashProposal(
        address[] memory targets,
        uint256[] memory values,
        bytes[] memory calldatas,
        bytes32 descriptionHash
    ) public pure returns (uint256) {
        revert("Write your solution here");
    }

    function quorum(uint256 timepoint) public view returns (uint256) {
        revert("Write your solution here");
    }

    function state(uint256 proposalId) public view returns (IGovernor.ProposalState) {
        revert("Write your solution here");
    }

    function propose(
        address[] memory targets,
        uint256[] memory values,
        bytes[] memory calldatas,
        string memory description
    ) public returns (uint256 proposalId) {
        revert("Write your solution here");
    }

    function castVote(uint256 proposalId, uint8 support) public returns (uint256 weight) {
        revert("Write your solution here");
    }

    function queue(uint256 proposalId) external returns (uint256 eta) {
        revert("Write your solution here");
    }

    function execute(uint256 proposalId) external {
        revert("Write your solution here");
    }

    function cancel(uint256 proposalId) external {
        revert("Write your solution here");
    }
}

/// An action target that tries to execute the same proposal again while the timelock is running it.
contract Reentrant1235 {
    MiniGovernor1235 public governor;
    uint256 public proposalId;
    bool public ran;
    bytes public lastRevert;

    function configure(MiniGovernor1235 governor_, uint256 proposalId_) external {
        governor = governor_;
        proposalId = proposalId_;
    }

    function run() external {
        ran = true;
        try governor.execute(proposalId) {}
        catch (bytes memory reason) {
            lastRevert = reason;
        }
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract GovernorLifecycleTest is Test {
    event ProposalCreated(uint256 indexed proposalId, address indexed proposer, uint256 snapshot, uint256 deadline);
    event VoteCast(address indexed voter, uint256 indexed proposalId, uint8 support, uint256 weight);
    event ProposalQueued(uint256 indexed proposalId, uint256 eta);
    event ProposalExecuted(uint256 indexed proposalId);
    event ProposalCanceled(uint256 indexed proposalId);

    uint256 internal constant MIN_DELAY = 2 days;
    uint256 internal constant VOTING_DELAY = 10;
    uint256 internal constant VOTING_PERIOD = 50;
    uint256 internal constant THRESHOLD = 10_000 ether;
    uint256 internal constant QUORUM_PERCENT = 4;

    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal carol = makeAddr("carol");
    address internal dave = makeAddr("dave");
    address internal frank = makeAddr("frank");
    address internal grace = makeAddr("grace");
    address internal erin = makeAddr("erin");
    address internal idle = makeAddr("idle");
    address internal grantee = makeAddr("grantee");
    address internal stranger = makeAddr("stranger");

    GovToken1235 internal token;
    TimelockController internal timelock;
    MiniGovernor1235 internal governor;
    Treasury1235 internal treasury;

    // Total supply 1_000_000 tokens, so the quorum is 40_000. `idle` holds 45_000 and has not delegated.
    function setUp() public {
        token = new GovToken1235();
        _give(alice, 400_000 ether, true);
        _give(bob, 300_000 ether, true);
        _give(carol, 150_000 ether, true);
        _give(dave, 60_000 ether, true);
        _give(frank, 25_000 ether, true);
        _give(grace, 15_000 ether, true);
        _give(erin, 5_000 ether, true);
        _give(idle, 45_000 ether, false);

        timelock = new TimelockController(MIN_DELAY, new address[](0), new address[](0), address(this));
        governor = new MiniGovernor1235(token, timelock, VOTING_DELAY, VOTING_PERIOD, THRESHOLD, QUORUM_PERCENT);
        timelock.grantRole(timelock.PROPOSER_ROLE(), address(governor));
        timelock.grantRole(timelock.EXECUTOR_ROLE(), address(governor));
        timelock.renounceRole(timelock.DEFAULT_ADMIN_ROLE(), address(this));

        treasury = new Treasury1235(address(timelock));
        vm.deal(address(treasury), 10 ether);
        vm.roll(block.number + 1);
    }

    function _give(address to, uint256 amount, bool selfDelegate) internal {
        token.mint(to, amount);
        if (selfDelegate) {
            vm.prank(to);
            token.delegate(to);
        }
    }

    function _actions(uint16 newFee, uint256 grant)
        internal
        view
        returns (address[] memory targets, uint256[] memory values, bytes[] memory calldatas)
    {
        targets = new address[](2);
        values = new uint256[](2);
        calldatas = new bytes[](2);
        targets[0] = address(treasury);
        calldatas[0] = abi.encodeCall(Treasury1235.setFeeBps, (newFee));
        targets[1] = address(treasury);
        calldatas[1] = abi.encodeCall(Treasury1235.pay, (payable(grantee), grant));
    }

    function _propose(address proposer, string memory description) internal returns (uint256) {
        (address[] memory t, uint256[] memory v, bytes[] memory c) = _actions(250, 1 ether);
        vm.prank(proposer);
        return governor.propose(t, v, c, description);
    }

    function _id(string memory description) internal view returns (uint256) {
        (address[] memory t, uint256[] memory v, bytes[] memory c) = _actions(250, 1 ether);
        return uint256(keccak256(abi.encode(t, v, c, keccak256(bytes(description)))));
    }

    function _vote(address voter, uint256 id, uint8 support) internal {
        vm.prank(voter);
        governor.castVote(id, support);
    }

    function _toActive(uint256 id) internal {
        vm.roll(governor.proposalSnapshot(id) + 1);
    }

    function _pastDeadline(uint256 id) internal {
        vm.roll(governor.proposalDeadline(id) + 1);
    }

    function _operationId(uint256 id) internal view returns (bytes32) {
        (address[] memory t, uint256[] memory v, bytes[] memory c) = _actions(250, 1 ether);
        return timelock.hashOperationBatch(t, v, c, bytes32(0), bytes32(id));
    }

    function test_full_lifecycle_from_proposal_to_execution() public {
        uint256 start = block.number;
        vm.expectEmit(true, true, false, true, address(governor));
        emit ProposalCreated(_id("raise fee"), alice, start + VOTING_DELAY, start + VOTING_DELAY + VOTING_PERIOD);
        uint256 id = _propose(alice, "raise fee");
        assertEq(id, _id("raise fee"));
        assertEq(governor.proposalProposer(id), alice);
        assertEq(governor.proposalSnapshot(id), start + VOTING_DELAY);
        assertEq(governor.proposalDeadline(id), start + VOTING_DELAY + VOTING_PERIOD);
        assertEq(uint8(governor.state(id)), uint8(IGovernor.ProposalState.Pending));

        _toActive(id);
        assertEq(uint8(governor.state(id)), uint8(IGovernor.ProposalState.Active));
        vm.expectEmit(true, true, false, true, address(governor));
        emit VoteCast(alice, id, 1, 400_000 ether);
        _vote(alice, id, 1);
        _vote(bob, id, 1);
        _vote(carol, id, 0);
        (uint256 against, uint256 forVotes, uint256 abstain) = governor.proposalVotes(id);
        assertEq(against, 150_000 ether);
        assertEq(forVotes, 700_000 ether);
        assertEq(abstain, 0);

        _pastDeadline(id);
        assertEq(uint8(governor.state(id)), uint8(IGovernor.ProposalState.Succeeded));
        vm.expectEmit(true, false, false, true, address(governor));
        emit ProposalQueued(id, block.timestamp + MIN_DELAY);
        assertEq(governor.queue(id), block.timestamp + MIN_DELAY);
        assertEq(governor.proposalEta(id), block.timestamp + MIN_DELAY);
        assertEq(uint8(governor.state(id)), uint8(IGovernor.ProposalState.Queued));
        assertTrue(timelock.isOperationPending(_operationId(id)));

        vm.expectRevert(
            abi.encodeWithSelector(
                TimelockController.TimelockUnexpectedOperationState.selector, _operationId(id), bytes32(uint256(1) << 2)
            )
        );
        governor.execute(id);
        assertEq(uint8(governor.state(id)), uint8(IGovernor.ProposalState.Queued));

        vm.warp(block.timestamp + MIN_DELAY);
        vm.expectEmit(true, false, false, false, address(governor));
        emit ProposalExecuted(id);
        governor.execute(id);
        assertEq(treasury.feeBps(), 250);
        assertEq(grantee.balance, 1 ether);
        assertEq(uint8(governor.state(id)), uint8(IGovernor.ProposalState.Executed));
        assertTrue(timelock.isOperationDone(_operationId(id)));

        vm.expectRevert(
            abi.encodeWithSelector(
                MiniGovernor1235.ProposalNotQueued.selector, id, uint8(IGovernor.ProposalState.Executed)
            )
        );
        governor.execute(id);
    }

    function test_state_follows_the_clock_at_every_boundary() public {
        uint256 start = block.number;
        uint256 id = _propose(alice, "boundaries");
        uint256 snapshot = start + VOTING_DELAY;
        uint256 deadline = snapshot + VOTING_PERIOD;

        vm.roll(snapshot);
        assertEq(uint8(governor.state(id)), uint8(IGovernor.ProposalState.Pending));
        vm.roll(snapshot + 1);
        assertEq(uint8(governor.state(id)), uint8(IGovernor.ProposalState.Active));
        _vote(alice, id, 1);
        vm.roll(deadline);
        assertEq(uint8(governor.state(id)), uint8(IGovernor.ProposalState.Active));
        vm.roll(deadline + 1);
        assertEq(uint8(governor.state(id)), uint8(IGovernor.ProposalState.Succeeded));

        vm.expectRevert(abi.encodeWithSelector(MiniGovernor1235.UnknownProposal.selector, 12345));
        governor.state(12345);
    }

    function test_quorum_counts_for_and_abstain_but_not_against() public {
        assertEq(governor.quorum(block.number - 1), 40_000 ether);

        // Exactly the quorum: 25_000 for + 15_000 abstain.
        uint256 reached = _propose(alice, "exactly quorum");
        // 25_000 for + 15_000 against: only 25_000 count towards the quorum.
        uint256 againstDoesNotCount = _propose(bob, "against does not count");
        // Plenty of abstentions but nobody for the proposal.
        uint256 onlyAbstain = _propose(carol, "only abstain");
        // 5_000 for is far below the quorum.
        uint256 tooSmall = _propose(dave, "too small");

        _toActive(reached);
        _vote(frank, reached, 1);
        _vote(grace, reached, 2);
        _vote(frank, againstDoesNotCount, 1);
        _vote(grace, againstDoesNotCount, 0);
        _vote(dave, onlyAbstain, 2);
        _vote(erin, tooSmall, 1);
        _pastDeadline(reached);

        assertEq(uint8(governor.state(reached)), uint8(IGovernor.ProposalState.Succeeded));
        assertEq(uint8(governor.state(againstDoesNotCount)), uint8(IGovernor.ProposalState.Defeated));
        assertEq(uint8(governor.state(onlyAbstain)), uint8(IGovernor.ProposalState.Defeated));
        assertEq(uint8(governor.state(tooSmall)), uint8(IGovernor.ProposalState.Defeated));
    }

    function test_a_lost_vote_and_an_exact_tie_are_defeats() public {
        // 210_000 for, 300_000 against: the quorum is reached but the proposal lost.
        uint256 lost = _propose(alice, "lost");
        // Two fresh holders with the same stake: for == against is not enough either.
        address yes = makeAddr("yes");
        address no = makeAddr("no");
        _give(yes, 50_000 ether, true);
        _give(no, 50_000 ether, true);
        vm.roll(block.number + 1);
        uint256 tie = _propose(alice, "tie");

        _toActive(tie);
        _vote(carol, lost, 1);
        _vote(dave, lost, 1);
        _vote(bob, lost, 0);
        _vote(yes, tie, 1);
        _vote(no, tie, 0);
        _pastDeadline(tie);

        assertEq(uint8(governor.state(lost)), uint8(IGovernor.ProposalState.Defeated));
        assertEq(uint8(governor.state(tie)), uint8(IGovernor.ProposalState.Defeated));
    }

    function test_votes_are_weighed_at_the_snapshot() public {
        uint256 id = _propose(alice, "snapshot");

        vm.prank(idle);
        token.delegate(idle); // inside the voting delay: counts
        vm.roll(governor.proposalSnapshot(id));

        vm.prank(carol);
        vm.expectRevert(
            abi.encodeWithSelector(
                MiniGovernor1235.ProposalNotActive.selector, id, uint8(IGovernor.ProposalState.Pending)
            )
        );
        governor.castVote(id, 1);

        vm.roll(block.number + 1);
        address latecomer = makeAddr("latecomer");
        vm.prank(alice);
        token.transfer(latecomer, 400_000 ether);
        vm.prank(latecomer);
        token.delegate(latecomer);
        vm.roll(block.number + 1);

        vm.expectEmit(true, true, false, true, address(governor));
        emit VoteCast(latecomer, id, 1, 0);
        _vote(latecomer, id, 1);
        vm.expectEmit(true, true, false, true, address(governor));
        emit VoteCast(alice, id, 1, 400_000 ether);
        _vote(alice, id, 1);
        vm.expectEmit(true, true, false, true, address(governor));
        emit VoteCast(idle, id, 2, 45_000 ether);
        _vote(idle, id, 2);

        (uint256 against, uint256 forVotes, uint256 abstain) = governor.proposalVotes(id);
        assertEq(against, 0);
        assertEq(forVotes, 400_000 ether);
        assertEq(abstain, 45_000 ether);
    }

    function test_voting_rules() public {
        uint256 id = _propose(alice, "rules");
        _toActive(id);
        _vote(bob, id, 1);
        assertTrue(governor.hasVoted(id, bob));
        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(MiniGovernor1235.AlreadyVoted.selector, id, bob));
        governor.castVote(id, 0);
        vm.prank(carol);
        vm.expectRevert(abi.encodeWithSelector(MiniGovernor1235.InvalidSupport.selector, uint8(3)));
        governor.castVote(id, 3);
        assertFalse(governor.hasVoted(id, carol));

        _pastDeadline(id);
        vm.prank(carol);
        vm.expectRevert(
            abi.encodeWithSelector(
                MiniGovernor1235.ProposalNotActive.selector, id, uint8(IGovernor.ProposalState.Succeeded)
            )
        );
        governor.castVote(id, 1);
        vm.prank(carol);
        vm.expectRevert(abi.encodeWithSelector(MiniGovernor1235.UnknownProposal.selector, 777));
        governor.castVote(777, 1);
    }

    function test_proposal_validation() public {
        (address[] memory t, uint256[] memory v, bytes[] memory c) = _actions(250, 1 ether);

        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(MiniGovernor1235.InvalidProposalLength.selector, 0, 0, 0));
        governor.propose(new address[](0), new uint256[](0), new bytes[](0), "empty");
        uint256[] memory oneValue = new uint256[](1);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(MiniGovernor1235.InvalidProposalLength.selector, 2, 2, 1));
        governor.propose(t, oneValue, c, "mismatch");

        vm.prank(erin);
        vm.expectRevert(
            abi.encodeWithSelector(MiniGovernor1235.ProposerBelowThreshold.selector, 5_000 ether, THRESHOLD)
        );
        governor.propose(t, v, c, "too small");
        // Tokens that were never delegated carry no votes.
        vm.prank(idle);
        vm.expectRevert(abi.encodeWithSelector(MiniGovernor1235.ProposerBelowThreshold.selector, 0, THRESHOLD));
        governor.propose(t, v, c, "undelegated");

        // The threshold itself is enough, one wei less is not.
        address edge = makeAddr("edge");
        address nearEdge = makeAddr("nearEdge");
        _give(edge, THRESHOLD, true);
        _give(nearEdge, THRESHOLD - 1, true);
        vm.roll(block.number + 1);
        _propose(edge, "at the threshold");
        vm.prank(nearEdge);
        vm.expectRevert(
            abi.encodeWithSelector(MiniGovernor1235.ProposerBelowThreshold.selector, THRESHOLD - 1, THRESHOLD)
        );
        governor.propose(t, v, c, "one wei short");

        uint256 id = _propose(frank, "first");
        vm.prank(frank);
        vm.expectRevert(abi.encodeWithSelector(MiniGovernor1235.ProposalAlreadyExists.selector, id));
        governor.propose(t, v, c, "first");
        // Another description is another proposal.
        assertTrue(_propose(frank, "second") != id);
    }

    function test_queue_and_execute_need_the_right_state() public {
        uint256 pending = _propose(alice, "pending");
        vm.expectRevert(
            abi.encodeWithSelector(
                MiniGovernor1235.ProposalNotSucceeded.selector, pending, uint8(IGovernor.ProposalState.Pending)
            )
        );
        governor.queue(pending);

        _toActive(pending);
        _vote(erin, pending, 1);
        _pastDeadline(pending);
        vm.expectRevert(
            abi.encodeWithSelector(
                MiniGovernor1235.ProposalNotSucceeded.selector, pending, uint8(IGovernor.ProposalState.Defeated)
            )
        );
        governor.queue(pending);

        uint256 passed = _propose(alice, "passed");
        _toActive(passed);
        _vote(alice, passed, 1);
        _pastDeadline(passed);
        vm.expectRevert(
            abi.encodeWithSelector(
                MiniGovernor1235.ProposalNotQueued.selector, passed, uint8(IGovernor.ProposalState.Succeeded)
            )
        );
        governor.execute(passed);
        governor.queue(passed);
        vm.expectRevert(
            abi.encodeWithSelector(
                MiniGovernor1235.ProposalNotSucceeded.selector, passed, uint8(IGovernor.ProposalState.Queued)
            )
        );
        governor.queue(passed);
    }

    function test_only_the_proposer_cancels_and_only_before_voting_opens() public {
        uint256 id = _propose(alice, "cancel me");
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(MiniGovernor1235.NotProposer.selector, stranger));
        governor.cancel(id);
        vm.prank(bob);
        vm.expectRevert(abi.encodeWithSelector(MiniGovernor1235.NotProposer.selector, bob));
        governor.cancel(id);
        vm.expectRevert(abi.encodeWithSelector(MiniGovernor1235.UnknownProposal.selector, 99));
        governor.cancel(99);

        vm.expectEmit(true, false, false, false, address(governor));
        emit ProposalCanceled(id);
        vm.prank(alice);
        governor.cancel(id);
        assertEq(uint8(governor.state(id)), uint8(IGovernor.ProposalState.Canceled));

        _toActive(id);
        assertEq(uint8(governor.state(id)), uint8(IGovernor.ProposalState.Canceled));
        vm.prank(bob);
        vm.expectRevert(
            abi.encodeWithSelector(
                MiniGovernor1235.ProposalNotActive.selector, id, uint8(IGovernor.ProposalState.Canceled)
            )
        );
        governor.castVote(id, 1);
        // The id stays taken.
        (address[] memory t, uint256[] memory v, bytes[] memory c) = _actions(250, 1 ether);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(MiniGovernor1235.ProposalAlreadyExists.selector, id));
        governor.propose(t, v, c, "cancel me");

        uint256 voting = _propose(bob, "already voting");
        _toActive(voting);
        vm.prank(bob);
        vm.expectRevert(
            abi.encodeWithSelector(
                MiniGovernor1235.ProposalNotPending.selector, voting, uint8(IGovernor.ProposalState.Active)
            )
        );
        governor.cancel(voting);
    }

    function test_a_failing_action_leaves_the_proposal_queued_and_retryable() public {
        (address[] memory t, uint256[] memory v, bytes[] memory c) = _actions(100, 50 ether);
        vm.prank(alice);
        uint256 id = governor.propose(t, v, c, "pay too much");
        _toActive(id);
        _vote(alice, id, 1);
        _pastDeadline(id);
        governor.queue(id);
        vm.warp(block.timestamp + MIN_DELAY);

        vm.expectRevert(abi.encodeWithSelector(Treasury1235.InsufficientFunds.selector, 50 ether, 10 ether));
        governor.execute(id);
        assertEq(uint8(governor.state(id)), uint8(IGovernor.ProposalState.Queued));
        assertEq(treasury.feeBps(), 0);

        vm.deal(address(treasury), 60 ether);
        governor.execute(id);
        assertEq(treasury.feeBps(), 100);
        assertEq(grantee.balance, 50 ether);
        assertEq(uint8(governor.state(id)), uint8(IGovernor.ProposalState.Executed));
    }

    function test_the_treasury_and_the_timelock_cannot_be_reached_around_the_governor() public {
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(Ownable.OwnableUnauthorizedAccount.selector, alice));
        treasury.setFeeBps(9_999);
        vm.prank(address(governor));
        vm.expectRevert(abi.encodeWithSelector(Ownable.OwnableUnauthorizedAccount.selector, address(governor)));
        treasury.setFeeBps(9_999);

        uint256 id = _propose(alice, "queued for real");
        _toActive(id);
        _vote(alice, id, 1);
        _pastDeadline(id);
        governor.queue(id);
        vm.warp(block.timestamp + MIN_DELAY);

        bytes32 executorRole = timelock.EXECUTOR_ROLE();
        bytes32 proposerRole = timelock.PROPOSER_ROLE();
        (address[] memory t, uint256[] memory v, bytes[] memory c) = _actions(250, 1 ether);
        vm.prank(alice);
        vm.expectRevert(
            abi.encodeWithSelector(IAccessControl.AccessControlUnauthorizedAccount.selector, alice, executorRole)
        );
        timelock.executeBatch(t, v, c, bytes32(0), bytes32(id));
        vm.prank(alice);
        vm.expectRevert(
            abi.encodeWithSelector(IAccessControl.AccessControlUnauthorizedAccount.selector, alice, proposerRole)
        );
        timelock.scheduleBatch(t, v, c, bytes32(0), bytes32(uint256(1)), MIN_DELAY);
    }

    function test_a_proposal_cannot_be_executed_again_from_inside_its_own_execution() public {
        Reentrant1235 reentrant = new Reentrant1235();
        address[] memory t = new address[](1);
        uint256[] memory v = new uint256[](1);
        bytes[] memory c = new bytes[](1);
        t[0] = address(reentrant);
        c[0] = abi.encodeCall(Reentrant1235.run, ());
        vm.prank(alice);
        uint256 id = governor.propose(t, v, c, "reenter");
        reentrant.configure(governor, id);

        _toActive(id);
        _vote(alice, id, 1);
        _pastDeadline(id);
        governor.queue(id);
        vm.warp(block.timestamp + MIN_DELAY);
        governor.execute(id);

        assertTrue(reentrant.ran());
        assertEq(
            reentrant.lastRevert(),
            abi.encodeWithSelector(
                MiniGovernor1235.ProposalNotQueued.selector, id, uint8(IGovernor.ProposalState.Executed)
            )
        );
        assertEq(uint8(governor.state(id)), uint8(IGovernor.ProposalState.Executed));
    }

    function testFuzz_outcome_follows_the_counting_rule(uint96 forStake, uint96 againstStake, uint96 abstainStake)
        public
    {
        address forVoter = makeAddr("forVoter");
        address againstVoter = makeAddr("againstVoter");
        address abstainVoter = makeAddr("abstainVoter");
        uint256 f = bound(forStake, 0, 600_000 ether);
        uint256 a = bound(againstStake, 0, 600_000 ether);
        uint256 s = bound(abstainStake, 0, 600_000 ether);
        _give(forVoter, f, true);
        _give(againstVoter, a, true);
        _give(abstainVoter, s, true);
        vm.roll(block.number + 1);

        uint256 id = _propose(alice, "fuzz");
        _toActive(id);
        _vote(forVoter, id, 1);
        _vote(againstVoter, id, 0);
        _vote(abstainVoter, id, 2);
        _pastDeadline(id);

        uint256 quorum = token.totalSupply() * QUORUM_PERCENT / 100;
        bool passes = f + s >= quorum && f > a;
        assertEq(governor.quorum(governor.proposalSnapshot(id)), quorum);
        assertEq(
            uint8(governor.state(id)),
            uint8(passes ? IGovernor.ProposalState.Succeeded : IGovernor.ProposalState.Defeated)
        );
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** governance is a state machine driven by two clocks. The governor's clock (blocks here) decides when
voting opens and closes; the timelock's clock (timestamps) decides when the passed proposal may run. Voting weight is
read from a past checkpoint, the snapshot, which is fixed when the proposal is created plus the voting delay: buying
or borrowing tokens after that block gives no vote, and moving tokens away afterwards does not remove one. That is why
the delay exists: holders can still delegate before the snapshot. Quorum is measured against the supply at the same
snapshot. Queueing moves the actions into the timelock under a salt equal to the proposal id, so one proposal
maps to exactly one timelock operation. Execution marks the proposal as done first (checks-effects-interactions),
and since the timelock reverts when the operation is not ready or an action fails, the whole transaction reverts and
the proposal can be retried. The timelock, not the governor, owns the treasury, so nothing can reach it without
passing through the delay.

**Solidity concepts:**

- `ERC20Votes` keeps checkpoints and exposes `getPastVotes` / `getPastTotalSupply`; the clock is `block.number` unless
  overridden ([ERC-5805](https://eips.ethereum.org/EIPS/eip-5805),
  [Votes](https://docs.openzeppelin.com/contracts/5.x/api/governance#Votes)).
- `TimelockController` stores an operation id (the hash of the batch, the predecessor and the salt) with a ready
  timestamp, and `executeBatch` bubbles up the revert of a failing action
  ([TimelockController](https://docs.openzeppelin.com/contracts/5.x/api/governance#TimelockController)).
- Structs with a `mapping` cannot be copied or returned; keep them in a `mapping(uint256 => Proposal)` and write
  fields one by one.
- Enums from an imported interface (`IGovernor.ProposalState`) are values `0..7` in ABI encodings and logs.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {ERC20Votes} from "@openzeppelin/contracts/token/ERC20/extensions/ERC20Votes.sol";
import {EIP712} from "@openzeppelin/contracts/utils/cryptography/EIP712.sol";
import {Ownable} from "@openzeppelin/contracts/access/Ownable.sol";
import {IAccessControl} from "@openzeppelin/contracts/access/IAccessControl.sol";
import {IGovernor} from "@openzeppelin/contracts/governance/IGovernor.sol";
import {IVotes} from "@openzeppelin/contracts/governance/utils/IVotes.sol";
import {TimelockController} from "@openzeppelin/contracts/governance/TimelockController.sol";

contract GovToken1235 is ERC20, ERC20Votes {
    constructor() ERC20("Governance", "GOV") EIP712("Governance", "1") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }

    function _update(address from, address to, uint256 value) internal override(ERC20, ERC20Votes) {
        super._update(from, to, value);
    }
}

/// The contract the DAO controls: only its owner, the timelock, may change it.
contract Treasury1235 is Ownable {
    error InsufficientFunds(uint256 requested, uint256 available);
    error TransferFailed(address to);

    uint16 public feeBps;

    constructor(address owner_) Ownable(owner_) {}

    receive() external payable {}

    function setFeeBps(uint16 newFeeBps) external onlyOwner {
        feeBps = newFeeBps;
    }

    function pay(address payable to, uint256 amount) external onlyOwner {
        if (amount > address(this).balance) revert InsufficientFunds(amount, address(this).balance);
        (bool ok,) = to.call{value: amount}("");
        if (!ok) revert TransferFailed(to);
    }
}

contract MiniGovernor1235 {
    error InvalidProposalLength(uint256 targets, uint256 calldatas, uint256 values);
    error ProposerBelowThreshold(uint256 votes, uint256 threshold);
    error ProposalAlreadyExists(uint256 proposalId);
    error UnknownProposal(uint256 proposalId);
    error ProposalNotActive(uint256 proposalId, IGovernor.ProposalState current);
    error InvalidSupport(uint8 support);
    error AlreadyVoted(uint256 proposalId, address voter);
    error ProposalNotSucceeded(uint256 proposalId, IGovernor.ProposalState current);
    error ProposalNotQueued(uint256 proposalId, IGovernor.ProposalState current);
    error NotProposer(address caller);
    error ProposalNotPending(uint256 proposalId, IGovernor.ProposalState current);

    event ProposalCreated(uint256 indexed proposalId, address indexed proposer, uint256 snapshot, uint256 deadline);
    event VoteCast(address indexed voter, uint256 indexed proposalId, uint8 support, uint256 weight);
    event ProposalQueued(uint256 indexed proposalId, uint256 eta);
    event ProposalExecuted(uint256 indexed proposalId);
    event ProposalCanceled(uint256 indexed proposalId);

    uint8 public constant AGAINST = 0;
    uint8 public constant FOR = 1;
    uint8 public constant ABSTAIN = 2;

    struct Proposal {
        address proposer;
        uint256 snapshot;
        uint256 deadline;
        uint256 eta;
        bool canceled;
        bool executed;
        uint256 againstVotes;
        uint256 forVotes;
        uint256 abstainVotes;
        address[] targets;
        uint256[] values;
        bytes[] calldatas;
        mapping(address => bool) hasVoted;
    }

    IVotes public immutable token;
    TimelockController public immutable timelock;
    uint256 public immutable votingDelay;
    uint256 public immutable votingPeriod;
    uint256 public immutable proposalThreshold;
    uint256 public immutable quorumPercent;

    mapping(uint256 => Proposal) private _proposals;

    constructor(
        IVotes token_,
        TimelockController timelock_,
        uint256 votingDelay_,
        uint256 votingPeriod_,
        uint256 proposalThreshold_,
        uint256 quorumPercent_
    ) {
        token = token_;
        timelock = timelock_;
        votingDelay = votingDelay_;
        votingPeriod = votingPeriod_;
        proposalThreshold = proposalThreshold_;
        quorumPercent = quorumPercent_;
    }

    function clock() public view returns (uint256) {
        return block.number;
    }

    function proposalProposer(uint256 proposalId) external view returns (address) {
        return _proposals[proposalId].proposer;
    }

    function proposalSnapshot(uint256 proposalId) external view returns (uint256) {
        return _proposals[proposalId].snapshot;
    }

    function proposalDeadline(uint256 proposalId) external view returns (uint256) {
        return _proposals[proposalId].deadline;
    }

    function proposalEta(uint256 proposalId) external view returns (uint256) {
        return _proposals[proposalId].eta;
    }

    function proposalVotes(uint256 proposalId)
        external
        view
        returns (uint256 againstVotes, uint256 forVotes, uint256 abstainVotes)
    {
        Proposal storage p = _proposals[proposalId];
        return (p.againstVotes, p.forVotes, p.abstainVotes);
    }

    function hasVoted(uint256 proposalId, address account) external view returns (bool) {
        return _proposals[proposalId].hasVoted[account];
    }

    function hashProposal(
        address[] memory targets,
        uint256[] memory values,
        bytes[] memory calldatas,
        bytes32 descriptionHash
    ) public pure returns (uint256) {
        return uint256(keccak256(abi.encode(targets, values, calldatas, descriptionHash)));
    }

    function quorum(uint256 timepoint) public view returns (uint256) {
        return token.getPastTotalSupply(timepoint) * quorumPercent / 100;
    }

    function state(uint256 proposalId) public view returns (IGovernor.ProposalState) {
        Proposal storage p = _proposals[proposalId];
        if (p.snapshot == 0) revert UnknownProposal(proposalId);
        if (p.canceled) return IGovernor.ProposalState.Canceled;
        if (p.executed) return IGovernor.ProposalState.Executed;
        if (clock() <= p.snapshot) return IGovernor.ProposalState.Pending;
        if (clock() <= p.deadline) return IGovernor.ProposalState.Active;
        bool quorumReached = p.forVotes + p.abstainVotes >= quorum(p.snapshot);
        if (!quorumReached || p.forVotes <= p.againstVotes) return IGovernor.ProposalState.Defeated;
        return p.eta == 0 ? IGovernor.ProposalState.Succeeded : IGovernor.ProposalState.Queued;
    }

    function propose(
        address[] memory targets,
        uint256[] memory values,
        bytes[] memory calldatas,
        string memory description
    ) public returns (uint256 proposalId) {
        if (targets.length == 0 || targets.length != values.length || targets.length != calldatas.length) {
            revert InvalidProposalLength(targets.length, calldatas.length, values.length);
        }
        uint256 votes = token.getPastVotes(msg.sender, clock() - 1);
        if (votes < proposalThreshold) revert ProposerBelowThreshold(votes, proposalThreshold);
        proposalId = hashProposal(targets, values, calldatas, keccak256(bytes(description)));
        Proposal storage p = _proposals[proposalId];
        if (p.snapshot != 0) revert ProposalAlreadyExists(proposalId);
        p.proposer = msg.sender;
        p.snapshot = clock() + votingDelay;
        p.deadline = p.snapshot + votingPeriod;
        p.targets = targets;
        p.values = values;
        p.calldatas = calldatas;
        emit ProposalCreated(proposalId, msg.sender, p.snapshot, p.deadline);
    }

    function castVote(uint256 proposalId, uint8 support) public returns (uint256 weight) {
        IGovernor.ProposalState current = state(proposalId);
        if (current != IGovernor.ProposalState.Active) revert ProposalNotActive(proposalId, current);
        if (support > ABSTAIN) revert InvalidSupport(support);
        Proposal storage p = _proposals[proposalId];
        if (p.hasVoted[msg.sender]) revert AlreadyVoted(proposalId, msg.sender);
        weight = token.getPastVotes(msg.sender, p.snapshot);
        p.hasVoted[msg.sender] = true;
        if (support == AGAINST) p.againstVotes += weight;
        else if (support == FOR) p.forVotes += weight;
        else p.abstainVotes += weight;
        emit VoteCast(msg.sender, proposalId, support, weight);
    }

    function queue(uint256 proposalId) external returns (uint256 eta) {
        IGovernor.ProposalState current = state(proposalId);
        if (current != IGovernor.ProposalState.Succeeded) revert ProposalNotSucceeded(proposalId, current);
        Proposal storage p = _proposals[proposalId];
        uint256 delay = timelock.getMinDelay();
        timelock.scheduleBatch(p.targets, p.values, p.calldatas, bytes32(0), bytes32(proposalId), delay);
        eta = block.timestamp + delay;
        p.eta = eta;
        emit ProposalQueued(proposalId, eta);
    }

    function execute(uint256 proposalId) external {
        IGovernor.ProposalState current = state(proposalId);
        if (current != IGovernor.ProposalState.Queued) revert ProposalNotQueued(proposalId, current);
        Proposal storage p = _proposals[proposalId];
        p.executed = true;
        emit ProposalExecuted(proposalId);
        timelock.executeBatch(p.targets, p.values, p.calldatas, bytes32(0), bytes32(proposalId));
    }

    function cancel(uint256 proposalId) external {
        IGovernor.ProposalState current = state(proposalId);
        Proposal storage p = _proposals[proposalId];
        if (msg.sender != p.proposer) revert NotProposer(msg.sender);
        if (current != IGovernor.ProposalState.Pending) revert ProposalNotPending(proposalId, current);
        p.canceled = true;
        emit ProposalCanceled(proposalId);
    }
}

/// An action target that tries to execute the same proposal again while the timelock is running it.
contract Reentrant1235 {
    MiniGovernor1235 public governor;
    uint256 public proposalId;
    bool public ran;
    bytes public lastRevert;

    function configure(MiniGovernor1235 governor_, uint256 proposalId_) external {
        governor = governor_;
        proposalId = proposalId_;
    }

    function run() external {
        ran = true;
        try governor.execute(proposalId) {}
        catch (bytes memory reason) {
            lastRevert = reason;
        }
    }
}
```

Full tested solution: [`solidity/src/solutions/p1235_governor_timelock_lifecycle.sol`](../solidity/src/solutions/p1235_governor_timelock_lifecycle.sol)

</details>
