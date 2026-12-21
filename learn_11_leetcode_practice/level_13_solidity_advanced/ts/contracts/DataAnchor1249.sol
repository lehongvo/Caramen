// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

/// Given contract for problem 1249: posts a blob of data as calldata and logs its digest, the way rollup
/// style apps anchor data on an L2. The cost of such a transaction is dominated by its L1 data fee.
contract DataAnchor1249 {
    event Posted(address indexed sender, bytes32 indexed digest, uint256 size);

    function post(bytes calldata data) external {
        emit Posted(msg.sender, keccak256(data), data.length);
    }
}
