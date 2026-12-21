// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {ERC20Permit} from "@openzeppelin/contracts/token/ERC20/extensions/ERC20Permit.sol";

/// Given contract for problem 1242: an ERC-20 with EIP-2612 `permit`. Its EIP-712 domain name ("PUSD Permit") is
/// deliberately not its ERC-20 name ("Permit Dollar"): read the domain from the token, do not guess it.
contract PermitToken1242 is ERC20, ERC20Permit {
    constructor(uint256 initialSupply) ERC20("Permit Dollar", "PUSD") ERC20Permit("PUSD Permit") {
        _mint(msg.sender, initialSupply);
    }
}
