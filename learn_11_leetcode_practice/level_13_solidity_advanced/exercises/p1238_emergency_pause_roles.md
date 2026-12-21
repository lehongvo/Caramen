# Problem 1238: Circuit Breaker with a Fast Guardian and a Slow Admin

- **Difficulty:** Medium
- **Topics:** role separation, custom errors, `constant`, time-delayed state transitions, `block.timestamp`, fuzzing and handler-based invariants
- **Source:** Original · [OpenZeppelin Contracts: Pausable](https://docs.openzeppelin.com/contracts/5.x/api/utils#Pausable), [OpenZeppelin Contracts: Access Control](https://docs.openzeppelin.com/contracts/5.x/access-control), [Foundry: invariant testing](https://getfoundry.sh/forge/invariant-testing)

## Real-world context

**From job descriptions:** a security engineering role that includes working through findings from audits, an AI red team and a bug bounty ([Rain: Senior Blockchain Security Engineer](https://jobs.ashbyhq.com/rain/aa39ee38-a16f-4538-9137-fa517c66fd6b)).

When a critical finding arrives, someone must be able to stop the protocol within minutes, without the power to
restart it alone. Production systems therefore split a fast `guardian` (a bot or an on-call key) from a slow
`admin` (usually the governance timelock), and a reviewer checks that the split really holds.

## Problem

`CircuitBreaker1238` is the switch that other contracts consult. Two roles, with no overlap:

- **Guardians** (several are allowed) can only make the system safer: they `pause()` at once and they can
  `cancelUnpause()` a pending restart.
- **The admin** (fixed at deployment) cannot pause. It manages the guardian set, asks for a restart with
  `requestUnpause()` and finishes it with `unpause()` only after `unpauseDelay` seconds, which gives the guardians
  time to veto a restart that was requested by mistake or by a compromised admin key.

Complete the contract. Every function checks the caller first, then the state in the order listed:

- `constructor(address admin_, address guardian_, uint256 unpauseDelay_)`: revert with `ZeroAddress()` when
  `admin_` or `guardian_` is the zero address, then with `DelayTooShort(unpauseDelay_, MIN_UNPAUSE_DELAY)` when
  the delay is below `MIN_UNPAUSE_DELAY` (1 hours; a zero delay would make the delay pointless). Store `admin`
  and `unpauseDelay`, make `guardian_` a guardian and `emit GuardianSet(guardian_, true)`.
- `modifier onlyAdmin()` reverts with `NotAdmin(msg.sender)`; `modifier onlyGuardian()` reverts with
  `NotGuardian(msg.sender)`.
- `setGuardian(address guardian, bool active)` (admin): revert with `ZeroAddress()` for the zero address; store the
  flag in `isGuardian` and `emit GuardianSet(guardian, active)`.
- `pause()` (guardian): revert with `AlreadyPaused()` when `paused`; otherwise set `paused`, `emit Paused(msg.sender)`.
- `requestUnpause()` (admin): revert with `NotPaused()` when not paused, with `UnpauseAlreadyRequested(unpauseReadyAt)`
  when a request is pending; otherwise set `unpauseReadyAt = block.timestamp + unpauseDelay` and
  `emit UnpauseRequested(unpauseReadyAt)`.
- `cancelUnpause()` (guardian): revert with `NoUnpauseRequested()` when no request is pending (`unpauseReadyAt == 0`);
  otherwise reset `unpauseReadyAt` to 0 and `emit UnpauseCancelled(msg.sender)`. The system stays paused.
- `unpause()` (admin): revert with `NotPaused()` when not paused, with `NoUnpauseRequested()` when no request is
  pending, with `UnpauseNotReady(unpauseReadyAt, block.timestamp)` when `block.timestamp < unpauseReadyAt`;
  otherwise clear `paused` and `unpauseReadyAt` and `emit Unpaused(msg.sender)`.
- `requireNotPaused() external view`: revert with `EnforcedPause()` while paused.

`BreakerVault1238` (given) calls `requireNotPaused()` in `deposit` but not in `withdraw`: pausing stops new risk
and never traps the money users already have.

The errors, events and state variables are given.

## Examples

```text
unpauseDelay = 1 days, guardian G, admin A, t = 1_000_000
G.pause()                          -> paused, deposits revert EnforcedPause(), withdrawals still work
A.pause()                          -> revert NotGuardian(A)       G.unpause() -> revert NotAdmin(G)
A.requestUnpause()                 -> unpauseReadyAt = 1_086_400
A.unpause() at t = 1_086_399       -> revert UnpauseNotReady(1_086_400, 1_086_399)
G.cancelUnpause()                  -> still paused, unpauseReadyAt = 0
A.unpause()                        -> revert NoUnpauseRequested()
A.requestUnpause(); warp +1 days; A.unpause() -> ok, paused = false, deposits work again
```

## Constraints

- The delay is measured with `block.timestamp`; a request made at time `t` can be executed at `t + unpauseDelay`
  and not before.
- A pending request exists only while the system is paused.

## Hints

1. Keep `_;` in the modifiers: the check goes before it.
2. `unpauseReadyAt == 0` is the "no request" marker, so `block.timestamp + unpauseDelay` is never 0.
3. `cancelUnpause()` leaves `paused` alone: the system stays paused until the admin finishes a new request.

## Starter code

Write your code in [`solidity/src/practice/p1238_emergency_pause_roles.sol`](../solidity/src/practice/p1238_emergency_pause_roles.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1238_emergency_pause_roles.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {StdInvariant} from "forge-std/StdInvariant.sol";

contract CircuitBreaker1238 {
    error NotAdmin(address caller);
    error NotGuardian(address caller);
    error ZeroAddress();
    error DelayTooShort(uint256 delay, uint256 minDelay);
    error AlreadyPaused();
    error NotPaused();
    error UnpauseAlreadyRequested(uint256 readyAt);
    error NoUnpauseRequested();
    error UnpauseNotReady(uint256 readyAt, uint256 currentTime);
    error EnforcedPause();

    event GuardianSet(address indexed guardian, bool active);
    event Paused(address indexed guardian);
    event UnpauseRequested(uint256 readyAt);
    event UnpauseCancelled(address indexed guardian);
    event Unpaused(address indexed admin);

    uint256 public constant MIN_UNPAUSE_DELAY = 1 hours;

    address public admin;
    uint256 public unpauseDelay;
    mapping(address => bool) public isGuardian;
    bool public paused;
    /// Time from which `unpause()` may run; 0 means no restart was requested.
    uint256 public unpauseReadyAt;

    constructor(address admin_, address guardian_, uint256 unpauseDelay_) {
        revert("Write your solution here");
    }

    modifier onlyAdmin() {
        revert("Write your solution here");
        _;
    }

    modifier onlyGuardian() {
        revert("Write your solution here");
        _;
    }

    function setGuardian(address guardian, bool active) external onlyAdmin {
        revert("Write your solution here");
    }

    function pause() external onlyGuardian {
        revert("Write your solution here");
    }

    function requestUnpause() external onlyAdmin {
        revert("Write your solution here");
    }

    function cancelUnpause() external onlyGuardian {
        revert("Write your solution here");
    }

    function unpause() external onlyAdmin {
        revert("Write your solution here");
    }

    function requireNotPaused() external view {
        revert("Write your solution here");
    }
}

/// A ledger that stops taking deposits while paused but always lets users withdraw.
contract BreakerVault1238 {
    error InsufficientBalance(uint256 requested, uint256 available);

    CircuitBreaker1238 public immutable breaker;
    mapping(address => uint256) public balanceOf;

    constructor(CircuitBreaker1238 breaker_) {
        breaker = breaker_;
    }

    function deposit(uint256 amount) external {
        breaker.requireNotPaused();
        balanceOf[msg.sender] += amount;
    }

    function withdraw(uint256 amount) external {
        uint256 available = balanceOf[msg.sender];
        if (amount > available) revert InsufficientBalance(amount, available);
        balanceOf[msg.sender] = available - amount;
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract CircuitBreakerTest is Test {
    event GuardianSet(address indexed guardian, bool active);
    event Paused(address indexed guardian);
    event UnpauseRequested(uint256 readyAt);
    event UnpauseCancelled(address indexed guardian);
    event Unpaused(address indexed admin);

    uint256 internal constant DELAY = 1 days;
    uint256 internal constant T0 = 1_000_000;

    address internal admin = makeAddr("admin");
    address internal guardian = makeAddr("guardian");
    address internal stranger = makeAddr("stranger");
    address internal alice = makeAddr("alice");

    CircuitBreaker1238 internal breaker;
    BreakerVault1238 internal vault;

    function setUp() public {
        vm.warp(T0);
        breaker = new CircuitBreaker1238(admin, guardian, DELAY);
        vault = new BreakerVault1238(breaker);
    }

    function _pause() internal {
        vm.prank(guardian);
        breaker.pause();
    }

    function _request() internal {
        vm.prank(admin);
        breaker.requestUnpause();
    }

    function test_constructor_validates_and_stores_the_configuration() public {
        assertEq(breaker.admin(), admin);
        assertEq(breaker.unpauseDelay(), DELAY);
        assertTrue(breaker.isGuardian(guardian));
        assertFalse(breaker.isGuardian(admin));
        assertFalse(breaker.paused());

        vm.expectRevert(CircuitBreaker1238.ZeroAddress.selector);
        new CircuitBreaker1238(address(0), guardian, DELAY);
        vm.expectRevert(CircuitBreaker1238.ZeroAddress.selector);
        new CircuitBreaker1238(admin, address(0), DELAY);
        vm.expectRevert(abi.encodeWithSelector(CircuitBreaker1238.DelayTooShort.selector, 0, 1 hours));
        new CircuitBreaker1238(admin, guardian, 0);
        vm.expectRevert(abi.encodeWithSelector(CircuitBreaker1238.DelayTooShort.selector, 1 hours - 1, 1 hours));
        new CircuitBreaker1238(admin, guardian, 1 hours - 1);
        new CircuitBreaker1238(admin, guardian, 1 hours);
    }

    function test_guardian_pauses_at_once_and_deposits_stop_but_withdrawals_work() public {
        vm.prank(alice);
        vault.deposit(100);

        vm.expectEmit(true, false, false, false, address(breaker));
        emit Paused(guardian);
        _pause();
        assertTrue(breaker.paused());

        vm.prank(alice);
        vm.expectRevert(CircuitBreaker1238.EnforcedPause.selector);
        vault.deposit(1);
        vm.prank(alice);
        vault.withdraw(40);
        assertEq(vault.balanceOf(alice), 60);
    }

    function test_roles_do_not_overlap() public {
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(CircuitBreaker1238.NotGuardian.selector, stranger));
        breaker.pause();
        vm.prank(admin);
        vm.expectRevert(abi.encodeWithSelector(CircuitBreaker1238.NotGuardian.selector, admin));
        breaker.pause();

        _pause();
        vm.prank(guardian);
        vm.expectRevert(abi.encodeWithSelector(CircuitBreaker1238.NotAdmin.selector, guardian));
        breaker.requestUnpause();
        _request();
        vm.warp(T0 + DELAY);
        vm.prank(guardian);
        vm.expectRevert(abi.encodeWithSelector(CircuitBreaker1238.NotAdmin.selector, guardian));
        breaker.unpause();
        vm.prank(admin);
        vm.expectRevert(abi.encodeWithSelector(CircuitBreaker1238.NotGuardian.selector, admin));
        breaker.cancelUnpause();
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(CircuitBreaker1238.NotGuardian.selector, stranger));
        breaker.cancelUnpause();
        assertTrue(breaker.paused());
    }

    function test_pausing_twice_reverts() public {
        _pause();
        vm.prank(guardian);
        vm.expectRevert(CircuitBreaker1238.AlreadyPaused.selector);
        breaker.pause();
    }

    function test_unpause_waits_for_the_full_delay() public {
        _pause();
        vm.expectEmit(false, false, false, true, address(breaker));
        emit UnpauseRequested(T0 + DELAY);
        _request();
        assertEq(breaker.unpauseReadyAt(), T0 + DELAY);

        vm.warp(T0 + DELAY - 1);
        vm.prank(admin);
        vm.expectRevert(abi.encodeWithSelector(CircuitBreaker1238.UnpauseNotReady.selector, T0 + DELAY, T0 + DELAY - 1));
        breaker.unpause();
        assertTrue(breaker.paused());

        vm.warp(T0 + DELAY);
        vm.expectEmit(true, false, false, false, address(breaker));
        emit Unpaused(admin);
        vm.prank(admin);
        breaker.unpause();
        assertFalse(breaker.paused());
        assertEq(breaker.unpauseReadyAt(), 0);
        vm.prank(alice);
        vault.deposit(5);
        assertEq(vault.balanceOf(alice), 5);
    }

    function test_state_checks_of_requests_and_unpause() public {
        vm.prank(admin);
        vm.expectRevert(CircuitBreaker1238.NotPaused.selector);
        breaker.requestUnpause();
        vm.prank(admin);
        vm.expectRevert(CircuitBreaker1238.NotPaused.selector);
        breaker.unpause();
        vm.prank(guardian);
        vm.expectRevert(CircuitBreaker1238.NoUnpauseRequested.selector);
        breaker.cancelUnpause();

        _pause();
        vm.prank(admin);
        vm.expectRevert(CircuitBreaker1238.NoUnpauseRequested.selector);
        breaker.unpause();

        _request();
        vm.warp(T0 + 3 hours);
        vm.prank(admin);
        vm.expectRevert(abi.encodeWithSelector(CircuitBreaker1238.UnpauseAlreadyRequested.selector, T0 + DELAY));
        breaker.requestUnpause();
        assertEq(breaker.unpauseReadyAt(), T0 + DELAY);
    }

    function test_guardian_vetoes_a_request_and_the_next_one_waits_again() public {
        _pause();
        _request();
        vm.warp(T0 + 2 hours);

        vm.expectEmit(true, false, false, false, address(breaker));
        emit UnpauseCancelled(guardian);
        vm.prank(guardian);
        breaker.cancelUnpause();
        assertTrue(breaker.paused());
        assertEq(breaker.unpauseReadyAt(), 0);

        vm.warp(T0 + DELAY + 1);
        vm.prank(admin);
        vm.expectRevert(CircuitBreaker1238.NoUnpauseRequested.selector);
        breaker.unpause();

        _request();
        assertEq(breaker.unpauseReadyAt(), T0 + DELAY + 1 + DELAY);
        vm.prank(guardian);
        vm.expectRevert(CircuitBreaker1238.AlreadyPaused.selector);
        breaker.pause();
    }

    function test_a_new_pause_after_unpause_starts_clean() public {
        _pause();
        _request();
        vm.warp(T0 + DELAY);
        vm.prank(admin);
        breaker.unpause();

        vm.prank(guardian);
        breaker.pause();
        assertTrue(breaker.paused());
        assertEq(breaker.unpauseReadyAt(), 0);
        vm.prank(admin);
        vm.expectRevert(CircuitBreaker1238.NoUnpauseRequested.selector);
        breaker.unpause();
    }

    function test_admin_manages_the_guardian_set() public {
        address bot = makeAddr("bot");
        vm.prank(stranger);
        vm.expectRevert(abi.encodeWithSelector(CircuitBreaker1238.NotAdmin.selector, stranger));
        breaker.setGuardian(bot, true);
        vm.prank(guardian);
        vm.expectRevert(abi.encodeWithSelector(CircuitBreaker1238.NotAdmin.selector, guardian));
        breaker.setGuardian(bot, true);
        vm.prank(admin);
        vm.expectRevert(CircuitBreaker1238.ZeroAddress.selector);
        breaker.setGuardian(address(0), true);

        vm.expectEmit(true, false, false, true, address(breaker));
        emit GuardianSet(bot, true);
        vm.prank(admin);
        breaker.setGuardian(bot, true);
        vm.prank(bot);
        breaker.pause();
        assertTrue(breaker.paused());

        vm.prank(admin);
        breaker.setGuardian(bot, false);
        _request();
        vm.prank(bot);
        vm.expectRevert(abi.encodeWithSelector(CircuitBreaker1238.NotGuardian.selector, bot));
        breaker.cancelUnpause();
    }

    function testFuzz_unpause_is_possible_exactly_from_the_ready_time(uint256 waited) public {
        waited = bound(waited, 0, 30 days);
        _pause();
        _request();
        vm.warp(T0 + waited);
        vm.prank(admin);
        if (waited < DELAY) {
            vm.expectRevert(
                abi.encodeWithSelector(CircuitBreaker1238.UnpauseNotReady.selector, T0 + DELAY, T0 + waited)
            );
            breaker.unpause();
            assertTrue(breaker.paused());
        } else {
            breaker.unpause();
            assertFalse(breaker.paused());
        }
    }
}

/// Random sequences of calls from the three kinds of callers, with ghost variables that record rule violations.
contract BreakerHandler1238 is Test {
    CircuitBreaker1238 public breaker;
    address public admin;
    address public guardian;
    address public stranger;

    uint256 public earlyUnpauses;
    uint256 public unauthorizedSuccesses;
    uint256 public successfulUnpauses;
    uint256 internal requestedAt;

    constructor(CircuitBreaker1238 breaker_, address admin_, address guardian_, address stranger_) {
        breaker = breaker_;
        admin = admin_;
        guardian = guardian_;
        stranger = stranger_;
    }

    /// Mostly the role that is allowed to make the call, sometimes the other role or a stranger.
    function _caller(uint256 seed, address right) internal view returns (address) {
        uint256 pick = seed % 5;
        if (pick < 3) return right;
        if (pick == 3) return right == admin ? guardian : admin;
        return stranger;
    }

    function pause(uint256 seed) external {
        address caller = _caller(seed, guardian);
        vm.prank(caller);
        try breaker.pause() {
            if (caller != guardian) unauthorizedSuccesses++;
        } catch {}
    }

    function requestUnpause(uint256 seed) external {
        address caller = _caller(seed, admin);
        vm.prank(caller);
        try breaker.requestUnpause() {
            if (caller != admin) unauthorizedSuccesses++;
            requestedAt = block.timestamp;
        } catch {}
    }

    function cancelUnpause(uint256 seed) external {
        address caller = _caller(seed, guardian);
        vm.prank(caller);
        try breaker.cancelUnpause() {
            if (caller != guardian) unauthorizedSuccesses++;
        } catch {}
    }

    function unpause(uint256 seed) external {
        address caller = _caller(seed, admin);
        vm.prank(caller);
        try breaker.unpause() {
            if (caller != admin) unauthorizedSuccesses++;
            successfulUnpauses++;
            if (block.timestamp < requestedAt + breaker.unpauseDelay()) earlyUnpauses++;
        } catch {}
    }

    function wait(uint256 seconds_) external {
        skip(bound(seconds_, 1, 2 days));
    }
}

/// forge-config: default.invariant.runs = 64
/// forge-config: default.invariant.depth = 100
contract CircuitBreakerInvariantTest is StdInvariant, Test {
    CircuitBreaker1238 internal breaker;
    BreakerHandler1238 internal handler;

    function setUp() public {
        vm.warp(1_000_000);
        address admin = makeAddr("admin");
        address guardian = makeAddr("guardian");
        breaker = new CircuitBreaker1238(admin, guardian, 1 days);
        handler = new BreakerHandler1238(breaker, admin, guardian, makeAddr("stranger"));
        targetContract(address(handler));
    }

    function invariant_a_pending_request_exists_only_while_paused() public view {
        if (breaker.unpauseReadyAt() != 0) assertTrue(breaker.paused());
    }

    function invariant_no_unpause_happens_before_the_delay() public view {
        assertEq(handler.earlyUnpauses(), 0);
    }

    function invariant_only_the_right_role_changes_the_state() public view {
        assertEq(handler.unauthorizedSuccesses(), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the guardian's power is one-directional: everything it can do reduces risk (stop, veto), so a stolen
guardian key can at worst freeze the protocol until the admin's delayed restart. The admin's power is slow: even
with a stolen admin key, a restart is visible for `unpauseDelay` seconds and any guardian can cancel it. The two
sets do not overlap, so the cheapest path to restart a hacked protocol needs both the delay and the absence of
a watching guardian. The pending request is state that must be cleared on every path that leaves it meaningless
(cancel, unpause), which is what the invariant `pending request implies paused` checks.

**Solidity concepts:**

- Modifiers wrap a function body; check the role, then the state
  ([function modifiers](https://docs.soliditylang.org/en/latest/contracts.html#function-modifiers)).
- Custom errors with arguments make test assertions exact and give a reviewer the numbers
  ([errors](https://docs.soliditylang.org/en/latest/contracts.html#errors)).
- `admin` and `unpauseDelay` are written once in the constructor and have no setter, so nobody can change them later;
  `MIN_UNPAUSE_DELAY` is a `constant` compiled into the code
  ([constant and immutable](https://docs.soliditylang.org/en/latest/contracts.html#constant-and-immutable-state-variables)).
- OpenZeppelin's [Pausable](https://docs.openzeppelin.com/contracts/5.x/api/utils#Pausable) has one `paused` flag
  and no delay; this contract adds the two-role split and the delayed exit on top of the same idea.
- Foundry: `vm.warp` moves `block.timestamp`; a handler contract plus `invariant_` functions run random call
  sequences against properties ([invariant testing](https://getfoundry.sh/forge/invariant-testing)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {StdInvariant} from "forge-std/StdInvariant.sol";

contract CircuitBreaker1238 {
    error NotAdmin(address caller);
    error NotGuardian(address caller);
    error ZeroAddress();
    error DelayTooShort(uint256 delay, uint256 minDelay);
    error AlreadyPaused();
    error NotPaused();
    error UnpauseAlreadyRequested(uint256 readyAt);
    error NoUnpauseRequested();
    error UnpauseNotReady(uint256 readyAt, uint256 currentTime);
    error EnforcedPause();

    event GuardianSet(address indexed guardian, bool active);
    event Paused(address indexed guardian);
    event UnpauseRequested(uint256 readyAt);
    event UnpauseCancelled(address indexed guardian);
    event Unpaused(address indexed admin);

    uint256 public constant MIN_UNPAUSE_DELAY = 1 hours;

    address public admin;
    uint256 public unpauseDelay;
    mapping(address => bool) public isGuardian;
    bool public paused;
    /// Time from which `unpause()` may run; 0 means no restart was requested.
    uint256 public unpauseReadyAt;

    constructor(address admin_, address guardian_, uint256 unpauseDelay_) {
        if (admin_ == address(0) || guardian_ == address(0)) revert ZeroAddress();
        if (unpauseDelay_ < MIN_UNPAUSE_DELAY) revert DelayTooShort(unpauseDelay_, MIN_UNPAUSE_DELAY);
        admin = admin_;
        unpauseDelay = unpauseDelay_;
        isGuardian[guardian_] = true;
        emit GuardianSet(guardian_, true);
    }

    modifier onlyAdmin() {
        if (msg.sender != admin) revert NotAdmin(msg.sender);
        _;
    }

    modifier onlyGuardian() {
        if (!isGuardian[msg.sender]) revert NotGuardian(msg.sender);
        _;
    }

    function setGuardian(address guardian, bool active) external onlyAdmin {
        if (guardian == address(0)) revert ZeroAddress();
        isGuardian[guardian] = active;
        emit GuardianSet(guardian, active);
    }

    function pause() external onlyGuardian {
        if (paused) revert AlreadyPaused();
        paused = true;
        emit Paused(msg.sender);
    }

    function requestUnpause() external onlyAdmin {
        if (!paused) revert NotPaused();
        if (unpauseReadyAt != 0) revert UnpauseAlreadyRequested(unpauseReadyAt);
        unpauseReadyAt = block.timestamp + unpauseDelay;
        emit UnpauseRequested(unpauseReadyAt);
    }

    function cancelUnpause() external onlyGuardian {
        if (unpauseReadyAt == 0) revert NoUnpauseRequested();
        unpauseReadyAt = 0;
        emit UnpauseCancelled(msg.sender);
    }

    function unpause() external onlyAdmin {
        if (!paused) revert NotPaused();
        if (unpauseReadyAt == 0) revert NoUnpauseRequested();
        if (block.timestamp < unpauseReadyAt) revert UnpauseNotReady(unpauseReadyAt, block.timestamp);
        paused = false;
        unpauseReadyAt = 0;
        emit Unpaused(msg.sender);
    }

    function requireNotPaused() external view {
        if (paused) revert EnforcedPause();
    }
}

/// A ledger that stops taking deposits while paused but always lets users withdraw.
contract BreakerVault1238 {
    error InsufficientBalance(uint256 requested, uint256 available);

    CircuitBreaker1238 public immutable breaker;
    mapping(address => uint256) public balanceOf;

    constructor(CircuitBreaker1238 breaker_) {
        breaker = breaker_;
    }

    function deposit(uint256 amount) external {
        breaker.requireNotPaused();
        balanceOf[msg.sender] += amount;
    }

    function withdraw(uint256 amount) external {
        uint256 available = balanceOf[msg.sender];
        if (amount > available) revert InsufficientBalance(amount, available);
        balanceOf[msg.sender] = available - amount;
    }
}
```

Full tested solution: [`solidity/src/solutions/p1238_emergency_pause_roles.sol`](../solidity/src/solutions/p1238_emergency_pause_roles.sol)

</details>
