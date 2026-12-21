# Problem 1347: Lending Protocol Mini Audit (Four Planted Bugs)

**Review task:** the starter compiles and runs, but it has vulnerabilities. Find them, fix them and explain each fix.

- **Difficulty:** Hard
- **Topics:** smart contract audit, lending protocol, cross-function reentrancy, unchecked ERC-20 return values, unprotected initializer, stale oracle price, exploit tests, Foundry `warp`, `prank` and `deal`
- **Source:** Original · [Solidity: security considerations](https://docs.soliditylang.org/en/latest/security-considerations.html), [EIP-20: Token Standard](https://eips.ethereum.org/EIPS/eip-20), [OpenZeppelin: SafeERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#SafeERC20)

## Real-world context

**From job descriptions:** a banking security role for crypto assets that asks the candidate to "Perform manual and automated source code reviews of smart contracts written in Solidity, Rust, Go, or Vyper" ([Citi: Senior Offensive Security Pentester (Crypto)](https://web3.career/senior-offensive-security-pentester-crypto-and-digital-assets-senior-vice-president-citi/156402)).

A lending pool holds the deposits of many users, so a review reads each function with the same short list of questions: who can call it, in what order does it change books and move money, and which outside contract does it trust. This capstone is that review in small form: four bugs, each proven by an exploit test that works against the given copy and must fail against your fix.

## Problem

`MiniLend1347` is a tiny lending pool. Users deposit ETH as collateral and borrow a USD stablecoin against it, up to 75% of the collateral value (`LTV_BPS = 7_500`). A price feed returns the USD price of one ETH; ETH amounts, USD amounts and prices all use 18 decimals. Interest and liquidations are out of scope: the pool's USD liquidity is simply its balance of the USD token, funded by lenders outside this contract.

```text
initialize(owner, usd, feed)   sets the owner, the USD token and the price feed
setFeed(newFeed)               owner only
depositCollateral()            payable: adds msg.value to collateral[msg.sender]
withdrawCollateral(amount)     sends ETH back; the position must stay healthy
borrow(amount)                 debt += amount, then the pool sends `amount` USD
repay(amount)                  the pool pulls `amount` USD from the caller, debt -= amount

healthy  <=>  debt * 10_000 <= collateral * price / 1e18 * LTV_BPS     (no debt: always healthy)
```

The USD token and the price feed are trusted contracts, but the token is a plain EIP-20: it may signal a failed transfer by returning `false` instead of reverting (the standard tells callers to handle that). The feed returns `(price, updatedAt)`; `MAX_PRICE_AGE` is one hour.

`LendVulnerable1347` is an untouched copy of the starter: the exploit tests attack it first to prove that every bug is real, then run the same attack against `MiniLend1347` and assert that it fails. Your job is to fix `MiniLend1347` so that all of these rules hold:

1. **Books before money.** The collateral of a user is updated before ETH leaves the pool. A function called from the receiver's `receive()` in the middle of `withdrawCollateral` must not see the old collateral: after such an attempt the withdrawer owns exactly the ETH it deposited, holds no USD and has no debt (the attack contract swallows a reverted re-entrant call, so any revert reason is accepted).
2. **Token failures are not silent.** When the token returns `false` in `repay` (for example because the caller never approved the pool) or in `borrow` (for example because the pool lacks the liquidity), revert with `TransferFailed()` and leave the debt unchanged.
3. **Initialise once.** A second call to `initialize` reverts with `AlreadyInitialized()`, whoever calls it, and changes nothing.
4. **No stale prices.** Whenever the price is needed (a position with debt is checked), a price older than `MAX_PRICE_AGE` reverts with `StalePrice(updatedAt, MAX_PRICE_AGE)`. A price that is exactly `MAX_PRICE_AGE` old is still fine, and a user without debt can always withdraw.

Keep every signature, error, constant and state variable that `ILend1347` and the contract already declare; you may add state variables and internal helpers. The tests call exactly this interface. Do not edit `LendVulnerable1347`, the tokens, the feed, the attackers or the tests.

## Examples

```text
pool liquidity 100_000 USD, price 2_000 USD per ETH, LTV 75%

1 books before money:   the attacker deposits 10 ETH, calls withdrawCollateral(10 ETH), and from receive() calls borrow(15_000 USD)
  vulnerable: attacker ends with 10 ETH + 15_000 USD, collateral 0, debt 15_000 USD (pool USD 85_000)
  fixed:      attacker ends with 10 ETH, 0 USD, debt 0 (pool USD 100_000)
2 token failures:       mallory deposits 10 ETH, borrows 15_000 USD, never approves, calls repay(15_000 USD), then withdraws 10 ETH
  vulnerable: debt 0, mallory keeps 15_000 USD and her 10 ETH (pool USD 85_000)
  fixed:      repay reverts TransferFailed(); debt stays 15_000 USD
  a borrower with 100 ETH of collateral asks for 120_000 USD from a pool holding 100_000 USD
  vulnerable: debt 120_000 USD recorded, 0 USD received
  fixed:      borrow reverts TransferFailed(), debt 0
3 initialise once:      a stranger calls initialize(stranger, usd, feedPricingEthAt1_000_000), deposits 1 ETH, borrows 100_000 USD
  vulnerable: the stranger owns the pool and walks away with all 100_000 USD
  fixed:      initialize reverts AlreadyInitialized(); the pool keeps its owner and feed
4 no stale prices:      the feed last said 2_000 USD at time t0 and its keeper stops; 6 hours later the market stands at 1_000 USD but the feed has not moved, and mallory borrows 1_500 USD against 1 ETH
  vulnerable: the borrow works; once the feed catches up to 1_000 USD, debt 1_500 USD vs collateral worth 1_000 USD: shortfall 500 USD
  fixed:      borrow reverts StalePrice(t0, 3_600)
```

## Constraints

- Solidity 0.8.28+. No libraries are needed (OpenZeppelin's `ReentrancyGuard` and `SafeERC20` exist, but the tests pin the error `TransferFailed()`, so write the checks yourself).
- Collateral and debt in the tests stay below 2^96, so `collateral * price` never overflows.
- Each exploit test performs the same steps on `LendVulnerable1347` and on `MiniLend1347`, then checks that honest users are still served.

## Hints

1. Read each external call in the contract and ask what state the pool is in at that moment, and what it does with the answer afterwards.
2. `withdrawCollateral` reads `collateral[msg.sender]` into a local variable, hands control to the caller and only then writes the new value back. Which other function reads that storage slot in between?
3. A bug in the fix of rule 4 is easy to introduce: compare ages with `>`, not `>=`, and read the price only when there is debt to check.

## Starter code

Write your code in [`solidity/src/practice/p1347_lending_protocol_mini_audit.sol`](../solidity/src/practice/p1347_lending_protocol_mini_audit.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1347_lending_protocol_mini_audit.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IERC20Like1347 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

interface IPriceFeed1347 {
    /// USD price of one ETH with 18 decimals, and the timestamp of its last update.
    function latestPrice() external view returns (uint256 price, uint256 updatedAt);
}

interface ILend1347 {
    error AlreadyInitialized();
    error NotOwner(address caller);
    error InsufficientCollateral(uint256 available, uint256 requested);
    error Undercollateralized();
    error RepayExceedsDebt(uint256 owed, uint256 requested);
    error StalePrice(uint256 updatedAt, uint256 maxAge);
    error TransferFailed();

    function owner() external view returns (address);
    function feed() external view returns (IPriceFeed1347);
    function collateral(address user) external view returns (uint256);
    function debt(address user) external view returns (uint256);
    function initialize(address owner_, IERC20Like1347 usd_, IPriceFeed1347 feed_) external;
    function setFeed(IPriceFeed1347 newFeed) external;
    function depositCollateral() external payable;
    function withdrawCollateral(uint256 amount) external;
    function borrow(uint256 amount) external;
    function repay(uint256 amount) external;
}

/// Given: an EIP-20 stablecoin that reports a failed transfer by returning `false` instead of reverting.
contract StableToken1347 is IERC20Like1347 {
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
        return _move(msg.sender, to, amount);
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        uint256 allowed = allowance[from][msg.sender];
        if (allowed < amount) return false;
        if (!_move(from, to, amount)) return false;
        allowance[from][msg.sender] = allowed - amount;
        return true;
    }

    function _move(address from, address to, uint256 amount) internal returns (bool) {
        if (balanceOf[from] < amount) return false;
        balanceOf[from] -= amount;
        balanceOf[to] += amount;
        return true;
    }
}

/// Given: a feed whose price is set by hand; every `set` stamps the current block time.
contract PriceFeed1347 is IPriceFeed1347 {
    uint256 public price;
    uint256 public updatedAt;

    constructor(uint256 price_) {
        set(price_);
    }

    function set(uint256 newPrice) public {
        price = newPrice;
        updatedAt = block.timestamp;
    }

    function latestPrice() external view returns (uint256, uint256) {
        return (price, updatedAt);
    }
}

/// Given: an untouched copy of the starter below. The exploit tests attack it to prove that the bugs are real.
contract LendVulnerable1347 is ILend1347 {
    uint256 public constant LTV_BPS = 7_500;
    uint256 public constant MAX_PRICE_AGE = 1 hours;

    address public owner;
    IERC20Like1347 public usd;
    IPriceFeed1347 public feed;
    mapping(address => uint256) public collateral;
    mapping(address => uint256) public debt;

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    function initialize(address owner_, IERC20Like1347 usd_, IPriceFeed1347 feed_) external {
        owner = owner_;
        usd = usd_;
        feed = feed_;
    }

    function setFeed(IPriceFeed1347 newFeed) external onlyOwner {
        feed = newFeed;
    }

    function depositCollateral() external payable {
        collateral[msg.sender] += msg.value;
    }

    function withdrawCollateral(uint256 amount) external {
        uint256 col = collateral[msg.sender];
        if (amount > col) revert InsufficientCollateral(col, amount);
        if (!_isHealthy(col - amount, debt[msg.sender])) revert Undercollateralized();
        (bool ok,) = msg.sender.call{value: amount}("");
        if (!ok) revert TransferFailed();
        collateral[msg.sender] = col - amount;
    }

    function borrow(uint256 amount) external {
        uint256 newDebt = debt[msg.sender] + amount;
        if (!_isHealthy(collateral[msg.sender], newDebt)) revert Undercollateralized();
        debt[msg.sender] = newDebt;
        usd.transfer(msg.sender, amount);
    }

    function repay(uint256 amount) external {
        uint256 owed = debt[msg.sender];
        if (amount > owed) revert RepayExceedsDebt(owed, amount);
        usd.transferFrom(msg.sender, address(this), amount);
        debt[msg.sender] = owed - amount;
    }

    function _isHealthy(uint256 col, uint256 owed) internal view returns (bool) {
        if (owed == 0) return true;
        uint256 value = col * _price() / 1e18;
        return owed * 10_000 <= value * LTV_BPS;
    }

    function _price() internal view returns (uint256 price) {
        (price,) = feed.latestPrice();
    }
}

/// The contract under test: FIX IT. It starts out identical to `LendVulnerable1347`.
contract MiniLend1347 is ILend1347 {
    uint256 public constant LTV_BPS = 7_500;
    uint256 public constant MAX_PRICE_AGE = 1 hours;

    address public owner;
    IERC20Like1347 public usd;
    IPriceFeed1347 public feed;
    mapping(address => uint256) public collateral;
    mapping(address => uint256) public debt;

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    function initialize(address owner_, IERC20Like1347 usd_, IPriceFeed1347 feed_) external {
        owner = owner_;
        usd = usd_;
        feed = feed_;
    }

    function setFeed(IPriceFeed1347 newFeed) external onlyOwner {
        feed = newFeed;
    }

    function depositCollateral() external payable {
        collateral[msg.sender] += msg.value;
    }

    function withdrawCollateral(uint256 amount) external {
        uint256 col = collateral[msg.sender];
        if (amount > col) revert InsufficientCollateral(col, amount);
        if (!_isHealthy(col - amount, debt[msg.sender])) revert Undercollateralized();
        (bool ok,) = msg.sender.call{value: amount}("");
        if (!ok) revert TransferFailed();
        collateral[msg.sender] = col - amount;
    }

    function borrow(uint256 amount) external {
        uint256 newDebt = debt[msg.sender] + amount;
        if (!_isHealthy(collateral[msg.sender], newDebt)) revert Undercollateralized();
        debt[msg.sender] = newDebt;
        usd.transfer(msg.sender, amount);
    }

    function repay(uint256 amount) external {
        uint256 owed = debt[msg.sender];
        if (amount > owed) revert RepayExceedsDebt(owed, amount);
        usd.transferFrom(msg.sender, address(this), amount);
        debt[msg.sender] = owed - amount;
    }

    function _isHealthy(uint256 col, uint256 owed) internal view returns (bool) {
        if (owed == 0) return true;
        uint256 value = col * _price() / 1e18;
        return owed * 10_000 <= value * LTV_BPS;
    }

    function _price() internal view returns (uint256 price) {
        (price,) = feed.latestPrice();
    }
}

/// Given: deposits ETH, withdraws all of it and, from `receive()`, tries to borrow against the collateral
/// that is still booked. A reverted re-entrant call is swallowed.
contract ReentrantBorrower1347 {
    ILend1347 public immutable pool;
    uint256 public immutable borrowAmount;
    bool private _entered;

    constructor(ILend1347 pool_, uint256 borrowAmount_) {
        pool = pool_;
        borrowAmount = borrowAmount_;
    }

    function attack() external payable {
        pool.depositCollateral{value: msg.value}();
        pool.withdrawCollateral(msg.value);
    }

    receive() external payable {
        if (_entered) return;
        _entered = true;
        try pool.borrow(borrowAmount) {} catch {}
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract LendingMiniAuditTest1347 is Test {
    uint256 internal constant START = 1_800_000_000;
    uint256 internal constant PRICE = 2_000e18;
    uint256 internal constant LIQUIDITY = 100_000e18;
    uint256 internal constant MAX_AGE = 1 hours;

    StableToken1347 internal usd;
    PriceFeed1347 internal feed;
    address internal owner = makeAddr("owner");
    address internal alice = makeAddr("alice");
    address internal mallory = makeAddr("mallory");

    function setUp() public {
        vm.warp(START);
        usd = new StableToken1347();
        feed = new PriceFeed1347(PRICE);
        vm.deal(address(this), 1_000 ether);
    }

    function _deploy(bool vulnerable) internal returns (ILend1347 pool) {
        pool = vulnerable ? ILend1347(address(new LendVulnerable1347())) : ILend1347(address(new MiniLend1347()));
        pool.initialize(owner, usd, feed);
        usd.mint(address(pool), LIQUIDITY);
    }

    function _deposit(ILend1347 pool, address user, uint256 amount) internal {
        vm.deal(user, user.balance + amount);
        vm.prank(user);
        pool.depositCollateral{value: amount}();
    }

    function _borrow(ILend1347 pool, address user, uint256 amount) internal {
        vm.prank(user);
        pool.borrow(amount);
    }

    function _repay(ILend1347 pool, address user, uint256 amount) internal {
        vm.startPrank(user);
        usd.approve(address(pool), amount);
        pool.repay(amount);
        vm.stopPrank();
    }

    /// An honest user deposits 10 ETH, borrows 5_000 USD, takes 3 ETH out, repays and leaves.
    function _assertHonestLifecycle(ILend1347 pool) internal {
        uint256 poolUsdBefore = usd.balanceOf(address(pool));
        uint256 ethBefore = alice.balance;
        _deposit(pool, alice, 10 ether);
        _borrow(pool, alice, 5_000e18);
        assertEq(usd.balanceOf(alice), 5_000e18);
        assertEq(usd.balanceOf(address(pool)), poolUsdBefore - 5_000e18);

        vm.prank(alice);
        pool.withdrawCollateral(3 ether);
        assertEq(pool.collateral(alice), 7 ether);

        // 2 ETH would leave 4_000 USD of collateral value, which supports only 3_000 USD of debt
        vm.prank(alice);
        vm.expectRevert(ILend1347.Undercollateralized.selector);
        pool.withdrawCollateral(5 ether);

        _repay(pool, alice, 5_000e18);
        assertEq(pool.debt(alice), 0);
        vm.prank(alice);
        pool.withdrawCollateral(7 ether);
        assertEq(alice.balance - ethBefore, 10 ether);
        assertEq(usd.balanceOf(alice), 0);
        assertEq(usd.balanceOf(address(pool)), poolUsdBefore);
    }

    function _reentrancyAttack(ILend1347 pool) internal returns (ReentrantBorrower1347 attacker) {
        attacker = new ReentrantBorrower1347(pool, 15_000e18);
        attacker.attack{value: 10 ether}();
    }

    function test_bug1_a_reentrant_borrow_inside_withdraw_leaves_bad_debt_only_in_the_vulnerable_pool() public {
        ILend1347 vulnerable = _deploy(true);
        ReentrantBorrower1347 thief = _reentrancyAttack(vulnerable);
        assertEq(address(thief).balance, 10 ether, "the collateral comes back");
        assertEq(usd.balanceOf(address(thief)), 15_000e18, "and 15_000 USD were borrowed against nothing");
        assertEq(vulnerable.collateral(address(thief)), 0);
        assertEq(vulnerable.debt(address(thief)), 15_000e18);
        assertEq(usd.balanceOf(address(vulnerable)), 85_000e18);

        ILend1347 fixedPool = _deploy(false);
        ReentrantBorrower1347 failed = _reentrancyAttack(fixedPool);
        assertEq(address(failed).balance, 10 ether);
        assertEq(usd.balanceOf(address(failed)), 0);
        assertEq(fixedPool.debt(address(failed)), 0);
        assertEq(fixedPool.collateral(address(failed)), 0);
        assertEq(usd.balanceOf(address(fixedPool)), LIQUIDITY);

        _assertHonestLifecycle(fixedPool);
    }

    function test_bug2_repay_without_paying_clears_the_debt_only_in_the_vulnerable_pool() public {
        ILend1347 vulnerable = _deploy(true);
        _deposit(vulnerable, mallory, 10 ether);
        _borrow(vulnerable, mallory, 15_000e18);
        vm.prank(mallory);
        vulnerable.repay(15_000e18); // never approved the pool: the token returns false
        assertEq(vulnerable.debt(mallory), 0, "the debt was erased without a payment");
        vm.prank(mallory);
        vulnerable.withdrawCollateral(10 ether);
        assertEq(mallory.balance, 10 ether);
        assertEq(usd.balanceOf(mallory), 15_000e18, "mallory keeps the loan");
        assertEq(usd.balanceOf(address(vulnerable)), 85_000e18);

        ILend1347 fixedPool = _deploy(false);
        _deposit(fixedPool, mallory, 10 ether);
        _borrow(fixedPool, mallory, 15_000e18);
        vm.prank(mallory);
        vm.expectRevert(ILend1347.TransferFailed.selector);
        fixedPool.repay(15_000e18);
        assertEq(fixedPool.debt(mallory), 15_000e18);
        assertEq(usd.balanceOf(address(fixedPool)), 85_000e18);

        // a partial repayment that is paid for works, and the collateral stays locked until the debt is gone
        _repay(fixedPool, mallory, 6_000e18);
        assertEq(fixedPool.debt(mallory), 9_000e18);
        assertEq(usd.balanceOf(address(fixedPool)), 91_000e18);
        vm.prank(mallory);
        vm.expectRevert(ILend1347.Undercollateralized.selector);
        fixedPool.withdrawCollateral(10 ether);

        _assertHonestLifecycle(_deploy(false));
    }

    function test_bug2_borrowing_beyond_the_liquidity_records_a_debt_that_was_never_paid_out() public {
        ILend1347 vulnerable = _deploy(true);
        _deposit(vulnerable, alice, 100 ether);
        _borrow(vulnerable, alice, 120_000e18);
        assertEq(vulnerable.debt(alice), 120_000e18, "the books say 120_000 USD");
        assertEq(usd.balanceOf(alice), 0, "but no USD arrived");

        ILend1347 fixedPool = _deploy(false);
        _deposit(fixedPool, alice, 100 ether);
        vm.prank(alice);
        vm.expectRevert(ILend1347.TransferFailed.selector);
        fixedPool.borrow(120_000e18);
        assertEq(fixedPool.debt(alice), 0);

        // exactly the liquidity is still available
        _borrow(fixedPool, alice, LIQUIDITY);
        assertEq(fixedPool.debt(alice), LIQUIDITY);
        assertEq(usd.balanceOf(alice), LIQUIDITY);
        assertEq(usd.balanceOf(address(fixedPool)), 0);
    }

    function test_bug3_anyone_can_initialize_again_and_swap_in_a_price_feed_in_the_vulnerable_pool() public {
        PriceFeed1347 evilFeed = new PriceFeed1347(1_000_000e18);

        ILend1347 vulnerable = _deploy(true);
        vm.prank(mallory);
        vulnerable.initialize(mallory, usd, evilFeed);
        assertEq(vulnerable.owner(), mallory);
        _deposit(vulnerable, mallory, 1 ether);
        _borrow(vulnerable, mallory, LIQUIDITY);
        assertEq(usd.balanceOf(mallory), LIQUIDITY, "one ETH of collateral drained the whole pool");
        assertEq(usd.balanceOf(address(vulnerable)), 0);

        ILend1347 fixedPool = _deploy(false);
        vm.prank(mallory);
        vm.expectRevert(ILend1347.AlreadyInitialized.selector);
        fixedPool.initialize(mallory, usd, evilFeed);
        vm.prank(owner);
        vm.expectRevert(ILend1347.AlreadyInitialized.selector);
        fixedPool.initialize(owner, usd, evilFeed);
        assertEq(fixedPool.owner(), owner);
        assertEq(address(fixedPool.feed()), address(feed));
        _deposit(fixedPool, mallory, 1 ether);
        vm.prank(mallory);
        vm.expectRevert(ILend1347.Undercollateralized.selector);
        fixedPool.borrow(LIQUIDITY);
        assertEq(usd.balanceOf(address(fixedPool)), LIQUIDITY);

        // the owner can still manage the feed, a stranger cannot
        PriceFeed1347 newFeed = new PriceFeed1347(PRICE);
        vm.prank(mallory);
        vm.expectRevert(abi.encodeWithSelector(ILend1347.NotOwner.selector, mallory));
        fixedPool.setFeed(newFeed);
        vm.prank(owner);
        fixedPool.setFeed(newFeed);
        assertEq(address(fixedPool.feed()), address(newFeed));
    }

    function test_bug4_a_borrow_against_a_stale_price_leaves_a_shortfall_only_in_the_vulnerable_pool() public {
        uint256 t0 = block.timestamp;
        ILend1347 vulnerable = _deploy(true);
        ILend1347 fixedPool = _deploy(false);

        vm.warp(t0 + 6 hours); // the keeper is down: the feed still says 2_000 USD
        _deposit(vulnerable, mallory, 1 ether);
        _borrow(vulnerable, mallory, 1_500e18);
        assertEq(usd.balanceOf(mallory), 1_500e18);

        _deposit(fixedPool, mallory, 1 ether);
        vm.prank(mallory);
        vm.expectRevert(abi.encodeWithSelector(ILend1347.StalePrice.selector, t0, MAX_AGE));
        fixedPool.borrow(1_500e18);
        assertEq(fixedPool.debt(mallory), 0);

        feed.set(1_000e18); // the keeper is back: the market fell to 1_000 USD
        uint256 collateralValue = vulnerable.collateral(mallory) * 1_000e18 / 1e18;
        assertEq(vulnerable.debt(mallory) - collateralValue, 500e18, "bad debt of 500 USD");

        // with a fresh price the same user borrows normally: 75% of 1_000 USD
        _borrow(fixedPool, mallory, 750e18);
        assertEq(usd.balanceOf(mallory), 1_500e18 + 750e18);
        vm.prank(mallory);
        vm.expectRevert(ILend1347.Undercollateralized.selector);
        fixedPool.borrow(1);
    }

    function test_bug4_the_price_may_be_exactly_one_hour_old_and_users_without_debt_can_always_leave() public {
        ILend1347 fixedPool = _deploy(false);
        uint256 t0 = block.timestamp;
        _deposit(fixedPool, alice, 2 ether);
        _deposit(fixedPool, mallory, 1 ether);

        vm.warp(t0 + MAX_AGE); // exactly one hour old: still accepted
        _borrow(fixedPool, alice, 1_000e18);
        assertEq(fixedPool.debt(alice), 1_000e18);

        vm.warp(t0 + MAX_AGE + 1); // one second too old
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(ILend1347.StalePrice.selector, t0, MAX_AGE));
        fixedPool.borrow(1);
        vm.prank(alice);
        vm.expectRevert(abi.encodeWithSelector(ILend1347.StalePrice.selector, t0, MAX_AGE));
        fixedPool.withdrawCollateral(1 ether);

        // mallory has no debt, so her exit needs no price
        vm.prank(mallory);
        fixedPool.withdrawCollateral(1 ether);
        assertEq(mallory.balance, 1 ether);

        // a fresh price unblocks alice again
        feed.set(PRICE);
        vm.prank(alice);
        fixedPool.withdrawCollateral(1 ether);
        assertEq(fixedPool.collateral(alice), 1 ether);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** every bug is a one-place fix, but only a test that replays the attack proves it. (1) `withdrawCollateral` makes its effect (the collateral update) before its interaction (the ETH transfer), the checks-effects-interactions order; the re-entrant `borrow` then finds no collateral and reverts `Undercollateralized()`. A contract-wide `nonReentrant` lock on `withdrawCollateral` and `borrow` would also stop it. (2) The two token calls check the returned boolean and revert `TransferFailed()`; this is what `SafeERC20` does for you, and ignoring the result makes the books claim a payment that never happened. (3) A one-way `_initialized` flag makes `initialize` run once; without it anyone can swap in a feed that prices ETH at any number. (4) `_price()` rejects an `updatedAt` older than `MAX_PRICE_AGE`: a feed that stopped updating is a price the market no longer pays.

**Solidity concepts:**

- A low-level `call{value: ...}("")` forwards all gas and runs the receiver's `receive()`, so it hands control to untrusted code
  ([reentrancy](https://docs.soliditylang.org/en/latest/security-considerations.html#reentrancy)).
- Cross-function reentrancy: the callback does not need to call the same function, any function that reads the stale storage slot is enough.
- EIP-20 lets a token return `false` on failure, so a caller that ignores the return value of `transfer` and `transferFrom` can record a payment that did not happen
  ([EIP-20](https://eips.ethereum.org/EIPS/eip-20), [SafeERC20](https://docs.openzeppelin.com/contracts/5.x/api/token/erc20#SafeERC20)).
- Initialisers replace constructors for proxied contracts and must lock themselves after the first call.
- Oracle answers carry a timestamp; a consumer must bound the age of the answer it accepts.
- Foundry: `vm.warp` moves `block.timestamp`, `vm.deal` sets an ETH balance, `vm.prank` sets `msg.sender` for the next call, and `vm.expectRevert(abi.encodeWithSelector(...))` asserts an exact custom error
  ([expectRevert](https://getfoundry.sh/reference/cheatcodes/expect-revert), [warp](https://getfoundry.sh/reference/cheatcodes/warp)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IERC20Like1347 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

interface IPriceFeed1347 {
    /// USD price of one ETH with 18 decimals, and the timestamp of its last update.
    function latestPrice() external view returns (uint256 price, uint256 updatedAt);
}

interface ILend1347 {
    error AlreadyInitialized();
    error NotOwner(address caller);
    error InsufficientCollateral(uint256 available, uint256 requested);
    error Undercollateralized();
    error RepayExceedsDebt(uint256 owed, uint256 requested);
    error StalePrice(uint256 updatedAt, uint256 maxAge);
    error TransferFailed();

    function owner() external view returns (address);
    function feed() external view returns (IPriceFeed1347);
    function collateral(address user) external view returns (uint256);
    function debt(address user) external view returns (uint256);
    function initialize(address owner_, IERC20Like1347 usd_, IPriceFeed1347 feed_) external;
    function setFeed(IPriceFeed1347 newFeed) external;
    function depositCollateral() external payable;
    function withdrawCollateral(uint256 amount) external;
    function borrow(uint256 amount) external;
    function repay(uint256 amount) external;
}

/// Given: an EIP-20 stablecoin that reports a failed transfer by returning `false` instead of reverting.
contract StableToken1347 is IERC20Like1347 {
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
        return _move(msg.sender, to, amount);
    }

    function transferFrom(address from, address to, uint256 amount) external returns (bool) {
        uint256 allowed = allowance[from][msg.sender];
        if (allowed < amount) return false;
        if (!_move(from, to, amount)) return false;
        allowance[from][msg.sender] = allowed - amount;
        return true;
    }

    function _move(address from, address to, uint256 amount) internal returns (bool) {
        if (balanceOf[from] < amount) return false;
        balanceOf[from] -= amount;
        balanceOf[to] += amount;
        return true;
    }
}

/// Given: a feed whose price is set by hand; every `set` stamps the current block time.
contract PriceFeed1347 is IPriceFeed1347 {
    uint256 public price;
    uint256 public updatedAt;

    constructor(uint256 price_) {
        set(price_);
    }

    function set(uint256 newPrice) public {
        price = newPrice;
        updatedAt = block.timestamp;
    }

    function latestPrice() external view returns (uint256, uint256) {
        return (price, updatedAt);
    }
}

/// Given: an untouched copy of the starter below. The exploit tests attack it to prove that the bugs are real.
contract LendVulnerable1347 is ILend1347 {
    uint256 public constant LTV_BPS = 7_500;
    uint256 public constant MAX_PRICE_AGE = 1 hours;

    address public owner;
    IERC20Like1347 public usd;
    IPriceFeed1347 public feed;
    mapping(address => uint256) public collateral;
    mapping(address => uint256) public debt;

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    function initialize(address owner_, IERC20Like1347 usd_, IPriceFeed1347 feed_) external {
        owner = owner_;
        usd = usd_;
        feed = feed_;
    }

    function setFeed(IPriceFeed1347 newFeed) external onlyOwner {
        feed = newFeed;
    }

    function depositCollateral() external payable {
        collateral[msg.sender] += msg.value;
    }

    function withdrawCollateral(uint256 amount) external {
        uint256 col = collateral[msg.sender];
        if (amount > col) revert InsufficientCollateral(col, amount);
        if (!_isHealthy(col - amount, debt[msg.sender])) revert Undercollateralized();
        (bool ok,) = msg.sender.call{value: amount}("");
        if (!ok) revert TransferFailed();
        collateral[msg.sender] = col - amount;
    }

    function borrow(uint256 amount) external {
        uint256 newDebt = debt[msg.sender] + amount;
        if (!_isHealthy(collateral[msg.sender], newDebt)) revert Undercollateralized();
        debt[msg.sender] = newDebt;
        usd.transfer(msg.sender, amount);
    }

    function repay(uint256 amount) external {
        uint256 owed = debt[msg.sender];
        if (amount > owed) revert RepayExceedsDebt(owed, amount);
        usd.transferFrom(msg.sender, address(this), amount);
        debt[msg.sender] = owed - amount;
    }

    function _isHealthy(uint256 col, uint256 owed) internal view returns (bool) {
        if (owed == 0) return true;
        uint256 value = col * _price() / 1e18;
        return owed * 10_000 <= value * LTV_BPS;
    }

    function _price() internal view returns (uint256 price) {
        (price,) = feed.latestPrice();
    }
}

/// The contract under test: FIX IT. It starts out identical to `LendVulnerable1347`.
contract MiniLend1347 is ILend1347 {
    uint256 public constant LTV_BPS = 7_500;
    uint256 public constant MAX_PRICE_AGE = 1 hours;

    address public owner;
    IERC20Like1347 public usd;
    IPriceFeed1347 public feed;
    mapping(address => uint256) public collateral;
    mapping(address => uint256) public debt;
    bool private _initialized;

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    function initialize(address owner_, IERC20Like1347 usd_, IPriceFeed1347 feed_) external {
        if (_initialized) revert AlreadyInitialized();
        _initialized = true;
        owner = owner_;
        usd = usd_;
        feed = feed_;
    }

    function setFeed(IPriceFeed1347 newFeed) external onlyOwner {
        feed = newFeed;
    }

    function depositCollateral() external payable {
        collateral[msg.sender] += msg.value;
    }

    function withdrawCollateral(uint256 amount) external {
        uint256 col = collateral[msg.sender];
        if (amount > col) revert InsufficientCollateral(col, amount);
        if (!_isHealthy(col - amount, debt[msg.sender])) revert Undercollateralized();
        collateral[msg.sender] = col - amount;
        (bool ok,) = msg.sender.call{value: amount}("");
        if (!ok) revert TransferFailed();
    }

    function borrow(uint256 amount) external {
        uint256 newDebt = debt[msg.sender] + amount;
        if (!_isHealthy(collateral[msg.sender], newDebt)) revert Undercollateralized();
        debt[msg.sender] = newDebt;
        if (!usd.transfer(msg.sender, amount)) revert TransferFailed();
    }

    function repay(uint256 amount) external {
        uint256 owed = debt[msg.sender];
        if (amount > owed) revert RepayExceedsDebt(owed, amount);
        if (!usd.transferFrom(msg.sender, address(this), amount)) revert TransferFailed();
        debt[msg.sender] = owed - amount;
    }

    function _isHealthy(uint256 col, uint256 owed) internal view returns (bool) {
        if (owed == 0) return true;
        uint256 value = col * _price() / 1e18;
        return owed * 10_000 <= value * LTV_BPS;
    }

    function _price() internal view returns (uint256 price) {
        uint256 updatedAt;
        (price, updatedAt) = feed.latestPrice();
        if (block.timestamp - updatedAt > MAX_PRICE_AGE) revert StalePrice(updatedAt, MAX_PRICE_AGE);
    }
}

/// Given: deposits ETH, withdraws all of it and, from `receive()`, tries to borrow against the collateral
/// that is still booked. A reverted re-entrant call is swallowed.
contract ReentrantBorrower1347 {
    ILend1347 public immutable pool;
    uint256 public immutable borrowAmount;
    bool private _entered;

    constructor(ILend1347 pool_, uint256 borrowAmount_) {
        pool = pool_;
        borrowAmount = borrowAmount_;
    }

    function attack() external payable {
        pool.depositCollateral{value: msg.value}();
        pool.withdrawCollateral(msg.value);
    }

    receive() external payable {
        if (_entered) return;
        _entered = true;
        try pool.borrow(borrowAmount) {} catch {}
    }
}
```

Full tested solution: [`solidity/src/solutions/p1347_lending_protocol_mini_audit.sol`](../solidity/src/solutions/p1347_lending_protocol_mini_audit.sol)

</details>
