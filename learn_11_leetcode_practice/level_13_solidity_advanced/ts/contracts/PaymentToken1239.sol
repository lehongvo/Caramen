// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";

/// Given contract for problem 1239: a plain ERC-20 whose deployer receives the whole supply.
contract PaymentToken1239 is ERC20 {
    constructor(uint256 initialSupply) ERC20("Payment Token", "PAY") {
        _mint(msg.sender, initialSupply);
    }
}
