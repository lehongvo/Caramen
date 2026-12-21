// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {LedgerV1_1241} from "./LedgerV1_1241.sol";

/// Given contract for problem 1241: version 2 appends one storage variable (`creditCap`) after the V1 layout,
/// adds `debit` and a cap that `_credit` enforces, and sets the cap in `initializeV2` (a `reinitializer(2)` that runs inside the upgrade call).
contract LedgerV2_1241 is LedgerV1_1241 {
    error CapExceeded(uint256 totalAfter, uint256 cap);
    error InsufficientCredit(address account, uint256 available, uint256 requested);

    event Debited(address indexed account, uint256 amount);

    uint256 public creditCap;

    function initializeV2(uint256 cap) external reinitializer(2) onlyOwner {
        creditCap = cap;
    }

    function version() public pure override returns (uint256) {
        return 2;
    }

    function _credit(address account, uint256 amount) internal override {
        uint256 totalAfter = totalCredits + amount;
        if (creditCap != 0 && totalAfter > creditCap) revert CapExceeded(totalAfter, creditCap);
        super._credit(account, amount);
    }

    function debit(address account, uint256 amount) external onlyOwner {
        uint256 available = credits[account];
        if (amount > available) revert InsufficientCredit(account, available, amount);
        credits[account] = available - amount;
        totalCredits -= amount;
        emit Debited(account, amount);
    }
}
