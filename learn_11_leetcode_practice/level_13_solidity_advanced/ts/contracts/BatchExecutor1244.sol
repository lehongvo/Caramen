// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

/// Given contract for problem 1244: the code an EOA delegates to with EIP-7702. When an account whose code is
/// `0xef0100 || address(this)` is called, this code runs with the account's own storage and balance, so
/// `address(this)` is the EOA. `execute` runs a list of calls and only accepts a call that the EOA made itself.
contract BatchExecutor1244 {
    struct Call {
        address to;
        uint256 value;
        bytes data;
    }

    error NotSelf(address caller);
    error CallFailed(uint256 index, bytes returnData);

    event BatchExecuted(address indexed account, uint256 calls);

    function execute(Call[] calldata calls) external payable {
        if (msg.sender != address(this)) revert NotSelf(msg.sender);
        for (uint256 i = 0; i < calls.length; ++i) {
            (bool ok, bytes memory ret) = calls[i].to.call{value: calls[i].value}(calls[i].data);
            if (!ok) revert CallFailed(i, ret);
        }
        emit BatchExecuted(address(this), calls.length);
    }
}
