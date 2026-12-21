// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC1967Proxy} from "@openzeppelin/contracts/proxy/ERC1967/ERC1967Proxy.sol";

/// Given contract for problem 1241: OpenZeppelin's ERC-1967 proxy under a local name, so Hardhat builds its artifact.
contract LedgerProxy1241 is ERC1967Proxy {
    constructor(address implementation, bytes memory data) ERC1967Proxy(implementation, data) {}
}
