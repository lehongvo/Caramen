// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";

/// Given contract for problem 1243: a plain ERC-20 (no permit support) whose deployer receives the whole supply.
/// Deploy it once per token with its own name and symbol.
contract Coin1243 is ERC20 {
    constructor(string memory name_, string memory symbol_, uint256 initialSupply) ERC20(name_, symbol_) {
        _mint(msg.sender, initialSupply);
    }
}
