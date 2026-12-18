# Problem 0749: Fuzz and Invariant Suite for a Token (Mutation-Tested)

- **Difficulty:** Hard
- **Topics:** Foundry fuzz tests, `bound`, invariant tests with a handler, ghost variables, property-based testing, mutation testing
- **Source:** Original · [Foundry: testing (fuzz and invariant tests)](https://getfoundry.sh/forge/testing), [Foundry: invariant testing guide](https://getfoundry.sh/guides/invariant-testing), [Foundry: bound](https://getfoundry.sh/reference/forge-std/bound)

## Real-world context

**From job descriptions:** a core protocol node engineer role that lists property-based testing and fuzzing among its requirements ([Matter Labs: Software Engineer, Node](https://jobs.ashbyhq.com/matter-labs/23235c26-230f-42fe-a538-1a82dc18ca92)).

Token and vault audits ship with fuzz and invariant suites, and a suite is only as good as the bugs it catches. Teams therefore plant a bug (a mutant) and expect a red test; this problem grades your properties the same way.

## Problem

`PropertyToken0749` is a minimal ERC-20 with a public `mint(to, amount)` (a test fixture), `burn(amount)` (burns the caller's tokens), `transfer`, `approve` and `transferFrom`. It has no zero-address checks. Its documented behaviour:

- `transfer` and `transferFrom` move exactly `amount` between the two balances; moving tokens to yourself changes nothing; `totalSupply` never changes.
- `transferFrom` lowers the allowance by exactly `amount`, except an allowance of `type(uint256).max`, which means "unlimited" and is never lowered.
- `burn` lowers the caller's balance and `totalSupply` by exactly `amount`.
- Without enough balance or allowance the calls revert (your checks never provoke that).

Four mutants (`SelfTransferCreditToken0749`, `AllowanceNotSpentToken0749`, `UnlimitedAllowanceSpentToken0749`, `BurnKeepsSupplyToken0749`) each break exactly one rule. `TokenHandler0749` (given) drives three actors (`handler.actors(i)`) through `mint`, `burn`, `transfer`, `approve` and `transferFrom` with bounded random arguments and keeps the ghost counters `ghostMinted` and `ghostBurned`.

Complete the six functions of `TokenChecks0749`. Each one is a property: it asserts with `assertEq`/`assertTrue` and must not revert on the correct token for ANY arguments. Never use `vm.assume` (the grader passes raw values and does not discard inputs); shape every input with `bound`.

- `checkTransfer(address from, address to, uint256 minted, uint256 amount)`: mint `bound(minted, 0, 1e30)` to `from`, bound `amount` to `[0, balanceOf(from)]`, transfer `amount` from `from` to `to` (`vm.prank(from)`). Assert it returns `true`, `totalSupply` is unchanged, and the balances changed exactly as documented (including `from == to`).
- `checkTransferFrom(address owner, address spender, address to, uint256 minted, uint256 approved, uint256 amount)`: mint to `owner`, set a finite allowance `bound(approved, 0, type(uint256).max - 1)`, bound `amount` to `[0, min(allowance, balanceOf(owner))]`, call `transferFrom` as `spender`. Assert the return value, the new allowance (`approved - amount`), the balances (including `owner == to`) and the unchanged supply.
- `checkUnlimitedAllowance(address owner, address spender, address to, uint256 minted, uint256 amount)`: same, with `approve(spender, type(uint256).max)`; assert the allowance is still `type(uint256).max` afterwards and the balances moved.
- `checkBurn(address who, uint256 minted, uint256 amount)`: mint, bound `amount` to `[0, balanceOf(who)]`, burn as `who`; assert the balance and `totalSupply` both dropped by exactly `amount`.
- `checkSupplyIsSumOfBalances()` (view): `totalSupply` equals the sum of `balanceOf` over all `handler.actorCount()` actors.
- `checkSupplyIsMintedMinusBurned()` (view): `totalSupply == handler.ghostMinted() - handler.ghostBurned()`.

How you are graded. `TokenFuzzTest0749` runs your four property checks under Foundry's fuzzer and your two supply checks as invariants against the correct token. `MutantHuntTest0749` runs the same checks on 24 fixed pseudo-random argument tuples (the actors appear as `from`, `to`, `owner` and `spender` at random, so equal addresses happen) plus a 60-step handler walk, first on the correct token (no check may revert) and then on each mutant (at least one check must revert, which is how a mutant is "killed").

## Examples

```text
SelfTransferCreditToken0749:      transfer(self, 5) makes balanceOf(self) grow by 5        -> checkTransfer or the sum invariant fails
AllowanceNotSpentToken0749:       transferFrom leaves the allowance unchanged               -> checkTransferFrom fails
UnlimitedAllowanceSpentToken0749: an allowance of type(uint256).max is lowered              -> checkUnlimitedAllowance fails
BurnKeepsSupplyToken0749:         burn lowers the balance but not totalSupply               -> checkBurn or either supply check fails
correct token:                    all six checks pass for every input (256 fuzz runs, 24 fixed tuples, the walk)
```

## Constraints

- The checks may mint directly with `token.mint` (the two supply checks only run on a token that is driven by the handler alone).
- Do not read or write anything of the test contracts; use only `token`, `handler` and cheatcodes.

## Hints

1. Record the "before" values after minting, then compare "after" with `before +/- amount`; for `from == to` the expected change is zero.
2. A mutant that only misbehaves when `from == to` or when the allowance is `type(uint256).max` is invisible to a test that never produces that input: handle those cases explicitly in the check.
3. The supply checks only make sense because the handler is the only way tokens are created or destroyed, so every wei is accounted for by the ghost counters or by an actor balance.

## Starter code

Write your code in [`solidity/src/practice/p0749_fuzz_and_invariant_tests.sol`](../solidity/src/practice/p0749_fuzz_and_invariant_tests.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0749_fuzz_and_invariant_tests.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {StdAssertions} from "forge-std/StdAssertions.sol";
import {StdUtils} from "forge-std/StdUtils.sol";

interface IToken0749 {
    function totalSupply() external view returns (uint256);
    function balanceOf(address account) external view returns (uint256);
    function allowance(address owner, address spender) external view returns (uint256);
    function mint(address to, uint256 amount) external;
    function burn(uint256 amount) external;
    function transfer(address to, uint256 amount) external returns (bool);
    function approve(address spender, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
}

/// The correct token. Given.
contract PropertyToken0749 is IToken0749 {
    error InsufficientBalance(address account, uint256 balance, uint256 needed);
    error InsufficientAllowance(address spender, uint256 allowance, uint256 needed);

    uint256 public totalSupply;
    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    function mint(address to, uint256 amount) external {
        totalSupply += amount;
        balanceOf[to] += amount;
    }

    function burn(uint256 amount) external virtual {
        uint256 balance = balanceOf[msg.sender];
        if (balance < amount) revert InsufficientBalance(msg.sender, balance, amount);
        balanceOf[msg.sender] = balance - amount;
        totalSupply -= amount;
    }

    function approve(address spender, uint256 amount) external returns (bool) {
        allowance[msg.sender][spender] = amount;
        return true;
    }

    function transfer(address to, uint256 amount) external returns (bool) {
        _transfer(msg.sender, to, amount);
        return true;
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        _spendAllowance(from, msg.sender, amount);
        _transfer(from, to, amount);
        return true;
    }

    function _spendAllowance(address owner, address spender, uint256 amount) internal virtual {
        uint256 allowed = allowance[owner][spender];
        if (allowed == type(uint256).max) return;
        if (allowed < amount) revert InsufficientAllowance(spender, allowed, amount);
        allowance[owner][spender] = allowed - amount;
    }

    function _transfer(address from, address to, uint256 amount) internal virtual {
        uint256 fromBalance = balanceOf[from];
        if (fromBalance < amount) revert InsufficientBalance(from, fromBalance, amount);
        balanceOf[from] = fromBalance - amount;
        balanceOf[to] += amount;
    }
}

/// Mutant 1: reads the receiver balance before the debit, so a transfer to yourself credits you. Given.
contract SelfTransferCreditToken0749 is PropertyToken0749 {
    function _transfer(address from, address to, uint256 amount) internal override {
        uint256 fromBalance = balanceOf[from];
        uint256 toBalance = balanceOf[to];
        if (fromBalance < amount) revert InsufficientBalance(from, fromBalance, amount);
        balanceOf[from] = fromBalance - amount;
        balanceOf[to] = toBalance + amount;
    }
}

/// Mutant 2: checks the allowance but never lowers it. Given.
contract AllowanceNotSpentToken0749 is PropertyToken0749 {
    function _spendAllowance(address owner, address spender, uint256 amount) internal view override {
        uint256 allowed = allowance[owner][spender];
        if (allowed < amount) revert InsufficientAllowance(spender, allowed, amount);
    }
}

/// Mutant 3: lowers every allowance, including the "unlimited" one. Given.
contract UnlimitedAllowanceSpentToken0749 is PropertyToken0749 {
    function _spendAllowance(address owner, address spender, uint256 amount) internal override {
        uint256 allowed = allowance[owner][spender];
        if (allowed < amount) revert InsufficientAllowance(spender, allowed, amount);
        allowance[owner][spender] = allowed - amount;
    }
}

/// Mutant 4: burn lowers the balance but forgets `totalSupply`. Given.
contract BurnKeepsSupplyToken0749 is PropertyToken0749 {
    function burn(uint256 amount) external override {
        uint256 balance = balanceOf[msg.sender];
        if (balance < amount) revert InsufficientBalance(msg.sender, balance, amount);
        balanceOf[msg.sender] = balance - amount;
    }
}

/// Drives three actors through random token calls and counts what was minted and burned. Given.
contract TokenHandler0749 is CommonBase, StdUtils {
    IToken0749 public immutable token;
    address[] public actors;
    uint256 public ghostMinted;
    uint256 public ghostBurned;

    constructor(IToken0749 token_) {
        token = token_;
        actors.push(address(0xA11CE));
        actors.push(address(0xB0B));
        actors.push(address(0xCA201));
    }

    function actorCount() external view returns (uint256) {
        return actors.length;
    }

    function mint(uint256 actorSeed, uint256 amount) external {
        amount = bound(amount, 0, 1e30);
        token.mint(_actor(actorSeed), amount);
        ghostMinted += amount;
    }

    function burn(uint256 actorSeed, uint256 amount) external {
        address who = _actor(actorSeed);
        amount = bound(amount, 0, token.balanceOf(who));
        vm.prank(who);
        token.burn(amount);
        ghostBurned += amount;
    }

    function transfer(uint256 fromSeed, uint256 toSeed, uint256 amount) external {
        address from = _actor(fromSeed);
        amount = bound(amount, 0, token.balanceOf(from));
        vm.prank(from);
        token.transfer(_actor(toSeed), amount);
    }

    function approve(uint256 ownerSeed, uint256 spenderSeed, uint256 amount) external {
        vm.prank(_actor(ownerSeed));
        token.approve(_actor(spenderSeed), amount);
    }

    function transferFrom(uint256 spenderSeed, uint256 ownerSeed, uint256 toSeed, uint256 amount) external {
        address spender = _actor(spenderSeed);
        address owner = _actor(ownerSeed);
        uint256 allowed = token.allowance(owner, spender);
        uint256 balance = token.balanceOf(owner);
        amount = bound(amount, 0, allowed < balance ? allowed : balance);
        vm.prank(spender);
        token.transferFrom(owner, _actor(toSeed), amount);
    }

    function _actor(uint256 seed) internal view returns (address) {
        return actors[seed % actors.length];
    }
}

/// The properties. YOU write the bodies of the six check functions.
contract TokenChecks0749 is CommonBase, StdAssertions, StdUtils {
    IToken0749 public immutable token;
    TokenHandler0749 public immutable handler;

    constructor(IToken0749 token_, TokenHandler0749 handler_) {
        token = token_;
        handler = handler_;
    }

    function checkTransfer(address from, address to, uint256 minted, uint256 amount) public {
        revert("Write your solution here");
    }

    function checkTransferFrom(
        address owner,
        address spender,
        address to,
        uint256 minted,
        uint256 approved,
        uint256 amount
    ) public {
        revert("Write your solution here");
    }

    function checkUnlimitedAllowance(address owner, address spender, address to, uint256 minted, uint256 amount)
        public
    {
        revert("Write your solution here");
    }

    function checkBurn(address who, uint256 minted, uint256 amount) public {
        revert("Write your solution here");
    }

    function checkSupplyIsSumOfBalances() public view {
        revert("Write your solution here");
    }

    function checkSupplyIsMintedMinusBurned() public view {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract TokenFuzzTest0749 is Test {
    TokenChecks0749 internal props; // exercised directly by the fuzz tests
    TokenChecks0749 internal walk; // its token is only ever touched by the handler

    function setUp() public {
        IToken0749 propToken = new PropertyToken0749();
        props = new TokenChecks0749(propToken, new TokenHandler0749(propToken));

        IToken0749 walkToken = new PropertyToken0749();
        TokenHandler0749 handler = new TokenHandler0749(walkToken);
        walk = new TokenChecks0749(walkToken, handler);
        targetContract(address(handler));
    }

    function testFuzz_transfer_moves_exactly_the_amount(address from, address to, uint256 minted, uint256 amount)
        public
    {
        props.checkTransfer(from, to, minted, amount);
    }

    function testFuzz_transfer_from_spends_exactly_the_allowance(
        address owner,
        address spender,
        address to,
        uint256 minted,
        uint256 approved,
        uint256 amount
    ) public {
        props.checkTransferFrom(owner, spender, to, minted, approved, amount);
    }

    function testFuzz_unlimited_allowance_is_never_spent(
        address owner,
        address spender,
        address to,
        uint256 minted,
        uint256 amount
    ) public {
        props.checkUnlimitedAllowance(owner, spender, to, minted, amount);
    }

    function testFuzz_burn_lowers_balance_and_supply(address who, uint256 minted, uint256 amount) public {
        props.checkBurn(who, minted, amount);
    }

    /// forge-config: default.invariant.runs = 64
    /// forge-config: default.invariant.depth = 64
    function invariant_total_supply_is_the_sum_of_balances() public view {
        walk.checkSupplyIsSumOfBalances();
    }

    /// forge-config: default.invariant.runs = 64
    /// forge-config: default.invariant.depth = 64
    function invariant_total_supply_is_minted_minus_burned() public view {
        walk.checkSupplyIsMintedMinusBurned();
    }
}

/// Grades the checks by mutation: they must pass on the correct token and catch every mutant. Given.
contract MutantHuntTest0749 is Test {
    uint256 internal constant ROUNDS = 24;
    uint256 internal constant WALK_STEPS = 60;

    function _deploy(uint256 kind) internal returns (IToken0749) {
        if (kind == 1) return new SelfTransferCreditToken0749();
        if (kind == 2) return new AllowanceNotSpentToken0749();
        if (kind == 3) return new UnlimitedAllowanceSpentToken0749();
        if (kind == 4) return new BurnKeepsSupplyToken0749();
        return new PropertyToken0749();
    }

    function _ok(address target, bytes memory data) internal returns (bool ok) {
        (ok,) = target.call(data);
    }

    function _rand(string memory tag, uint256 i, uint256 salt) internal pure returns (uint256) {
        return uint256(keccak256(abi.encode(tag, i, salt)));
    }

    /// True when at least one check reverts on the token of the given kind.
    function _suiteFails(uint256 kind) internal returns (bool) {
        IToken0749 propToken = _deploy(kind);
        TokenChecks0749 props = new TokenChecks0749(propToken, new TokenHandler0749(propToken));
        IToken0749 walkToken = _deploy(kind);
        TokenHandler0749 handler = new TokenHandler0749(walkToken);
        TokenChecks0749 walk = new TokenChecks0749(walkToken, handler);

        for (uint256 i = 0; i < ROUNDS; i++) {
            address a = handler.actors(_rand("a", i, 0) % 3);
            address b = handler.actors(_rand("b", i, 0) % 3);
            address c = handler.actors(_rand("c", i, 0) % 3);
            if (!_ok(address(props), abi.encodeCall(props.checkTransfer, (a, b, _rand("m", i, 1), _rand("x", i, 1))))) {
                return true;
            }
            if (!_ok(
                    address(props),
                    abi.encodeCall(
                        props.checkTransferFrom, (a, b, c, _rand("m", i, 2), _rand("p", i, 2), _rand("x", i, 2))
                    )
                )) return true;
            if (!_ok(
                    address(props),
                    abi.encodeCall(props.checkUnlimitedAllowance, (a, b, c, _rand("m", i, 3), _rand("x", i, 3)))
                )) return true;
            if (!_ok(address(props), abi.encodeCall(props.checkBurn, (a, _rand("m", i, 4), _rand("x", i, 4))))) {
                return true;
            }
        }

        for (uint256 i = 0; i < 3; i++) {
            handler.mint(i, 1e20 + _rand("seed", i, 0) % 1e20);
        }
        for (uint256 i = 0; i < WALK_STEPS; i++) {
            uint256 r = _rand("walk", i, 0);
            uint256 action = r % 4;
            if (action == 0) handler.transfer(_rand("f", i, 5), _rand("t", i, 5), _rand("x", i, 5));
            if (action == 1) handler.burn(_rand("f", i, 6), _rand("x", i, 6) % 1e18);
            if (action == 2) handler.approve(_rand("f", i, 7), _rand("t", i, 7), _rand("x", i, 7));
            if (action == 3) {
                handler.transferFrom(_rand("s", i, 8), _rand("f", i, 8), _rand("t", i, 8), _rand("x", i, 8));
            }
        }
        return !_ok(address(walk), abi.encodeCall(walk.checkSupplyIsSumOfBalances, ()))
            || !_ok(address(walk), abi.encodeCall(walk.checkSupplyIsMintedMinusBurned, ()));
    }

    function _assertKills(uint256 kind) internal {
        assertFalse(_suiteFails(0), "the checks must pass on the correct token");
        assertTrue(_suiteFails(kind), "the checks must catch the mutant");
    }

    function test_checks_pass_on_the_correct_token() public {
        assertFalse(_suiteFails(0));
    }

    function test_checks_kill_the_self_transfer_mutant() public {
        _assertKills(1);
    }

    function test_checks_kill_the_allowance_not_spent_mutant() public {
        _assertKills(2);
    }

    function test_checks_kill_the_unlimited_allowance_mutant() public {
        _assertKills(3);
    }

    function test_checks_kill_the_burn_keeps_supply_mutant() public {
        _assertKills(4);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** write down the token's laws as functions of arbitrary inputs: conservation of value on transfers, exact allowance accounting (with the unlimited special case), burn symmetry, and two global invariants. Each mutant breaks exactly one law, and a property only catches it if the input space reaches the case (self-transfer, max allowance, positive amounts), which is why the checks bound inputs instead of discarding them. The harness shows the real fuzzer would find the same bugs; the fixed tuples make the grading deterministic.

**Solidity concepts:**

- Foundry fuzz tests take arguments and run them with random values; `bound` maps any value into a range without discarding the run
  ([forge-std bound](https://getfoundry.sh/reference/forge-std/bound)).
- Invariant tests assert a property after random sequences of calls to a handler contract; ghost variables record what the token itself cannot tell you
  ([invariant testing](https://getfoundry.sh/guides/invariant-testing)).
- `vm.prank` makes the next call come from another address
  ([prank](https://getfoundry.sh/reference/cheatcodes/prank)).
- Inheritance with `virtual`/`override` lets a mutant change one function of the original
  ([inheritance](https://docs.soliditylang.org/en/latest/contracts.html#inheritance)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {StdAssertions} from "forge-std/StdAssertions.sol";
import {StdUtils} from "forge-std/StdUtils.sol";

interface IToken0749 {
    function totalSupply() external view returns (uint256);
    function balanceOf(address account) external view returns (uint256);
    function allowance(address owner, address spender) external view returns (uint256);
    function mint(address to, uint256 amount) external;
    function burn(uint256 amount) external;
    function transfer(address to, uint256 amount) external returns (bool);
    function approve(address spender, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
}

/// The correct token. Given.
contract PropertyToken0749 is IToken0749 {
    error InsufficientBalance(address account, uint256 balance, uint256 needed);
    error InsufficientAllowance(address spender, uint256 allowance, uint256 needed);

    uint256 public totalSupply;
    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    function mint(address to, uint256 amount) external {
        totalSupply += amount;
        balanceOf[to] += amount;
    }

    function burn(uint256 amount) external virtual {
        uint256 balance = balanceOf[msg.sender];
        if (balance < amount) revert InsufficientBalance(msg.sender, balance, amount);
        balanceOf[msg.sender] = balance - amount;
        totalSupply -= amount;
    }

    function approve(address spender, uint256 amount) external returns (bool) {
        allowance[msg.sender][spender] = amount;
        return true;
    }

    function transfer(address to, uint256 amount) external returns (bool) {
        _transfer(msg.sender, to, amount);
        return true;
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        _spendAllowance(from, msg.sender, amount);
        _transfer(from, to, amount);
        return true;
    }

    function _spendAllowance(address owner, address spender, uint256 amount) internal virtual {
        uint256 allowed = allowance[owner][spender];
        if (allowed == type(uint256).max) return;
        if (allowed < amount) revert InsufficientAllowance(spender, allowed, amount);
        allowance[owner][spender] = allowed - amount;
    }

    function _transfer(address from, address to, uint256 amount) internal virtual {
        uint256 fromBalance = balanceOf[from];
        if (fromBalance < amount) revert InsufficientBalance(from, fromBalance, amount);
        balanceOf[from] = fromBalance - amount;
        balanceOf[to] += amount;
    }
}

/// Mutant 1: reads the receiver balance before the debit, so a transfer to yourself credits you. Given.
contract SelfTransferCreditToken0749 is PropertyToken0749 {
    function _transfer(address from, address to, uint256 amount) internal override {
        uint256 fromBalance = balanceOf[from];
        uint256 toBalance = balanceOf[to];
        if (fromBalance < amount) revert InsufficientBalance(from, fromBalance, amount);
        balanceOf[from] = fromBalance - amount;
        balanceOf[to] = toBalance + amount;
    }
}

/// Mutant 2: checks the allowance but never lowers it. Given.
contract AllowanceNotSpentToken0749 is PropertyToken0749 {
    function _spendAllowance(address owner, address spender, uint256 amount) internal view override {
        uint256 allowed = allowance[owner][spender];
        if (allowed < amount) revert InsufficientAllowance(spender, allowed, amount);
    }
}

/// Mutant 3: lowers every allowance, including the "unlimited" one. Given.
contract UnlimitedAllowanceSpentToken0749 is PropertyToken0749 {
    function _spendAllowance(address owner, address spender, uint256 amount) internal override {
        uint256 allowed = allowance[owner][spender];
        if (allowed < amount) revert InsufficientAllowance(spender, allowed, amount);
        allowance[owner][spender] = allowed - amount;
    }
}

/// Mutant 4: burn lowers the balance but forgets `totalSupply`. Given.
contract BurnKeepsSupplyToken0749 is PropertyToken0749 {
    function burn(uint256 amount) external override {
        uint256 balance = balanceOf[msg.sender];
        if (balance < amount) revert InsufficientBalance(msg.sender, balance, amount);
        balanceOf[msg.sender] = balance - amount;
    }
}

/// Drives three actors through random token calls and counts what was minted and burned. Given.
contract TokenHandler0749 is CommonBase, StdUtils {
    IToken0749 public immutable token;
    address[] public actors;
    uint256 public ghostMinted;
    uint256 public ghostBurned;

    constructor(IToken0749 token_) {
        token = token_;
        actors.push(address(0xA11CE));
        actors.push(address(0xB0B));
        actors.push(address(0xCA201));
    }

    function actorCount() external view returns (uint256) {
        return actors.length;
    }

    function mint(uint256 actorSeed, uint256 amount) external {
        amount = bound(amount, 0, 1e30);
        token.mint(_actor(actorSeed), amount);
        ghostMinted += amount;
    }

    function burn(uint256 actorSeed, uint256 amount) external {
        address who = _actor(actorSeed);
        amount = bound(amount, 0, token.balanceOf(who));
        vm.prank(who);
        token.burn(amount);
        ghostBurned += amount;
    }

    function transfer(uint256 fromSeed, uint256 toSeed, uint256 amount) external {
        address from = _actor(fromSeed);
        amount = bound(amount, 0, token.balanceOf(from));
        vm.prank(from);
        token.transfer(_actor(toSeed), amount);
    }

    function approve(uint256 ownerSeed, uint256 spenderSeed, uint256 amount) external {
        vm.prank(_actor(ownerSeed));
        token.approve(_actor(spenderSeed), amount);
    }

    function transferFrom(uint256 spenderSeed, uint256 ownerSeed, uint256 toSeed, uint256 amount) external {
        address spender = _actor(spenderSeed);
        address owner = _actor(ownerSeed);
        uint256 allowed = token.allowance(owner, spender);
        uint256 balance = token.balanceOf(owner);
        amount = bound(amount, 0, allowed < balance ? allowed : balance);
        vm.prank(spender);
        token.transferFrom(owner, _actor(toSeed), amount);
    }

    function _actor(uint256 seed) internal view returns (address) {
        return actors[seed % actors.length];
    }
}

/// The properties. YOU write the bodies of the six check functions.
contract TokenChecks0749 is CommonBase, StdAssertions, StdUtils {
    IToken0749 public immutable token;
    TokenHandler0749 public immutable handler;

    constructor(IToken0749 token_, TokenHandler0749 handler_) {
        token = token_;
        handler = handler_;
    }

    function checkTransfer(address from, address to, uint256 minted, uint256 amount) public {
        token.mint(from, bound(minted, 0, 1e30));
        amount = bound(amount, 0, token.balanceOf(from));
        uint256 supplyBefore = token.totalSupply();
        uint256 fromBefore = token.balanceOf(from);
        uint256 toBefore = token.balanceOf(to);

        vm.prank(from);
        assertTrue(token.transfer(to, amount));

        assertEq(token.totalSupply(), supplyBefore);
        if (from == to) {
            assertEq(token.balanceOf(from), fromBefore);
        } else {
            assertEq(token.balanceOf(from), fromBefore - amount);
            assertEq(token.balanceOf(to), toBefore + amount);
        }
    }

    function checkTransferFrom(
        address owner,
        address spender,
        address to,
        uint256 minted,
        uint256 approved,
        uint256 amount
    ) public {
        token.mint(owner, bound(minted, 0, 1e30));
        approved = bound(approved, 0, type(uint256).max - 1);
        vm.prank(owner);
        token.approve(spender, approved);

        uint256 ownerBalance = token.balanceOf(owner);
        amount = bound(amount, 0, approved < ownerBalance ? approved : ownerBalance);
        uint256 supplyBefore = token.totalSupply();
        uint256 ownerBefore = token.balanceOf(owner);
        uint256 toBefore = token.balanceOf(to);

        vm.prank(spender);
        assertTrue(token.transferFrom(owner, to, amount));

        assertEq(token.allowance(owner, spender), approved - amount);
        assertEq(token.totalSupply(), supplyBefore);
        if (owner == to) {
            assertEq(token.balanceOf(owner), ownerBefore);
        } else {
            assertEq(token.balanceOf(owner), ownerBefore - amount);
            assertEq(token.balanceOf(to), toBefore + amount);
        }
    }

    function checkUnlimitedAllowance(address owner, address spender, address to, uint256 minted, uint256 amount)
        public
    {
        token.mint(owner, bound(minted, 0, 1e30));
        vm.prank(owner);
        token.approve(spender, type(uint256).max);

        amount = bound(amount, 0, token.balanceOf(owner));
        uint256 ownerBefore = token.balanceOf(owner);
        uint256 toBefore = token.balanceOf(to);

        vm.prank(spender);
        assertTrue(token.transferFrom(owner, to, amount));

        assertEq(token.allowance(owner, spender), type(uint256).max);
        if (owner == to) {
            assertEq(token.balanceOf(owner), ownerBefore);
        } else {
            assertEq(token.balanceOf(owner), ownerBefore - amount);
            assertEq(token.balanceOf(to), toBefore + amount);
        }
    }

    function checkBurn(address who, uint256 minted, uint256 amount) public {
        token.mint(who, bound(minted, 0, 1e30));
        amount = bound(amount, 0, token.balanceOf(who));
        uint256 supplyBefore = token.totalSupply();
        uint256 balanceBefore = token.balanceOf(who);

        vm.prank(who);
        token.burn(amount);

        assertEq(token.balanceOf(who), balanceBefore - amount);
        assertEq(token.totalSupply(), supplyBefore - amount);
    }

    function checkSupplyIsSumOfBalances() public view {
        uint256 sum;
        for (uint256 i = 0; i < handler.actorCount(); i++) {
            sum += token.balanceOf(handler.actors(i));
        }
        assertEq(token.totalSupply(), sum);
    }

    function checkSupplyIsMintedMinusBurned() public view {
        assertEq(token.totalSupply(), handler.ghostMinted() - handler.ghostBurned());
    }
}
```

Full tested solution: [`solidity/src/solutions/p0749_fuzz_and_invariant_tests.sol`](../solidity/src/solutions/p0749_fuzz_and_invariant_tests.sol)

</details>
