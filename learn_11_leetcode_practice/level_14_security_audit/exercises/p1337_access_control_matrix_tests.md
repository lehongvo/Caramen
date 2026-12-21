# Problem 1337: Access Control Matrix Test That Finds the Open Function

- **Difficulty:** Medium
- **Topics:** access control review, role-based permissions, matrix testing, `vm.prank`, state snapshots (`vm.snapshotState`), low-level `call` and revert data, OpenZeppelin `AccessControl`
- **Source:** Original · [OpenZeppelin: AccessControl](https://docs.openzeppelin.com/contracts/5.x/api/access#AccessControl), [Foundry: state snapshots](https://getfoundry.sh/reference/cheatcodes/state-snapshots), [Foundry: prank](https://getfoundry.sh/reference/cheatcodes/prank)

## Real-world context

**From interviews:** a security researcher application challenge from OtterSec in which candidates must find a `tx.value` and `tx.data` that do not revert on a deployed contract, and are told "Please use Foundry or similar tools to run local tests." ([OtterSec: Security Researcher application challenge](https://osec.io/careers/security-researcher)).

Hunting for the call that should have reverted but did not is the core of an access-control review. Auditors do it systematically: every privileged function is tried by every kind of caller, and the outcome of each pair is compared with the permission table the team intended.

## Problem

`Treasury1337` (given) is an OpenZeppelin `AccessControl` contract with eight privileged functions. Its intended permission table gives each function exactly one required role (a caller holds a function's role, or it does not; `DEFAULT_ADMIN_ROLE` is `bytes32(0)` and does not imply any other role):

```text
probe  call                              required role
0      pause()                           PAUSER_ROLE
1      unpause()                         DEFAULT_ADMIN_ROLE
2      setFeeBps(100)                    OPERATOR_ROLE
3      setOracle(address(0x0AC1E))       OPERATOR_ROLE
4      setLimit(5e18)                    OPERATOR_ROLE
5      withdraw(address(0xCAFE), 1e18)   TREASURER_ROLE
6      rescue(asset, address(0xCAFE))    TREASURER_ROLE
7      grantRole(OPERATOR_ROLE, 0xBEEF)  DEFAULT_ADMIN_ROLE
```

The test fixture (given, `ProbeTable1337`) hands you the table as `Probe1337` structs (`name`, `callData` that is valid for every caller, `requiredRole`) and five `Actor1337` structs (`account`, `role`): 0 admin (`DEFAULT_ADMIN_ROLE`), 1 pauser, 2 operator, 3 treasurer, and 4 a stranger who holds nothing (`role` is the sentinel `NO_ROLE`). An actor is allowed to call a probe exactly when `actor.role == probe.requiredRole`.

Complete `AccessMatrix1337.run(address target, Probe1337[] memory probes, Actor1337[] memory actors) returns (Cell1337[] memory cells)`. It tries every actor on every probe against `target`, as that actor (`vm.prank`) with a low-level `call`, and returns one cell per pair at index `probeIndex * actors.length + actorIndex`:

- `Cell1337.Ok`: an allowed actor succeeded, or a denied actor reverted with exactly `abi.encodeWithSelector(IAccessControl.AccessControlUnauthorizedAccount.selector, actor.account, probe.requiredRole)`.
- `Cell1337.Open`: a denied actor's call succeeded.
- `Cell1337.Locked`: an allowed actor's call reverted.
- `Cell1337.WrongError`: a denied actor's call reverted with any other data (a reverted call proves nothing unless it reverted for the right reason).

`run` must leave `target` exactly as it found it: most calls change state (a granted role, a changed fee, withdrawn tokens), so each probe runs between `vm.snapshotState()` and `vm.revertToState(id)`. The probes of one contract never depend on each other.

How you are graded. `AccessMatrixTest1337` runs your matrix on `Treasury1337` (one function is open), on a fixed copy (every cell `Ok`) and on three more variants that each break the policy in a different way: the wrong role guards a function, a hand-written check reverts with its own error, and a function is guarded by a role nobody holds. It also checks that the probed contract is unchanged afterwards, and fuzzes random callers against the fixed copy.

## Examples

```text
Treasury1337, probe 3 (setOracle), actors [admin, pauser, operator, treasurer, stranger]:
  [Open, Open, Ok, Open, Open]      the guard was forgotten: anyone can replace the oracle
Treasury1337, every other probe:
  [Ok, Ok, Ok, Ok, Ok]              allowed actors succeed, the rest revert AccessControlUnauthorizedAccount(actor, role)
WrongRoleTreasury1337, probe 1 (unpause guarded by PAUSER_ROLE):
  [Locked, Open, WrongError, WrongError, WrongError]
FrozenTreasury1337, probe 5 (withdraw guarded by a role nobody holds):
  [WrongError, WrongError, WrongError, Locked, WrongError]
after run(...) the fee is still 30, the oracle unchanged, 0xBEEF holds no role, the treasury still holds 1000e18
```

## Constraints

- `cells.length == probes.length * actors.length`. The call data of every probe is valid, so a denied call can only fail because of access control.
- Do not use `vm.expectRevert`: you must observe the outcome instead of asserting it.

## Hints

1. `vm.prank` affects only the next call, and the next call must be the probe itself: take the snapshot before pranking.
2. Take a fresh snapshot for every cell. Reverting restores the target's state; your own memory (the `cells` array) is not affected.
3. Compare revert data with `keccak256(returned) == keccak256(expected)` or `bytes` equality helpers; `bytes` values cannot be compared with `==`.

## Starter code

Write your code in [`solidity/src/practice/p1337_access_control_matrix_tests.sol`](../solidity/src/practice/p1337_access_control_matrix_tests.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1337_access_control_matrix_tests.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {AccessControl} from "@openzeppelin/contracts/access/AccessControl.sol";
import {IAccessControl} from "@openzeppelin/contracts/access/IAccessControl.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";

/// Given: the asset the treasury holds.
contract Token1337 is ERC20 {
    constructor() ERC20("Asset", "AST") {
        _mint(msg.sender, 1000e18);
    }
}

/// Given: the contract under audit. Its constructor hands the roles to the five fixed addresses of `ProbeTable1337`.
contract Treasury1337 is AccessControl {
    bytes32 public constant PAUSER_ROLE = keccak256("PAUSER_ROLE");
    bytes32 public constant OPERATOR_ROLE = keccak256("OPERATOR_ROLE");
    bytes32 public constant TREASURER_ROLE = keccak256("TREASURER_ROLE");

    IERC20 public immutable asset;
    bool public paused;
    uint16 public feeBps = 30;
    address public oracle = address(0x0AC1E0);
    uint256 public limit = 1e18;

    constructor() {
        asset = new Token1337();
        _grantRole(DEFAULT_ADMIN_ROLE, address(0xA0));
        _grantRole(PAUSER_ROLE, address(0xA1));
        _grantRole(OPERATOR_ROLE, address(0xA2));
        _grantRole(TREASURER_ROLE, address(0xA3));
    }

    function pause() external virtual onlyRole(PAUSER_ROLE) {
        paused = true;
    }

    function unpause() external virtual onlyRole(DEFAULT_ADMIN_ROLE) {
        paused = false;
    }

    function setFeeBps(uint16 newFeeBps) external virtual onlyRole(OPERATOR_ROLE) {
        feeBps = newFeeBps;
    }

    function setOracle(address newOracle) external virtual {
        oracle = newOracle;
    }

    function setLimit(uint256 newLimit) external virtual onlyRole(OPERATOR_ROLE) {
        limit = newLimit;
    }

    function withdraw(address to, uint256 amount) external virtual onlyRole(TREASURER_ROLE) {
        asset.transfer(to, amount);
    }

    function rescue(IERC20 token, address to) external virtual onlyRole(TREASURER_ROLE) {
        token.transfer(to, token.balanceOf(address(this)));
    }
}

/// Given: the same treasury with the missing guard added.
contract FixedTreasury1337 is Treasury1337 {
    function setOracle(address newOracle) external virtual override onlyRole(OPERATOR_ROLE) {
        oracle = newOracle;
    }
}

/// Given: `unpause` is guarded by the wrong role.
contract WrongRoleTreasury1337 is FixedTreasury1337 {
    function unpause() external override onlyRole(PAUSER_ROLE) {
        paused = false;
    }
}

/// Given: `setFeeBps` uses a hand-written check with its own error.
contract HandRolledTreasury1337 is FixedTreasury1337 {
    error NotOperator();

    function setFeeBps(uint16 newFeeBps) external override {
        if (!hasRole(OPERATOR_ROLE, msg.sender)) revert NotOperator();
        feeBps = newFeeBps;
    }
}

/// Given: `withdraw` is guarded by a role that nobody holds.
contract FrozenTreasury1337 is FixedTreasury1337 {
    bytes32 public constant UNHELD_ROLE = keccak256("UNHELD_ROLE");

    function withdraw(address to, uint256 amount) external override onlyRole(UNHELD_ROLE) {
        asset.transfer(to, amount);
    }
}

struct Probe1337 {
    string name;
    bytes callData;
    bytes32 requiredRole;
}

struct Actor1337 {
    address account;
    bytes32 role;
}

enum Cell1337 {
    Ok,
    Open,
    Locked,
    WrongError
}

/// Given: the permission table as data.
library ProbeTable1337 {
    bytes32 internal constant NO_ROLE = keccak256("NO_ROLE");

    function actors() internal pure returns (Actor1337[] memory list) {
        list = new Actor1337[](5);
        list[0] = Actor1337(address(0xA0), bytes32(0));
        list[1] = Actor1337(address(0xA1), keccak256("PAUSER_ROLE"));
        list[2] = Actor1337(address(0xA2), keccak256("OPERATOR_ROLE"));
        list[3] = Actor1337(address(0xA3), keccak256("TREASURER_ROLE"));
        list[4] = Actor1337(address(0xA4), NO_ROLE);
    }

    function probes(Treasury1337 t) internal view returns (Probe1337[] memory list) {
        list = new Probe1337[](8);
        list[0] = Probe1337("pause", abi.encodeCall(Treasury1337.pause, ()), t.PAUSER_ROLE());
        list[1] = Probe1337("unpause", abi.encodeCall(Treasury1337.unpause, ()), bytes32(0));
        list[2] = Probe1337("setFeeBps", abi.encodeCall(Treasury1337.setFeeBps, (100)), t.OPERATOR_ROLE());
        list[3] = Probe1337("setOracle", abi.encodeCall(Treasury1337.setOracle, (address(0x0AC1E))), t.OPERATOR_ROLE());
        list[4] = Probe1337("setLimit", abi.encodeCall(Treasury1337.setLimit, (5e18)), t.OPERATOR_ROLE());
        list[5] =
            Probe1337("withdraw", abi.encodeCall(Treasury1337.withdraw, (address(0xCAFE), 1e18)), t.TREASURER_ROLE());
        list[6] =
            Probe1337("rescue", abi.encodeCall(Treasury1337.rescue, (t.asset(), address(0xCAFE))), t.TREASURER_ROLE());
        list[7] = Probe1337(
            "grantRole", abi.encodeCall(IAccessControl.grantRole, (t.OPERATOR_ROLE(), address(0xBEEF))), bytes32(0)
        );
    }
}

/// YOU complete `run`.
contract AccessMatrix1337 is CommonBase {
    function run(address target, Probe1337[] memory probes, Actor1337[] memory actors)
        external
        returns (Cell1337[] memory cells)
    {
        revert("Write your solution here");
    }
}

/// Given: grades the matrix on the audited treasury, a fixed copy and three policy-breaking variants.
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract AccessMatrixTest1337 is Test {
    uint256 internal constant ACTORS = 5;
    uint256 internal constant PROBES = 8;

    AccessMatrix1337 internal matrix;

    function setUp() public {
        matrix = new AccessMatrix1337();
    }

    function _run(Treasury1337 t) internal returns (Cell1337[] memory) {
        return matrix.run(address(t), ProbeTable1337.probes(t), ProbeTable1337.actors());
    }

    /// Asserts that every cell is `Ok` except the listed ones: `expected[i]` is `(probe, actor, cell)`.
    function _assertMatrix(Cell1337[] memory cells, uint256[3][] memory deviations) internal pure {
        assertEq(cells.length, PROBES * ACTORS, "one cell per probe and actor");
        Cell1337[] memory want = new Cell1337[](PROBES * ACTORS);
        for (uint256 i = 0; i < deviations.length; i++) {
            want[deviations[i][0] * ACTORS + deviations[i][1]] = Cell1337(deviations[i][2]);
        }
        for (uint256 i = 0; i < cells.length; i++) {
            assertEq(
                uint256(cells[i]),
                uint256(want[i]),
                string.concat("probe ", vm.toString(i / ACTORS), " actor ", vm.toString(i % ACTORS))
            );
        }
    }

    function test_the_matrix_is_clean_on_the_fixed_treasury() public {
        _assertMatrix(_run(new FixedTreasury1337()), new uint256[3][](0));
    }

    function test_the_matrix_finds_the_open_function() public {
        uint256[3][] memory d = new uint256[3][](4);
        d[0] = [uint256(3), 0, uint256(Cell1337.Open)];
        d[1] = [uint256(3), 1, uint256(Cell1337.Open)];
        d[2] = [uint256(3), 3, uint256(Cell1337.Open)];
        d[3] = [uint256(3), 4, uint256(Cell1337.Open)];
        _assertMatrix(_run(new Treasury1337()), d);
    }

    function test_the_matrix_reports_a_function_guarded_by_the_wrong_role() public {
        uint256[3][] memory d = new uint256[3][](5);
        d[0] = [uint256(1), 0, uint256(Cell1337.Locked)];
        d[1] = [uint256(1), 1, uint256(Cell1337.Open)];
        d[2] = [uint256(1), 2, uint256(Cell1337.WrongError)];
        d[3] = [uint256(1), 3, uint256(Cell1337.WrongError)];
        d[4] = [uint256(1), 4, uint256(Cell1337.WrongError)];
        _assertMatrix(_run(new WrongRoleTreasury1337()), d);
    }

    function test_the_matrix_reports_a_hand_written_check_as_the_wrong_error() public {
        uint256[3][] memory d = new uint256[3][](4);
        d[0] = [uint256(2), 0, uint256(Cell1337.WrongError)];
        d[1] = [uint256(2), 1, uint256(Cell1337.WrongError)];
        d[2] = [uint256(2), 3, uint256(Cell1337.WrongError)];
        d[3] = [uint256(2), 4, uint256(Cell1337.WrongError)];
        _assertMatrix(_run(new HandRolledTreasury1337()), d);
    }

    function test_the_matrix_reports_a_function_nobody_can_call() public {
        uint256[3][] memory d = new uint256[3][](5);
        d[0] = [uint256(5), 0, uint256(Cell1337.WrongError)];
        d[1] = [uint256(5), 1, uint256(Cell1337.WrongError)];
        d[2] = [uint256(5), 2, uint256(Cell1337.WrongError)];
        d[3] = [uint256(5), 3, uint256(Cell1337.Locked)];
        d[4] = [uint256(5), 4, uint256(Cell1337.WrongError)];
        _assertMatrix(_run(new FrozenTreasury1337()), d);
    }

    function test_the_matrix_leaves_the_probed_contract_unchanged() public {
        Treasury1337 t = new Treasury1337();
        _run(t);
        assertFalse(t.paused());
        assertEq(t.feeBps(), 30);
        assertEq(t.oracle(), address(0x0AC1E0));
        assertEq(t.limit(), 1e18);
        assertEq(t.asset().balanceOf(address(t)), 1000e18);
        assertFalse(t.hasRole(t.OPERATOR_ROLE(), address(0xBEEF)));
    }

    function testFuzz_no_random_caller_gets_through_on_the_fixed_treasury(address caller) public {
        assumeNotPrecompile(caller);
        assumeNotForgeAddress(caller);
        vm.assume(caller != address(0) && caller != address(this) && caller != address(matrix));
        vm.assume(uint160(caller) < 0xA0 || uint160(caller) > 0xA4);
        FixedTreasury1337 t = new FixedTreasury1337();
        Actor1337[] memory one = new Actor1337[](1);
        one[0] = Actor1337(caller, ProbeTable1337.NO_ROLE);
        Cell1337[] memory cells = matrix.run(address(t), ProbeTable1337.probes(t), one);
        assertEq(cells.length, PROBES);
        for (uint256 i = 0; i < cells.length; i++) {
            assertEq(uint256(cells[i]), uint256(Cell1337.Ok));
        }
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** treat the access policy as data (probe by actor) and let one loop check all 40 cells, so a function added later cannot be forgotten. Every cell must be both executed and classified by the revert reason, not just by "did it revert": a denied call that reverted with an unrelated error would pass a naive test, and an allowed call that reverted means a feature is dead. Snapshots keep the cells independent.

**Solidity concepts:**

- OpenZeppelin `AccessControl` reverts with `AccessControlUnauthorizedAccount(account, neededRole)`; a role admin is `DEFAULT_ADMIN_ROLE` unless changed, and holding it does not grant other roles
  ([AccessControl](https://docs.openzeppelin.com/contracts/5.x/api/access#AccessControl)).
- A low-level `call` returns `(bool success, bytes memory data)` and never bubbles up the revert, so the caller can classify it
  ([address members](https://docs.soliditylang.org/en/latest/types.html#members-of-addresses)).
- `vm.snapshotState()` and `vm.revertToState(id)` roll the whole EVM state back to a point, which isolates probes from each other
  ([state snapshots](https://getfoundry.sh/reference/cheatcodes/state-snapshots)).
- `vm.prank(addr)` sets `msg.sender` for the next call only
  ([prank](https://getfoundry.sh/reference/cheatcodes/prank)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {AccessControl} from "@openzeppelin/contracts/access/AccessControl.sol";
import {IAccessControl} from "@openzeppelin/contracts/access/IAccessControl.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";

/// Given: the asset the treasury holds.
contract Token1337 is ERC20 {
    constructor() ERC20("Asset", "AST") {
        _mint(msg.sender, 1000e18);
    }
}

/// Given: the contract under audit. Its constructor hands the roles to the five fixed addresses of `ProbeTable1337`.
contract Treasury1337 is AccessControl {
    bytes32 public constant PAUSER_ROLE = keccak256("PAUSER_ROLE");
    bytes32 public constant OPERATOR_ROLE = keccak256("OPERATOR_ROLE");
    bytes32 public constant TREASURER_ROLE = keccak256("TREASURER_ROLE");

    IERC20 public immutable asset;
    bool public paused;
    uint16 public feeBps = 30;
    address public oracle = address(0x0AC1E0);
    uint256 public limit = 1e18;

    constructor() {
        asset = new Token1337();
        _grantRole(DEFAULT_ADMIN_ROLE, address(0xA0));
        _grantRole(PAUSER_ROLE, address(0xA1));
        _grantRole(OPERATOR_ROLE, address(0xA2));
        _grantRole(TREASURER_ROLE, address(0xA3));
    }

    function pause() external virtual onlyRole(PAUSER_ROLE) {
        paused = true;
    }

    function unpause() external virtual onlyRole(DEFAULT_ADMIN_ROLE) {
        paused = false;
    }

    function setFeeBps(uint16 newFeeBps) external virtual onlyRole(OPERATOR_ROLE) {
        feeBps = newFeeBps;
    }

    function setOracle(address newOracle) external virtual {
        oracle = newOracle;
    }

    function setLimit(uint256 newLimit) external virtual onlyRole(OPERATOR_ROLE) {
        limit = newLimit;
    }

    function withdraw(address to, uint256 amount) external virtual onlyRole(TREASURER_ROLE) {
        asset.transfer(to, amount);
    }

    function rescue(IERC20 token, address to) external virtual onlyRole(TREASURER_ROLE) {
        token.transfer(to, token.balanceOf(address(this)));
    }
}

/// Given: the same treasury with the missing guard added.
contract FixedTreasury1337 is Treasury1337 {
    function setOracle(address newOracle) external virtual override onlyRole(OPERATOR_ROLE) {
        oracle = newOracle;
    }
}

/// Given: `unpause` is guarded by the wrong role.
contract WrongRoleTreasury1337 is FixedTreasury1337 {
    function unpause() external override onlyRole(PAUSER_ROLE) {
        paused = false;
    }
}

/// Given: `setFeeBps` uses a hand-written check with its own error.
contract HandRolledTreasury1337 is FixedTreasury1337 {
    error NotOperator();

    function setFeeBps(uint16 newFeeBps) external override {
        if (!hasRole(OPERATOR_ROLE, msg.sender)) revert NotOperator();
        feeBps = newFeeBps;
    }
}

/// Given: `withdraw` is guarded by a role that nobody holds.
contract FrozenTreasury1337 is FixedTreasury1337 {
    bytes32 public constant UNHELD_ROLE = keccak256("UNHELD_ROLE");

    function withdraw(address to, uint256 amount) external override onlyRole(UNHELD_ROLE) {
        asset.transfer(to, amount);
    }
}

struct Probe1337 {
    string name;
    bytes callData;
    bytes32 requiredRole;
}

struct Actor1337 {
    address account;
    bytes32 role;
}

enum Cell1337 {
    Ok,
    Open,
    Locked,
    WrongError
}

/// Given: the permission table as data.
library ProbeTable1337 {
    bytes32 internal constant NO_ROLE = keccak256("NO_ROLE");

    function actors() internal pure returns (Actor1337[] memory list) {
        list = new Actor1337[](5);
        list[0] = Actor1337(address(0xA0), bytes32(0));
        list[1] = Actor1337(address(0xA1), keccak256("PAUSER_ROLE"));
        list[2] = Actor1337(address(0xA2), keccak256("OPERATOR_ROLE"));
        list[3] = Actor1337(address(0xA3), keccak256("TREASURER_ROLE"));
        list[4] = Actor1337(address(0xA4), NO_ROLE);
    }

    function probes(Treasury1337 t) internal view returns (Probe1337[] memory list) {
        list = new Probe1337[](8);
        list[0] = Probe1337("pause", abi.encodeCall(Treasury1337.pause, ()), t.PAUSER_ROLE());
        list[1] = Probe1337("unpause", abi.encodeCall(Treasury1337.unpause, ()), bytes32(0));
        list[2] = Probe1337("setFeeBps", abi.encodeCall(Treasury1337.setFeeBps, (100)), t.OPERATOR_ROLE());
        list[3] = Probe1337("setOracle", abi.encodeCall(Treasury1337.setOracle, (address(0x0AC1E))), t.OPERATOR_ROLE());
        list[4] = Probe1337("setLimit", abi.encodeCall(Treasury1337.setLimit, (5e18)), t.OPERATOR_ROLE());
        list[5] =
            Probe1337("withdraw", abi.encodeCall(Treasury1337.withdraw, (address(0xCAFE), 1e18)), t.TREASURER_ROLE());
        list[6] =
            Probe1337("rescue", abi.encodeCall(Treasury1337.rescue, (t.asset(), address(0xCAFE))), t.TREASURER_ROLE());
        list[7] = Probe1337(
            "grantRole", abi.encodeCall(IAccessControl.grantRole, (t.OPERATOR_ROLE(), address(0xBEEF))), bytes32(0)
        );
    }
}

/// YOU complete `run`.
contract AccessMatrix1337 is CommonBase {
    function run(address target, Probe1337[] memory probes, Actor1337[] memory actors)
        external
        returns (Cell1337[] memory cells)
    {
        cells = new Cell1337[](probes.length * actors.length);
        for (uint256 p = 0; p < probes.length; p++) {
            for (uint256 a = 0; a < actors.length; a++) {
                uint256 snapshot = vm.snapshotState();
                vm.prank(actors[a].account);
                (bool ok, bytes memory returned) = target.call(probes[p].callData);
                vm.revertToState(snapshot);

                bool allowed = actors[a].role == probes[p].requiredRole;
                Cell1337 cell = Cell1337.Ok;
                if (allowed && !ok) {
                    cell = Cell1337.Locked;
                } else if (!allowed && ok) {
                    cell = Cell1337.Open;
                } else if (!allowed) {
                    bytes memory expected = abi.encodeWithSelector(
                        IAccessControl.AccessControlUnauthorizedAccount.selector,
                        actors[a].account,
                        probes[p].requiredRole
                    );
                    if (keccak256(returned) != keccak256(expected)) cell = Cell1337.WrongError;
                }
                cells[p * actors.length + a] = cell;
            }
        }
    }
}

/// Given: grades the matrix on the audited treasury, a fixed copy and three policy-breaking variants.
```

Full tested solution: [`solidity/src/solutions/p1337_access_control_matrix_tests.sol`](../solidity/src/solutions/p1337_access_control_matrix_tests.sol)

</details>
