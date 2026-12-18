# Problem 0733: ERC-4626 Vault with Virtual Shares against the First-Depositor Attack

- **Difficulty:** Hard
- **Topics:** ERC-4626 share maths, rounding direction, donation (inflation) attack, virtual shares and assets, Foundry fuzz tests
- **Source:** Original · [EIP-4626: Tokenized Vaults](https://eips.ethereum.org/EIPS/eip-4626), [OpenZeppelin: ERC-4626 and inflation attacks](https://docs.openzeppelin.com/contracts/5.x/erc4626), [Solidity: arithmetic](https://docs.soliditylang.org/en/latest/types.html#integers)

## Real-world context

**From job descriptions:** a Solana protocol role that lists AMMs, lending and perps, and oracle and liquidation logic among the DeFi systems the engineer builds ([Solana Foundation: Solana Program Engineer](https://jobs.solana.com/companies/solana-foundation-2/jobs/55766630-solana-program-engineer)).

Share-price maths is the core of every vault, lending pool and staking contract, on the EVM as
ERC-4626 and on Solana as pool and LP-token accounting. Vault reviews always check the
first-depositor donation attack and the rounding direction of each conversion.

## Problem

A vault turns deposited `asset` tokens into shares. The textbook vault (`NaiveVault0733`, given)
mints `assets * totalSupply / totalAssets` shares and mints 1:1 while it is empty. Its
`totalAssets()` is the vault's token balance, so anyone can raise the price of a share by
transferring tokens straight to the vault. That makes the **first-depositor attack** work:

1. The attacker deposits 1 unit and owns the only share.
2. The attacker donates `D` tokens by a plain `transfer` to the vault.
3. A victim deposits `D`: `D * 1 / (D + 1)` rounds down to **0 shares**.
4. The attacker redeems the one share and takes the victim's deposit.

Build `OffsetVault0733`, which uses **virtual shares and virtual assets** (the OpenZeppelin
defence): every conversion pretends the vault holds `10**decimalsOffset` extra shares and 1 extra
asset unit. Implement, always rounding in favour of the vault and against the user:

- `convertToShares(assets)`: `assets * (totalSupply + 10**decimalsOffset) / (totalAssets() + 1)`,
  rounded down.
- `convertToAssets(shares)`: `shares * (totalAssets() + 1) / (totalSupply + 10**decimalsOffset)`,
  rounded down.
- `previewDeposit(assets)` (shares minted for a deposit): same as `convertToShares`, rounded down.
- `previewRedeem(shares)` (assets paid for a redeem): same as `convertToAssets`, rounded down.
- `previewMint(shares)` (assets charged to mint exact shares): the `convertToAssets` ratio,
  rounded **up**.
- `previewWithdraw(assets)` (shares burned to withdraw exact assets): the `convertToShares` ratio,
  rounded **up**.

`VaultBase0733` (given) holds the share accounting and the four flows `deposit`, `mint`,
`withdraw` and `redeem`, which call your previews before moving any state. It also gives
`totalAssets()` and `_ceilDiv(a, b)` (division rounded up). Shares are tracked in `balanceOf` and
`totalSupply`; a full ERC-4626 vault is also an ERC-20 with allowances, which this exercise leaves
out. `decimalsOffset` is a constructor argument.

## Examples

```text
OffsetVault0733, decimalsOffset = 6, empty vault:
  deposit(1_000_000)                      -> 1_000_000_000_000 shares   (1_000_000 * 10**6 / 1)
after that deposit, plus 333_333 tokens donated to the vault:
  totalAssets = 1_333_333, totalSupply = 10**12
  convertToShares(100)  = 75_000_037      previewWithdraw(100)    = 75_000_038  (rounded up)
  convertToAssets(10**12) = 1_333_332     previewMint(10**12)     = 1_333_333   (rounded up)
  previewMint(1) = 1, although convertToAssets(1) = 0
the attack above with 10_000_000_000 units (10_000 USDC) for victim and donation:
  NaiveVault0733:  victim gets 0 shares; attacker nets +10_000_000_000
  OffsetVault0733: attacker nets -4_999_998_751; victim redeems 9_999_997_501
```

## Constraints

- Amounts in the tests stay below 10^15 and `decimalsOffset` is at most 18, so no product
  overflows 256 bits.

## Hints

1. With `decimalsOffset = 0` the formulas still work; the offset only adds precision: an attacker
   needs `10**decimalsOffset` times more tokens to round the victim's shares down to nothing.
2. Rounding up `a / b` is `(a + b - 1) / b` for `a > 0`; the given `_ceilDiv` does it.
3. Remember which side the vault is on: minting and withdrawing round up, depositing and
   redeeming round down.

## Starter code

Write your code in [`solidity/src/practice/p0733_erc4626_vault_inflation_defense.sol`](../solidity/src/practice/p0733_erc4626_vault_inflation_defense.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0733_erc4626_vault_inflation_defense.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IERC20Min0733 {
    function balanceOf(address account) external view returns (uint256);
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function approve(address spender, uint256 amount) external returns (bool);
}

/// A 6-decimals stablecoin with a free `mint`, used as the vault asset.
contract MockUSDC0733 is IERC20Min0733 {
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
        balanceOf[msg.sender] -= amount;
        balanceOf[to] += amount;
        return true;
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        allowance[from][msg.sender] -= amount;
        balanceOf[from] -= amount;
        balanceOf[to] += amount;
        return true;
    }
}

/// Given: share accounting and the four ERC-4626 flows. Subclasses provide the previews.
abstract contract VaultBase0733 {
    error NotOwner(address caller, address owner);
    error TransferFailed();

    event Deposit(address indexed sender, address indexed owner, uint256 assets, uint256 shares);
    event Withdraw(
        address indexed sender, address indexed receiver, address indexed owner, uint256 assets, uint256 shares
    );

    IERC20Min0733 public immutable asset;
    uint256 public totalSupply;
    mapping(address => uint256) public balanceOf;

    constructor(IERC20Min0733 asset_) {
        asset = asset_;
    }

    function totalAssets() public view returns (uint256) {
        return asset.balanceOf(address(this));
    }

    function previewDeposit(uint256 assets) public view virtual returns (uint256);
    function previewMint(uint256 shares) public view virtual returns (uint256);
    function previewWithdraw(uint256 assets) public view virtual returns (uint256);
    function previewRedeem(uint256 shares) public view virtual returns (uint256);

    function deposit(uint256 assets, address receiver) external returns (uint256 shares) {
        shares = previewDeposit(assets);
        _enter(assets, shares, receiver);
    }

    function mint(uint256 shares, address receiver) external returns (uint256 assets) {
        assets = previewMint(shares);
        _enter(assets, shares, receiver);
    }

    function withdraw(uint256 assets, address receiver, address owner) external returns (uint256 shares) {
        shares = previewWithdraw(assets);
        _exit(assets, shares, receiver, owner);
    }

    function redeem(uint256 shares, address receiver, address owner) external returns (uint256 assets) {
        assets = previewRedeem(shares);
        _exit(assets, shares, receiver, owner);
    }

    function _enter(uint256 assets, uint256 shares, address receiver) private {
        if (!asset.transferFrom(msg.sender, address(this), assets)) revert TransferFailed();
        totalSupply += shares;
        balanceOf[receiver] += shares;
        emit Deposit(msg.sender, receiver, assets, shares);
    }

    function _exit(uint256 assets, uint256 shares, address receiver, address owner) private {
        if (msg.sender != owner) revert NotOwner(msg.sender, owner);
        balanceOf[owner] -= shares;
        totalSupply -= shares;
        if (!asset.transfer(receiver, assets)) revert TransferFailed();
        emit Withdraw(msg.sender, receiver, owner, assets, shares);
    }

    function _ceilDiv(uint256 a, uint256 b) internal pure returns (uint256) {
        return a == 0 ? 0 : (a - 1) / b + 1;
    }
}

/// Given: the textbook vault that the first-depositor attack breaks.
contract NaiveVault0733 is VaultBase0733 {
    constructor(IERC20Min0733 asset_) VaultBase0733(asset_) {}

    function previewDeposit(uint256 assets) public view override returns (uint256) {
        return totalSupply == 0 ? assets : assets * totalSupply / totalAssets();
    }

    function previewMint(uint256 shares) public view override returns (uint256) {
        return totalSupply == 0 ? shares : _ceilDiv(shares * totalAssets(), totalSupply);
    }

    function previewWithdraw(uint256 assets) public view override returns (uint256) {
        return totalSupply == 0 ? assets : _ceilDiv(assets * totalSupply, totalAssets());
    }

    function previewRedeem(uint256 shares) public view override returns (uint256) {
        return totalSupply == 0 ? shares : shares * totalAssets() / totalSupply;
    }
}

contract OffsetVault0733 is VaultBase0733 {
    uint8 public immutable decimalsOffset;

    constructor(IERC20Min0733 asset_, uint8 decimalsOffset_) VaultBase0733(asset_) {
        decimalsOffset = decimalsOffset_;
    }

    function convertToShares(uint256 assets) public view returns (uint256) {
        revert("Write your solution here");
    }

    function convertToAssets(uint256 shares) public view returns (uint256) {
        revert("Write your solution here");
    }

    function previewDeposit(uint256 assets) public view override returns (uint256) {
        revert("Write your solution here");
    }

    function previewMint(uint256 shares) public view override returns (uint256) {
        revert("Write your solution here");
    }

    function previewWithdraw(uint256 assets) public view override returns (uint256) {
        revert("Write your solution here");
    }

    function previewRedeem(uint256 shares) public view override returns (uint256) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract OffsetVault0733Test is Test {
    uint8 internal constant OFFSET = 6;
    uint256 internal constant VICTIM_DEPOSIT = 10_000_000_000; // 10_000 USDC
    uint256 internal constant DONATION = 10_000_000_000;

    MockUSDC0733 internal usdc;
    OffsetVault0733 internal vault;
    NaiveVault0733 internal naive;
    address internal alice = makeAddr("alice");
    address internal bob = makeAddr("bob");
    address internal attacker = makeAddr("attacker");
    address internal victim = makeAddr("victim");

    function setUp() public {
        usdc = new MockUSDC0733();
        vault = new OffsetVault0733(usdc, OFFSET);
        naive = new NaiveVault0733(usdc);
        _fund(alice, 1_000_000_000_000);
        _fund(bob, 1_000_000_000_000);
        _fund(attacker, 1_000_000_000_000);
        _fund(victim, 1_000_000_000_000);
    }

    function _fund(address user, uint256 amount) internal {
        usdc.mint(user, amount);
        vm.prank(user);
        usdc.approve(address(vault), type(uint256).max);
        vm.prank(user);
        usdc.approve(address(naive), type(uint256).max);
    }

    /// Alice deposits 1_000_000 into the empty vault, then 333_333 tokens are donated to it.
    function _seedWithYield() internal {
        vm.prank(alice);
        vault.deposit(1_000_000, alice);
        usdc.mint(address(vault), 333_333);
    }

    /// Runs the first-depositor attack against `target`; returns the attacker's net gain and what the victim redeems.
    function _attack(VaultBase0733 target)
        internal
        returns (int256 attackerNet, uint256 victimOut, uint256 victimShares)
    {
        uint256 before = usdc.balanceOf(attacker);
        vm.startPrank(attacker);
        target.deposit(1, attacker);
        usdc.transfer(address(target), DONATION);
        vm.stopPrank();

        vm.prank(victim);
        victimShares = target.deposit(VICTIM_DEPOSIT, victim);

        uint256 attackerShares = target.balanceOf(attacker);
        vm.prank(attacker);
        target.redeem(attackerShares, attacker, attacker);
        uint256 victimLeft = target.balanceOf(victim);
        vm.prank(victim);
        victimOut = target.redeem(victimLeft, victim, victim);
        attackerNet = int256(usdc.balanceOf(attacker)) - int256(before);
    }

    function test_the_attack_wipes_out_a_victim_of_the_naive_vault_but_not_of_the_offset_vault() public {
        (int256 netNaive, uint256 outNaive, uint256 sharesNaive) = _attack(naive);
        assertEq(sharesNaive, 0);
        assertEq(outNaive, 0);
        assertEq(netNaive, int256(VICTIM_DEPOSIT));

        (int256 netOffset, uint256 outOffset, uint256 sharesOffset) = _attack(vault);
        assertEq(sharesOffset, 1_999_999);
        assertEq(netOffset, -4_999_998_751);
        assertEq(outOffset, 9_999_997_501);
        assertGt(outOffset, VICTIM_DEPOSIT * 9_999 / 10_000);
    }

    function test_first_deposit_mints_assets_times_the_virtual_shares() public {
        vm.prank(alice);
        uint256 shares = vault.deposit(1_000_000, alice);
        assertEq(shares, 1_000_000_000_000);
        assertEq(vault.balanceOf(alice), 1_000_000_000_000);
        assertEq(vault.totalSupply(), 1_000_000_000_000);
        assertEq(vault.totalAssets(), 1_000_000);
    }

    function test_previews_round_in_favour_of_the_vault() public {
        _seedWithYield();
        assertEq(vault.totalAssets(), 1_333_333);
        assertEq(vault.totalSupply(), 1_000_000_000_000);

        // round down: shares for a deposit, assets for a redeem
        assertEq(vault.convertToShares(100), 75_000_037);
        assertEq(vault.previewDeposit(100), 75_000_037);
        assertEq(vault.convertToAssets(1_000_000_000_000), 1_333_332);
        assertEq(vault.previewRedeem(1_000_000_000_000), 1_333_332);
        assertEq(vault.convertToAssets(1), 0);

        // round up: shares for a withdraw, assets for a mint
        assertEq(vault.previewWithdraw(100), 75_000_038);
        assertEq(vault.previewMint(1_000_000_000_000), 1_333_333);
        assertEq(vault.previewMint(1), 1);
    }

    function test_deposit_rounds_shares_down() public {
        _seedWithYield();
        vm.prank(bob);
        uint256 shares = vault.deposit(100, bob);
        assertEq(shares, 75_000_037);
        assertEq(vault.balanceOf(bob), 75_000_037);
        assertEq(usdc.balanceOf(bob), 1_000_000_000_000 - 100);
    }

    function test_mint_charges_the_rounded_up_assets() public {
        _seedWithYield();
        vm.prank(bob);
        uint256 paid = vault.mint(1_000_000_000_000, bob);
        assertEq(paid, 1_333_333);
        assertEq(vault.balanceOf(bob), 1_000_000_000_000);
        assertEq(usdc.balanceOf(bob), 1_000_000_000_000 - 1_333_333);
    }

    function test_withdraw_burns_the_rounded_up_shares() public {
        _seedWithYield();
        vm.prank(alice);
        uint256 burned = vault.withdraw(100, alice, alice);
        assertEq(burned, 75_000_038);
        assertEq(vault.balanceOf(alice), 1_000_000_000_000 - 75_000_038);
        assertEq(usdc.balanceOf(alice), 1_000_000_000_000 - 1_000_000 + 100);
    }

    function test_redeem_rounds_assets_down_and_the_vault_keeps_the_dust() public {
        _seedWithYield();
        vm.prank(alice);
        uint256 received = vault.redeem(1_000_000_000_000, alice, alice);
        assertEq(received, 1_333_332);
        assertEq(vault.totalSupply(), 0);
        assertEq(vault.totalAssets(), 1);
    }

    function testFuzz_a_round_trip_never_returns_more_than_was_deposited(
        uint256 firstDeposit,
        uint256 donation,
        uint256 amount
    ) public {
        firstDeposit = bound(firstDeposit, 1, 1e12);
        donation = bound(donation, 0, 1e15);
        amount = bound(amount, 1, 1e12);

        vm.prank(alice);
        vault.deposit(firstDeposit, alice);
        usdc.mint(address(vault), donation);

        vm.startPrank(bob);
        uint256 shares = vault.deposit(amount, bob);
        uint256 out = vault.redeem(shares, bob, bob);
        vm.stopPrank();
        assertLe(out, amount);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the naive vault prices a share at exactly `totalAssets / totalSupply`, so a tiny supply
plus a donation makes the price huge and rounding wipes out the next depositor. Virtual shares and
one virtual asset unit change the starting point: a share costs about `1 / 10**offset` asset units,
and part of every donation is absorbed by the virtual shares and by the other depositors. The
attacker therefore loses money instead of making it, and the victim loses almost nothing. Rounding
every conversion in the vault's favour guarantees that a deposit followed by a redeem never returns
more than was paid in.

**Solidity concepts:**

- Integer division rounds down; rounding up needs an explicit ceiling division
  ([integers](https://docs.soliditylang.org/en/latest/types.html#integers)).
- A literal base with a variable exponent (`10 ** decimalsOffset`) is computed in `uint256`.
- An `abstract` contract declares `virtual` functions without a body that derived contracts must
  implement with `override`
  ([abstract contracts](https://docs.soliditylang.org/en/latest/contracts.html#abstract-contracts)).
- ERC-4626 requires `previewDeposit` and `previewRedeem` to round down and `previewMint` and
  `previewWithdraw` to round up ([EIP-4626](https://eips.ethereum.org/EIPS/eip-4626)).
- Foundry fuzz tests take arguments; `bound(x, min, max)` keeps them in a useful range.

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IERC20Min0733 {
    function balanceOf(address account) external view returns (uint256);
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function approve(address spender, uint256 amount) external returns (bool);
}

/// A 6-decimals stablecoin with a free `mint`, used as the vault asset.
contract MockUSDC0733 is IERC20Min0733 {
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
        balanceOf[msg.sender] -= amount;
        balanceOf[to] += amount;
        return true;
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        allowance[from][msg.sender] -= amount;
        balanceOf[from] -= amount;
        balanceOf[to] += amount;
        return true;
    }
}

/// Given: share accounting and the four ERC-4626 flows. Subclasses provide the previews.
abstract contract VaultBase0733 {
    error NotOwner(address caller, address owner);
    error TransferFailed();

    event Deposit(address indexed sender, address indexed owner, uint256 assets, uint256 shares);
    event Withdraw(
        address indexed sender, address indexed receiver, address indexed owner, uint256 assets, uint256 shares
    );

    IERC20Min0733 public immutable asset;
    uint256 public totalSupply;
    mapping(address => uint256) public balanceOf;

    constructor(IERC20Min0733 asset_) {
        asset = asset_;
    }

    function totalAssets() public view returns (uint256) {
        return asset.balanceOf(address(this));
    }

    function previewDeposit(uint256 assets) public view virtual returns (uint256);
    function previewMint(uint256 shares) public view virtual returns (uint256);
    function previewWithdraw(uint256 assets) public view virtual returns (uint256);
    function previewRedeem(uint256 shares) public view virtual returns (uint256);

    function deposit(uint256 assets, address receiver) external returns (uint256 shares) {
        shares = previewDeposit(assets);
        _enter(assets, shares, receiver);
    }

    function mint(uint256 shares, address receiver) external returns (uint256 assets) {
        assets = previewMint(shares);
        _enter(assets, shares, receiver);
    }

    function withdraw(uint256 assets, address receiver, address owner) external returns (uint256 shares) {
        shares = previewWithdraw(assets);
        _exit(assets, shares, receiver, owner);
    }

    function redeem(uint256 shares, address receiver, address owner) external returns (uint256 assets) {
        assets = previewRedeem(shares);
        _exit(assets, shares, receiver, owner);
    }

    function _enter(uint256 assets, uint256 shares, address receiver) private {
        if (!asset.transferFrom(msg.sender, address(this), assets)) revert TransferFailed();
        totalSupply += shares;
        balanceOf[receiver] += shares;
        emit Deposit(msg.sender, receiver, assets, shares);
    }

    function _exit(uint256 assets, uint256 shares, address receiver, address owner) private {
        if (msg.sender != owner) revert NotOwner(msg.sender, owner);
        balanceOf[owner] -= shares;
        totalSupply -= shares;
        if (!asset.transfer(receiver, assets)) revert TransferFailed();
        emit Withdraw(msg.sender, receiver, owner, assets, shares);
    }

    function _ceilDiv(uint256 a, uint256 b) internal pure returns (uint256) {
        return a == 0 ? 0 : (a - 1) / b + 1;
    }
}

/// Given: the textbook vault that the first-depositor attack breaks.
contract NaiveVault0733 is VaultBase0733 {
    constructor(IERC20Min0733 asset_) VaultBase0733(asset_) {}

    function previewDeposit(uint256 assets) public view override returns (uint256) {
        return totalSupply == 0 ? assets : assets * totalSupply / totalAssets();
    }

    function previewMint(uint256 shares) public view override returns (uint256) {
        return totalSupply == 0 ? shares : _ceilDiv(shares * totalAssets(), totalSupply);
    }

    function previewWithdraw(uint256 assets) public view override returns (uint256) {
        return totalSupply == 0 ? assets : _ceilDiv(assets * totalSupply, totalAssets());
    }

    function previewRedeem(uint256 shares) public view override returns (uint256) {
        return totalSupply == 0 ? shares : shares * totalAssets() / totalSupply;
    }
}

contract OffsetVault0733 is VaultBase0733 {
    uint8 public immutable decimalsOffset;

    constructor(IERC20Min0733 asset_, uint8 decimalsOffset_) VaultBase0733(asset_) {
        decimalsOffset = decimalsOffset_;
    }

    function convertToShares(uint256 assets) public view returns (uint256) {
        return assets * (totalSupply + 10 ** decimalsOffset) / (totalAssets() + 1);
    }

    function convertToAssets(uint256 shares) public view returns (uint256) {
        return shares * (totalAssets() + 1) / (totalSupply + 10 ** decimalsOffset);
    }

    function previewDeposit(uint256 assets) public view override returns (uint256) {
        return convertToShares(assets);
    }

    function previewMint(uint256 shares) public view override returns (uint256) {
        return _ceilDiv(shares * (totalAssets() + 1), totalSupply + 10 ** decimalsOffset);
    }

    function previewWithdraw(uint256 assets) public view override returns (uint256) {
        return _ceilDiv(assets * (totalSupply + 10 ** decimalsOffset), totalAssets() + 1);
    }

    function previewRedeem(uint256 shares) public view override returns (uint256) {
        return convertToAssets(shares);
    }
}
```

Full tested solution: [`solidity/src/solutions/p0733_erc4626_vault_inflation_defense.sol`](../solidity/src/solutions/p0733_erc4626_vault_inflation_defense.sol)

</details>
