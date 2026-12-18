# Problem 0737: Rock-Paper-Scissors Without Cheating (Commit-Reveal)

- **Difficulty:** Hard
- **Topics:** commit-reveal, `keccak256` with `abi.encode`, state machine with an enum, timeouts with `block.timestamp`, pull payments, front-running and replay defences
- **Source:** Original · [Solidity: ABI encoding and decoding functions](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#abi-encoding-and-decoding-functions), [Solidity: enums](https://docs.soliditylang.org/en/latest/types.html#enums), [Solidity: security considerations](https://docs.soliditylang.org/en/latest/security-considerations.html)

## Real-world context

**From interviews:** a widely used Solidity interview question bank groups more than 150 questions by difficulty from Easy to Advanced ([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

Commit-reveal hides a value until every party has committed: on-chain games, sealed-bid auctions
and NFT reveals all use it. The interesting part is closing the cheats around it: no sender
binding, no timeout and push payments each break a naive version.

## Problem

`RockPaperScissors0737` hosts one match between two players who each stake `stake` wei. Everything
on a public chain is visible, so a player cannot send a move in the clear. The match has three
phases (`Phase.Commit`, `Phase.Reveal`, `Phase.Finished`):

- `hashMove(move, salt, player)`: the commitment, exactly `keccak256(abi.encode(player, move,
  salt))`. Binding the sender stops a copycat from replaying the opponent's hash.
- `beats(a, b)`: `true` when `a` beats `b` (Rock beats Scissors, Scissors beats Paper, Paper beats
  Rock). `Move.None` beats nothing and loses to nothing; equal moves return `false`.
- `commit(commitment)` (payable). Checks in this order: `phase != Commit` ->
  `WrongPhase(phase)`; `msg.value != stake` -> `WrongStake(msg.value, stake)`; the caller already
  committed -> `AlreadyCommitted(msg.sender)`. Then record the player (`players`, `isPlayer`) and
  the commitment. The second commit starts the reveal phase and sets `revealDeadline` to
  `block.timestamp + revealWindow`.
- `reveal(move, salt)`. Checks in this order: `phase != Reveal` -> `WrongPhase(phase)`; not a
  player -> `NotAPlayer(msg.sender)`; `block.timestamp > revealDeadline` ->
  `RevealWindowClosed(revealDeadline)`; already revealed -> `AlreadyRevealed(msg.sender)`;
  `move == Move.None` -> `InvalidMove()`; the hash does not match the stored commitment ->
  `CommitmentMismatch(msg.sender)`. Then store the move. When both players have revealed, settle:
  the winner is credited `2 * stake` in `payouts`, a draw credits `stake` to each player, and the
  phase becomes `Finished`.
- `claimTimeout()` (anyone may call it): `phase != Reveal` -> `WrongPhase(phase)`;
  `block.timestamp <= revealDeadline` -> `RevealWindowOpen(revealDeadline)`. Otherwise the player
  who revealed takes the pot (`2 * stake`); if nobody revealed, each player is credited `stake`.
  The phase becomes `Finished`. This stops a loser from stalling forever.

Money only leaves through the given `withdraw()` (pull payments: one failing recipient cannot
block the match). The errors, enums, state variables, the constructor and `withdraw()` are given.

## Examples

```text
stake = 1 ether, revealWindow = 1 hours
hashMove(Paper, 0x00..01, 0x00000000000000000000000000000000000A11CE)
    = 0x2854818173c848e782184fee307e2e1b10ef52c9aba74657a9d644b4d96a0df8
alice commits with 0.5 ether                      -> revert WrongStake(0.5 ether, 1 ether)
alice and bob commit                              -> phase = Reveal, revealDeadline = now + 1 hours
carol commits                                     -> revert WrongPhase(Reveal)
alice reveals Rock, bob reveals Scissors          -> payouts[alice] = 2 ether, phase = Finished
alice reveals Paper, bob reveals Paper            -> payouts[alice] = payouts[bob] = 1 ether
bob copies alice's commitment, then reveals alice's move and salt
                                                  -> revert CommitmentMismatch(bob)
bob never reveals, the window is over             -> claimTimeout(): payouts[alice] = 2 ether
```

## Constraints

- One contract instance hosts exactly one match; the tests deploy a fresh one each time.
- `stake` is greater than zero and `revealWindow` stays below 2^32 seconds.

## Hints

1. `abi.encode` pads every argument to 32 bytes, so the order `(player, move, salt)` matters.
2. Rock, Paper and Scissors are 1, 2 and 3 in the enum. If you use modular arithmetic for
   `beats`, watch out for unsigned underflow and for `Move.None`.
3. Both `reveal` and `claimTimeout` can finish the match; make sure each of them credits `payouts`
   exactly once and then sets the phase to `Finished`.

## Starter code

Write your code in [`solidity/src/practice/p0737_commit_reveal_game.sol`](../solidity/src/practice/p0737_commit_reveal_game.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0737_commit_reveal_game.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract RockPaperScissors0737 {
    enum Move {
        None,
        Rock,
        Paper,
        Scissors
    }

    enum Phase {
        Commit,
        Reveal,
        Finished
    }

    error WrongStake(uint256 sent, uint256 expected);
    error WrongPhase(Phase current);
    error AlreadyCommitted(address player);
    error NotAPlayer(address caller);
    error AlreadyRevealed(address player);
    error InvalidMove();
    error CommitmentMismatch(address player);
    error RevealWindowClosed(uint256 deadline);
    error RevealWindowOpen(uint256 deadline);
    error NothingToWithdraw();
    error TransferFailed();

    uint256 public immutable stake;
    uint256 public immutable revealWindow;
    Phase public phase;
    uint256 public revealDeadline;
    address[] public players;
    mapping(address => bool) public isPlayer;
    mapping(address => bytes32) public commitments;
    mapping(address => Move) public moves;
    mapping(address => uint256) public payouts;

    constructor(uint256 stake_, uint256 revealWindow_) {
        stake = stake_;
        revealWindow = revealWindow_;
    }

    function hashMove(Move move, bytes32 salt, address player) public pure returns (bytes32) {
        revert("Write your solution here");
    }

    function beats(Move a, Move b) public pure returns (bool) {
        revert("Write your solution here");
    }

    function commit(bytes32 commitment) external payable {
        revert("Write your solution here");
    }

    function reveal(Move move, bytes32 salt) external {
        revert("Write your solution here");
    }

    function claimTimeout() external {
        revert("Write your solution here");
    }

    function withdraw() external {
        uint256 amount = payouts[msg.sender];
        if (amount == 0) revert NothingToWithdraw();
        payouts[msg.sender] = 0;
        (bool ok,) = msg.sender.call{value: amount}("");
        if (!ok) revert TransferFailed();
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract RockPaperScissorsTest is Test {
    RockPaperScissors0737 internal game;

    RockPaperScissors0737.Move internal constant NONE = RockPaperScissors0737.Move.None;
    RockPaperScissors0737.Move internal constant ROCK = RockPaperScissors0737.Move.Rock;
    RockPaperScissors0737.Move internal constant PAPER = RockPaperScissors0737.Move.Paper;
    RockPaperScissors0737.Move internal constant SCISSORS = RockPaperScissors0737.Move.Scissors;
    RockPaperScissors0737.Phase internal constant COMMIT = RockPaperScissors0737.Phase.Commit;
    RockPaperScissors0737.Phase internal constant REVEAL = RockPaperScissors0737.Phase.Reveal;
    RockPaperScissors0737.Phase internal constant FINISHED = RockPaperScissors0737.Phase.Finished;

    uint256 internal constant STAKE = 1 ether;
    uint256 internal constant WINDOW = 1 hours;
    bytes32 internal constant SALT_A = keccak256("alice-salt");
    bytes32 internal constant SALT_B = keccak256("bob-salt");

    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal carol = makeAddr("carol");

    function setUp() public {
        vm.warp(1_000_000);
        game = new RockPaperScissors0737(STAKE, WINDOW);
        vm.deal(alice, 10 ether);
        vm.deal(bob, 10 ether);
        vm.deal(carol, 10 ether);
    }

    function _hash(address who, RockPaperScissors0737.Move move, bytes32 salt) internal pure returns (bytes32) {
        return keccak256(abi.encode(who, move, salt));
    }

    function _commit(address who, RockPaperScissors0737.Move move, bytes32 salt) internal {
        bytes32 commitment = _hash(who, move, salt);
        vm.prank(who);
        game.commit{value: STAKE}(commitment);
    }

    function _reveal(address who, RockPaperScissors0737.Move move, bytes32 salt) internal {
        vm.prank(who);
        game.reveal(move, salt);
    }

    function _commitBoth(RockPaperScissors0737.Move a, RockPaperScissors0737.Move b) internal {
        _commit(alice, a, SALT_A);
        _commit(bob, b, SALT_B);
    }

    function _play(RockPaperScissors0737.Move a, RockPaperScissors0737.Move b) internal {
        _commitBoth(a, b);
        _reveal(alice, a, SALT_A);
        _reveal(bob, b, SALT_B);
    }

    function _wrongPhase(RockPaperScissors0737.Phase current) internal pure returns (bytes memory) {
        return abi.encodeWithSelector(RockPaperScissors0737.WrongPhase.selector, current);
    }

    function test_the_commitment_binds_move_salt_and_player() public view {
        bytes32 salt = bytes32(uint256(1));
        bytes32 expected = 0x2854818173c848e782184fee307e2e1b10ef52c9aba74657a9d644b4d96a0df8;
        assertEq(game.hashMove(PAPER, salt, address(0xA11CE)), expected);
        // any change of an input changes the commitment
        assertTrue(game.hashMove(ROCK, salt, address(0xA11CE)) != expected);
        assertTrue(game.hashMove(PAPER, bytes32(uint256(2)), address(0xA11CE)) != expected);
        assertTrue(game.hashMove(PAPER, salt, address(0xB0B)) != expected);
    }

    function test_beats_follows_the_rules_and_ignores_none() public view {
        assertTrue(game.beats(ROCK, SCISSORS));
        assertTrue(game.beats(SCISSORS, PAPER));
        assertTrue(game.beats(PAPER, ROCK));
        assertFalse(game.beats(SCISSORS, ROCK));
        assertFalse(game.beats(PAPER, SCISSORS));
        assertFalse(game.beats(ROCK, PAPER));
        // equal moves and Move.None never win
        assertFalse(game.beats(ROCK, ROCK));
        assertFalse(game.beats(PAPER, PAPER));
        assertFalse(game.beats(SCISSORS, SCISSORS));
        assertFalse(game.beats(NONE, NONE));
        assertFalse(game.beats(ROCK, NONE));
        assertFalse(game.beats(NONE, ROCK));
        assertFalse(game.beats(SCISSORS, NONE));
        assertFalse(game.beats(NONE, PAPER));
    }

    function test_commits_take_the_stake_and_the_second_one_opens_the_reveal_phase() public {
        _commit(alice, ROCK, SALT_A);
        assertEq(uint8(game.phase()), uint8(COMMIT));
        assertEq(game.players(0), alice);
        assertTrue(game.isPlayer(alice));
        assertEq(game.commitments(alice), _hash(alice, ROCK, SALT_A));
        assertEq(address(game).balance, STAKE);
        assertEq(alice.balance, 10 ether - STAKE);

        _commit(bob, SCISSORS, SALT_B);
        assertEq(uint8(game.phase()), uint8(REVEAL));
        assertEq(game.players(1), bob);
        assertEq(game.revealDeadline(), block.timestamp + WINDOW);
        assertEq(address(game).balance, 2 * STAKE);
    }

    function test_commit_is_validated_in_the_documented_order() public {
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(RockPaperScissors0737.WrongStake.selector, 0.5 ether, STAKE));
        game.commit{value: 0.5 ether}(_hash(alice, ROCK, SALT_A));

        _commit(alice, ROCK, SALT_A);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(RockPaperScissors0737.AlreadyCommitted.selector, alice));
        game.commit{value: STAKE}(_hash(alice, PAPER, SALT_A));

        _commit(bob, PAPER, SALT_B);
        // the match is full: the phase check comes before the stake check
        vm.prank(carol);
        vm.expectRevert(_wrongPhase(REVEAL));
        game.commit{value: 0.5 ether}(_hash(carol, ROCK, SALT_A));
    }

    function test_reveal_is_validated_in_the_documented_order() public {
        // too early: only one player has committed
        _commit(alice, ROCK, SALT_A);
        vm.expectRevert(_wrongPhase(COMMIT));
        _reveal(alice, ROCK, SALT_A);

        // bob commits a hash of Move.None: nobody can ever reveal it successfully
        _commit(bob, NONE, SALT_B);
        vm.expectRevert(abi.encodeWithSelector(RockPaperScissors0737.NotAPlayer.selector, carol));
        _reveal(carol, ROCK, SALT_A);
        vm.expectRevert(abi.encodeWithSelector(RockPaperScissors0737.InvalidMove.selector));
        _reveal(bob, NONE, SALT_B);

        // a different move or salt than the one committed
        vm.expectRevert(abi.encodeWithSelector(RockPaperScissors0737.CommitmentMismatch.selector, alice));
        _reveal(alice, PAPER, SALT_A);
        vm.expectRevert(abi.encodeWithSelector(RockPaperScissors0737.CommitmentMismatch.selector, alice));
        _reveal(alice, ROCK, SALT_B);

        _reveal(alice, ROCK, SALT_A);
        vm.expectRevert(abi.encodeWithSelector(RockPaperScissors0737.AlreadyRevealed.selector, alice));
        _reveal(alice, ROCK, SALT_A);
    }

    function test_the_reveal_window_includes_its_last_second() public {
        _commitBoth(ROCK, SCISSORS);
        uint256 deadline = game.revealDeadline();

        vm.warp(deadline);
        _reveal(alice, ROCK, SALT_A);

        vm.warp(deadline + 1);
        vm.expectRevert(abi.encodeWithSelector(RockPaperScissors0737.RevealWindowClosed.selector, deadline));
        _reveal(bob, SCISSORS, SALT_B);
    }

    function test_copying_the_opponents_commitment_does_not_help() public {
        _commit(alice, ROCK, SALT_A);
        // bob submits alice's hash unchanged
        bytes32 copied = game.commitments(alice);
        vm.prank(bob);
        game.commit{value: STAKE}(copied);

        _reveal(alice, ROCK, SALT_A);
        // bob would have to reveal alice's move and salt, but the hash covers the sender
        vm.expectRevert(abi.encodeWithSelector(RockPaperScissors0737.CommitmentMismatch.selector, bob));
        _reveal(bob, ROCK, SALT_A);

        // so bob can only stall, and alice collects the pot after the window
        vm.warp(game.revealDeadline() + 1);
        game.claimTimeout();
        assertEq(game.payouts(alice), 2 * STAKE);
        assertEq(game.payouts(bob), 0);
    }

    function test_the_winner_takes_the_pot_and_withdraws_it() public {
        _play(ROCK, SCISSORS);
        assertEq(uint8(game.phase()), uint8(FINISHED));
        assertEq(game.payouts(alice), 2 * STAKE);
        assertEq(game.payouts(bob), 0);

        vm.prank(alice);
        game.withdraw();
        assertEq(alice.balance, 10 ether + STAKE);
        assertEq(bob.balance, 10 ether - STAKE);
        assertEq(address(game).balance, 0);
        assertEq(game.payouts(alice), 0);
    }

    function test_the_second_player_can_win_too() public {
        _play(ROCK, PAPER);
        assertEq(game.payouts(alice), 0);
        assertEq(game.payouts(bob), 2 * STAKE);
    }

    function test_a_draw_refunds_both_stakes() public {
        _play(PAPER, PAPER);
        assertEq(game.payouts(alice), STAKE);
        assertEq(game.payouts(bob), STAKE);
        assertEq(uint8(game.phase()), uint8(FINISHED));
    }

    function test_a_finished_match_accepts_nothing_more() public {
        _play(SCISSORS, PAPER);
        vm.expectRevert(_wrongPhase(FINISHED));
        _reveal(alice, SCISSORS, SALT_A);
        vm.prank(carol);
        vm.expectRevert(_wrongPhase(FINISHED));
        game.commit{value: STAKE}(_hash(carol, ROCK, SALT_A));
        vm.expectRevert(_wrongPhase(FINISHED));
        game.claimTimeout();
    }

    function test_a_stalling_player_loses_the_pot_after_the_window() public {
        _commitBoth(ROCK, SCISSORS);
        _reveal(alice, ROCK, SALT_A);
        uint256 deadline = game.revealDeadline();

        vm.warp(deadline);
        vm.prank(carol);
        vm.expectRevert(abi.encodeWithSelector(RockPaperScissors0737.RevealWindowOpen.selector, deadline));
        game.claimTimeout();

        vm.warp(deadline + 1);
        vm.prank(carol);
        game.claimTimeout();
        assertEq(game.payouts(alice), 2 * STAKE);
        assertEq(game.payouts(bob), 0);
        assertEq(uint8(game.phase()), uint8(FINISHED));
    }

    function test_a_timeout_without_any_reveal_refunds_both_stakes() public {
        _commitBoth(ROCK, SCISSORS);
        vm.warp(game.revealDeadline() + 1);
        game.claimTimeout();
        assertEq(game.payouts(alice), STAKE);
        assertEq(game.payouts(bob), STAKE);
        assertEq(uint8(game.phase()), uint8(FINISHED));
    }

    function test_a_timeout_is_only_possible_in_the_reveal_phase() public {
        vm.expectRevert(_wrongPhase(COMMIT));
        game.claimTimeout();
        _commit(alice, ROCK, SALT_A);
        vm.warp(block.timestamp + 10 * WINDOW);
        vm.expectRevert(_wrongPhase(COMMIT));
        game.claimTimeout();
    }

    function testFuzz_every_move_pair_pays_out_the_whole_pot(uint8 a, uint8 b) public {
        a = uint8(bound(a, 1, 3));
        b = uint8(bound(b, 1, 3));
        _play(RockPaperScissors0737.Move(a), RockPaperScissors0737.Move(b));

        bool aWins = (a == 1 && b == 3) || (a == 2 && b == 1) || (a == 3 && b == 2);
        if (a == b) {
            assertEq(game.payouts(alice), STAKE);
            assertEq(game.payouts(bob), STAKE);
        } else if (aWins) {
            assertEq(game.payouts(alice), 2 * STAKE);
            assertEq(game.payouts(bob), 0);
        } else {
            assertEq(game.payouts(alice), 0);
            assertEq(game.payouts(bob), 2 * STAKE);
        }
        assertEq(address(game).balance, 2 * STAKE);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the commitment is a hash of the move plus a secret salt, so the opponent learns nothing
while the match is in the commit phase, and a player cannot change a move after seeing the other
one because the reveal must hash to the stored value. Putting the player's address into the hash
makes a copied commitment useless to everybody but its author. The reveal deadline gives the
honest player a way out when the opponent walks away after losing, and crediting `payouts` instead
of sending ETH keeps settlement from failing because of a hostile recipient.

**Solidity concepts:**

- `abi.encode` produces an unambiguous 32-byte-padded encoding; `keccak256` over it is the
  commitment ([ABI encoding functions](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#abi-encoding-and-decoding-functions)).
- Enums model the phases and moves; the default value of an enum variable is its first member
  ([enums](https://docs.soliditylang.org/en/latest/types.html#enums)).
- `block.timestamp` is set by the block proposer within small bounds, so deadlines measured in
  minutes or hours are safe and second-level precision is not
  ([block properties](https://docs.soliditylang.org/en/latest/units-and-global-variables.html#block-and-transaction-properties)).
- Pull over push: record what each party may withdraw instead of sending ETH during state changes.
- Foundry: `vm.warp` moves `block.timestamp`, so deadlines are tested without waiting.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract RockPaperScissors0737 {
    enum Move {
        None,
        Rock,
        Paper,
        Scissors
    }

    enum Phase {
        Commit,
        Reveal,
        Finished
    }

    error WrongStake(uint256 sent, uint256 expected);
    error WrongPhase(Phase current);
    error AlreadyCommitted(address player);
    error NotAPlayer(address caller);
    error AlreadyRevealed(address player);
    error InvalidMove();
    error CommitmentMismatch(address player);
    error RevealWindowClosed(uint256 deadline);
    error RevealWindowOpen(uint256 deadline);
    error NothingToWithdraw();
    error TransferFailed();

    uint256 public immutable stake;
    uint256 public immutable revealWindow;
    Phase public phase;
    uint256 public revealDeadline;
    address[] public players;
    mapping(address => bool) public isPlayer;
    mapping(address => bytes32) public commitments;
    mapping(address => Move) public moves;
    mapping(address => uint256) public payouts;

    constructor(uint256 stake_, uint256 revealWindow_) {
        stake = stake_;
        revealWindow = revealWindow_;
    }

    function hashMove(Move move, bytes32 salt, address player) public pure returns (bytes32) {
        return keccak256(abi.encode(player, move, salt));
    }

    function beats(Move a, Move b) public pure returns (bool) {
        if (a == Move.None || b == Move.None) return false;
        return (uint8(a) + 3 - uint8(b)) % 3 == 1;
    }

    function commit(bytes32 commitment) external payable {
        if (phase != Phase.Commit) revert WrongPhase(phase);
        if (msg.value != stake) revert WrongStake(msg.value, stake);
        if (isPlayer[msg.sender]) revert AlreadyCommitted(msg.sender);
        isPlayer[msg.sender] = true;
        commitments[msg.sender] = commitment;
        players.push(msg.sender);
        if (players.length == 2) {
            phase = Phase.Reveal;
            revealDeadline = block.timestamp + revealWindow;
        }
    }

    function reveal(Move move, bytes32 salt) external {
        if (phase != Phase.Reveal) revert WrongPhase(phase);
        if (!isPlayer[msg.sender]) revert NotAPlayer(msg.sender);
        if (block.timestamp > revealDeadline) revert RevealWindowClosed(revealDeadline);
        if (moves[msg.sender] != Move.None) revert AlreadyRevealed(msg.sender);
        if (move == Move.None) revert InvalidMove();
        if (hashMove(move, salt, msg.sender) != commitments[msg.sender]) revert CommitmentMismatch(msg.sender);
        moves[msg.sender] = move;

        address first = players[0];
        address second = players[1];
        Move firstMove = moves[first];
        Move secondMove = moves[second];
        if (firstMove == Move.None || secondMove == Move.None) return;
        if (beats(firstMove, secondMove)) {
            payouts[first] += 2 * stake;
        } else if (beats(secondMove, firstMove)) {
            payouts[second] += 2 * stake;
        } else {
            payouts[first] += stake;
            payouts[second] += stake;
        }
        phase = Phase.Finished;
    }

    function claimTimeout() external {
        if (phase != Phase.Reveal) revert WrongPhase(phase);
        if (block.timestamp <= revealDeadline) revert RevealWindowOpen(revealDeadline);
        address first = players[0];
        address second = players[1];
        if (moves[first] != Move.None) {
            payouts[first] += 2 * stake;
        } else if (moves[second] != Move.None) {
            payouts[second] += 2 * stake;
        } else {
            payouts[first] += stake;
            payouts[second] += stake;
        }
        phase = Phase.Finished;
    }

    function withdraw() external {
        uint256 amount = payouts[msg.sender];
        if (amount == 0) revert NothingToWithdraw();
        payouts[msg.sender] = 0;
        (bool ok,) = msg.sender.call{value: amount}("");
        if (!ok) revert TransferFailed();
    }
}
```

Full tested solution: [`solidity/src/solutions/p0737_commit_reveal_game.sol`](../solidity/src/solutions/p0737_commit_reveal_game.sol)

</details>
