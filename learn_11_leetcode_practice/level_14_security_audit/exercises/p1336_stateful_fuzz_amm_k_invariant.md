# Problem 1336: Stateful Fuzzing of an AMM Pair: Constant Product Must Not Shrink

- **Difficulty:** Hard
- **Topics:** stateful fuzzing, invariant testing, transition properties (before and after), constant-product AMM, value per LP share, rounding direction, mutation testing
- **Source:** Original · [Foundry: invariant testing](https://getfoundry.sh/guides/invariant-testing), [Uniswap V2 whitepaper](https://app.uniswap.org/whitepaper.pdf), [Foundry: bound](https://getfoundry.sh/reference/forge-std/bound)

## Real-world context

**From job descriptions:** a blockchain security engineer role that lists "fuzzing and invariant tests" next to reviewing contract changes ([Rain: Senior Blockchain Security Engineer](https://jobs.ashbyhq.com/rain/aa39ee38-a16f-4538-9137-fa517c66fd6b)).

AMM audits revolve around one question: can any sequence of swaps and liquidity changes make a pair hand out more value than it received? The properties are not plain states but transitions (value before an action against value after it), and the bugs are often a single wei of rounding that only matters when repeated.

## Problem

`ConstantProductPair1336` (given) is a two-token pair in the style of Uniswap V2. `reserve0` and `reserve1` are its recorded reserves, `totalShares` the LP shares in existence (the first deposit locks `1000` of them for ever). The constant product is `k = reserve0 * reserve1`.

- `swap(zeroForOne, amountIn)`: charges a 0.3% fee, pays `amountIn * 997 * rOut / (rIn * 1000 + amountIn * 997)` rounded down, and reverts `InsufficientOutput()` when that is 0.
- `addLiquidity(amount0, amount1)`: the first deposit mints `sqrt(amount0 * amount1)` shares (minus the locked 1000); later deposits mint `min(amount0 * S / reserve0, amount1 * S / reserve1)`, so the side that exceeds the pool ratio is a gift to the existing LPs.
- `removeLiquidity(burned)`: pays `burned * reserve / S` of each token, rounded down.

`PairHandler1336` (given, except `swap`) drives three actors through `addLiquidity`, `removeLiquidity` and `swap` with bounded random arguments. Around every successful action it snapshots the pair (`_snapshot`), then calls `_finish`, which builds a `Transition1336` (kind, reserves and shares before and after), asks `PairLaws1336.violates` whether it is legal and counts the violations. Complete the handler's `swap` the same way its two siblings are written, and complete two functions of `PairLaws1336`:

- `swap(uint256 seed, uint256 amountIn)` (in the handler): `zeroForOne = seed % 2 == 0`, actor `actors[(seed >> 1) % actors.length]`, `amountIn` shaped with `bound(amountIn, 1, MAX_AMOUNT)`. Take the snapshot, call the pair as the actor, and call `_finish(t, Kind1336.Swap)` only if the pair call succeeded. The pair may legitimately revert (a dust swap pays 0), so the action must catch that and return; it must never revert itself.
- `violates(Transition1336 memory t) external pure returns (bool)`: true when the transition breaks one of the pair's laws. No action may make the LPs worse off, which for a pair means: (1) a swap does not change `totalShares`; (2) value per share, `sqrt(k) / totalShares`, never decreases in any action, compared exactly as `kAfter * sharesBefore^2 >= kBefore * sharesAfter^2`; (3) the first deposit (`sharesBefore == 0`) is never a violation.
- `reservesMatchBalances(ConstantProductPair1336 pair) external view returns (bool)`: true when `reserve0` and `reserve1` equal the pair's actual token balances (`pair.token0()` and `pair.token1()` are ERC-20 tokens; in the grader nobody sends tokens to the pair directly).

Note what the laws do not say: `k` may fall when liquidity is removed, so a rule "k never decreases" would flag the correct pair; and `k` may rise while LPs lose (a one-sided deposit that mints too many shares), so that rule alone also misses real bugs.

How you are graded. `PairCampaignTest1336` first checks `violates` against a table of legal and illegal transitions, then runs your handler and rules through a fixed 300-step pseudo-random walk (log-scale amounts, so one-wei swaps appear). On the correct pair no law may break and all three actions must have run; on each of four mutant pairs (`DustRoundingPair1336`, `FeeLeakPair1336`, `OneSidedMintPair1336`, `GenerousPayoutPair1336`) some step must break a law or leave the reserves different from the balances. Your rules also run under Foundry's real invariant fuzzer against the correct pair.

## Examples

```text
reserves (1_000_000, 1_000_000), shares 1_000_000, swap 1000 of token0 in, 996 of token1 out:
  reserves (1_001_000, 999_004), k grows from 1e12 to 1_000_003_004_000     -> legal
reserves (1000, 1000), shares 1000:
  swap -> (1001, 999): k = 999_999 < 1_000_000                            -> violation
  swap -> (1100, 1000) and shares 1001: shares changed by a swap          -> violation
  add  -> (2000, 1001) and shares 2000: k grows but value per share halves -> violation
reserves (1_000_000, 1_000_000), shares 1_000_000, burn 1 share:
  -> (999_999, 999_999), shares 999_999: k fell, value per share is equal -> legal
  -> (999_998, 999_999), shares 999_999: the pair paid one wei too much   -> violation
first deposit: reserves (0, 0), shares 0 -> (1_000_000, 4_000_000), shares 2_000_000 -> legal
```

## Constraints

- In the grader reserves and shares stay below `1e19` (each actor holds `1e18` of each token), so `kAfter * sharesBefore^2` stays below `1e76` and fits 256 bits. Every action amount is at most `MAX_AMOUNT` (`1e15`).
- `violates` is `pure`: it may use only the transition. Never use `vm.assume`.

## Hints

1. Per-action properties are easiest as a pure function of (before, after): you can unit-test it with hand-made transitions, long before any fuzzing.
2. Value per share is a ratio. Cross-multiply instead of dividing, so rounding in your check cannot hide a one-wei loss.
3. A swap of one wei is a different world from a swap of `1e15`: if your handler's amounts are always large, fee income hides rounding that favours the trader.

## Starter code

Write your code in [`solidity/src/practice/p1336_stateful_fuzz_amm_k_invariant.sol`](../solidity/src/practice/p1336_stateful_fuzz_amm_k_invariant.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1336_stateful_fuzz_amm_k_invariant.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {StdAssertions} from "forge-std/StdAssertions.sol";
import {StdUtils} from "forge-std/StdUtils.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";

/// Given: a mintable test token.
contract PairToken1336 is ERC20 {
    constructor(string memory name_) ERC20(name_, name_) {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

/// Given: the correct pair. The four hooks are the rounding decisions the mutants change.
contract ConstantProductPair1336 {
    error InsufficientOutput();
    error InsufficientLiquidityMinted();
    error InsufficientShares(uint256 have, uint256 requested);

    uint256 public constant MINIMUM_LIQUIDITY = 1000;
    address internal constant LOCKED = address(0xdead);

    IERC20 public immutable token0;
    IERC20 public immutable token1;
    uint256 public reserve0;
    uint256 public reserve1;
    uint256 public totalShares;
    mapping(address => uint256) public shares;

    constructor(IERC20 token0_, IERC20 token1_) {
        token0 = token0_;
        token1 = token1_;
    }

    function addLiquidity(uint256 amount0, uint256 amount1) external returns (uint256 minted) {
        if (totalShares == 0) {
            minted = Math.sqrt(amount0 * amount1);
            if (minted <= MINIMUM_LIQUIDITY) revert InsufficientLiquidityMinted();
            shares[LOCKED] = MINIMUM_LIQUIDITY;
            totalShares = MINIMUM_LIQUIDITY;
            minted -= MINIMUM_LIQUIDITY;
        } else {
            minted = _mintedShares(amount0, amount1, reserve0, reserve1, totalShares);
            if (minted == 0) revert InsufficientLiquidityMinted();
        }
        token0.transferFrom(msg.sender, address(this), amount0);
        token1.transferFrom(msg.sender, address(this), amount1);
        reserve0 += amount0;
        reserve1 += amount1;
        shares[msg.sender] += minted;
        totalShares += minted;
    }

    function removeLiquidity(uint256 burned) external returns (uint256 amount0, uint256 amount1) {
        uint256 have = shares[msg.sender];
        if (burned > have) revert InsufficientShares(have, burned);
        amount0 = _payout(burned, reserve0, totalShares);
        amount1 = _payout(burned, reserve1, totalShares);
        shares[msg.sender] = have - burned;
        totalShares -= burned;
        reserve0 -= amount0;
        reserve1 -= amount1;
        token0.transfer(msg.sender, amount0);
        token1.transfer(msg.sender, amount1);
    }

    function swap(bool zeroForOne, uint256 amountIn) external returns (uint256 amountOut) {
        (IERC20 tokenIn, IERC20 tokenOut, uint256 reserveIn, uint256 reserveOut) =
            zeroForOne ? (token0, token1, reserve0, reserve1) : (token1, token0, reserve1, reserve0);
        amountOut = _amountOut(amountIn, reserveIn, reserveOut);
        if (amountOut == 0) revert InsufficientOutput();
        tokenIn.transferFrom(msg.sender, address(this), amountIn);
        tokenOut.transfer(msg.sender, amountOut);
        uint256 newReserveIn = reserveIn + _reserveCredit(amountIn);
        uint256 newReserveOut = reserveOut - amountOut;
        (reserve0, reserve1) = zeroForOne ? (newReserveIn, newReserveOut) : (newReserveOut, newReserveIn);
    }

    function _amountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut)
        internal
        pure
        virtual
        returns (uint256)
    {
        uint256 inWithFee = amountIn * 997;
        return inWithFee * reserveOut / (reserveIn * 1000 + inWithFee);
    }

    function _reserveCredit(uint256 amountIn) internal pure virtual returns (uint256) {
        return amountIn;
    }

    function _mintedShares(uint256 amount0, uint256 amount1, uint256 r0, uint256 r1, uint256 supply)
        internal
        pure
        virtual
        returns (uint256)
    {
        return Math.min(amount0 * supply / r0, amount1 * supply / r1);
    }

    function _payout(uint256 burned, uint256 reserve, uint256 supply) internal pure virtual returns (uint256) {
        return burned * reserve / supply;
    }
}

/// Mutant 1: the swap output is rounded up instead of down.
contract DustRoundingPair1336 is ConstantProductPair1336 {
    constructor(IERC20 t0, IERC20 t1) ConstantProductPair1336(t0, t1) {}

    function _amountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut)
        internal
        pure
        override
        returns (uint256)
    {
        uint256 inWithFee = amountIn * 997;
        return Math.ceilDiv(inWithFee * reserveOut, reserveIn * 1000 + inWithFee);
    }
}

/// Mutant 2: the reserves are credited with the post-fee input only.
contract FeeLeakPair1336 is ConstantProductPair1336 {
    constructor(IERC20 t0, IERC20 t1) ConstantProductPair1336(t0, t1) {}

    function _reserveCredit(uint256 amountIn) internal pure override returns (uint256) {
        return amountIn * 997 / 1000;
    }
}

/// Mutant 3: later deposits mint by the larger side instead of the smaller one.
contract OneSidedMintPair1336 is ConstantProductPair1336 {
    constructor(IERC20 t0, IERC20 t1) ConstantProductPair1336(t0, t1) {}

    function _mintedShares(uint256 amount0, uint256 amount1, uint256 r0, uint256 r1, uint256 supply)
        internal
        pure
        override
        returns (uint256)
    {
        return Math.max(amount0 * supply / r0, amount1 * supply / r1);
    }
}

/// Mutant 4: withdrawals are rounded up instead of down.
contract GenerousPayoutPair1336 is ConstantProductPair1336 {
    constructor(IERC20 t0, IERC20 t1) ConstantProductPair1336(t0, t1) {}

    function _payout(uint256 burned, uint256 reserve, uint256 supply) internal pure override returns (uint256) {
        return Math.ceilDiv(burned * reserve, supply);
    }
}

enum Kind1336 {
    Swap,
    AddLiquidity,
    RemoveLiquidity
}

struct Transition1336 {
    Kind1336 kind;
    uint256 reserve0Before;
    uint256 reserve1Before;
    uint256 sharesBefore;
    uint256 reserve0After;
    uint256 reserve1After;
    uint256 sharesAfter;
}

/// YOU complete the two checks.
contract PairLaws1336 {
    function violates(Transition1336 memory t) external pure returns (bool) {
        revert("Write your solution here");
    }

    function reservesMatchBalances(ConstantProductPair1336 pair) external view returns (bool) {
        revert("Write your solution here");
    }
}

/// Given, except `swap`: drives three actors and records every transition.
contract PairHandler1336 is CommonBase, StdAssertions, StdUtils {
    uint256 internal constant MAX_AMOUNT = 1e15;

    ConstantProductPair1336 public immutable pair;
    PairLaws1336 public immutable laws;
    address[] public actors;
    uint256 public violations;
    uint256 public swaps;
    uint256 public adds;
    uint256 public removes;

    constructor(ConstantProductPair1336 pair_, PairLaws1336 laws_) {
        pair = pair_;
        laws = laws_;
        actors.push(address(0xA11CE));
        actors.push(address(0xB0B));
        actors.push(address(0xCA201));
        for (uint256 i = 0; i < actors.length; i++) {
            PairToken1336(address(pair_.token0())).mint(actors[i], 1e18);
            PairToken1336(address(pair_.token1())).mint(actors[i], 1e18);
            vm.startPrank(actors[i]);
            pair_.token0().approve(address(pair_), type(uint256).max);
            pair_.token1().approve(address(pair_), type(uint256).max);
            vm.stopPrank();
        }
        vm.prank(actors[0]);
        pair_.addLiquidity(1e12, 1e12);
    }

    function _snapshot() internal view returns (Transition1336 memory t) {
        t.reserve0Before = pair.reserve0();
        t.reserve1Before = pair.reserve1();
        t.sharesBefore = pair.totalShares();
    }

    function _finish(Transition1336 memory t, Kind1336 kind) internal {
        t.kind = kind;
        t.reserve0After = pair.reserve0();
        t.reserve1After = pair.reserve1();
        t.sharesAfter = pair.totalShares();
        if (kind == Kind1336.Swap) swaps++;
        if (kind == Kind1336.AddLiquidity) adds++;
        if (kind == Kind1336.RemoveLiquidity) removes++;
        if (laws.violates(t)) violations++;
    }

    function addLiquidity(uint256 seed, uint256 amount0, uint256 amount1) external {
        address who = actors[seed % actors.length];
        amount0 = bound(amount0, 1, MAX_AMOUNT);
        amount1 = bound(amount1, 1, MAX_AMOUNT);
        Transition1336 memory t = _snapshot();
        vm.prank(who);
        try pair.addLiquidity(amount0, amount1) {}
        catch {
            return;
        }
        _finish(t, Kind1336.AddLiquidity);
    }

    function removeLiquidity(uint256 seed, uint256 burned) external {
        address who = actors[seed % actors.length];
        uint256 have = pair.shares(who);
        if (have == 0) return;
        burned = bound(burned, 1, have);
        Transition1336 memory t = _snapshot();
        vm.prank(who);
        pair.removeLiquidity(burned);
        _finish(t, Kind1336.RemoveLiquidity);
    }

    function swap(uint256 seed, uint256 amountIn) external {
        revert("Write your solution here");
    }
}

/// Given: grades the rules with a table, deterministic walks over the correct pair and four mutants, and the real fuzzer.
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract PairCampaignTest1336 is Test {
    uint256 internal constant STEPS = 300;
    uint256 internal constant NEVER = type(uint256).max;

    ConstantProductPair1336 internal pair;
    PairHandler1336 internal handler;

    function setUp() public {
        (pair, handler) = _deploy(0);
        targetContract(address(handler));
        bytes4[] memory selectors = new bytes4[](3);
        selectors[0] = PairHandler1336.swap.selector;
        selectors[1] = PairHandler1336.addLiquidity.selector;
        selectors[2] = PairHandler1336.removeLiquidity.selector;
        targetSelector(FuzzSelector({addr: address(handler), selectors: selectors}));
    }

    /// kind 0 is the correct pair; 1 to 4 are the mutants in the order of the statement.
    function _deploy(uint256 kind) internal returns (ConstantProductPair1336 p, PairHandler1336 h) {
        PairToken1336 t0 = new PairToken1336("T0");
        PairToken1336 t1 = new PairToken1336("T1");
        if (kind == 1) {
            p = new DustRoundingPair1336(t0, t1);
        } else if (kind == 2) {
            p = new FeeLeakPair1336(t0, t1);
        } else if (kind == 3) {
            p = new OneSidedMintPair1336(t0, t1);
        } else if (kind == 4) {
            p = new GenerousPayoutPair1336(t0, t1);
        } else {
            p = new ConstantProductPair1336(t0, t1);
        }
        h = new PairHandler1336(p, new PairLaws1336());
    }

    function _rand(string memory tag, uint256 i) internal pure returns (uint256) {
        return uint256(keccak256(abi.encode(tag, i)));
    }

    /// A pseudo-random value shifted right by a pseudo-random 0..255 bits, so every magnitude appears.
    function _scaled(string memory tag, uint256 i) internal pure returns (uint256) {
        return _rand(tag, i) >> (_rand(tag, i + STEPS) % 256);
    }

    /// Runs the walk; returns the first step after which a law is broken, or NEVER. A handler action that reverts fails the test.
    function _walk(ConstantProductPair1336 p, PairHandler1336 h) internal returns (uint256) {
        for (uint256 i = 0; i < STEPS; i++) {
            uint256 action = _rand("action", i) % 4;
            uint256 seed = _rand("seed", i);
            if (action < 2) {
                h.swap(seed, _scaled("amount", i));
            } else if (action == 2) {
                h.addLiquidity(seed, _scaled("amount0", i), _scaled("amount1", i));
            } else {
                h.removeLiquidity(seed, _scaled("burn", i));
            }
            if (h.violations() > 0 || !h.laws().reservesMatchBalances(p)) return i;
        }
        return NEVER;
    }

    function _t(Kind1336 kind, uint256 r0, uint256 r1, uint256 s, uint256 a0, uint256 a1, uint256 sa)
        internal
        pure
        returns (Transition1336 memory)
    {
        return Transition1336(kind, r0, r1, s, a0, a1, sa);
    }

    function test_rules_accept_every_legal_transition() public {
        PairLaws1336 l = new PairLaws1336();
        assertFalse(l.violates(_t(Kind1336.Swap, 1_000_000, 1_000_000, 1_000_000, 1_001_000, 999_004, 1_000_000)));
        assertFalse(l.violates(_t(Kind1336.Swap, 2000, 3000, 1000, 3000, 2000, 1000)), "equal k is legal");
        assertFalse(l.violates(_t(Kind1336.AddLiquidity, 0, 0, 0, 1_000_000, 4_000_000, 2_000_000)), "first deposit");
        assertFalse(
            l.violates(_t(Kind1336.AddLiquidity, 1_000_000, 1_000_000, 1_000_000, 1_500_000, 1_500_000, 1_500_000))
        );
        assertFalse(
            l.violates(_t(Kind1336.RemoveLiquidity, 1_000_000, 1_000_000, 1_000_000, 999_999, 999_999, 999_999)),
            "removal lowers k but not value per share"
        );
    }

    function test_rules_flag_every_illegal_transition() public {
        PairLaws1336 l = new PairLaws1336();
        assertTrue(l.violates(_t(Kind1336.Swap, 1000, 1000, 1000, 1001, 999, 1000)), "k fell by one");
        assertTrue(l.violates(_t(Kind1336.Swap, 1000, 1000, 1000, 1100, 1000, 1001)), "a swap changed the shares");
        assertTrue(
            l.violates(_t(Kind1336.AddLiquidity, 1000, 1000, 1000, 2000, 1001, 2000)), "k grew, value per share halved"
        );
        assertTrue(
            l.violates(_t(Kind1336.RemoveLiquidity, 1_000_000, 1_000_000, 1_000_000, 999_998, 999_999, 999_999)),
            "one wei too much was paid out"
        );
    }

    function test_the_correct_pair_keeps_every_law_and_every_action_runs() public {
        (ConstantProductPair1336 p, PairHandler1336 h) = _deploy(0);
        assertEq(_walk(p, h), NEVER);
        assertGt(h.swaps(), 0, "no swap succeeded");
        assertGt(h.adds(), 0, "no deposit succeeded");
        assertGt(h.removes(), 0, "no withdrawal succeeded");
    }

    function test_the_walk_catches_the_dust_rounding_mutant() public {
        (ConstantProductPair1336 p, PairHandler1336 h) = _deploy(1);
        assertLt(_walk(p, h), STEPS, "rounding the output up was not caught");
    }

    function test_the_walk_catches_the_fee_leak_mutant() public {
        (ConstantProductPair1336 p, PairHandler1336 h) = _deploy(2);
        assertLt(_walk(p, h), STEPS, "reserves that miss the fee were not caught");
    }

    function test_the_walk_catches_the_one_sided_mint_mutant() public {
        (ConstantProductPair1336 p, PairHandler1336 h) = _deploy(3);
        assertLt(_walk(p, h), STEPS, "minting by the larger side was not caught");
    }

    function test_the_walk_catches_the_generous_payout_mutant() public {
        (ConstantProductPair1336 p, PairHandler1336 h) = _deploy(4);
        assertLt(_walk(p, h), STEPS, "rounding withdrawals up was not caught");
    }

    /// forge-config: default.invariant.runs = 32
    /// forge-config: default.invariant.depth = 40
    function invariant_pair_obeys_every_law() public view {
        assertEq(handler.violations(), 0, "a transition broke a law");
        assertTrue(handler.laws().reservesMatchBalances(pair), "reserves differ from balances");
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every honest participant must be at least as well off after every action. For liquidity providers that is value per share, and `k` is the same quantity when shares do not move (swaps). Encoding the law as a pure predicate over a (before, after) pair makes it testable by hand and by the fuzzer. The four mutants break different parts: rounding the swap output up lets one-wei swaps shrink `k`; crediting only the post-fee amount to the reserve leaves the fee in the balance but not in the books; minting by the larger side hands the depositor shares worth more than they paid, which raises `k` and still hurts LPs; rounding withdrawals up pays out one wei too much.

**Solidity concepts:**

- Ghost counters updated by the handler turn a property about transitions into an ordinary invariant (`violations == 0`) that Foundry's invariant runner can check after every call
  ([invariant testing](https://getfoundry.sh/guides/invariant-testing)).
- `try`/`catch` on an external call lets a handler absorb the reverts that the target is supposed to produce
  ([try/catch](https://docs.soliditylang.org/en/latest/control-structures.html#try-catch)).
- Cross-multiplying two fractions compares them exactly in integer arithmetic; the product must fit 256 bits
  ([checked or unchecked arithmetic](https://docs.soliditylang.org/en/latest/control-structures.html#checked-or-unchecked-arithmetic)).
- Virtual internal functions let a mutant override one rounding decision of the original
  ([function overriding](https://docs.soliditylang.org/en/latest/contracts.html#function-overriding)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {CommonBase} from "forge-std/Base.sol";
import {StdAssertions} from "forge-std/StdAssertions.sol";
import {StdUtils} from "forge-std/StdUtils.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {Math} from "@openzeppelin/contracts/utils/math/Math.sol";

/// Given: a mintable test token.
contract PairToken1336 is ERC20 {
    constructor(string memory name_) ERC20(name_, name_) {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

/// Given: the correct pair. The four hooks are the rounding decisions the mutants change.
contract ConstantProductPair1336 {
    error InsufficientOutput();
    error InsufficientLiquidityMinted();
    error InsufficientShares(uint256 have, uint256 requested);

    uint256 public constant MINIMUM_LIQUIDITY = 1000;
    address internal constant LOCKED = address(0xdead);

    IERC20 public immutable token0;
    IERC20 public immutable token1;
    uint256 public reserve0;
    uint256 public reserve1;
    uint256 public totalShares;
    mapping(address => uint256) public shares;

    constructor(IERC20 token0_, IERC20 token1_) {
        token0 = token0_;
        token1 = token1_;
    }

    function addLiquidity(uint256 amount0, uint256 amount1) external returns (uint256 minted) {
        if (totalShares == 0) {
            minted = Math.sqrt(amount0 * amount1);
            if (minted <= MINIMUM_LIQUIDITY) revert InsufficientLiquidityMinted();
            shares[LOCKED] = MINIMUM_LIQUIDITY;
            totalShares = MINIMUM_LIQUIDITY;
            minted -= MINIMUM_LIQUIDITY;
        } else {
            minted = _mintedShares(amount0, amount1, reserve0, reserve1, totalShares);
            if (minted == 0) revert InsufficientLiquidityMinted();
        }
        token0.transferFrom(msg.sender, address(this), amount0);
        token1.transferFrom(msg.sender, address(this), amount1);
        reserve0 += amount0;
        reserve1 += amount1;
        shares[msg.sender] += minted;
        totalShares += minted;
    }

    function removeLiquidity(uint256 burned) external returns (uint256 amount0, uint256 amount1) {
        uint256 have = shares[msg.sender];
        if (burned > have) revert InsufficientShares(have, burned);
        amount0 = _payout(burned, reserve0, totalShares);
        amount1 = _payout(burned, reserve1, totalShares);
        shares[msg.sender] = have - burned;
        totalShares -= burned;
        reserve0 -= amount0;
        reserve1 -= amount1;
        token0.transfer(msg.sender, amount0);
        token1.transfer(msg.sender, amount1);
    }

    function swap(bool zeroForOne, uint256 amountIn) external returns (uint256 amountOut) {
        (IERC20 tokenIn, IERC20 tokenOut, uint256 reserveIn, uint256 reserveOut) =
            zeroForOne ? (token0, token1, reserve0, reserve1) : (token1, token0, reserve1, reserve0);
        amountOut = _amountOut(amountIn, reserveIn, reserveOut);
        if (amountOut == 0) revert InsufficientOutput();
        tokenIn.transferFrom(msg.sender, address(this), amountIn);
        tokenOut.transfer(msg.sender, amountOut);
        uint256 newReserveIn = reserveIn + _reserveCredit(amountIn);
        uint256 newReserveOut = reserveOut - amountOut;
        (reserve0, reserve1) = zeroForOne ? (newReserveIn, newReserveOut) : (newReserveOut, newReserveIn);
    }

    function _amountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut)
        internal
        pure
        virtual
        returns (uint256)
    {
        uint256 inWithFee = amountIn * 997;
        return inWithFee * reserveOut / (reserveIn * 1000 + inWithFee);
    }

    function _reserveCredit(uint256 amountIn) internal pure virtual returns (uint256) {
        return amountIn;
    }

    function _mintedShares(uint256 amount0, uint256 amount1, uint256 r0, uint256 r1, uint256 supply)
        internal
        pure
        virtual
        returns (uint256)
    {
        return Math.min(amount0 * supply / r0, amount1 * supply / r1);
    }

    function _payout(uint256 burned, uint256 reserve, uint256 supply) internal pure virtual returns (uint256) {
        return burned * reserve / supply;
    }
}

/// Mutant 1: the swap output is rounded up instead of down.
contract DustRoundingPair1336 is ConstantProductPair1336 {
    constructor(IERC20 t0, IERC20 t1) ConstantProductPair1336(t0, t1) {}

    function _amountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut)
        internal
        pure
        override
        returns (uint256)
    {
        uint256 inWithFee = amountIn * 997;
        return Math.ceilDiv(inWithFee * reserveOut, reserveIn * 1000 + inWithFee);
    }
}

/// Mutant 2: the reserves are credited with the post-fee input only.
contract FeeLeakPair1336 is ConstantProductPair1336 {
    constructor(IERC20 t0, IERC20 t1) ConstantProductPair1336(t0, t1) {}

    function _reserveCredit(uint256 amountIn) internal pure override returns (uint256) {
        return amountIn * 997 / 1000;
    }
}

/// Mutant 3: later deposits mint by the larger side instead of the smaller one.
contract OneSidedMintPair1336 is ConstantProductPair1336 {
    constructor(IERC20 t0, IERC20 t1) ConstantProductPair1336(t0, t1) {}

    function _mintedShares(uint256 amount0, uint256 amount1, uint256 r0, uint256 r1, uint256 supply)
        internal
        pure
        override
        returns (uint256)
    {
        return Math.max(amount0 * supply / r0, amount1 * supply / r1);
    }
}

/// Mutant 4: withdrawals are rounded up instead of down.
contract GenerousPayoutPair1336 is ConstantProductPair1336 {
    constructor(IERC20 t0, IERC20 t1) ConstantProductPair1336(t0, t1) {}

    function _payout(uint256 burned, uint256 reserve, uint256 supply) internal pure override returns (uint256) {
        return Math.ceilDiv(burned * reserve, supply);
    }
}

enum Kind1336 {
    Swap,
    AddLiquidity,
    RemoveLiquidity
}

struct Transition1336 {
    Kind1336 kind;
    uint256 reserve0Before;
    uint256 reserve1Before;
    uint256 sharesBefore;
    uint256 reserve0After;
    uint256 reserve1After;
    uint256 sharesAfter;
}

/// YOU complete the two checks.
contract PairLaws1336 {
    function violates(Transition1336 memory t) external pure returns (bool) {
        if (t.sharesBefore == 0) return false;
        if (t.kind == Kind1336.Swap && t.sharesAfter != t.sharesBefore) return true;
        uint256 kBefore = t.reserve0Before * t.reserve1Before;
        uint256 kAfter = t.reserve0After * t.reserve1After;
        return kAfter * t.sharesBefore ** 2 < kBefore * t.sharesAfter ** 2;
    }

    function reservesMatchBalances(ConstantProductPair1336 pair) external view returns (bool) {
        return pair.reserve0() == pair.token0().balanceOf(address(pair))
            && pair.reserve1() == pair.token1().balanceOf(address(pair));
    }
}

/// Given, except `swap`: drives three actors and records every transition.
contract PairHandler1336 is CommonBase, StdAssertions, StdUtils {
    uint256 internal constant MAX_AMOUNT = 1e15;

    ConstantProductPair1336 public immutable pair;
    PairLaws1336 public immutable laws;
    address[] public actors;
    uint256 public violations;
    uint256 public swaps;
    uint256 public adds;
    uint256 public removes;

    constructor(ConstantProductPair1336 pair_, PairLaws1336 laws_) {
        pair = pair_;
        laws = laws_;
        actors.push(address(0xA11CE));
        actors.push(address(0xB0B));
        actors.push(address(0xCA201));
        for (uint256 i = 0; i < actors.length; i++) {
            PairToken1336(address(pair_.token0())).mint(actors[i], 1e18);
            PairToken1336(address(pair_.token1())).mint(actors[i], 1e18);
            vm.startPrank(actors[i]);
            pair_.token0().approve(address(pair_), type(uint256).max);
            pair_.token1().approve(address(pair_), type(uint256).max);
            vm.stopPrank();
        }
        vm.prank(actors[0]);
        pair_.addLiquidity(1e12, 1e12);
    }

    function _snapshot() internal view returns (Transition1336 memory t) {
        t.reserve0Before = pair.reserve0();
        t.reserve1Before = pair.reserve1();
        t.sharesBefore = pair.totalShares();
    }

    function _finish(Transition1336 memory t, Kind1336 kind) internal {
        t.kind = kind;
        t.reserve0After = pair.reserve0();
        t.reserve1After = pair.reserve1();
        t.sharesAfter = pair.totalShares();
        if (kind == Kind1336.Swap) swaps++;
        if (kind == Kind1336.AddLiquidity) adds++;
        if (kind == Kind1336.RemoveLiquidity) removes++;
        if (laws.violates(t)) violations++;
    }

    function addLiquidity(uint256 seed, uint256 amount0, uint256 amount1) external {
        address who = actors[seed % actors.length];
        amount0 = bound(amount0, 1, MAX_AMOUNT);
        amount1 = bound(amount1, 1, MAX_AMOUNT);
        Transition1336 memory t = _snapshot();
        vm.prank(who);
        try pair.addLiquidity(amount0, amount1) {}
        catch {
            return;
        }
        _finish(t, Kind1336.AddLiquidity);
    }

    function removeLiquidity(uint256 seed, uint256 burned) external {
        address who = actors[seed % actors.length];
        uint256 have = pair.shares(who);
        if (have == 0) return;
        burned = bound(burned, 1, have);
        Transition1336 memory t = _snapshot();
        vm.prank(who);
        pair.removeLiquidity(burned);
        _finish(t, Kind1336.RemoveLiquidity);
    }

    function swap(uint256 seed, uint256 amountIn) external {
        address who = actors[(seed >> 1) % actors.length];
        bool zeroForOne = seed % 2 == 0;
        amountIn = bound(amountIn, 1, MAX_AMOUNT);
        Transition1336 memory t = _snapshot();
        vm.prank(who);
        try pair.swap(zeroForOne, amountIn) {}
        catch {
            return;
        }
        _finish(t, Kind1336.Swap);
    }
}

/// Given: grades the rules with a table, deterministic walks over the correct pair and four mutants, and the real fuzzer.
```

Full tested solution: [`solidity/src/solutions/p1336_stateful_fuzz_amm_k_invariant.sol`](../solidity/src/solutions/p1336_stateful_fuzz_amm_k_invariant.sol)

</details>
