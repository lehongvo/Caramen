# Problem 0745: Constant-Product AMM Swap with Fee and Slippage Limit

- **Difficulty:** Medium
- **Topics:** constant-product AMM (`x * y = k`), swap fee in basis points, rounding direction, slippage limit, sandwich attacks, checks-effects-interactions, Foundry fuzz test
- **Source:** Original · [Uniswap v2: how it works](https://docs.uniswap.org/contracts/v2/concepts/protocol-overview/how-uniswap-works), [Solidity: errors](https://docs.soliditylang.org/en/latest/contracts.html#errors), [Foundry: fuzz testing](https://getfoundry.sh/forge/testing)

## Real-world context

**From job descriptions:** a freelance rate guide that advises clients to check smart contract developers for "security testing, gas optimization, and successful deployment on mainnet" ([Upwork: Smart contract developer rates](https://www.upwork.com/hire/smart-contracts-freelancers/cost/)).

A swap that accepts any output price is an invitation to a sandwich attack, so every DEX router takes a minimum-output argument. Auditors read the same few lines for the rounding direction of each quote and for the order of state updates and token transfers.

## Problem

`ConstantProductPool0745` holds two tokens and quotes trades from its reserves with the invariant `reserve0 * reserve1 = k` and a 0.30% fee (`FEE_BPS = 30` out of `BPS = 10_000`), taken from the input. The constructor, the errors, the reserves, `addLiquidity(amount0, amount1)` (pulls both tokens from the caller and adds them to the reserves) and `MockToken0745` are given. Complete:

- `getAmountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut) public pure returns (uint256)`: with `amountInWithFee = amountIn * (BPS - FEE_BPS)` return `amountInWithFee * reserveOut / (reserveIn * BPS + amountInWithFee)`, rounded down (the pool keeps the dust). Revert `ZeroAmount()` when `amountIn == 0`; revert `InsufficientLiquidity()` when either reserve is 0.
- `getAmountIn(uint256 amountOut, uint256 reserveIn, uint256 reserveOut) public pure returns (uint256)`: the smallest input that buys at least `amountOut`: `reserveIn * amountOut * BPS / ((reserveOut - amountOut) * (BPS - FEE_BPS)) + 1`, so it always rounds in favour of the pool. Revert `ZeroAmount()` when `amountOut == 0`; revert `InsufficientLiquidity()` when either reserve is 0 or `amountOut >= reserveOut`.
- `swapExactIn(address tokenIn, uint256 amountIn, uint256 minAmountOut, address to) external returns (uint256 amountOut)`, in this order: revert `UnknownToken(tokenIn)` when `tokenIn` is neither token; compute `amountOut` with `getAmountOut` (its errors propagate); revert `Slippage(amountOut, minAmountOut)` when `amountOut < minAmountOut`; update both reserves (`+amountIn`, `-amountOut`); only then pull `amountIn` from `msg.sender` with `transferFrom` and send `amountOut` to `to` with `transfer`.

## Examples

```text
reserves: token0 = 1_000_000, token1 = 2_000_000, fee 30 bps
getAmountOut(10_000, 1_000_000, 2_000_000)  -> 19_743     (spot price would give 20_000)
getAmountOut(100_000, 1_000_000, 2_000_000) -> 181_322    (price impact: 200_000 at spot)
getAmountIn(20_000, 1_000_000, 2_000_000)   -> 10_132     (getAmountOut(10_132) = 20_001, getAmountOut(10_131) = 19_999)

swapExactIn(token0, 10_000, 19_743, bob)  -> reserves (1_010_000, 1_980_257), k grows 2_000_000_000_000 -> 2_000_059_570_000
victim quote for 50_000 token0 = 94_965, minAmountOut = 94_016 (about 1% slippage)
an attacker first swaps 200_000 token0 -> victim's swap reverts Slippage(66_507, 94_016)
```

## Constraints

- Reserves and amounts in the tests stay below 2^96, so no product overflows 256 bits.
- Both tokens are well-behaved ERC-20s (no fee on transfer, no callbacks).

## Hints

1. Derive `getAmountOut` from `(reserveIn + inAfterFee) * (reserveOut - out) >= reserveIn * reserveOut`; integer division rounding down is exactly what keeps `k` from shrinking.
2. Round in favour of the pool in both quote functions: the trader receives less on the way out and pays more on the way in.
3. Write the new reserves before the two token transfers (checks, effects, interactions).

## Starter code

Write your code in [`solidity/src/practice/p0745_constant_product_amm.sol`](../solidity/src/practice/p0745_constant_product_amm.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0745_constant_product_amm.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IToken0745 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

/// Minimal ERC-20. Given.
contract MockToken0745 is IToken0745 {
    error InsufficientBalance(address account, uint256 balance, uint256 needed);
    error InsufficientAllowance(address spender, uint256 allowance, uint256 needed);

    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function approve(address spender, uint256 amount) external returns (bool) {
        allowance[msg.sender][spender] = amount;
        return true;
    }

    function transfer(address to, uint256 amount) external returns (bool) {
        _move(msg.sender, to, amount);
        return true;
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        uint256 allowed = allowance[from][msg.sender];
        if (allowed < amount) revert InsufficientAllowance(msg.sender, allowed, amount);
        allowance[from][msg.sender] = allowed - amount;
        _move(from, to, amount);
        return true;
    }

    function _move(address from, address to, uint256 amount) internal {
        uint256 balance = balanceOf[from];
        if (balance < amount) revert InsufficientBalance(from, balance, amount);
        balanceOf[from] = balance - amount;
        balanceOf[to] += amount;
    }
}

contract ConstantProductPool0745 {
    error ZeroAmount();
    error InsufficientLiquidity();
    error UnknownToken(address token);
    error Slippage(uint256 amountOut, uint256 minAmountOut);

    uint256 public constant FEE_BPS = 30;
    uint256 public constant BPS = 10_000;

    IToken0745 public immutable token0;
    IToken0745 public immutable token1;
    uint256 public reserve0;
    uint256 public reserve1;

    constructor(IToken0745 token0_, IToken0745 token1_) {
        token0 = token0_;
        token1 = token1_;
    }

    function addLiquidity(uint256 amount0, uint256 amount1) external {
        token0.transferFrom(msg.sender, address(this), amount0);
        token1.transferFrom(msg.sender, address(this), amount1);
        reserve0 += amount0;
        reserve1 += amount1;
    }

    function getAmountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut) public pure returns (uint256) {
        revert("Write your solution here");
    }

    function getAmountIn(uint256 amountOut, uint256 reserveIn, uint256 reserveOut) public pure returns (uint256) {
        revert("Write your solution here");
    }

    function swapExactIn(address tokenIn, uint256 amountIn, uint256 minAmountOut, address to)
        external
        returns (uint256 amountOut)
    {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract ConstantProductPoolTest0745 is Test {
    MockToken0745 internal token0;
    MockToken0745 internal token1;
    ConstantProductPool0745 internal pool;

    address internal lp;
    address internal alice;
    address internal bob;
    address internal attacker;

    function setUp() public {
        token0 = new MockToken0745();
        token1 = new MockToken0745();
        pool = new ConstantProductPool0745(token0, token1);
        lp = makeAddr("lp");
        alice = makeAddr("alice");
        bob = makeAddr("bob");
        attacker = makeAddr("attacker");
        _fund(lp, 1_000_000, 2_000_000);
        _fund(alice, 1_000_000, 1_000_000);
        _fund(attacker, 1_000_000, 1_000_000);
        vm.prank(lp);
        pool.addLiquidity(1_000_000, 2_000_000);
    }

    function _fund(address who, uint256 amount0, uint256 amount1) internal {
        token0.mint(who, amount0);
        token1.mint(who, amount1);
        vm.startPrank(who);
        token0.approve(address(pool), type(uint256).max);
        token1.approve(address(pool), type(uint256).max);
        vm.stopPrank();
    }

    function test_quotes_follow_the_fee_formula() public view {
        assertEq(pool.getAmountOut(10_000, 1_000_000, 2_000_000), 19_743);
        assertEq(pool.getAmountOut(100_000, 1_000_000, 2_000_000), 181_322);
        assertEq(pool.getAmountOut(10_000, 2_000_000, 1_000_000), 4_960);
    }

    function test_quote_errors_are_exact() public {
        vm.expectRevert(ConstantProductPool0745.ZeroAmount.selector);
        pool.getAmountOut(0, 1_000_000, 2_000_000);
        vm.expectRevert(ConstantProductPool0745.InsufficientLiquidity.selector);
        pool.getAmountOut(1, 0, 2_000_000);
        vm.expectRevert(ConstantProductPool0745.InsufficientLiquidity.selector);
        pool.getAmountOut(1, 1_000_000, 0);
        vm.expectRevert(ConstantProductPool0745.ZeroAmount.selector);
        pool.getAmountIn(0, 1_000_000, 2_000_000);
        vm.expectRevert(ConstantProductPool0745.InsufficientLiquidity.selector);
        pool.getAmountIn(2_000_000, 1_000_000, 2_000_000);
    }

    function test_get_amount_in_is_the_smallest_input_that_covers_the_output() public view {
        uint256 amountIn = pool.getAmountIn(20_000, 1_000_000, 2_000_000);
        assertEq(amountIn, 10_132);
        assertGe(pool.getAmountOut(amountIn, 1_000_000, 2_000_000), 20_000);
        assertLt(pool.getAmountOut(amountIn - 1, 1_000_000, 2_000_000), 20_000);
    }

    function test_swap_moves_tokens_and_reserves_and_k_grows() public {
        uint256 kBefore = pool.reserve0() * pool.reserve1();
        assertEq(kBefore, 2_000_000_000_000);

        vm.prank(alice);
        uint256 out = pool.swapExactIn(address(token0), 10_000, 19_743, bob);

        assertEq(out, 19_743);
        assertEq(token1.balanceOf(bob), 19_743);
        assertEq(token0.balanceOf(alice), 990_000);
        assertEq(pool.reserve0(), 1_010_000);
        assertEq(pool.reserve1(), 1_980_257);
        assertEq(pool.reserve0() * pool.reserve1(), 2_000_059_570_000);
        assertEq(token0.balanceOf(address(pool)), pool.reserve0());
        assertEq(token1.balanceOf(address(pool)), pool.reserve1());
    }

    function test_swap_works_in_the_other_direction() public {
        vm.prank(alice);
        uint256 out = pool.swapExactIn(address(token1), 10_000, 0, alice);
        assertEq(out, 4_960);
        assertEq(pool.reserve1(), 2_010_000);
        assertEq(pool.reserve0(), 995_040);
    }

    function test_slippage_limit_stops_a_sandwiched_trade() public {
        uint256 quote = pool.getAmountOut(50_000, pool.reserve0(), pool.reserve1());
        assertEq(quote, 94_965);
        uint256 minOut = 94_016;

        vm.prank(attacker);
        pool.swapExactIn(address(token0), 200_000, 0, attacker);

        vm.expectRevert(abi.encodeWithSelector(ConstantProductPool0745.Slippage.selector, 66_507, minOut));
        vm.prank(alice);
        pool.swapExactIn(address(token0), 50_000, minOut, alice);

        // The same trade with a limit that accepts the worse price fills at exactly that price.
        vm.prank(alice);
        assertEq(pool.swapExactIn(address(token0), 50_000, 66_507, alice), 66_507);
    }

    function test_unknown_token_and_zero_amount_are_rejected_before_any_transfer() public {
        vm.expectRevert(abi.encodeWithSelector(ConstantProductPool0745.UnknownToken.selector, address(0xBAD)));
        vm.prank(alice);
        pool.swapExactIn(address(0xBAD), 1_000, 0, alice);

        vm.expectRevert(ConstantProductPool0745.ZeroAmount.selector);
        vm.prank(alice);
        pool.swapExactIn(address(token0), 0, 0, alice);

        assertEq(token0.balanceOf(alice), 1_000_000);
        assertEq(pool.reserve0(), 1_000_000);
    }

    function testFuzz_swap_never_decreases_k_and_never_drains_the_pool(
        uint96 seed0,
        uint96 seed1,
        uint96 amountIn,
        bool zeroForOne
    ) public {
        uint256 r0 = bound(seed0, 1_000, type(uint96).max);
        uint256 r1 = bound(seed1, 1_000, type(uint96).max);
        uint256 amount = bound(amountIn, 1, type(uint96).max);

        ConstantProductPool0745 fresh = new ConstantProductPool0745(token0, token1);
        token0.mint(address(this), r0 + amount);
        token1.mint(address(this), r1 + amount);
        token0.approve(address(fresh), type(uint256).max);
        token1.approve(address(fresh), type(uint256).max);
        fresh.addLiquidity(r0, r1);

        uint256 kBefore = r0 * r1;
        address tokenIn = zeroForOne ? address(token0) : address(token1);
        uint256 out = fresh.swapExactIn(tokenIn, amount, 0, address(this));

        uint256 reserveOutBefore = zeroForOne ? r1 : r0;
        assertLt(out, reserveOutBefore);
        assertGe(fresh.reserve0() * fresh.reserve1(), kBefore);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the fee is applied to the input (`amountIn * 9970 / 10000`), then the output is whatever keeps `x * y` constant: `out = in' * y / (x + in')`. Rounding down the output (and up the input in `getAmountIn`) means the product of reserves can only grow, which the fuzz test checks. `minAmountOut` is the trader's price protection: a front-run that moves the reserves makes the quote worse and the transaction reverts instead of filling at the manipulated price.

**Solidity concepts:**

- `pure` functions compute from their arguments only, so the same math serves quotes and swaps
  ([state mutability](https://docs.soliditylang.org/en/latest/contracts.html#state-mutability)).
- Custom errors with arguments make failures assertable
  ([errors](https://docs.soliditylang.org/en/latest/contracts.html#errors)).
- Update storage before calling out to other contracts (checks-effects-interactions)
  ([security considerations](https://docs.soliditylang.org/en/latest/security-considerations.html)).
- Integer division truncates; choosing where the truncation goes decides who wins the dust
  ([types: division](https://docs.soliditylang.org/en/latest/types.html#division)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IToken0745 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

/// Minimal ERC-20. Given.
contract MockToken0745 is IToken0745 {
    error InsufficientBalance(address account, uint256 balance, uint256 needed);
    error InsufficientAllowance(address spender, uint256 allowance, uint256 needed);

    mapping(address => uint256) public balanceOf;
    mapping(address => mapping(address => uint256)) public allowance;

    function mint(address to, uint256 amount) external {
        balanceOf[to] += amount;
    }

    function approve(address spender, uint256 amount) external returns (bool) {
        allowance[msg.sender][spender] = amount;
        return true;
    }

    function transfer(address to, uint256 amount) external returns (bool) {
        _move(msg.sender, to, amount);
        return true;
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        uint256 allowed = allowance[from][msg.sender];
        if (allowed < amount) revert InsufficientAllowance(msg.sender, allowed, amount);
        allowance[from][msg.sender] = allowed - amount;
        _move(from, to, amount);
        return true;
    }

    function _move(address from, address to, uint256 amount) internal {
        uint256 balance = balanceOf[from];
        if (balance < amount) revert InsufficientBalance(from, balance, amount);
        balanceOf[from] = balance - amount;
        balanceOf[to] += amount;
    }
}

contract ConstantProductPool0745 {
    error ZeroAmount();
    error InsufficientLiquidity();
    error UnknownToken(address token);
    error Slippage(uint256 amountOut, uint256 minAmountOut);

    uint256 public constant FEE_BPS = 30;
    uint256 public constant BPS = 10_000;

    IToken0745 public immutable token0;
    IToken0745 public immutable token1;
    uint256 public reserve0;
    uint256 public reserve1;

    constructor(IToken0745 token0_, IToken0745 token1_) {
        token0 = token0_;
        token1 = token1_;
    }

    function addLiquidity(uint256 amount0, uint256 amount1) external {
        token0.transferFrom(msg.sender, address(this), amount0);
        token1.transferFrom(msg.sender, address(this), amount1);
        reserve0 += amount0;
        reserve1 += amount1;
    }

    function getAmountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut) public pure returns (uint256) {
        if (amountIn == 0) revert ZeroAmount();
        if (reserveIn == 0 || reserveOut == 0) revert InsufficientLiquidity();
        uint256 amountInWithFee = amountIn * (BPS - FEE_BPS);
        return amountInWithFee * reserveOut / (reserveIn * BPS + amountInWithFee);
    }

    function getAmountIn(uint256 amountOut, uint256 reserveIn, uint256 reserveOut) public pure returns (uint256) {
        if (amountOut == 0) revert ZeroAmount();
        if (reserveIn == 0 || reserveOut == 0 || amountOut >= reserveOut) revert InsufficientLiquidity();
        return reserveIn * amountOut * BPS / ((reserveOut - amountOut) * (BPS - FEE_BPS)) + 1;
    }

    function swapExactIn(address tokenIn, uint256 amountIn, uint256 minAmountOut, address to)
        external
        returns (uint256 amountOut)
    {
        bool zeroForOne = tokenIn == address(token0);
        if (!zeroForOne && tokenIn != address(token1)) revert UnknownToken(tokenIn);

        (uint256 reserveIn, uint256 reserveOut) = zeroForOne ? (reserve0, reserve1) : (reserve1, reserve0);
        amountOut = getAmountOut(amountIn, reserveIn, reserveOut);
        if (amountOut < minAmountOut) revert Slippage(amountOut, minAmountOut);

        if (zeroForOne) {
            reserve0 += amountIn;
            reserve1 -= amountOut;
        } else {
            reserve1 += amountIn;
            reserve0 -= amountOut;
        }

        (IToken0745 tIn, IToken0745 tOut) = zeroForOne ? (token0, token1) : (token1, token0);
        tIn.transferFrom(msg.sender, address(this), amountIn);
        tOut.transfer(to, amountOut);
    }
}
```

Full tested solution: [`solidity/src/solutions/p0745_constant_product_amm.sol`](../solidity/src/solutions/p0745_constant_product_amm.sol)

</details>
