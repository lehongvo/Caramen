// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";

/// Given contract for problem 1244: an ERC-20 that mints the whole supply to `holder`.
contract CreditToken1244 is ERC20 {
    constructor(address holder, uint256 initialSupply) ERC20("Credit Token", "CRD") {
        _mint(holder, initialSupply);
    }
}
