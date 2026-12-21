// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

/// Given contract for problem 1248: a price source that can be stale. Its custom error is NOT part of the
/// `Treasury1248` ABI, even though `Treasury1248.settle()` bubbles it up.
contract PriceSource1248 {
    error PriceStale(uint256 updatedAt, uint256 maxAge);

    function latestPrice() external pure returns (uint256) {
        revert PriceStale(1_700_000_000, 3600);
    }
}

/// Given contract for problem 1248: every function fails in a different way, so a client can practise
/// decoding revert data: custom errors with and without arguments, `Error(string)`, `Panic(uint256)`,
/// an empty revert and an error that comes from another contract.
contract Treasury1248 {
    address public immutable owner;
    uint256 public immutable available;
    PriceSource1248 public immutable priceSource;
    uint256[] private _slots;

    error InsufficientBalance(address account, uint256 needed, uint256 available);
    error Unauthorized(address caller);
    error DeadlinePassed(uint256 deadline, uint256 timestamp);
    error Frozen();

    constructor(uint256 available_, PriceSource1248 priceSource_) {
        owner = msg.sender;
        available = available_;
        priceSource = priceSource_;
        _slots.push(7);
    }

    function withdraw(uint256 amount) external view returns (uint256) {
        if (amount > available) revert InsufficientBalance(msg.sender, amount, available);
        return available - amount;
    }

    function ownerAction() external view {
        if (msg.sender != owner) revert Unauthorized(msg.sender);
    }

    function executeBefore(uint256 deadline) external view returns (bool) {
        if (block.timestamp > deadline) revert DeadlinePassed(deadline, block.timestamp);
        return true;
    }

    function freeze() external pure {
        revert Frozen();
    }

    function ownerOnlyText() external view {
        require(msg.sender == owner, "only the owner can do this");
    }

    function add(uint256 a, uint256 b) external pure returns (uint256) {
        return a + b;
    }

    function divide(uint256 a, uint256 b) external pure returns (uint256) {
        return a / b;
    }

    function slot(uint256 index) external view returns (uint256) {
        return _slots[index];
    }

    function brokenInvariant() external pure {
        assert(false);
    }

    function bareRevert() external pure {
        revert();
    }

    function settle() external view returns (uint256) {
        return priceSource.latestPrice();
    }
}
