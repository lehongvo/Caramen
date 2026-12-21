# Problem 1201: Handler-Based Invariant Campaign for a Lending Pool (Ghost Variables)

- **Difficulty:** Medium
- **Topics:** Foundry invariant tests, handler contract, ghost variables, `bound`, `try`/`catch` exploration, `targetSelector`, mutation check
- **Source:** Original · [Foundry: invariant testing](https://getfoundry.sh/forge/invariant-testing), [Foundry: bound](https://getfoundry.sh/reference/forge-std/bound), [Foundry: prank](https://getfoundry.sh/reference/cheatcodes/prank)

## Real-world context

**From job descriptions:** a blockchain security role at Rain that lists "fuzzing and invariant tests" among the skills it asks for ([Rain: Senior Blockchain Security Engineer](https://jobs.ashbyhq.com/rain/aa39ee38-a16f-4538-9137-fa517c66fd6b)).

Lending protocols are tested with a handler contract: the fuzzer calls a few bounded actions, and ghost variables keep a second set of books that the invariants compare against the protocol's own accounting. A pool that is only checked with single-call unit tests tends to hide bugs that appear after a specific sequence of calls.

## Problem

`LendingPool1201` (given) is a single-asset pool without interest. Users `supply(amount)` tokens, `withdraw(amount)` them, `borrow(amount)` against their own supply and `repay(amount)`. Its rules:

- A position must stay covered: after every `withdraw` or `borrow`, `2 * debt[user] <= supplied[user]`, otherwise the call reverts with `PositionNotCovered(user)`.
- `withdraw` and `borrow` cannot take more than the pool's cash, `totalSupplied - totalBorrowed`.
- `totalSupplied` and `totalBorrowed` are the sums of the per-user `supplied` and `debt`, and the pool's token balance is exactly its cash.

Write the two contracts that turn this into an invariant campaign.

**`PoolHandler1201`**: the only contract the fuzzer calls. It drives three actors (`actors(i)`, given). In every function `actor = actors[actorSeed % actors.length]`, and the four ghost counters change only when the pool call succeeded.

- `supply(uint256 actorSeed, uint256 amount)`: `amount = bound(amount, 1, 1e24)`; mint `amount` to the actor, then as the actor approve the pool and call `pool.supply(amount)`; `ghostSupplied += amount`. It never reverts.
- `withdraw(uint256 actorSeed, uint256 amount)`: if the actor has nothing supplied, return. Otherwise `amount = bound(amount, 1, supplied)`: the amount is **not** limited by the collateral rule or the cash, so the pool must be able to reject it. Call `pool.withdraw(amount)` as the actor inside `try`/`catch`; on success `ghostWithdrawn += amount`.
- `borrow(uint256 actorSeed, uint256 amount)`: if the actor has nothing supplied, return. Otherwise `amount = bound(amount, 1, 2 * supplied)` and call `pool.borrow(amount)` as the actor inside `try`/`catch`; on success `ghostBorrowed += amount`.
- `repay(uint256 actorSeed, uint256 amount)`: if the actor has no debt, return. Otherwise `amount = bound(amount, 1, debt)`, approve the pool and call `pool.repay(amount)` as the actor; `ghostRepaid += amount`. It never reverts.

**`PoolChecks1201`**: five checks, each a `view` function that reverts (use `assertEq`/`assertTrue`/`assertLe`) when its property is broken:

- `checkSupplyMatchesGhosts()`: `pool.totalSupplied() == ghostSupplied - ghostWithdrawn`.
- `checkBorrowMatchesGhosts()`: `pool.totalBorrowed() == ghostBorrowed - ghostRepaid`.
- `checkTotalsAreSumsOfPositions()`: over all actors, the sum of `pool.supplied` equals `pool.totalSupplied()` and the sum of `pool.debt` equals `pool.totalBorrowed()`.
- `checkCashMatchesTokenBalance()`: `token.balanceOf(pool) == totalSupplied - totalBorrowed`.
- `checkEveryPositionIsCovered()`: for every actor, `2 * debt <= supplied`.

The pool, the token, the five mutant pools, the handler's state (the `ghost...` counters, `actors`), the constructors and all tests are given.

How you are graded. `PoolInvariantTest1201` runs your checks as invariants (64 runs of depth 64, `fail_on_revert` on, so a handler that reverts is a failure) against the correct pool. `PoolMutantHunt1201` replays a fixed pseudo-random walk of 200 handler calls, runs all five checks after every call, and requires that the checks never fail on the correct pool, that the walk reaches every action (all four ghost counters end above zero), and that the walk fails on each of the five mutant pools: `UncoveredWithdrawPool1201` (`withdraw` skips the collateral rule), `RepayKeepsTotalPool1201` (`repay` forgets `totalBorrowed`), `BorrowWithoutPayoutPool1201` (`borrow` books the debt but sends no tokens), `SupplyCountsTwicePool1201` (`supply` adds to `totalSupplied` twice) and `HalfCoverPool1201` (`borrow` demands only 100% cover).

## Examples

```text
ghostSupplied = 900, ghostWithdrawn = 100  -> pool.totalSupplied() must be 800
actor supplies 100 and borrows 50          -> covered (2 * 50 <= 100)
the same actor then tries to withdraw 60   -> the pool reverts, the handler's catch swallows it,
                                              ghostWithdrawn stays 0
UncoveredWithdrawPool1201 lets that withdraw through -> checkEveryPositionIsCovered fails
BorrowWithoutPayoutPool1201: totalBorrowed = 50 but the pool still holds all tokens
                                              -> checkCashMatchesTokenBalance fails
```

## Constraints

- Use `bound`, never `vm.assume`: the grader passes raw values and discards nothing.
- Use only `pool`, `token`, `actors` and cheatcodes. The ghost counters are updated by the handler only.

## Hints

1. A handler that always picks valid arguments can never expose a pool that fails to reject invalid ones. `withdraw` and `borrow` therefore try amounts the pool should refuse, and the ghost counters follow what the pool actually did.
2. Read the pool's state (`supplied`, `debt`) before the prank: `vm.prank` applies to the next external call, and a state read is an external call.
3. Each mutant breaks exactly one of the five properties. Ask for each check which wrong totals it would see.

## Starter code

Write your code in [`solidity/src/practice/p1201_handler_invariant_ghost_variables.sol`](../solidity/src/practice/p1201_handler_invariant_ghost_variables.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1201_handler_invariant_ghost_variables.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {StdAssertions} from "forge-std/StdAssertions.sol";
import {StdInvariant} from "forge-std/StdInvariant.sol";
import {StdUtils} from "forge-std/StdUtils.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";

/// Test token with a public mint. Given.
contract Token1201 is ERC20 {
    constructor() ERC20("Pool Token", "PT") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

/// The correct pool. Given.
contract LendingPool1201 {
    error ZeroAmount();
    error InsufficientSupply(uint256 supplied, uint256 requested);
    error InsufficientLiquidity(uint256 available, uint256 requested);
    error PositionNotCovered(address account);
    error RepayExceedsDebt(uint256 debt, uint256 requested);

    Token1201 public immutable token;
    uint256 public totalSupplied;
    uint256 public totalBorrowed;
    mapping(address => uint256) public supplied;
    mapping(address => uint256) public debt;

    constructor(Token1201 token_) {
        token = token_;
    }

    function cash() public view returns (uint256) {
        return totalSupplied - totalBorrowed;
    }

    function supply(uint256 amount) external virtual {
        if (amount == 0) revert ZeroAmount();
        supplied[msg.sender] += amount;
        totalSupplied += amount;
        token.transferFrom(msg.sender, address(this), amount);
    }

    function withdraw(uint256 amount) external virtual {
        if (amount == 0) revert ZeroAmount();
        uint256 mine = supplied[msg.sender];
        if (amount > mine) revert InsufficientSupply(mine, amount);
        if (amount > cash()) revert InsufficientLiquidity(cash(), amount);
        if (2 * debt[msg.sender] > mine - amount) revert PositionNotCovered(msg.sender);
        supplied[msg.sender] = mine - amount;
        totalSupplied -= amount;
        token.transfer(msg.sender, amount);
    }

    function borrow(uint256 amount) external virtual {
        if (amount == 0) revert ZeroAmount();
        if (amount > cash()) revert InsufficientLiquidity(cash(), amount);
        uint256 newDebt = debt[msg.sender] + amount;
        if (2 * newDebt > supplied[msg.sender]) revert PositionNotCovered(msg.sender);
        debt[msg.sender] = newDebt;
        totalBorrowed += amount;
        token.transfer(msg.sender, amount);
    }

    function repay(uint256 amount) external virtual {
        if (amount == 0) revert ZeroAmount();
        uint256 owed = debt[msg.sender];
        if (amount > owed) revert RepayExceedsDebt(owed, amount);
        debt[msg.sender] = owed - amount;
        totalBorrowed -= amount;
        token.transferFrom(msg.sender, address(this), amount);
    }
}

/// Mutant 1: `withdraw` never checks the collateral rule. Given.
contract UncoveredWithdrawPool1201 is LendingPool1201 {
    constructor(Token1201 token_) LendingPool1201(token_) {}

    function withdraw(uint256 amount) external override {
        if (amount == 0) revert ZeroAmount();
        uint256 mine = supplied[msg.sender];
        if (amount > mine) revert InsufficientSupply(mine, amount);
        if (amount > cash()) revert InsufficientLiquidity(cash(), amount);
        supplied[msg.sender] = mine - amount;
        totalSupplied -= amount;
        token.transfer(msg.sender, amount);
    }
}

/// Mutant 2: `repay` lowers the user's debt but forgets `totalBorrowed`. Given.
contract RepayKeepsTotalPool1201 is LendingPool1201 {
    constructor(Token1201 token_) LendingPool1201(token_) {}

    function repay(uint256 amount) external override {
        if (amount == 0) revert ZeroAmount();
        uint256 owed = debt[msg.sender];
        if (amount > owed) revert RepayExceedsDebt(owed, amount);
        debt[msg.sender] = owed - amount;
        token.transferFrom(msg.sender, address(this), amount);
    }
}

/// Mutant 3: `borrow` books the debt but never sends the tokens. Given.
contract BorrowWithoutPayoutPool1201 is LendingPool1201 {
    constructor(Token1201 token_) LendingPool1201(token_) {}

    function borrow(uint256 amount) external override {
        if (amount == 0) revert ZeroAmount();
        if (amount > cash()) revert InsufficientLiquidity(cash(), amount);
        uint256 newDebt = debt[msg.sender] + amount;
        if (2 * newDebt > supplied[msg.sender]) revert PositionNotCovered(msg.sender);
        debt[msg.sender] = newDebt;
        totalBorrowed += amount;
    }
}

/// Mutant 4: `supply` adds the amount to `totalSupplied` twice. Given.
contract SupplyCountsTwicePool1201 is LendingPool1201 {
    constructor(Token1201 token_) LendingPool1201(token_) {}

    function supply(uint256 amount) external override {
        if (amount == 0) revert ZeroAmount();
        supplied[msg.sender] += amount;
        totalSupplied += amount;
        totalSupplied += amount;
        token.transferFrom(msg.sender, address(this), amount);
    }
}

/// Mutant 5: `borrow` demands only 100% cover instead of 200%. Given.
contract HalfCoverPool1201 is LendingPool1201 {
    constructor(Token1201 token_) LendingPool1201(token_) {}

    function borrow(uint256 amount) external override {
        if (amount == 0) revert ZeroAmount();
        if (amount > cash()) revert InsufficientLiquidity(cash(), amount);
        uint256 newDebt = debt[msg.sender] + amount;
        if (newDebt > supplied[msg.sender]) revert PositionNotCovered(msg.sender);
        debt[msg.sender] = newDebt;
        totalBorrowed += amount;
        token.transfer(msg.sender, amount);
    }
}

/// The only contract the fuzzer calls. YOU write the four actions.
contract PoolHandler1201 is CommonBase, StdUtils {
    LendingPool1201 public immutable pool;
    Token1201 public immutable token;
    address[] public actors;
    uint256 public ghostSupplied;
    uint256 public ghostWithdrawn;
    uint256 public ghostBorrowed;
    uint256 public ghostRepaid;

    constructor(LendingPool1201 pool_, Token1201 token_) {
        pool = pool_;
        token = token_;
        actors.push(address(0xA11CE));
        actors.push(address(0xB0B));
        actors.push(address(0xCA201));
    }

    function actorCount() external view returns (uint256) {
        return actors.length;
    }

    function supply(uint256 actorSeed, uint256 amount) external {
        revert("Write your solution here");
    }

    function withdraw(uint256 actorSeed, uint256 amount) external {
        revert("Write your solution here");
    }

    function borrow(uint256 actorSeed, uint256 amount) external {
        revert("Write your solution here");
    }

    function repay(uint256 actorSeed, uint256 amount) external {
        revert("Write your solution here");
    }
}

/// The five properties. YOU write the bodies.
contract PoolChecks1201 is CommonBase, StdAssertions {
    LendingPool1201 public immutable pool;
    Token1201 public immutable token;
    PoolHandler1201 public immutable handler;

    constructor(LendingPool1201 pool_, Token1201 token_, PoolHandler1201 handler_) {
        pool = pool_;
        token = token_;
        handler = handler_;
    }

    function checkSupplyMatchesGhosts() public view {
        revert("Write your solution here");
    }

    function checkBorrowMatchesGhosts() public view {
        revert("Write your solution here");
    }

    function checkTotalsAreSumsOfPositions() public view {
        revert("Write your solution here");
    }

    function checkCashMatchesTokenBalance() public view {
        revert("Write your solution here");
    }

    function checkEveryPositionIsCovered() public view {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract PoolInvariantTest1201 is Test {
    PoolChecks1201 internal checks;

    function setUp() public {
        Token1201 token = new Token1201();
        LendingPool1201 pool = new LendingPool1201(token);
        PoolHandler1201 handler = new PoolHandler1201(pool, token);
        checks = new PoolChecks1201(pool, token, handler);

        bytes4[] memory selectors = new bytes4[](4);
        selectors[0] = PoolHandler1201.supply.selector;
        selectors[1] = PoolHandler1201.withdraw.selector;
        selectors[2] = PoolHandler1201.borrow.selector;
        selectors[3] = PoolHandler1201.repay.selector;
        targetContract(address(handler));
        targetSelector(FuzzSelector({addr: address(handler), selectors: selectors}));
    }

    /// forge-config: default.invariant.runs = 64
    /// forge-config: default.invariant.depth = 64
    /// forge-config: default.invariant.fail_on_revert = true
    function invariant_supply_matches_the_ghost_counters() public view {
        checks.checkSupplyMatchesGhosts();
    }

    /// forge-config: default.invariant.runs = 64
    /// forge-config: default.invariant.depth = 64
    /// forge-config: default.invariant.fail_on_revert = true
    function invariant_borrow_matches_the_ghost_counters() public view {
        checks.checkBorrowMatchesGhosts();
    }

    /// forge-config: default.invariant.runs = 64
    /// forge-config: default.invariant.depth = 64
    /// forge-config: default.invariant.fail_on_revert = true
    function invariant_totals_are_sums_of_positions() public view {
        checks.checkTotalsAreSumsOfPositions();
    }

    /// forge-config: default.invariant.runs = 64
    /// forge-config: default.invariant.depth = 64
    /// forge-config: default.invariant.fail_on_revert = true
    function invariant_cash_matches_the_token_balance() public view {
        checks.checkCashMatchesTokenBalance();
    }

    /// forge-config: default.invariant.runs = 64
    /// forge-config: default.invariant.depth = 64
    /// forge-config: default.invariant.fail_on_revert = true
    function invariant_every_position_is_covered() public view {
        checks.checkEveryPositionIsCovered();
    }
}

/// Replays one fixed walk against a pool and grades the checks by mutation. Given.
contract PoolMutantHunt1201 is Test {
    uint256 internal constant STEPS = 200;

    function _deploy(uint256 kind, Token1201 token) internal returns (LendingPool1201) {
        if (kind == 1) return new UncoveredWithdrawPool1201(token);
        if (kind == 2) return new RepayKeepsTotalPool1201(token);
        if (kind == 3) return new BorrowWithoutPayoutPool1201(token);
        if (kind == 4) return new SupplyCountsTwicePool1201(token);
        if (kind == 5) return new HalfCoverPool1201(token);
        return new LendingPool1201(token);
    }

    function _ok(address target, bytes memory data) internal returns (bool ok) {
        (ok,) = target.call(data);
    }

    function _rand(uint256 i, uint256 salt) internal pure returns (uint256) {
        return uint256(keccak256(abi.encode("p1201", i, salt)));
    }

    function _checksPass(PoolChecks1201 checks) internal returns (bool) {
        return _ok(address(checks), abi.encodeCall(checks.checkSupplyMatchesGhosts, ()))
            && _ok(address(checks), abi.encodeCall(checks.checkBorrowMatchesGhosts, ()))
            && _ok(address(checks), abi.encodeCall(checks.checkTotalsAreSumsOfPositions, ()))
            && _ok(address(checks), abi.encodeCall(checks.checkCashMatchesTokenBalance, ()))
            && _ok(address(checks), abi.encodeCall(checks.checkEveryPositionIsCovered, ()));
    }

    /// Runs the walk; true when a handler call reverted or a check failed at any step.
    function _walkFails(uint256 kind) internal returns (bool failed, PoolHandler1201 handler) {
        Token1201 token = new Token1201();
        LendingPool1201 pool = _deploy(kind, token);
        handler = new PoolHandler1201(pool, token);
        PoolChecks1201 checks = new PoolChecks1201(pool, token, handler);

        for (uint256 i = 0; i < STEPS; i++) {
            uint256 action = i < 6 ? 0 : _rand(i, 0) % 4;
            bytes memory data;
            if (action == 0) data = abi.encodeCall(handler.supply, (_rand(i, 1), _rand(i, 2) % 1e22));
            if (action == 1) data = abi.encodeCall(handler.withdraw, (_rand(i, 1), _rand(i, 2)));
            if (action == 2) data = abi.encodeCall(handler.borrow, (_rand(i, 1), _rand(i, 2)));
            if (action == 3) data = abi.encodeCall(handler.repay, (_rand(i, 1), _rand(i, 2)));
            if (!_ok(address(handler), data) || !_checksPass(checks)) return (true, handler);
        }
        return (false, handler);
    }

    function _assertKills(uint256 kind) internal {
        (bool failedOnCorrect,) = _walkFails(0);
        assertFalse(failedOnCorrect, "the campaign must pass on the correct pool");
        (bool failedOnMutant,) = _walkFails(kind);
        assertTrue(failedOnMutant, "the campaign must catch the mutant");
    }

    function test_walk_passes_on_the_correct_pool_and_reaches_every_action() public {
        (bool failed, PoolHandler1201 handler) = _walkFails(0);
        assertFalse(failed);
        assertGt(handler.ghostSupplied(), 0);
        assertGt(handler.ghostWithdrawn(), 0);
        assertGt(handler.ghostBorrowed(), 0);
        assertGt(handler.ghostRepaid(), 0);
    }

    function test_campaign_catches_the_uncovered_withdraw() public {
        _assertKills(1);
    }

    function test_campaign_catches_repay_that_keeps_the_total() public {
        _assertKills(2);
    }

    function test_campaign_catches_borrow_without_payout() public {
        _assertKills(3);
    }

    function test_campaign_catches_supply_counted_twice() public {
        _assertKills(4);
    }

    function test_campaign_catches_borrow_with_half_cover() public {
        _assertKills(5);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the handler is a small state machine around the pool: its actions are valid or at least well-formed, and its ghost counters are an independent record of every successful action. The invariants then say that the pool's own totals, the sum of its per-user books, its token balance and its solvency rule all agree with that record. The two rejected-call actions (`withdraw`, `borrow`) use `try`/`catch` so that a pool which wrongly accepts a call ends up in a state the coverage invariant rejects.

**Solidity concepts:**

- A handler contract narrows the fuzzer to meaningful call sequences; `targetSelector` restricts it to the handler's actions
  ([invariant testing](https://getfoundry.sh/forge/invariant-testing)).
- `bound` maps any `uint256` into a range without discarding the run
  ([bound](https://getfoundry.sh/reference/forge-std/bound)).
- `vm.prank` sets `msg.sender` for the next external call only
  ([prank](https://getfoundry.sh/reference/cheatcodes/prank)).
- `try`/`catch` on an external call lets a handler attempt a call that may revert
  ([try/catch](https://docs.soliditylang.org/en/latest/control-structures.html#try-catch)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {StdAssertions} from "forge-std/StdAssertions.sol";
import {StdInvariant} from "forge-std/StdInvariant.sol";
import {StdUtils} from "forge-std/StdUtils.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";

/// Test token with a public mint. Given.
contract Token1201 is ERC20 {
    constructor() ERC20("Pool Token", "PT") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

/// The correct pool. Given.
contract LendingPool1201 {
    error ZeroAmount();
    error InsufficientSupply(uint256 supplied, uint256 requested);
    error InsufficientLiquidity(uint256 available, uint256 requested);
    error PositionNotCovered(address account);
    error RepayExceedsDebt(uint256 debt, uint256 requested);

    Token1201 public immutable token;
    uint256 public totalSupplied;
    uint256 public totalBorrowed;
    mapping(address => uint256) public supplied;
    mapping(address => uint256) public debt;

    constructor(Token1201 token_) {
        token = token_;
    }

    function cash() public view returns (uint256) {
        return totalSupplied - totalBorrowed;
    }

    function supply(uint256 amount) external virtual {
        if (amount == 0) revert ZeroAmount();
        supplied[msg.sender] += amount;
        totalSupplied += amount;
        token.transferFrom(msg.sender, address(this), amount);
    }

    function withdraw(uint256 amount) external virtual {
        if (amount == 0) revert ZeroAmount();
        uint256 mine = supplied[msg.sender];
        if (amount > mine) revert InsufficientSupply(mine, amount);
        if (amount > cash()) revert InsufficientLiquidity(cash(), amount);
        if (2 * debt[msg.sender] > mine - amount) revert PositionNotCovered(msg.sender);
        supplied[msg.sender] = mine - amount;
        totalSupplied -= amount;
        token.transfer(msg.sender, amount);
    }

    function borrow(uint256 amount) external virtual {
        if (amount == 0) revert ZeroAmount();
        if (amount > cash()) revert InsufficientLiquidity(cash(), amount);
        uint256 newDebt = debt[msg.sender] + amount;
        if (2 * newDebt > supplied[msg.sender]) revert PositionNotCovered(msg.sender);
        debt[msg.sender] = newDebt;
        totalBorrowed += amount;
        token.transfer(msg.sender, amount);
    }

    function repay(uint256 amount) external virtual {
        if (amount == 0) revert ZeroAmount();
        uint256 owed = debt[msg.sender];
        if (amount > owed) revert RepayExceedsDebt(owed, amount);
        debt[msg.sender] = owed - amount;
        totalBorrowed -= amount;
        token.transferFrom(msg.sender, address(this), amount);
    }
}

/// Mutant 1: `withdraw` never checks the collateral rule. Given.
contract UncoveredWithdrawPool1201 is LendingPool1201 {
    constructor(Token1201 token_) LendingPool1201(token_) {}

    function withdraw(uint256 amount) external override {
        if (amount == 0) revert ZeroAmount();
        uint256 mine = supplied[msg.sender];
        if (amount > mine) revert InsufficientSupply(mine, amount);
        if (amount > cash()) revert InsufficientLiquidity(cash(), amount);
        supplied[msg.sender] = mine - amount;
        totalSupplied -= amount;
        token.transfer(msg.sender, amount);
    }
}

/// Mutant 2: `repay` lowers the user's debt but forgets `totalBorrowed`. Given.
contract RepayKeepsTotalPool1201 is LendingPool1201 {
    constructor(Token1201 token_) LendingPool1201(token_) {}

    function repay(uint256 amount) external override {
        if (amount == 0) revert ZeroAmount();
        uint256 owed = debt[msg.sender];
        if (amount > owed) revert RepayExceedsDebt(owed, amount);
        debt[msg.sender] = owed - amount;
        token.transferFrom(msg.sender, address(this), amount);
    }
}

/// Mutant 3: `borrow` books the debt but never sends the tokens. Given.
contract BorrowWithoutPayoutPool1201 is LendingPool1201 {
    constructor(Token1201 token_) LendingPool1201(token_) {}

    function borrow(uint256 amount) external override {
        if (amount == 0) revert ZeroAmount();
        if (amount > cash()) revert InsufficientLiquidity(cash(), amount);
        uint256 newDebt = debt[msg.sender] + amount;
        if (2 * newDebt > supplied[msg.sender]) revert PositionNotCovered(msg.sender);
        debt[msg.sender] = newDebt;
        totalBorrowed += amount;
    }
}

/// Mutant 4: `supply` adds the amount to `totalSupplied` twice. Given.
contract SupplyCountsTwicePool1201 is LendingPool1201 {
    constructor(Token1201 token_) LendingPool1201(token_) {}

    function supply(uint256 amount) external override {
        if (amount == 0) revert ZeroAmount();
        supplied[msg.sender] += amount;
        totalSupplied += amount;
        totalSupplied += amount;
        token.transferFrom(msg.sender, address(this), amount);
    }
}

/// Mutant 5: `borrow` demands only 100% cover instead of 200%. Given.
contract HalfCoverPool1201 is LendingPool1201 {
    constructor(Token1201 token_) LendingPool1201(token_) {}

    function borrow(uint256 amount) external override {
        if (amount == 0) revert ZeroAmount();
        if (amount > cash()) revert InsufficientLiquidity(cash(), amount);
        uint256 newDebt = debt[msg.sender] + amount;
        if (newDebt > supplied[msg.sender]) revert PositionNotCovered(msg.sender);
        debt[msg.sender] = newDebt;
        totalBorrowed += amount;
        token.transfer(msg.sender, amount);
    }
}

/// The only contract the fuzzer calls. YOU write the four actions.
contract PoolHandler1201 is CommonBase, StdUtils {
    LendingPool1201 public immutable pool;
    Token1201 public immutable token;
    address[] public actors;
    uint256 public ghostSupplied;
    uint256 public ghostWithdrawn;
    uint256 public ghostBorrowed;
    uint256 public ghostRepaid;

    constructor(LendingPool1201 pool_, Token1201 token_) {
        pool = pool_;
        token = token_;
        actors.push(address(0xA11CE));
        actors.push(address(0xB0B));
        actors.push(address(0xCA201));
    }

    function actorCount() external view returns (uint256) {
        return actors.length;
    }

    function supply(uint256 actorSeed, uint256 amount) external {
        address actor = actors[actorSeed % actors.length];
        amount = bound(amount, 1, 1e24);
        token.mint(actor, amount);
        vm.startPrank(actor);
        token.approve(address(pool), amount);
        pool.supply(amount);
        vm.stopPrank();
        ghostSupplied += amount;
    }

    function withdraw(uint256 actorSeed, uint256 amount) external {
        address actor = actors[actorSeed % actors.length];
        uint256 mine = pool.supplied(actor);
        if (mine == 0) return;
        amount = bound(amount, 1, mine);
        vm.prank(actor);
        try pool.withdraw(amount) {
            ghostWithdrawn += amount;
        } catch {}
    }

    function borrow(uint256 actorSeed, uint256 amount) external {
        address actor = actors[actorSeed % actors.length];
        uint256 mine = pool.supplied(actor);
        if (mine == 0) return;
        amount = bound(amount, 1, 2 * mine);
        vm.prank(actor);
        try pool.borrow(amount) {
            ghostBorrowed += amount;
        } catch {}
    }

    function repay(uint256 actorSeed, uint256 amount) external {
        address actor = actors[actorSeed % actors.length];
        uint256 owed = pool.debt(actor);
        if (owed == 0) return;
        amount = bound(amount, 1, owed);
        vm.startPrank(actor);
        token.approve(address(pool), amount);
        pool.repay(amount);
        vm.stopPrank();
        ghostRepaid += amount;
    }
}

/// The five properties. YOU write the bodies.
contract PoolChecks1201 is CommonBase, StdAssertions {
    LendingPool1201 public immutable pool;
    Token1201 public immutable token;
    PoolHandler1201 public immutable handler;

    constructor(LendingPool1201 pool_, Token1201 token_, PoolHandler1201 handler_) {
        pool = pool_;
        token = token_;
        handler = handler_;
    }

    function checkSupplyMatchesGhosts() public view {
        assertEq(pool.totalSupplied(), handler.ghostSupplied() - handler.ghostWithdrawn());
    }

    function checkBorrowMatchesGhosts() public view {
        assertEq(pool.totalBorrowed(), handler.ghostBorrowed() - handler.ghostRepaid());
    }

    function checkTotalsAreSumsOfPositions() public view {
        uint256 sumSupplied;
        uint256 sumDebt;
        for (uint256 i = 0; i < handler.actorCount(); i++) {
            address actor = handler.actors(i);
            sumSupplied += pool.supplied(actor);
            sumDebt += pool.debt(actor);
        }
        assertEq(pool.totalSupplied(), sumSupplied);
        assertEq(pool.totalBorrowed(), sumDebt);
    }

    function checkCashMatchesTokenBalance() public view {
        assertEq(token.balanceOf(address(pool)), pool.totalSupplied() - pool.totalBorrowed());
    }

    function checkEveryPositionIsCovered() public view {
        for (uint256 i = 0; i < handler.actorCount(); i++) {
            address actor = handler.actors(i);
            assertLe(2 * pool.debt(actor), pool.supplied(actor));
        }
    }
}
```

Full tested solution: [`solidity/src/solutions/p1201_handler_invariant_ghost_variables.sol`](../solidity/src/solutions/p1201_handler_invariant_ghost_variables.sol)

</details>
