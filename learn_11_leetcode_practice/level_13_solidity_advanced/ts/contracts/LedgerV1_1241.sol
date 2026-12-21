// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Initializable} from "@openzeppelin/contracts/proxy/utils/Initializable.sol";
import {UUPSUpgradeable} from "@openzeppelin/contracts/proxy/utils/UUPSUpgradeable.sol";

/// Given contract for problem 1241: version 1 of a credit ledger behind a UUPS proxy.
/// The owner is a plain storage variable set by `initialize`; the implementation itself can never be initialised.
contract LedgerV1_1241 is Initializable, UUPSUpgradeable {
    error NotOwner(address caller);

    event Credited(address indexed account, uint256 amount);

    address public owner;
    mapping(address account => uint256 amount) public credits;
    uint256 public totalCredits;

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner(msg.sender);
        _;
    }

    constructor() {
        _disableInitializers();
    }

    function initialize(address owner_) external initializer {
        owner = owner_;
    }

    function version() public pure virtual returns (uint256) {
        return 1;
    }

    function credit(address account, uint256 amount) external onlyOwner {
        _credit(account, amount);
    }

    function _credit(address account, uint256 amount) internal virtual {
        credits[account] += amount;
        totalCredits += amount;
        emit Credited(account, amount);
    }

    function _authorizeUpgrade(address) internal override onlyOwner {}
}
