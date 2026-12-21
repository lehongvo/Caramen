# Problem 1204: Gas Budget for a Batch Transfer (`gasleft()` and gas snapshots)

- **Difficulty:** Medium
- **Topics:** gas budgets in tests, `gasleft()`, `vm.snapshotState`/`vm.revertToState`, storage writes in loops, `SafeERC20`, token `Transfer` logs
- **Source:** Original · [Foundry: gas snapshots](https://getfoundry.sh/reference/cheatcodes/gas-snapshots), [Foundry: gas accounting](https://getfoundry.sh/forge/gas-accounting)

## Real-world context

**From job descriptions:** Upwork's page on smart contract developer rates advises clients to check a freelancer for "security testing, gas optimization, and successful deployment on mainnet" ([Upwork: Smart contract developer rates](https://www.upwork.com/hire/smart-contracts-freelancers/cost/)).

Airdrops, payroll runs and reward distributions are batch transfers, where a few hundred gas per recipient add up to real money on mainnet. Teams put a gas budget into the test suite so that a later refactor cannot silently make the batch more expensive.

## Problem

`BatchSender1204.batchTransfer(token, recipients, amounts)` sends `amounts[i]` of `token` from the caller to `recipients[i]`. The caller approves the sender first. Behaviour (it must stay exactly like this):

- If `recipients.length != amounts.length`, revert with `LengthMismatch(recipients.length, amounts.length)` before any token call.
- For every `i` with `amounts[i] != 0`: move the tokens **straight from the caller to the recipient** with `SafeERC20.safeTransferFrom` (the sender contract never holds tokens, and tokens that return no value, such as USDT, must work) and emit `Sent(address(token), recipients[i], amounts[i])`. Entries with amount `0` are skipped: no token call, no event. A recipient may appear several times; each entry is its own transfer and event, in input order.
- Once per call, after the loop: `totalSent[token] += total` and `transfers[token] += number of non-zero transfers`.
- Return `total`, the sum of the amounts.

`_naiveBatchTransfer` (given) is a correct but wasteful implementation of exactly these rules: it pulls every amount into the contract and pushes it out again, and it updates both counters in storage on every iteration. `NaiveBatchSender1204` (given) wraps it and serves as the baseline for the budgets.

Write the body of `BatchSender1204.batchTransfer` (start from `_naiveBatchTransfer` if you like) so that it meets the gas budgets. Five tests run the baseline and your contract on identical state (the state is restored between the two runs), measure the gas of each call with `gasleft()`, and assert that your contract uses at most the given share of the baseline's gas:

| Scenario | Budget |
| --- | --- |
| 10 recipients that already hold 1 token unit | at most 47.0% of the baseline |
| 40 recipients that already hold 1 token unit | at most 39.5% |
| 20 recipients with empty balances | at most 58.7% |
| 20 recipients that already hold 1 unit, every second amount `0` | at most 47.0% |
| 10 recipients, a token that returns no value | at most 46.5% |

Each of these tests also checks the exact behaviour: balances, `totalSent`, `transfers`, the `Sent` events (count, order, arguments) and that the sender holds no tokens. A sixth test has no gas budget. It checks that the token's own `Transfer` events go straight from the caller to each recipient, that duplicated recipients get one transfer per entry, and that a length mismatch reverts with `LengthMismatch(recipients.length, amounts.length)` without moving anything. The gas tests print the measured percentage with `-vv`.

## Examples

```text
recipients = [A, B, C], amounts = [5, 0, 7]
  -> two transfers (5 to A, 7 to C), two Sent events, total = 12
  -> totalSent[token] += 12, transfers[token] += 2 (one storage write each)
recipients = [A, B], amounts = [1]  -> revert LengthMismatch(2, 1)
```

## Constraints

- Keep `SafeERC20` (or an equivalent that accepts tokens without a return value). Do not remove events or counters.
- Do not change the contract's storage layout, events or errors; they are given.

## Hints

1. Look at the token's `Transfer` events of the baseline: every payment appears twice. Which call can you drop?
2. A storage counter that is incremented in a loop costs a load and a store per iteration. Count in a local variable and write once.
3. Read each array element into a local once, keep `recipients.length` in a local, and increment the loop counter in an `unchecked` block. These three changes are worth well under 1% here, so they are optional.

## Starter code

Write your code in [`solidity/src/practice/p1204_gas_snapshot_budget.sol`](../solidity/src/practice/p1204_gas_snapshot_budget.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1204_gas_snapshot_budget.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, Vm, console} from "forge-std/Test.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";

/// Standard token with a public mint. Given.
contract Token1204 is ERC20 {
    constructor() ERC20("Airdrop Token", "AIR") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

/// A USDT-style token: `transfer`, `transferFrom` and `approve` return nothing. Given.
contract NoReturnToken1204 {
    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function approve(address spender, uint256 amount) external {
        allowance[msg.sender][spender] = amount;
    }

    function transfer(address to, uint256 amount) external {
        balanceOf[msg.sender] -= amount;
        balanceOf[to] += amount;
    }

    function transferFrom(address from, address to, uint256 amount) external {
        allowance[from][msg.sender] -= amount;
        balanceOf[from] -= amount;
        balanceOf[to] += amount;
    }
}

/// State, events, errors and the wasteful reference implementation. Given.
abstract contract BatchBase1204 {
    using SafeERC20 for IERC20;

    error LengthMismatch(uint256 recipients, uint256 amounts);

    event Sent(address indexed token, address indexed to, uint256 amount);

    mapping(address token => uint256) public totalSent;
    mapping(address token => uint256) public transfers;

    function _naiveBatchTransfer(IERC20 token, address[] memory recipients, uint256[] memory amounts)
        internal
        returns (uint256 total)
    {
        if (recipients.length != amounts.length) revert LengthMismatch(recipients.length, amounts.length);
        for (uint256 i = 0; i < recipients.length; i++) {
            if (amounts[i] == 0) continue;
            token.safeTransferFrom(msg.sender, address(this), amounts[i]);
            token.safeTransfer(recipients[i], amounts[i]);
            totalSent[address(token)] += amounts[i];
            transfers[address(token)] += 1;
            total += amounts[i];
            emit Sent(address(token), recipients[i], amounts[i]);
        }
    }
}

/// The baseline for the budgets. Given.
contract NaiveBatchSender1204 is BatchBase1204 {
    function batchTransfer(IERC20 token, address[] memory recipients, uint256[] memory amounts)
        external
        returns (uint256)
    {
        return _naiveBatchTransfer(token, recipients, amounts);
    }
}

/// YOU optimise `batchTransfer`.
contract BatchSender1204 is BatchBase1204 {
    using SafeERC20 for IERC20;

    function batchTransfer(IERC20 token, address[] calldata recipients, uint256[] calldata amounts)
        external
        returns (uint256 total)
    {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract GasBudgetTest1204 is Test {
    event Sent(address indexed token, address indexed to, uint256 amount);

    address internal constant ALICE = address(0xA11CE);

    NaiveBatchSender1204 internal baseline;
    BatchSender1204 internal sender;
    Token1204 internal token;
    NoReturnToken1204 internal usdt;

    function setUp() public {
        baseline = new NaiveBatchSender1204();
        sender = new BatchSender1204();
        token = new Token1204();
        usdt = new NoReturnToken1204();
        token.mint(ALICE, 1e30);
        usdt.mint(ALICE, 1e30);
        vm.startPrank(ALICE);
        token.approve(address(baseline), 1e29);
        token.approve(address(sender), 1e29);
        usdt.approve(address(baseline), 1e29);
        usdt.approve(address(sender), 1e29);
        vm.stopPrank();
    }

    function _recipient(uint256 i) internal pure returns (address) {
        return address(uint160(0x1000 + i));
    }

    function _batch(uint256 n, bool zeroEverySecond)
        internal
        pure
        returns (address[] memory recipients, uint256[] memory amounts)
    {
        recipients = new address[](n);
        amounts = new uint256[](n);
        for (uint256 i = 0; i < n; i++) {
            recipients[i] = _recipient(i);
            amounts[i] = zeroEverySecond && i % 2 == 1 ? 0 : 1e18 + i;
        }
    }

    function _prefund(address asset, uint256 n) internal {
        for (uint256 i = 0; i < n; i++) {
            Token1204(asset).mint(_recipient(i), 1);
        }
    }

    /// Gas of one call from ALICE, measured from the outside with `gasleft()`.
    function _gasOf(address target, address asset, address[] memory recipients, uint256[] memory amounts)
        internal
        returns (uint256 used)
    {
        bytes memory data = abi.encodeCall(BatchSender1204.batchTransfer, (IERC20(asset), recipients, amounts));
        vm.prank(ALICE);
        uint256 before = gasleft();
        (bool ok,) = target.call(data);
        used = before - gasleft();
        require(ok, "batchTransfer reverted");
    }

    /// Runs the baseline and then your sender on identical state; asserts the budget and checks the outcome.
    function _runWithBudget(
        address asset,
        address[] memory recipients,
        uint256[] memory amounts,
        uint256 startBalance,
        uint256 permille
    ) internal {
        uint256 snapshot = vm.snapshotState();
        uint256 baselineGas = _gasOf(address(baseline), asset, recipients, amounts);
        vm.revertToState(snapshot);

        vm.recordLogs();
        uint256 yourGas = _gasOf(address(sender), asset, recipients, amounts);
        Vm.Log[] memory logs = vm.getRecordedLogs();

        console.log("gas used, permille of the baseline:", yourGas * 1000 / baselineGas);
        assertLe(yourGas * 1000, baselineGas * permille, "over the gas budget");
        _assertOutcome(asset, recipients, amounts, startBalance, logs);
    }

    /// Checks balances, counters and the Sent events of the run that was just recorded.
    function _assertOutcome(
        address asset,
        address[] memory recipients,
        uint256[] memory amounts,
        uint256 startBalance,
        Vm.Log[] memory logs
    ) internal view {
        uint256 total;
        uint256 count;
        for (uint256 i = 0; i < recipients.length; i++) {
            total += amounts[i];
            if (amounts[i] != 0) count++;
        }

        uint256 next;
        uint256 sentLogs;
        for (uint256 i = 0; i < logs.length; i++) {
            if (logs[i].emitter != address(sender)) continue;
            sentLogs++;
            while (next < recipients.length && amounts[next] == 0) next++;
            assertLt(next, recipients.length, "more Sent events than non-zero amounts");
            assertEq(logs[i].topics[0], Sent.selector);
            assertEq(logs[i].topics[1], bytes32(uint256(uint160(asset))));
            assertEq(logs[i].topics[2], bytes32(uint256(uint160(recipients[next]))));
            assertEq(abi.decode(logs[i].data, (uint256)), amounts[next]);
            next++;
        }
        assertEq(sentLogs, count, "one Sent event per non-zero amount");

        assertEq(sender.totalSent(asset), total);
        assertEq(sender.transfers(asset), count);
        assertEq(IERC20(asset).balanceOf(address(sender)), 0);
        assertEq(IERC20(asset).balanceOf(ALICE), 1e30 - total);
        for (uint256 i = 0; i < recipients.length; i++) {
            uint256 expected = startBalance;
            for (uint256 j = 0; j < recipients.length; j++) {
                if (recipients[j] == recipients[i]) expected += amounts[j];
            }
            assertEq(IERC20(asset).balanceOf(recipients[i]), expected);
        }
    }

    function test_ten_funded_recipients_stay_within_the_budget() public {
        _prefund(address(token), 10);
        (address[] memory recipients, uint256[] memory amounts) = _batch(10, false);
        _runWithBudget(address(token), recipients, amounts, 1, 470);
    }

    function test_forty_funded_recipients_stay_within_the_budget() public {
        _prefund(address(token), 40);
        (address[] memory recipients, uint256[] memory amounts) = _batch(40, false);
        _runWithBudget(address(token), recipients, amounts, 1, 395);
    }

    function test_twenty_empty_recipients_stay_within_the_budget() public {
        (address[] memory recipients, uint256[] memory amounts) = _batch(20, false);
        _runWithBudget(address(token), recipients, amounts, 0, 587);
    }

    function test_zero_amounts_are_skipped_within_the_budget() public {
        _prefund(address(token), 20);
        (address[] memory recipients, uint256[] memory amounts) = _batch(20, true);
        _runWithBudget(address(token), recipients, amounts, 1, 470);
    }

    function test_a_token_without_a_return_value_works_within_the_budget() public {
        _prefund(address(usdt), 10);
        (address[] memory recipients, uint256[] memory amounts) = _batch(10, false);
        _runWithBudget(address(usdt), recipients, amounts, 1, 465);
    }

    function test_tokens_move_straight_from_the_caller_and_a_length_mismatch_reverts() public {
        address[] memory recipients = new address[](4);
        recipients[0] = _recipient(1);
        recipients[1] = _recipient(2);
        recipients[2] = _recipient(1);
        recipients[3] = _recipient(3);
        uint256[] memory amounts = new uint256[](4);
        amounts[0] = 5;
        amounts[1] = 0;
        amounts[2] = 7;
        amounts[3] = 9;

        vm.recordLogs();
        vm.prank(ALICE);
        assertEq(sender.batchTransfer(IERC20(address(token)), recipients, amounts), 21);
        Vm.Log[] memory logs = vm.getRecordedLogs();

        uint256[3] memory expectedAmounts = [uint256(5), 7, 9];
        address[3] memory expectedTo = [_recipient(1), _recipient(1), _recipient(3)];
        uint256 seen;
        for (uint256 i = 0; i < logs.length; i++) {
            if (logs[i].emitter != address(token)) continue;
            assertLt(seen, 3, "more token transfers than non-zero amounts");
            assertEq(logs[i].topics[0], IERC20.Transfer.selector);
            assertEq(logs[i].topics[1], bytes32(uint256(uint160(ALICE))), "tokens must leave the caller directly");
            assertEq(logs[i].topics[2], bytes32(uint256(uint160(expectedTo[seen]))), "tokens must arrive directly");
            assertEq(abi.decode(logs[i].data, (uint256)), expectedAmounts[seen]);
            seen++;
        }
        assertEq(seen, 3, "one token transfer per non-zero amount");
        assertEq(token.balanceOf(_recipient(1)), 12);
        assertEq(token.balanceOf(_recipient(2)), 0);
        assertEq(token.balanceOf(_recipient(3)), 9);
        assertEq(sender.totalSent(address(token)), 21);
        assertEq(sender.transfers(address(token)), 3);

        (address[] memory longRecipients,) = _batch(5, false);
        (, uint256[] memory shortAmounts) = _batch(4, false);
        vm.expectRevert(abi.encodeWithSelector(BatchBase1204.LengthMismatch.selector, 5, 4));
        vm.prank(ALICE);
        sender.batchTransfer(IERC20(address(token)), longRecipients, shortAmounts);
        assertEq(token.balanceOf(address(sender)), 0);
        assertEq(token.balanceOf(_recipient(0)), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** measured on this test setup, moving the tokens straight from the caller to the recipient removes about half of the gas, because the baseline pays for two token calls (with two balance updates each) per recipient. Writing the two counters once after the loop instead of once per iteration is worth another 1.4% to 2.2% of the baseline's gas, and it is what separates the budgets from the "direct transfer only" version. Reading each array element once, keeping the length in a local and an `unchecked` increment each change the result by less than 1%, so no test requires them. `gasleft()` measures a call from the outside; the budgets are percentages of the baseline, measured on identical state, so the tests do not depend on absolute gas numbers. The sixth test pins the behaviour that the budgets cannot see: the token's `Transfer` events show whether the sender touched the tokens.

**Solidity concepts:**

- `calldata` parameters are read in place; `memory` parameters of an external function are copied first
  ([data location](https://docs.soliditylang.org/en/latest/types.html#data-location)).
- `unchecked` skips the overflow check for arithmetic that cannot overflow
  ([checked or unchecked](https://docs.soliditylang.org/en/latest/control-structures.html#checked-or-unchecked-arithmetic)).
- Reading and writing a storage slot costs far more than a local variable; accumulate in locals and write once
  ([gas accounting](https://getfoundry.sh/forge/gas-accounting)).
- `SafeERC20` calls tokens with and without a return value
  ([SafeERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#SafeERC20)).
- `vm.snapshotState` and `vm.revertToState` run two implementations on identical state. In a real repository `vm.snapshotGasLastFrame("name")` writes the gas of the last call to a file under `snapshots/`, and `gas_snapshot_check = true` fails the run when the number changes; these tests use `gasleft()` and a ratio so that they write no files
  ([gas snapshots](https://getfoundry.sh/reference/cheatcodes/gas-snapshots)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test, Vm, console} from "forge-std/Test.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";

/// Standard token with a public mint. Given.
contract Token1204 is ERC20 {
    constructor() ERC20("Airdrop Token", "AIR") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

/// A USDT-style token: `transfer`, `transferFrom` and `approve` return nothing. Given.
contract NoReturnToken1204 {
    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function approve(address spender, uint256 amount) external {
        allowance[msg.sender][spender] = amount;
    }

    function transfer(address to, uint256 amount) external {
        balanceOf[msg.sender] -= amount;
        balanceOf[to] += amount;
    }

    function transferFrom(address from, address to, uint256 amount) external {
        allowance[from][msg.sender] -= amount;
        balanceOf[from] -= amount;
        balanceOf[to] += amount;
    }
}

/// State, events, errors and the wasteful reference implementation. Given.
abstract contract BatchBase1204 {
    using SafeERC20 for IERC20;

    error LengthMismatch(uint256 recipients, uint256 amounts);

    event Sent(address indexed token, address indexed to, uint256 amount);

    mapping(address token => uint256) public totalSent;
    mapping(address token => uint256) public transfers;

    function _naiveBatchTransfer(IERC20 token, address[] memory recipients, uint256[] memory amounts)
        internal
        returns (uint256 total)
    {
        if (recipients.length != amounts.length) revert LengthMismatch(recipients.length, amounts.length);
        for (uint256 i = 0; i < recipients.length; i++) {
            if (amounts[i] == 0) continue;
            token.safeTransferFrom(msg.sender, address(this), amounts[i]);
            token.safeTransfer(recipients[i], amounts[i]);
            totalSent[address(token)] += amounts[i];
            transfers[address(token)] += 1;
            total += amounts[i];
            emit Sent(address(token), recipients[i], amounts[i]);
        }
    }
}

/// The baseline for the budgets. Given.
contract NaiveBatchSender1204 is BatchBase1204 {
    function batchTransfer(IERC20 token, address[] memory recipients, uint256[] memory amounts)
        external
        returns (uint256)
    {
        return _naiveBatchTransfer(token, recipients, amounts);
    }
}

/// YOU optimise `batchTransfer`.
contract BatchSender1204 is BatchBase1204 {
    using SafeERC20 for IERC20;

    function batchTransfer(IERC20 token, address[] calldata recipients, uint256[] calldata amounts)
        external
        returns (uint256 total)
    {
        uint256 n = recipients.length;
        if (n != amounts.length) revert LengthMismatch(n, amounts.length);
        uint256 count;
        for (uint256 i; i < n;) {
            uint256 amount = amounts[i];
            if (amount != 0) {
                token.safeTransferFrom(msg.sender, recipients[i], amount);
                total += amount;
                ++count;
                emit Sent(address(token), recipients[i], amount);
            }
            unchecked {
                ++i;
            }
        }
        totalSent[address(token)] += total;
        transfers[address(token)] += count;
    }
}
```

Full tested solution: [`solidity/src/solutions/p1204_gas_snapshot_budget.sol`](../solidity/src/solutions/p1204_gas_snapshot_budget.sol)

</details>
