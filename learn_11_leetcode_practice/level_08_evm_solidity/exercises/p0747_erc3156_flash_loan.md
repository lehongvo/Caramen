# Problem 0747: ERC-3156 Flash Lender and Borrower Callback

- **Difficulty:** Medium
- **Topics:** flash loans, ERC-3156, callbacks into untrusted contracts, `msg.sender` vs initiator checks, fee rounding, custom errors
- **Source:** Original · [EIP-3156: Flash Loans](https://eips.ethereum.org/EIPS/eip-3156), [Solidity: errors](https://docs.soliditylang.org/en/latest/contracts.html#errors), [Foundry: expectRevert](https://getfoundry.sh/reference/cheatcodes/expect-revert)

## Real-world context

**From interviews:** RareSkills publishes a list of 150+ Solidity interview questions graded from Easy to Advanced ([RareSkills: 150+ Solidity interview questions](https://rareskills.io/post/solidity-interview-questions)).

Flash-loan lenders and borrower contracts are among the most common DeFi code to write and to review. An audit of a borrower asks who is allowed to call its callback and who is allowed to start the loan; an audit of a lender asks how much it checks after the callback returns.

## Problem

Implement both sides of the [ERC-3156](https://eips.ethereum.org/EIPS/eip-3156) flow. The token (`MockToken0747`), the profit source (`ProfitVenue0747`), the errors, the constants and the constructors are given.

**`FlashLender0747`** lends one `token` with a fee of `FEE_BPS = 9` basis points (`BPS = 10_000`):

- `maxFlashLoan(address token_) view returns (uint256)`: the lender's token balance when `token_` is the supported token, otherwise 0.
- `flashFee(address token_, uint256 amount) view returns (uint256)`: revert `UnsupportedToken(token_)` for any other token; otherwise `ceil(amount * FEE_BPS / BPS)` (round up so the fee never rounds to a free loan).
- `flashLoan(IERC3156FlashBorrower0747 receiver, address token_, uint256 amount, bytes calldata data) returns (bool)`, in this order: revert `UnsupportedToken(token_)` for another token; revert `ExceedsMaxLoan(amount, maxFlashLoan(token_))` when `amount` is above the lender's balance; compute `fee`; transfer `amount` to `receiver`; call `receiver.onFlashLoan(msg.sender, token_, amount, fee, data)` and revert `InvalidCallback(returned)` unless it returns `CALLBACK_SUCCESS`; finally pull `amount + fee` back with `token.transferFrom(address(receiver), address(this), amount + fee)` (a failing repayment reverts with the token's own error). Return `true`.

**`ArbBorrower0747`** is a borrower that earns a small spread at `venue` (see `ProfitVenue0747.trade`). Complete `onFlashLoan(address initiator, address token_, uint256 amount, uint256 fee, bytes calldata data) returns (bytes32)`, in this order:

1. revert `UntrustedLender(msg.sender)` unless `msg.sender == address(lender)`;
2. revert `UntrustedInitiator(initiator)` unless `initiator == address(this)`;
3. approve `venue` for `amount` on the loaned token and call `venue.trade(amount)`;
4. approve the lender for `amount + fee`;
5. return `CALLBACK_SUCCESS`.

`run(uint256 amount)` (given) starts a loan for the borrower itself.

## Examples

```text
lender balance 1_000_000e18, FEE_BPS = 9
flashFee(10_000)       -> 9          flashFee(1) -> 1 (rounded up)
flashFee(100_000e18)   -> 90e18
maxFlashLoan(token)    -> 1_000_000e18       maxFlashLoan(otherToken) -> 0
flashLoan(..., 1_000_001e18, ...) -> revert ExceedsMaxLoan(1_000_001e18, 1_000_000e18)

venue pays 20 bps more than it receives; ArbBorrower0747.run(100_000e18):
  loan 100_000e18, fee 90e18, venue returns 100_200e18, repay 100_090e18
  borrower keeps 110e18, lender gained exactly 90e18
someone else calls lender.flashLoan(arbBorrower, ...) -> revert UntrustedInitiator(thatSomeone)
callback returns 0x...01 instead of CALLBACK_SUCCESS   -> revert InvalidCallback(0x...01)
```

## Constraints

- Amounts in the tests stay below 2^96, so `amount * FEE_BPS` cannot overflow.
- The lender supports a single token; `data` is opaque and passed through unchanged.

## Hints

1. The lender does not trust the borrower to repay: it pulls the repayment with `transferFrom`, so the borrower has to approve it first.
2. `ceil(a / b)` is `(a + b - 1) / b` for integers.
3. A callback can be reached by anyone: authenticate the caller (`msg.sender`) and the party that started the loan (`initiator`), or strangers can make the borrower pay fees.

## Starter code

Write your code in [`solidity/src/practice/p0747_erc3156_flash_loan.sol`](../solidity/src/practice/p0747_erc3156_flash_loan.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p0747_erc3156_flash_loan.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IToken0747 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function approve(address spender, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

interface IERC3156FlashBorrower0747 {
    function onFlashLoan(address initiator, address token, uint256 amount, uint256 fee, bytes calldata data)
        external
        returns (bytes32);
}

interface IERC3156FlashLender0747 {
    function maxFlashLoan(address token) external view returns (uint256);
    function flashFee(address token, uint256 amount) external view returns (uint256);
    function flashLoan(IERC3156FlashBorrower0747 receiver, address token, uint256 amount, bytes calldata data)
        external
        returns (bool);
}

/// Minimal ERC-20. Given.
contract MockToken0747 is IToken0747 {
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

/// Takes `amountIn` and pays back `amountIn * (BPS + gainBps) / BPS`: a stand-in for an arbitrage opportunity. Given.
contract ProfitVenue0747 {
    uint256 public constant BPS = 10_000;
    IToken0747 public immutable token;
    uint256 public immutable gainBps;

    constructor(IToken0747 token_, uint256 gainBps_) {
        token = token_;
        gainBps = gainBps_;
    }

    function trade(uint256 amountIn) external returns (uint256 amountOut) {
        amountOut = amountIn * (BPS + gainBps) / BPS;
        token.transferFrom(msg.sender, address(this), amountIn);
        token.transfer(msg.sender, amountOut);
    }
}

contract FlashLender0747 is IERC3156FlashLender0747 {
    error UnsupportedToken(address token);
    error ExceedsMaxLoan(uint256 amount, uint256 max);
    error InvalidCallback(bytes32 returned);

    bytes32 public constant CALLBACK_SUCCESS = keccak256("ERC3156FlashBorrower.onFlashLoan");
    uint256 public constant FEE_BPS = 9;
    uint256 public constant BPS = 10_000;

    IToken0747 public immutable token;

    constructor(IToken0747 token_) {
        token = token_;
    }

    function maxFlashLoan(address token_) public view returns (uint256) {
        revert("Write your solution here");
    }

    function flashFee(address token_, uint256 amount) public view returns (uint256) {
        revert("Write your solution here");
    }

    function flashLoan(IERC3156FlashBorrower0747 receiver, address token_, uint256 amount, bytes calldata data)
        external
        returns (bool)
    {
        revert("Write your solution here");
    }
}

contract ArbBorrower0747 is IERC3156FlashBorrower0747 {
    error UntrustedLender(address caller);
    error UntrustedInitiator(address initiator);

    bytes32 public constant CALLBACK_SUCCESS = keccak256("ERC3156FlashBorrower.onFlashLoan");

    IERC3156FlashLender0747 public immutable lender;
    ProfitVenue0747 public immutable venue;
    IToken0747 public immutable token;

    constructor(IERC3156FlashLender0747 lender_, ProfitVenue0747 venue_, IToken0747 token_) {
        lender = lender_;
        venue = venue_;
        token = token_;
    }

    function run(uint256 amount) external {
        lender.flashLoan(this, address(token), amount, "");
    }

    function onFlashLoan(address initiator, address token_, uint256 amount, uint256 fee, bytes calldata)
        external
        returns (bytes32)
    {
        revert("Write your solution here");
    }
}

/// Test double: records what the lender passed and can misbehave on purpose. Given.
contract ScriptedBorrower0747 is IERC3156FlashBorrower0747 {
    bytes32 public returnValue = keccak256("ERC3156FlashBorrower.onFlashLoan");
    bool public approveRepayment = true;

    address public lastInitiator;
    address public lastToken;
    uint256 public lastAmount;
    uint256 public lastFee;
    bytes public lastData;
    uint256 public balanceDuringLoan;

    function configure(bool approveRepayment_, bytes32 returnValue_) external {
        approveRepayment = approveRepayment_;
        returnValue = returnValue_;
    }

    function onFlashLoan(address initiator, address token, uint256 amount, uint256 fee, bytes calldata data)
        external
        returns (bytes32)
    {
        lastInitiator = initiator;
        lastToken = token;
        lastAmount = amount;
        lastFee = fee;
        lastData = data;
        balanceDuringLoan = IToken0747(token).balanceOf(address(this));
        if (approveRepayment) IToken0747(token).approve(msg.sender, amount + fee);
        return returnValue;
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract FlashLoanTest0747 is Test {
    MockToken0747 internal token;
    MockToken0747 internal otherToken;
    FlashLender0747 internal lender;
    ProfitVenue0747 internal venue;
    ArbBorrower0747 internal arb;
    ScriptedBorrower0747 internal scripted;

    address internal attacker = address(0xA77AC4);

    uint256 internal constant POOL = 1_000_000e18;
    bytes32 internal constant MAGIC = 0x439148f0bbc682ca079e46d6e2c2f0c1e3b820f1a291b069d8882abf8cf18dd9;

    function setUp() public {
        token = new MockToken0747();
        otherToken = new MockToken0747();
        lender = new FlashLender0747(token);
        token.mint(address(lender), POOL);

        venue = new ProfitVenue0747(token, 20); // pays 0.20% more than it receives
        token.mint(address(venue), 10_000e18);
        arb = new ArbBorrower0747(lender, venue, token);
        scripted = new ScriptedBorrower0747();
    }

    function test_fee_rounds_up_and_only_the_supported_token_has_one() public {
        assertEq(lender.flashFee(address(token), 10_000), 9);
        assertEq(lender.flashFee(address(token), 1), 1);
        assertEq(lender.flashFee(address(token), 100_000e18), 90e18);
        assertEq(lender.flashFee(address(token), 0), 0);

        vm.expectRevert(abi.encodeWithSelector(FlashLender0747.UnsupportedToken.selector, address(otherToken)));
        lender.flashFee(address(otherToken), 1);
    }

    function test_max_flash_loan_is_the_lender_balance_of_the_supported_token() public view {
        assertEq(lender.maxFlashLoan(address(token)), POOL);
        assertEq(lender.maxFlashLoan(address(otherToken)), 0);
    }

    function test_loan_hands_over_funds_passes_arguments_and_collects_the_fee() public {
        uint256 amount = 100_000e18;
        uint256 fee = 90e18;
        token.mint(address(scripted), fee);

        bool ok = lender.flashLoan(scripted, address(token), amount, hex"c0ffee");

        assertTrue(ok);
        assertEq(scripted.lastInitiator(), address(this));
        assertEq(scripted.lastToken(), address(token));
        assertEq(scripted.lastAmount(), amount);
        assertEq(scripted.lastFee(), fee);
        assertEq(scripted.lastData(), hex"c0ffee");
        assertEq(scripted.balanceDuringLoan(), amount + fee);
        assertEq(token.balanceOf(address(lender)), POOL + fee);
        assertEq(token.balanceOf(address(scripted)), 0);
        assertEq(lender.CALLBACK_SUCCESS(), MAGIC);
    }

    function test_loan_above_the_balance_or_of_another_token_reverts() public {
        vm.expectRevert(abi.encodeWithSelector(FlashLender0747.ExceedsMaxLoan.selector, POOL + 1e18, POOL));
        lender.flashLoan(scripted, address(token), POOL + 1e18, "");

        vm.expectRevert(abi.encodeWithSelector(FlashLender0747.UnsupportedToken.selector, address(otherToken)));
        lender.flashLoan(scripted, address(otherToken), 1, "");
    }

    function test_wrong_callback_value_reverts() public {
        token.mint(address(scripted), 1_000e18);
        scripted.configure(true, bytes32(uint256(1)));
        vm.expectRevert(abi.encodeWithSelector(FlashLender0747.InvalidCallback.selector, bytes32(uint256(1))));
        lender.flashLoan(scripted, address(token), 1_000e18, "");
    }

    function test_repayment_needs_an_allowance_and_enough_balance() public {
        uint256 amount = 100_000e18;
        uint256 fee = 90e18;

        // Funded but never approved the lender.
        token.mint(address(scripted), fee);
        scripted.configure(false, MAGIC);
        vm.expectRevert(
            abi.encodeWithSelector(MockToken0747.InsufficientAllowance.selector, address(lender), 0, amount + fee)
        );
        lender.flashLoan(scripted, address(token), amount, "");

        // Approved the lender but cannot pay the fee on top of the principal.
        ScriptedBorrower0747 broke = new ScriptedBorrower0747();
        vm.expectRevert(
            abi.encodeWithSelector(MockToken0747.InsufficientBalance.selector, address(broke), amount, amount + fee)
        );
        lender.flashLoan(broke, address(token), amount, "");
        assertEq(token.balanceOf(address(lender)), POOL);
    }

    function test_arbitrage_borrower_repays_and_keeps_the_spread() public {
        arb.run(100_000e18);

        assertEq(token.balanceOf(address(arb)), 110e18);
        assertEq(token.balanceOf(address(lender)), POOL + 90e18);
        assertEq(token.balanceOf(address(venue)), 10_000e18 - 200e18);
    }

    function test_borrower_refuses_a_loan_started_by_someone_else() public {
        vm.expectRevert(abi.encodeWithSelector(ArbBorrower0747.UntrustedInitiator.selector, attacker));
        vm.prank(attacker);
        lender.flashLoan(arb, address(token), 100_000e18, "");
        assertEq(token.balanceOf(address(lender)), POOL);
    }

    function test_borrower_refuses_direct_calls_to_its_callback() public {
        vm.expectRevert(abi.encodeWithSelector(ArbBorrower0747.UntrustedLender.selector, attacker));
        vm.prank(attacker);
        arb.onFlashLoan(address(arb), address(token), 1, 0, "");
    }

    function testFuzz_lender_gains_exactly_the_rounded_up_fee(uint96 rawAmount) public {
        uint256 amount = bound(rawAmount, 0, POOL);
        uint256 expectedFee = (amount * 9 + 9_999) / 10_000;
        token.mint(address(scripted), expectedFee);

        lender.flashLoan(scripted, address(token), amount, "");

        assertEq(scripted.lastFee(), expectedFee);
        assertEq(token.balanceOf(address(lender)), POOL + expectedFee);
        assertEq(token.balanceOf(address(scripted)), 0);
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** the lender sends the funds, hands control to the borrower, and afterwards takes back `amount + fee` itself. Because the lender pulls, a borrower that has not approved the repayment, or cannot afford it, reverts the whole transaction and the loan never happened. The borrower's callback is a public function, so it must check that the lender is the caller and that the borrower itself started the loan; otherwise anyone could force it into a loan whose fee it pays.

**Solidity concepts:**

- Interfaces describe the callback both sides agree on
  ([interfaces](https://docs.soliditylang.org/en/latest/contracts.html#interfaces)).
- Calls to untrusted contracts hand over control; do all checks that only depend on lender state before the call and verify the result after it
  ([security considerations](https://docs.soliditylang.org/en/latest/security-considerations.html)).
- The magic return value `keccak256("ERC3156FlashBorrower.onFlashLoan")` proves the receiver implements the interface
  ([EIP-3156](https://eips.ethereum.org/EIPS/eip-3156)).
- Custom errors bubble up from nested calls unchanged, so tests can assert them exactly
  ([errors](https://docs.soliditylang.org/en/latest/contracts.html#errors)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Test} from "forge-std/Test.sol";

interface IToken0747 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function approve(address spender, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

interface IERC3156FlashBorrower0747 {
    function onFlashLoan(address initiator, address token, uint256 amount, uint256 fee, bytes calldata data)
        external
        returns (bytes32);
}

interface IERC3156FlashLender0747 {
    function maxFlashLoan(address token) external view returns (uint256);
    function flashFee(address token, uint256 amount) external view returns (uint256);
    function flashLoan(IERC3156FlashBorrower0747 receiver, address token, uint256 amount, bytes calldata data)
        external
        returns (bool);
}

/// Minimal ERC-20. Given.
contract MockToken0747 is IToken0747 {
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

/// Takes `amountIn` and pays back `amountIn * (BPS + gainBps) / BPS`: a stand-in for an arbitrage opportunity. Given.
contract ProfitVenue0747 {
    uint256 public constant BPS = 10_000;
    IToken0747 public immutable token;
    uint256 public immutable gainBps;

    constructor(IToken0747 token_, uint256 gainBps_) {
        token = token_;
        gainBps = gainBps_;
    }

    function trade(uint256 amountIn) external returns (uint256 amountOut) {
        amountOut = amountIn * (BPS + gainBps) / BPS;
        token.transferFrom(msg.sender, address(this), amountIn);
        token.transfer(msg.sender, amountOut);
    }
}

contract FlashLender0747 is IERC3156FlashLender0747 {
    error UnsupportedToken(address token);
    error ExceedsMaxLoan(uint256 amount, uint256 max);
    error InvalidCallback(bytes32 returned);

    bytes32 public constant CALLBACK_SUCCESS = keccak256("ERC3156FlashBorrower.onFlashLoan");
    uint256 public constant FEE_BPS = 9;
    uint256 public constant BPS = 10_000;

    IToken0747 public immutable token;

    constructor(IToken0747 token_) {
        token = token_;
    }

    function maxFlashLoan(address token_) public view returns (uint256) {
        return token_ == address(token) ? token.balanceOf(address(this)) : 0;
    }

    function flashFee(address token_, uint256 amount) public view returns (uint256) {
        if (token_ != address(token)) revert UnsupportedToken(token_);
        return (amount * FEE_BPS + BPS - 1) / BPS;
    }

    function flashLoan(IERC3156FlashBorrower0747 receiver, address token_, uint256 amount, bytes calldata data)
        external
        returns (bool)
    {
        if (token_ != address(token)) revert UnsupportedToken(token_);
        uint256 max = maxFlashLoan(token_);
        if (amount > max) revert ExceedsMaxLoan(amount, max);
        uint256 fee = flashFee(token_, amount);

        token.transfer(address(receiver), amount);
        bytes32 returned = receiver.onFlashLoan(msg.sender, token_, amount, fee, data);
        if (returned != CALLBACK_SUCCESS) revert InvalidCallback(returned);

        token.transferFrom(address(receiver), address(this), amount + fee);
        return true;
    }
}

contract ArbBorrower0747 is IERC3156FlashBorrower0747 {
    error UntrustedLender(address caller);
    error UntrustedInitiator(address initiator);

    bytes32 public constant CALLBACK_SUCCESS = keccak256("ERC3156FlashBorrower.onFlashLoan");

    IERC3156FlashLender0747 public immutable lender;
    ProfitVenue0747 public immutable venue;
    IToken0747 public immutable token;

    constructor(IERC3156FlashLender0747 lender_, ProfitVenue0747 venue_, IToken0747 token_) {
        lender = lender_;
        venue = venue_;
        token = token_;
    }

    function run(uint256 amount) external {
        lender.flashLoan(this, address(token), amount, "");
    }

    function onFlashLoan(address initiator, address token_, uint256 amount, uint256 fee, bytes calldata)
        external
        returns (bytes32)
    {
        if (msg.sender != address(lender)) revert UntrustedLender(msg.sender);
        if (initiator != address(this)) revert UntrustedInitiator(initiator);

        IToken0747(token_).approve(address(venue), amount);
        venue.trade(amount);
        IToken0747(token_).approve(msg.sender, amount + fee);
        return CALLBACK_SUCCESS;
    }
}

/// Test double: records what the lender passed and can misbehave on purpose. Given.
contract ScriptedBorrower0747 is IERC3156FlashBorrower0747 {
    bytes32 public returnValue = keccak256("ERC3156FlashBorrower.onFlashLoan");
    bool public approveRepayment = true;

    address public lastInitiator;
    address public lastToken;
    uint256 public lastAmount;
    uint256 public lastFee;
    bytes public lastData;
    uint256 public balanceDuringLoan;

    function configure(bool approveRepayment_, bytes32 returnValue_) external {
        approveRepayment = approveRepayment_;
        returnValue = returnValue_;
    }

    function onFlashLoan(address initiator, address token, uint256 amount, uint256 fee, bytes calldata data)
        external
        returns (bytes32)
    {
        lastInitiator = initiator;
        lastToken = token;
        lastAmount = amount;
        lastFee = fee;
        lastData = data;
        balanceDuringLoan = IToken0747(token).balanceOf(address(this));
        if (approveRepayment) IToken0747(token).approve(msg.sender, amount + fee);
        return returnValue;
    }
}
```

Full tested solution: [`solidity/src/solutions/p0747_erc3156_flash_loan.sol`](../solidity/src/solutions/p0747_erc3156_flash_loan.sol)

</details>
