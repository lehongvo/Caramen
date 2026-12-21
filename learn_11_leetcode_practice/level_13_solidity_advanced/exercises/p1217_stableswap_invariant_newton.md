# Problem 1217: StableSwap Invariant D and Swap Output with Newton's Method

- **Difficulty:** Hard
- **Topics:** Curve StableSwap invariant, integer Newton iteration, stopping rule and iteration cap, rounding in favour of the pool, amplification, Foundry fuzz and property tests
- **Source:** Original · [Curve StableSwap paper](https://curve.fi/files/stableswap-paper.pdf), [Curve contracts: StableSwap3Pool.vy](https://github.com/curvefi/curve-contract/blob/master/contracts/pools/3pool/StableSwap3Pool.vy), [Solidity: checked arithmetic](https://docs.soliditylang.org/en/latest/control-structures.html#checked-or-unchecked-arithmetic)

## Real-world context

**From job descriptions:** a Solana engineering role at R3 that lists vaults, lending markets and related liquidity infrastructure among the programs to design and build ([Senior Engineer, Solana – R3](https://careers.r3.com/jobs/8433229-senior-engineer-solana)).

Stablecoin pools are the liquidity infrastructure behind every swap between assets that should trade at 1:1, and the StableSwap invariant is the maths they use on the EVM and, ported, on other chains. Routers, aggregators and risk engines must reproduce the pool's quote to the last unit, so they re-implement the same integer Newton iteration, including its stopping rule and its failure cases.

## Problem

A StableSwap pool holds `n` coins (2 to 8) whose balances `xp` are already scaled to one common precision (18 decimals). With the amplification coefficient `amp` and `Ann = amp * n`, the invariant `D` solves

```text
Ann * S + D = Ann * D + D^(n+1) / (n^n * x_0 * x_1 * ... * x_(n-1))        where S = x_0 + ... + x_(n-1)
```

A large `amp` makes the curve close to a constant sum (price 1:1 near the balance point), a small `amp` makes it close to a constant product. Build `StableSwapMath1217`; the errors and the constants `MAX_COINS` (8), `MAX_ITERATIONS` (255) and `FEE_DENOMINATOR` (`10**10`) are given. Complete (all arithmetic is plain `uint256` with `/` rounding down, in exactly the order written):

- `getD(uint256[] memory xp, uint256 amp, uint256 maxIterations) returns (uint256 d, uint256 iterations)`:
  revert `InvalidCoinCount(n)` unless `2 <= n <= MAX_COINS` (`n = xp.length`), then `InvalidAmplification()` when `amp == 0`. If `S == 0` return `(0, 0)`; otherwise revert `ZeroBalance(i)` for the first `i` with `xp[i] == 0`. Start with `d = S`. Each iteration: `dP = d`; for every coin in order `dP = dP * d / (xp[i] * n)`; `dPrev = d`; `d = (Ann * S + dP * n) * d / ((Ann - 1) * d + (n + 1) * dP)`. Count the iteration; if `|d - dPrev| <= 1` return `(d, iterations)`. If `maxIterations` iterations pass without that, revert `NoConvergence(maxIterations)`.
- `getY(uint256 i, uint256 j, uint256 x, uint256[] memory xp, uint256 amp, uint256 maxIterations) returns (uint256 y)`:
  the new balance of coin `j` when the balance of coin `i` becomes `x` and the invariant stays `D`. Revert `SameCoin()` when `i == j`, `InvalidCoinIndex(index)` for the first of `i`, `j` that is `>= n`, and `ZeroBalance(i)` when `x == 0` (in this order). Take `D` from `getD(xp, amp, maxIterations)` (it may revert). Then `c = D`, `s = 0`, and for every coin `k` in order except `j`: `balance = (k == i) ? x : xp[k]`, `s += balance`, `c = c * D / (balance * n)`. After the loop: `c = c * D / (Ann * n)` and `b = s + D / Ann`. Newton on `y^2 + (b - D) * y = c`: start with `y = D`; each iteration `yPrev = y`, `y = (y * y + c) / (2 * y + b - D)` and stop with `y` when `|y - yPrev| <= 1`. After `maxIterations` iterations without that, revert `NoConvergence(maxIterations)`.
- `getDy(uint256 i, uint256 j, uint256 dx, uint256[] memory xp, uint256 amp, uint256 fee) returns (uint256)`:
  the amount of coin `j` a trader receives for `dx` of coin `i`. Let `y = getY(i, j, xp[i] + dx, xp, amp, MAX_ITERATIONS)`. If `y + 1 >= xp[j]` return 0 (the trade is too small to pay anything). Otherwise `dy = xp[j] - y - 1` (the `- 1` rounds in favour of the pool) and the result is `dy - dy * fee / FEE_DENOMINATOR`, where `fee` is in units of `1 / 10**10` (4_000_000 is 0.04%).

## Examples

```text
E = 10**18.  Balanced pool, 3 coins of 100_000_000 * E each, amp = 2000:
  getD -> (300_000_000 * E, 1)           balanced: D is the sum and the first iteration does not move it
Imbalanced pool [150_000_000, 100_000_000, 50_000_000] * E:
  amp = 2000: getD -> (299983345360451377326030964, 4)
  amp = 100:  getD -> (299671403470155039781306230, 4)
  maxIterations = 3 -> revert NoConvergence(3)
2 coins [1_500_000, 500_000] * E, amp = 100: getD -> (1996715821544259128824509, 4)

Balanced 3-coin pool of 100_000_000 * E, fee 0, trade 1_000_000 * E of coin 0 for coin 1:
  amp = 1     -> 995024752478326190062200      (about 0.5% slippage)
  amp = 100   -> 999900990197039311813242
  amp = 10000 -> 999999000001010098969497
with fee 4_000_000 (0.04%) and amp = 100: 999501029800960496088517

xp = [1e27, 1e18], amp = 100: the integer iteration ends in a cycle that keeps moving by tens of units -> revert NoConvergence(255)
xp = [1e24, 1e18], amp = 100: getD -> (89974522822886810876290, 14)
```

## Constraints

- Balances stay below `2^100` (about 1.2e30) and `dx` below `2^100`, so no intermediate product overflows 256 bits.
- Use checked arithmetic (no `unchecked`): an overflow must revert, never wrap.

## Hints

1. For a balanced pool `dP` equals `d`, so the Newton step returns `S` again; that is why the iteration count is 1.
2. Both Newton loops stop on a change of at most 1, not on equality: rounding can keep the value moving by one unit forever.
3. If the compiler reports "stack too deep" in `getY`, compute `D`, `c` and `b` first and keep loop counters in small scopes.

## Starter code

Write your code in [`solidity/src/practice/p1217_stableswap_invariant_newton.sol`](../solidity/src/practice/p1217_stableswap_invariant_newton.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1217_stableswap_invariant_newton.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract StableSwapMath1217 {
    error InvalidCoinCount(uint256 coins);
    error InvalidAmplification();
    error ZeroBalance(uint256 index);
    error InvalidCoinIndex(uint256 index);
    error SameCoin();
    error NoConvergence(uint256 maxIterations);

    uint256 public constant MAX_COINS = 8;
    uint256 public constant MAX_ITERATIONS = 255;
    uint256 public constant FEE_DENOMINATOR = 1e10;

    function getD(uint256[] memory xp, uint256 amp, uint256 maxIterations)
        public
        pure
        returns (uint256 d, uint256 iterations)
    {
        revert("Write your solution here");
    }

    function getY(uint256 i, uint256 j, uint256 x, uint256[] memory xp, uint256 amp, uint256 maxIterations)
        public
        pure
        returns (uint256 y)
    {
        revert("Write your solution here");
    }

    function getDy(uint256 i, uint256 j, uint256 dx, uint256[] memory xp, uint256 amp, uint256 fee)
        public
        pure
        returns (uint256)
    {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract StableSwapMath1217Test is Test {
    StableSwapMath1217 internal math;
    uint256 internal constant E = 1e18;

    function setUp() public {
        math = new StableSwapMath1217();
    }

    function _pool3(uint256 a, uint256 b, uint256 c) internal pure returns (uint256[] memory xp) {
        xp = new uint256[](3);
        xp[0] = a * E;
        xp[1] = b * E;
        xp[2] = c * E;
    }

    function _pool2(uint256 a, uint256 b) internal pure returns (uint256[] memory xp) {
        xp = new uint256[](2);
        xp[0] = a * E;
        xp[1] = b * E;
    }

    function test_balanced_pool_has_d_equal_to_the_sum_after_one_iteration() public view {
        (uint256 d, uint256 it) = math.getD(_pool3(100_000_000, 100_000_000, 100_000_000), 2000, 255);
        assertEq(d, 300_000_000 * E);
        assertEq(it, 1);
        (d, it) = math.getD(_pool2(1_000_000, 1_000_000), 100, 255);
        assertEq(d, 2_000_000 * E);
        assertEq(it, 1);
    }

    function test_imbalanced_pools_converge_to_the_reference_d() public view {
        uint256[] memory imbalanced = _pool3(150_000_000, 100_000_000, 50_000_000);
        (uint256 d, uint256 it) = math.getD(imbalanced, 2000, 255);
        assertEq(d, 299983345360451377326030964);
        assertEq(it, 4);
        (d, it) = math.getD(imbalanced, 100, 255);
        assertEq(d, 299671403470155039781306230);
        assertEq(it, 4);
        (d, it) = math.getD(_pool2(1_500_000, 500_000), 100, 255);
        assertEq(d, 1996715821544259128824509);
        assertEq(it, 4);
        // d never exceeds the sum of the balances
        assertLe(d, 2_000_000 * E);
    }

    function test_the_iteration_cap_is_enforced() public {
        uint256[] memory imbalanced = _pool3(150_000_000, 100_000_000, 50_000_000);
        vm.expectRevert(abi.encodeWithSelector(StableSwapMath1217.NoConvergence.selector, 3));
        math.getD(imbalanced, 2000, 3);
        (uint256 d, uint256 it) = math.getD(imbalanced, 2000, 4);
        assertEq(d, 299983345360451377326030964);
        assertEq(it, 4);
    }

    function test_a_very_imbalanced_pool_cycles_and_reverts_instead_of_returning_a_wrong_d() public {
        uint256[] memory xp = new uint256[](2);
        xp[0] = 1e27;
        xp[1] = 1e18;
        vm.expectRevert(abi.encodeWithSelector(StableSwapMath1217.NoConvergence.selector, 255));
        math.getD(xp, 100, 255);

        // one thousand times less imbalance still converges, after more iterations
        xp[0] = 1e24;
        (uint256 d, uint256 it) = math.getD(xp, 100, 255);
        assertEq(d, 89974522822886810876290);
        assertEq(it, 14);
    }

    function test_get_d_input_errors_are_checked_in_order() public {
        uint256[] memory empty = new uint256[](0);
        vm.expectRevert(abi.encodeWithSelector(StableSwapMath1217.InvalidCoinCount.selector, 0));
        math.getD(empty, 100, 255);

        uint256[] memory single = new uint256[](1);
        single[0] = E;
        vm.expectRevert(abi.encodeWithSelector(StableSwapMath1217.InvalidCoinCount.selector, 1));
        math.getD(single, 100, 255);

        uint256[] memory nine = new uint256[](9);
        vm.expectRevert(abi.encodeWithSelector(StableSwapMath1217.InvalidCoinCount.selector, 9));
        math.getD(nine, 0, 255);

        vm.expectRevert(StableSwapMath1217.InvalidAmplification.selector);
        math.getD(_pool2(1, 1), 0, 255);

        // an empty pool has D = 0, a half-empty pool cannot be solved
        (uint256 d, uint256 it) = math.getD(new uint256[](2), 100, 255);
        assertEq(d, 0);
        assertEq(it, 0);
        uint256[] memory halfEmpty = _pool3(5, 0, 5);
        vm.expectRevert(abi.encodeWithSelector(StableSwapMath1217.ZeroBalance.selector, 1));
        math.getD(halfEmpty, 100, 255);
    }

    function test_get_y_gives_the_new_balance_of_the_other_coin() public view {
        uint256[] memory xp = _pool3(150_000_000, 100_000_000, 50_000_000);
        uint256 y = math.getY(0, 1, xp[0] + 1_000_000 * E, xp, 2000, 255);
        assertEq(y, 99000227235952559884052306);
        // the old balance minus the new balance is what the trader can take out
        assertEq(xp[1] - y, 999772764047440115947694);
    }

    function test_get_y_applies_the_iteration_cap_to_its_own_loop() public {
        uint256[] memory xp = _pool3(150_000_000, 100_000_000, 50_000_000);
        uint256 x = xp[0] + 1_000_000 * E;
        // getD needs 4 iterations, the y loop needs 9
        vm.expectRevert(abi.encodeWithSelector(StableSwapMath1217.NoConvergence.selector, 8));
        math.getY(0, 1, x, xp, 2000, 8);
        assertEq(math.getY(0, 1, x, xp, 2000, 9), 99000227235952559884052306);
        vm.expectRevert(abi.encodeWithSelector(StableSwapMath1217.NoConvergence.selector, 3));
        math.getY(0, 1, x, xp, 2000, 3);
    }

    function test_get_y_rejects_bad_coin_indices() public {
        uint256[] memory xp = _pool3(100, 100, 100);
        vm.expectRevert(StableSwapMath1217.SameCoin.selector);
        math.getY(1, 1, 101 * E, xp, 100, 255);
        vm.expectRevert(abi.encodeWithSelector(StableSwapMath1217.InvalidCoinIndex.selector, 3));
        math.getY(3, 1, 101 * E, xp, 100, 255);
        vm.expectRevert(abi.encodeWithSelector(StableSwapMath1217.InvalidCoinIndex.selector, 5));
        math.getY(0, 5, 101 * E, xp, 100, 255);
        vm.expectRevert(abi.encodeWithSelector(StableSwapMath1217.ZeroBalance.selector, 2));
        math.getY(2, 0, 0, xp, 100, 255);
    }

    function test_swap_output_with_and_without_fee() public view {
        uint256[] memory xp = _pool3(150_000_000, 100_000_000, 50_000_000);
        assertEq(math.getDy(0, 1, 1_000_000 * E, xp, 2000, 0), 999772764047440115947693);
        assertEq(math.getDy(0, 1, 1_000_000 * E, xp, 2000, 4_000_000), 999372854941821139901314);
        // the scarce coin is worth more than 1:1 in the pool, the abundant one less
        assertEq(math.getDy(2, 0, 1_000_000 * E, xp, 2000, 0), 1000867959274708403836154);
        assertEq(math.getDy(1, 2, 1_000_000 * E, xp, 2000, 0), 999314087677572404903806);

        uint256[] memory pair = _pool2(1_000_000, 1_000_000);
        assertEq(math.getDy(0, 1, 10_000 * E, pair, 100, 0), 9999009901970393118132);
        assertEq(math.getDy(0, 1, 10_000 * E, pair, 100, 4_000_000), 9995010298009604960885);
    }

    function test_higher_amplification_means_less_slippage() public view {
        uint256[] memory xp = _pool3(100_000_000, 100_000_000, 100_000_000);
        assertEq(math.getDy(0, 1, 1_000_000 * E, xp, 1, 0), 995024752478326190062200);
        assertEq(math.getDy(0, 1, 1_000_000 * E, xp, 10, 0), 999091659854052492936123);
        assertEq(math.getDy(0, 1, 1_000_000 * E, xp, 100, 0), 999900990197039311813242);
        assertEq(math.getDy(0, 1, 1_000_000 * E, xp, 2000, 0), 999995002024432400451537);
        assertEq(math.getDy(0, 1, 1_000_000 * E, xp, 10000, 0), 999999000001010098969497);
        assertEq(math.getDy(0, 1, 1_000_000 * E, xp, 100, 4_000_000), 999501029800960496088517);
    }

    function test_dust_trades_pay_nothing() public view {
        uint256[] memory xp = _pool3(100_000_000, 100_000_000, 100_000_000);
        assertEq(math.getDy(0, 1, 0, xp, 2000, 0), 0);
        assertEq(math.getDy(0, 1, 1, xp, 2000, 0), 0);
        assertEq(math.getDy(0, 1, 1e6, xp, 2000, 0), 999_999);
        assertEq(math.getDy(0, 1, 1e10, xp, 2000, 0), 9_999_999_999);
    }

    /// Rounding noise can leave the Newton loop in a cycle (see the examples); fuzz cases that hit the cap are skipped.
    function _dOrSkip(uint256[] memory xp, uint256 amp) internal view returns (uint256 d) {
        try math.getD(xp, amp, 255) returns (uint256 value, uint256) {
            return value;
        } catch (bytes memory err) {
            require(bytes4(err) == StableSwapMath1217.NoConvergence.selector, "unexpected revert");
            vm.assume(false);
        }
    }

    function _dyOrSkip(uint256 i, uint256 j, uint256 dx, uint256[] memory xp, uint256 amp)
        internal
        view
        returns (uint256 dy)
    {
        try math.getDy(i, j, dx, xp, amp, 0) returns (uint256 value) {
            return value;
        } catch (bytes memory err) {
            require(bytes4(err) == StableSwapMath1217.NoConvergence.selector, "unexpected revert");
            vm.assume(false);
        }
    }

    function testFuzz_a_swap_never_lowers_the_invariant(uint256 a, uint256 b, uint256 c, uint256 dx, uint256 amp)
        public
        view
    {
        uint256[] memory xp = new uint256[](3);
        xp[0] = bound(a, 1e24, 1e26);
        xp[1] = bound(b, 1e24, 1e26);
        xp[2] = bound(c, 1e24, 1e26);
        dx = bound(dx, 1e18, xp[0] / 2);
        amp = bound(amp, 1, 5000);

        uint256 before = _dOrSkip(xp, amp);
        uint256 dy = _dyOrSkip(0, 1, dx, xp, amp);
        uint256[] memory afterSwap = new uint256[](3);
        afterSwap[0] = xp[0] + dx;
        afterSwap[1] = xp[1] - dy;
        afterSwap[2] = xp[2];
        // the Newton loop stops within 1 of the root, so D may differ by a few units; 100 leaves a wide margin
        assertGe(_dOrSkip(afterSwap, amp) + 100, before);
        assertLt(dy, xp[1]);
    }

    function testFuzz_a_round_trip_gains_at_most_rounding_noise(uint256 a, uint256 b, uint256 dx, uint256 amp)
        public
        view
    {
        uint256[] memory xp = new uint256[](2);
        xp[0] = bound(a, 1e24, 1e26);
        xp[1] = bound(b, 1e24, 1e26);
        dx = bound(dx, 1e18, xp[0] / 2);
        amp = bound(amp, 1, 5000);

        uint256 dy = _dyOrSkip(0, 1, dx, xp, amp);
        uint256[] memory moved = new uint256[](2);
        moved[0] = xp[0] + dx;
        moved[1] = xp[1] - dy;
        // the Newton noise can leave a few wei on the table (at most 9 in a large random sample of extreme pools), never a real amount
        assertLe(_dyOrSkip(1, 0, dy, moved, amp), dx + 100);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the invariant is a polynomial in `D`, and Newton's method `D <- D - f(D)/f'(D)` on it simplifies to the one-line update in the statement; starting from `D = S` it converges quickly because `D` never exceeds `S`. A swap fixes the balance of coin `i` and asks for the balance of coin `j` that keeps `D`: that is a quadratic in `y`, again solved by Newton from `y = D`. Integer division truncates every step, so the stopping rule is "moved by at most 1" instead of "no change", and an iteration cap with a revert protects the caller from a pool state where the rounding noise is larger than 1 (the example with a 10^9 to 1 imbalance cycles forever). Returning `xp[j] - y - 1` and rounding the fee down puts the rounding on the pool's side; the Newton noise itself is a few units, so a trade followed by its reverse can still gain a few wei (units of 10^-18 of a token) in strongly imbalanced pools, which is far below any gas cost.

**Solidity concepts:**

- `uint256[] memory` parameters of `public` functions and loops over their length
  ([reference types](https://docs.soliditylang.org/en/latest/types.html#reference-types)).
- Checked arithmetic: overflow and underflow revert with `Panic(0x11)`; an integer division by zero reverts with `Panic(0x12)`
  ([checked or unchecked arithmetic](https://docs.soliditylang.org/en/latest/control-structures.html#checked-or-unchecked-arithmetic)).
- Loops with a hard iteration cap and a custom error are how on-chain numerical solvers stay safe.
- Foundry fuzz tests with `bound` for property checks such as "a swap never lowers the invariant"
  ([Foundry: fuzz testing](https://www.getfoundry.sh/forge/testing#fuzz-testing)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

contract StableSwapMath1217 {
    error InvalidCoinCount(uint256 coins);
    error InvalidAmplification();
    error ZeroBalance(uint256 index);
    error InvalidCoinIndex(uint256 index);
    error SameCoin();
    error NoConvergence(uint256 maxIterations);

    uint256 public constant MAX_COINS = 8;
    uint256 public constant MAX_ITERATIONS = 255;
    uint256 public constant FEE_DENOMINATOR = 1e10;

    function getD(uint256[] memory xp, uint256 amp, uint256 maxIterations)
        public
        pure
        returns (uint256 d, uint256 iterations)
    {
        uint256 n = xp.length;
        if (n < 2 || n > MAX_COINS) revert InvalidCoinCount(n);
        if (amp == 0) revert InvalidAmplification();

        uint256 sum;
        for (uint256 i = 0; i < n; i++) {
            sum += xp[i];
        }
        if (sum == 0) return (0, 0);
        for (uint256 i = 0; i < n; i++) {
            if (xp[i] == 0) revert ZeroBalance(i);
        }

        uint256 ann = amp * n;
        d = sum;
        while (iterations < maxIterations) {
            iterations++;
            uint256 dP = d;
            for (uint256 i = 0; i < n; i++) {
                dP = dP * d / (xp[i] * n);
            }
            uint256 dPrev = d;
            d = (ann * sum + dP * n) * d / ((ann - 1) * d + (n + 1) * dP);
            if (d > dPrev ? d - dPrev <= 1 : dPrev - d <= 1) return (d, iterations);
        }
        revert NoConvergence(maxIterations);
    }

    function getY(uint256 i, uint256 j, uint256 x, uint256[] memory xp, uint256 amp, uint256 maxIterations)
        public
        pure
        returns (uint256 y)
    {
        uint256 n = xp.length;
        if (i == j) revert SameCoin();
        if (i >= n) revert InvalidCoinIndex(i);
        if (j >= n) revert InvalidCoinIndex(j);
        if (x == 0) revert ZeroBalance(i);

        (uint256 d,) = getD(xp, amp, maxIterations);
        uint256 ann = amp * n;
        uint256 c = d;
        uint256 s;
        for (uint256 k = 0; k < n; k++) {
            if (k == j) continue;
            uint256 balance = k == i ? x : xp[k];
            s += balance;
            c = c * d / (balance * n);
        }
        c = c * d / (ann * n);
        uint256 b = s + d / ann;

        y = d;
        for (uint256 it = 0; it < maxIterations; it++) {
            uint256 yPrev = y;
            y = (y * y + c) / (2 * y + b - d);
            if (y > yPrev ? y - yPrev <= 1 : yPrev - y <= 1) return y;
        }
        revert NoConvergence(maxIterations);
    }

    function getDy(uint256 i, uint256 j, uint256 dx, uint256[] memory xp, uint256 amp, uint256 fee)
        public
        pure
        returns (uint256)
    {
        uint256 y = getY(i, j, xp[i] + dx, xp, amp, MAX_ITERATIONS);
        if (y + 1 >= xp[j]) return 0;
        uint256 dy = xp[j] - y - 1;
        return dy - dy * fee / FEE_DENOMINATOR;
    }
}
```

Full tested solution: [`solidity/src/solutions/p1217_stableswap_invariant_newton.sol`](../solidity/src/solutions/p1217_stableswap_invariant_newton.sol)

</details>
