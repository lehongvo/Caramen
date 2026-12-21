# Problem 1218: ERC-4626 Vault with a Strategy, Harvest and a Performance Fee in Shares

- **Difficulty:** Hard
- **Topics:** ERC-4626 (OpenZeppelin 5.x hooks), debt accounting for a strategy, harvesting gain and loss, performance fee paid by minting shares, virtual-share offset, rounding down for the fee recipient, `Ownable`, `vm.expectEmit` and fuzz tests
- **Source:** Original · [EIP-4626: Tokenized Vaults](https://eips.ethereum.org/EIPS/eip-4626), [OpenZeppelin: ERC-4626](https://docs.openzeppelin.com/contracts/5.x/erc4626), [OpenZeppelin: SafeERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#SafeERC20)

## Real-world context

**From job descriptions:** a Solana role at R3 that names vaults among the programs to design and build ([Senior Engineer, Solana – R3](https://careers.r3.com/jobs/8433229-senior-engineer-solana)).

A yield vault sends depositors' tokens to a strategy and keeps a performance fee on the profit. Paying that fee by minting new shares to the treasury, rather than selling assets, is the usual design, and an error in the share count either short-changes the treasury or dilutes every depositor of a vault that holds a lot of value.

## Problem

`HarvestVault1218` is an ERC-4626 vault (OpenZeppelin 5.6 `ERC4626` and `Ownable`) over a 6-decimals asset with `_decimalsOffset() = 6`, so the vault's own conversions use `totalSupply() + 10**6` and `totalAssets() + 1`. The vault keeps its tokens in two places: **idle** in the vault, and **deployed** in one strategy. `strategyDebt` is how many tokens the vault believes it has deployed. The vault never reads the strategy's live balance for its share price: profit is recognised only when someone calls `harvest()`. The constructor (which rejects `address(0)` and a fee above `MAX_FEE_BPS` = 3000, 30%), the errors, the events, `setPerformanceFee`, `_decimalsOffset`, the strategy interface `IStrategy1218`, a `MockStrategy1218` (holds the tokens, pays back on `withdraw`, can `lose` tokens) and `MockUSDC1218` are given. Complete:

- `totalAssets() public view override returns (uint256)`: the idle balance of the vault plus `strategyDebt`.
- `invest(uint256 assets) external onlyOwner`: revert `InsufficientIdle(assets, idle)` when `assets` is more than the idle balance. Otherwise `SafeERC20.safeTransfer` the tokens to the strategy, call `strategy.deposit(assets)`, add `assets` to `strategyDebt` and emit `Invested(assets)`.
- `_transferOut(address to, uint256 assets) internal override`: OpenZeppelin calls this from `withdraw` and `redeem`, after burning the shares. When `assets` is more than the idle balance, first call `strategy.withdraw(shortfall)` for `shortfall = assets - idle` (the strategy sends the tokens to the vault) and subtract `shortfall` from `strategyDebt`. Then do the normal transfer with `super._transferOut(to, assets)`.
- `harvest() external returns (uint256 gain, uint256 loss, uint256 feeShares)`, callable by anyone:
  1. `current = strategy.totalAssets()` and `debt = strategyDebt`. If `current > debt` then `gain = current - debt`, otherwise `loss = debt - current`.
  2. Set `strategyDebt = current` (this is when profit and loss become visible in `totalAssets()`).
  3. If `gain > 0`: `feeAssets = gain * performanceFeeBps / 10_000` (rounded down). If `feeAssets > 0`, mint `feeShares = feeAssets * (totalSupply() + 10**6) / (totalAssets() - feeAssets + 1)` (rounded down, with `totalAssets()` read **after** step 2) to `feeRecipient`. These are the shares OpenZeppelin would give for a deposit of `feeAssets` into a vault that holds `totalAssets() - feeAssets`, so after the mint the recipient's shares are worth about `feeAssets`.
  4. Always emit `Harvested(gain, loss, feeAssets, feeShares)` (all zero when nothing happened) and return `(gain, loss, feeShares)`.

The fee is charged on the gain of each harvest. There is no high-water mark: after a loss, the recovery is a new gain and pays the fee again.

## Examples

```text
asset = 6 decimals ("USDC"), U = 10**6, fee 1000 bps (10%).
Alice deposits 1_000_000 U into the empty vault     -> 10**18 shares (1_000_000 * U * 10**6 / 1)
owner invests 800_000 U                             -> idle 200_000 U, strategyDebt 800_000 U, totalAssets 1_000_000 U
the strategy earns 100_000 U                        -> totalAssets() is still 1_000_000 U
harvest()                                           -> gain 100_000 U, loss 0
  feeAssets = 10_000 U; strategyDebt = 900_000 U; totalAssets = 1_100_000 U
  feeShares = 10_000 U * (10**18 + 10**6) / (1_100_000 U - 10_000 U + 1) = 9174311926606262
  previewRedeem(feeShares) = 9_999_999_999 (the fee, minus one unit of rounding)
  Alice's previewRedeem(10**18) = 1_089_999_999_999

with fee 2000 bps instead: feeAssets = 20_000 U, feeShares = 18518518518519890
loss: the strategy loses 50_000 U, harvest() -> gain 0, loss 50_000 U, strategyDebt 750_000 U, no shares minted
then +30_000 U: harvest() -> gain 30_000 U, feeAssets 3_000 U, feeShares 3070624360286519 (the fee is charged again)
after the first harvest Alice withdraws 500_000 U: idle 200_000 U, so 300_000 U come from the strategy,
  strategyDebt = 600_000 U and she burns 458715596330313105 shares (rounded up)
```

## Constraints

- Amounts stay below `2^100`, so `a * b` never overflows in the formulas above.
- `performanceFeeBps` is between 0 and `MAX_FEE_BPS`; the given code enforces it.
- The strategy mock always pays back exactly what is asked and never fails.

## Hints

1. `strategyDebt` is bookkeeping, not a balance: it changes in `invest`, in the shortfall pull of `_transferOut` and in `harvest`, nowhere else.
2. If you read `totalAssets()` before updating `strategyDebt`, the fee shares are priced as if the gain did not exist and the treasury receives too many.
3. A loss is not an error: record it by setting the debt to the strategy's real balance and mint nothing.

## Starter code

Write your code in [`solidity/src/practice/p1218_vault_strategy_harvest_fees.sol`](../solidity/src/practice/p1218_vault_strategy_harvest_fees.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1218_vault_strategy_harvest_fees.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {ERC4626} from "@openzeppelin/contracts/token/ERC20/extensions/ERC4626.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";
import {Ownable} from "@openzeppelin/contracts/access/Ownable.sol";

/// A 6-decimals token with a free `mint`, used as the vault asset.
contract MockUSDC1218 is ERC20 {
    constructor() ERC20("Mock USDC", "USDC") {}

    function decimals() public pure override returns (uint8) {
        return 6;
    }

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

interface IStrategy1218 {
    /// Tokens the strategy currently manages for the vault (including unharvested profit).
    function totalAssets() external view returns (uint256);
    /// The vault has already transferred `assets` to the strategy.
    function deposit(uint256 assets) external;
    /// Send `assets` tokens back to the vault.
    function withdraw(uint256 assets) external;
}

/// Given: holds the tokens. Tests simulate profit by minting tokens to it and a loss by calling `lose`.
contract MockStrategy1218 is IStrategy1218 {
    error NotVault(address caller);
    error VaultAlreadySet();

    IERC20 public immutable token;
    address public vault;

    constructor(IERC20 token_) {
        token = token_;
    }

    function setVault(address vault_) external {
        if (vault != address(0)) revert VaultAlreadySet();
        vault = vault_;
    }

    function totalAssets() external view returns (uint256) {
        return token.balanceOf(address(this));
    }

    function deposit(uint256) external view {
        if (msg.sender != vault) revert NotVault(msg.sender);
    }

    function withdraw(uint256 assets) external {
        if (msg.sender != vault) revert NotVault(msg.sender);
        SafeERC20.safeTransfer(token, vault, assets);
    }

    function lose(uint256 assets) external {
        SafeERC20.safeTransfer(token, address(0xdead), assets);
    }
}

contract HarvestVault1218 is ERC4626, Ownable {
    error FeeTooHigh(uint256 requested, uint256 max);
    error ZeroAddress();
    error InsufficientIdle(uint256 requested, uint256 idle);

    event Invested(uint256 assets);
    event Harvested(uint256 gain, uint256 loss, uint256 feeAssets, uint256 feeShares);

    uint256 public constant MAX_FEE_BPS = 3000;
    uint256 internal constant BPS = 10_000;

    IStrategy1218 public immutable strategy;
    address public feeRecipient;
    uint256 public performanceFeeBps;
    /// Tokens the vault has sent to the strategy and accounted for.
    uint256 public strategyDebt;

    constructor(
        IERC20 asset_,
        IStrategy1218 strategy_,
        address owner_,
        address feeRecipient_,
        uint256 performanceFeeBps_
    ) ERC20("Harvest Vault Share", "hvUSDC") ERC4626(asset_) Ownable(owner_) {
        if (address(strategy_) == address(0) || feeRecipient_ == address(0)) {
            revert ZeroAddress();
        }
        if (performanceFeeBps_ > MAX_FEE_BPS) revert FeeTooHigh(performanceFeeBps_, MAX_FEE_BPS);
        strategy = strategy_;
        feeRecipient = feeRecipient_;
        performanceFeeBps = performanceFeeBps_;
    }

    function setPerformanceFee(uint256 newFeeBps) external onlyOwner {
        if (newFeeBps > MAX_FEE_BPS) revert FeeTooHigh(newFeeBps, MAX_FEE_BPS);
        performanceFeeBps = newFeeBps;
    }

    function _decimalsOffset() internal pure override returns (uint8) {
        return 6;
    }

    function totalAssets() public view override returns (uint256) {
        revert("Write your solution here");
    }

    function invest(uint256 assets) external onlyOwner {
        revert("Write your solution here");
    }

    function _transferOut(address to, uint256 assets) internal override {
        revert("Write your solution here");
    }

    function harvest() external returns (uint256 gain, uint256 loss, uint256 feeShares) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract HarvestVault1218Test is Test {
    event Invested(uint256 assets);
    event Harvested(uint256 gain, uint256 loss, uint256 feeAssets, uint256 feeShares);

    uint256 internal constant U = 1e6;

    MockUSDC1218 internal usdc;
    MockStrategy1218 internal strategy;
    HarvestVault1218 internal vault;

    address internal admin = makeAddr("admin");
    address internal treasury = makeAddr("treasury");
    address internal alice = makeAddr("alice");
    address internal stranger = makeAddr("stranger");

    function setUp() public {
        usdc = new MockUSDC1218();
        strategy = new MockStrategy1218(usdc);
        vault = new HarvestVault1218(usdc, strategy, admin, treasury, 1000);
        strategy.setVault(address(vault));

        usdc.mint(alice, 10_000_000 * U);
        vm.prank(alice);
        usdc.approve(address(vault), type(uint256).max);
    }

    /// Alice deposits 1_000_000 U and the owner sends 800_000 U to the strategy.
    function _seed() internal {
        vm.prank(alice);
        vault.deposit(1_000_000 * U, alice);
        vm.prank(admin);
        vault.invest(800_000 * U);
    }

    function test_total_assets_is_the_idle_balance_plus_the_recorded_debt() public {
        vm.prank(alice);
        uint256 shares = vault.deposit(1_000_000 * U, alice);
        assertEq(shares, 1e18);
        assertEq(vault.totalAssets(), 1_000_000 * U);

        vm.prank(admin);
        vault.invest(800_000 * U);
        assertEq(vault.totalAssets(), 1_000_000 * U);
        assertEq(vault.strategyDebt(), 800_000 * U);
        assertEq(usdc.balanceOf(address(vault)), 200_000 * U);
        assertEq(strategy.totalAssets(), 800_000 * U);

        // unharvested profit is invisible to the share price
        usdc.mint(address(strategy), 100_000 * U);
        assertEq(strategy.totalAssets(), 900_000 * U);
        assertEq(vault.totalAssets(), 1_000_000 * U);
        assertEq(vault.previewRedeem(1e18), 1_000_000 * U);
    }

    function test_invest_emits_and_is_limited_to_the_idle_balance_and_the_owner() public {
        vm.prank(alice);
        vault.deposit(1_000_000 * U, alice);

        vm.expectRevert(abi.encodeWithSelector(Ownable.OwnableUnauthorizedAccount.selector, stranger));
        vm.prank(stranger);
        vault.invest(1);

        vm.expectRevert(
            abi.encodeWithSelector(HarvestVault1218.InsufficientIdle.selector, 1_000_001 * U, 1_000_000 * U)
        );
        vm.prank(admin);
        vault.invest(1_000_001 * U);

        vm.expectEmit(address(vault));
        emit Invested(400_000 * U);
        vm.prank(admin);
        vault.invest(400_000 * U);
        assertEq(vault.strategyDebt(), 400_000 * U);
        assertEq(usdc.balanceOf(address(strategy)), 400_000 * U);
    }

    function test_harvest_mints_fee_shares_worth_the_fee() public {
        _seed();
        usdc.mint(address(strategy), 100_000 * U);

        vm.expectEmit(address(vault));
        emit Harvested(100_000 * U, 0, 10_000 * U, 9174311926606262);
        vm.prank(stranger);
        (uint256 gain, uint256 loss, uint256 feeShares) = vault.harvest();

        assertEq(gain, 100_000 * U);
        assertEq(loss, 0);
        assertEq(feeShares, 9174311926606262);
        assertEq(vault.strategyDebt(), 900_000 * U);
        assertEq(vault.totalAssets(), 1_100_000 * U);
        assertEq(vault.balanceOf(treasury), 9174311926606262);
        assertEq(vault.totalSupply(), 1e18 + 9174311926606262);
        // the treasury holds the fee, depositors keep the rest of the gain (minus rounding dust)
        assertEq(vault.previewRedeem(vault.balanceOf(treasury)), 10_000 * U - 1);
        assertEq(vault.previewRedeem(1e18), 1_090_000 * U - 1);
    }

    function test_the_fee_rate_is_read_at_harvest_time() public {
        _seed();
        vm.prank(admin);
        vault.setPerformanceFee(2000);
        usdc.mint(address(strategy), 100_000 * U);
        (,, uint256 feeShares) = vault.harvest();
        assertEq(feeShares, 18518518518519890);
        assertEq(vault.balanceOf(treasury), 18518518518519890);
        assertEq(vault.previewRedeem(feeShares), 20_000 * U - 1);

        vm.expectRevert(abi.encodeWithSelector(HarvestVault1218.FeeTooHigh.selector, 3001, 3000));
        vm.prank(admin);
        vault.setPerformanceFee(3001);
    }

    function test_a_harvest_without_gain_changes_nothing() public {
        _seed();
        vm.expectEmit(address(vault));
        emit Harvested(0, 0, 0, 0);
        (uint256 gain, uint256 loss, uint256 feeShares) = vault.harvest();
        assertEq(gain, 0);
        assertEq(loss, 0);
        assertEq(feeShares, 0);
        assertEq(vault.totalSupply(), 1e18);
        assertEq(vault.balanceOf(treasury), 0);
        assertEq(vault.strategyDebt(), 800_000 * U);

        // a second harvest right after a real one finds nothing new
        usdc.mint(address(strategy), 100_000 * U);
        vault.harvest();
        uint256 supply = vault.totalSupply();
        (gain,, feeShares) = vault.harvest();
        assertEq(gain, 0);
        assertEq(feeShares, 0);
        assertEq(vault.totalSupply(), supply);
    }

    function test_a_loss_lowers_the_debt_and_charges_no_fee() public {
        _seed();
        strategy.lose(50_000 * U);

        vm.expectEmit(address(vault));
        emit Harvested(0, 50_000 * U, 0, 0);
        (uint256 gain, uint256 loss, uint256 feeShares) = vault.harvest();
        assertEq(gain, 0);
        assertEq(loss, 50_000 * U);
        assertEq(feeShares, 0);
        assertEq(vault.strategyDebt(), 750_000 * U);
        assertEq(vault.totalAssets(), 950_000 * U);
        assertEq(vault.totalSupply(), 1e18);
        assertEq(vault.previewRedeem(1e18), 950_000 * U);
    }

    function test_a_recovery_after_a_loss_pays_the_fee_again() public {
        _seed();
        strategy.lose(50_000 * U);
        vault.harvest();
        usdc.mint(address(strategy), 30_000 * U);

        vm.expectEmit(address(vault));
        emit Harvested(30_000 * U, 0, 3_000 * U, 3070624360286519);
        (uint256 gain,, uint256 feeShares) = vault.harvest();
        assertEq(gain, 30_000 * U);
        assertEq(feeShares, 3070624360286519);
        assertEq(vault.strategyDebt(), 780_000 * U);
        assertEq(vault.totalAssets(), 980_000 * U);
    }

    function test_a_withdrawal_larger_than_the_idle_balance_pulls_the_shortfall_from_the_strategy() public {
        _seed();
        usdc.mint(address(strategy), 100_000 * U);
        vault.harvest();
        uint256 before = usdc.balanceOf(alice);

        vm.prank(alice);
        uint256 burned = vault.withdraw(500_000 * U, alice, alice);

        assertEq(burned, 458715596330313105);
        assertEq(usdc.balanceOf(alice), before + 500_000 * U);
        assertEq(vault.balanceOf(alice), 1e18 - 458715596330313105);
        assertEq(usdc.balanceOf(address(vault)), 0);
        assertEq(vault.strategyDebt(), 600_000 * U);
        assertEq(strategy.totalAssets(), 600_000 * U);
        assertEq(vault.totalAssets(), 600_000 * U);
    }

    function test_a_withdrawal_within_the_idle_balance_leaves_the_strategy_alone() public {
        _seed();
        vm.prank(alice);
        vault.withdraw(150_000 * U, alice, alice);
        assertEq(vault.strategyDebt(), 800_000 * U);
        assertEq(strategy.totalAssets(), 800_000 * U);
        assertEq(usdc.balanceOf(address(vault)), 50_000 * U);
    }

    function testFuzz_the_treasury_gets_the_fee_and_depositors_the_rest(uint256 gainRaw, uint256 feeBps) public {
        uint256 gain = bound(gainRaw, 1, 1_000_000_000 * U);
        feeBps = bound(feeBps, 0, 3000);
        vm.prank(admin);
        vault.setPerformanceFee(feeBps);
        _seed();
        usdc.mint(address(strategy), gain);

        uint256 supplyBefore = vault.totalSupply();
        uint256 aliceBefore = vault.previewRedeem(vault.balanceOf(alice));
        (uint256 reportedGain,, uint256 feeShares) = vault.harvest();

        uint256 fee = gain * feeBps / 10_000;
        assertEq(reportedGain, gain);
        assertEq(vault.totalAssets(), 1_000_000 * U + gain);
        assertEq(vault.totalSupply(), supplyBefore + feeShares);
        assertEq(vault.balanceOf(treasury), feeShares);

        uint256 treasuryValue = vault.previewRedeem(feeShares);
        assertLe(treasuryValue, fee);
        assertGe(treasuryValue + 1, fee);
        // depositors keep gain - fee, minus what the virtual shares absorb (about one part in 10^12) and rounding
        uint256 aliceGain = vault.previewRedeem(vault.balanceOf(alice)) - aliceBefore;
        assertLe(aliceGain, gain - fee);
        assertApproxEqAbs(aliceGain, gain - fee, gain / 1e11 + 3);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `totalAssets()` counts only what the vault has accounted for (idle tokens plus the recorded debt), so the share price moves exactly at harvest and a depositor cannot see profit in the strategy before it is recognised. At harvest the gain raises `totalAssets()` by `gain`; the fee must be paid out of that gain without lowering anyone's value below `gain - fee`. Minting shares to the treasury dilutes all holders equally, so the right number of new shares `s` solves `s * totalAssets / (totalSupply + s) = fee` in the vault's own price, which gives `s = fee * supply / (totalAssets - fee)` (here with the virtual offsets of OpenZeppelin). Rounding the shares down means the treasury never receives more than the fee, at most one unit less. Withdrawals pull the shortfall from the strategy and lower the recorded debt by the same amount, so debt and the strategy's balance stay in step. Production vaults add two things this exercise leaves out: profit locking (the gain is released over time, otherwise someone can deposit just before a harvest and withdraw just after it) and a high-water mark or loss offset (so a recovery after a loss does not pay the fee twice).

**Solidity concepts:**

- Overriding the OpenZeppelin ERC-4626 hooks: `totalAssets()` and `_transferOut` are `virtual`, and the price functions of the vault call them
  ([OpenZeppelin ERC-4626](https://docs.openzeppelin.com/contracts/5.x/erc4626)).
- `SafeERC20.safeTransfer` for tokens that do not return a value and `Ownable`'s `onlyOwner` with the custom error `OwnableUnauthorizedAccount`
  ([SafeERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#SafeERC20)).
- Minting shares as a fee is dilution: the supply grows, so every holder's share of the vault shrinks by the same proportion.
- Foundry: `vm.expectEmit` checks the topics and data of an event, and `vm.prank` / `vm.startPrank` set `msg.sender`
  ([Foundry: expectEmit](https://www.getfoundry.sh/reference/cheatcodes/expect-emit)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {ERC4626} from "@openzeppelin/contracts/token/ERC20/extensions/ERC4626.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";
import {Ownable} from "@openzeppelin/contracts/access/Ownable.sol";

/// A 6-decimals token with a free `mint`, used as the vault asset.
contract MockUSDC1218 is ERC20 {
    constructor() ERC20("Mock USDC", "USDC") {}

    function decimals() public pure override returns (uint8) {
        return 6;
    }

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }
}

interface IStrategy1218 {
    /// Tokens the strategy currently manages for the vault (including unharvested profit).
    function totalAssets() external view returns (uint256);
    /// The vault has already transferred `assets` to the strategy.
    function deposit(uint256 assets) external;
    /// Send `assets` tokens back to the vault.
    function withdraw(uint256 assets) external;
}

/// Given: holds the tokens. Tests simulate profit by minting tokens to it and a loss by calling `lose`.
contract MockStrategy1218 is IStrategy1218 {
    error NotVault(address caller);
    error VaultAlreadySet();

    IERC20 public immutable token;
    address public vault;

    constructor(IERC20 token_) {
        token = token_;
    }

    function setVault(address vault_) external {
        if (vault != address(0)) revert VaultAlreadySet();
        vault = vault_;
    }

    function totalAssets() external view returns (uint256) {
        return token.balanceOf(address(this));
    }

    function deposit(uint256) external view {
        if (msg.sender != vault) revert NotVault(msg.sender);
    }

    function withdraw(uint256 assets) external {
        if (msg.sender != vault) revert NotVault(msg.sender);
        SafeERC20.safeTransfer(token, vault, assets);
    }

    function lose(uint256 assets) external {
        SafeERC20.safeTransfer(token, address(0xdead), assets);
    }
}

contract HarvestVault1218 is ERC4626, Ownable {
    error FeeTooHigh(uint256 requested, uint256 max);
    error ZeroAddress();
    error InsufficientIdle(uint256 requested, uint256 idle);

    event Invested(uint256 assets);
    event Harvested(uint256 gain, uint256 loss, uint256 feeAssets, uint256 feeShares);

    uint256 public constant MAX_FEE_BPS = 3000;
    uint256 internal constant BPS = 10_000;

    IStrategy1218 public immutable strategy;
    address public feeRecipient;
    uint256 public performanceFeeBps;
    /// Tokens the vault has sent to the strategy and accounted for.
    uint256 public strategyDebt;

    constructor(
        IERC20 asset_,
        IStrategy1218 strategy_,
        address owner_,
        address feeRecipient_,
        uint256 performanceFeeBps_
    ) ERC20("Harvest Vault Share", "hvUSDC") ERC4626(asset_) Ownable(owner_) {
        if (address(strategy_) == address(0) || feeRecipient_ == address(0)) {
            revert ZeroAddress();
        }
        if (performanceFeeBps_ > MAX_FEE_BPS) revert FeeTooHigh(performanceFeeBps_, MAX_FEE_BPS);
        strategy = strategy_;
        feeRecipient = feeRecipient_;
        performanceFeeBps = performanceFeeBps_;
    }

    function setPerformanceFee(uint256 newFeeBps) external onlyOwner {
        if (newFeeBps > MAX_FEE_BPS) revert FeeTooHigh(newFeeBps, MAX_FEE_BPS);
        performanceFeeBps = newFeeBps;
    }

    function _decimalsOffset() internal pure override returns (uint8) {
        return 6;
    }

    function totalAssets() public view override returns (uint256) {
        return IERC20(asset()).balanceOf(address(this)) + strategyDebt;
    }

    function invest(uint256 assets) external onlyOwner {
        uint256 idle = IERC20(asset()).balanceOf(address(this));
        if (assets > idle) revert InsufficientIdle(assets, idle);
        SafeERC20.safeTransfer(IERC20(asset()), address(strategy), assets);
        strategy.deposit(assets);
        strategyDebt += assets;
        emit Invested(assets);
    }

    function _transferOut(address to, uint256 assets) internal override {
        uint256 idle = IERC20(asset()).balanceOf(address(this));
        if (assets > idle) {
            uint256 shortfall = assets - idle;
            strategy.withdraw(shortfall);
            strategyDebt -= shortfall;
        }
        super._transferOut(to, assets);
    }

    function harvest() external returns (uint256 gain, uint256 loss, uint256 feeShares) {
        uint256 current = strategy.totalAssets();
        uint256 debt = strategyDebt;
        if (current > debt) {
            gain = current - debt;
        } else {
            loss = debt - current;
        }
        strategyDebt = current;

        uint256 feeAssets;
        if (gain > 0) {
            feeAssets = gain * performanceFeeBps / BPS;
            if (feeAssets > 0) {
                feeShares = feeAssets * (totalSupply() + 10 ** _decimalsOffset()) / (totalAssets() - feeAssets + 1);
                _mint(feeRecipient, feeShares);
            }
        }
        emit Harvested(gain, loss, feeAssets, feeShares);
    }
}
```

Full tested solution: [`solidity/src/solutions/p1218_vault_strategy_harvest_fees.sol`](../solidity/src/solutions/p1218_vault_strategy_harvest_fees.sol)

</details>
