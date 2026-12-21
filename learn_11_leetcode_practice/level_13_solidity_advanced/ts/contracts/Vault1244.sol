// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";

/// Given contract for problem 1244: a vault that pulls tokens from the caller with `transferFrom`, so the caller
/// must approve it first.
contract Vault1244 {
    event Deposited(address indexed account, uint256 amount);

    IERC20 public immutable token;
    mapping(address account => uint256 amount) public balanceOf;

    constructor(IERC20 token_) {
        token = token_;
    }

    function deposit(uint256 amount) external {
        balanceOf[msg.sender] += amount;
        require(token.transferFrom(msg.sender, address(this), amount), "transferFrom failed");
        emit Deposited(msg.sender, amount);
    }
}
