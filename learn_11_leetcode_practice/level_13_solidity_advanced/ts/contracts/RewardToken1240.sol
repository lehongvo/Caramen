// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {Ownable} from "@openzeppelin/contracts/access/Ownable.sol";

/// Given contract for problem 1240: an ERC-20 whose owner appoints one minter. The deployer is the first owner
/// and receives `initialSupply`.
contract RewardToken1240 is ERC20, Ownable {
    error NotMinter(address caller);

    address public minter;

    constructor(uint256 initialSupply) ERC20("Reward Token", "RWD") Ownable(msg.sender) {
        _mint(msg.sender, initialSupply);
    }

    function setMinter(address newMinter) external onlyOwner {
        minter = newMinter;
    }

    function mint(address to, uint256 amount) external {
        if (msg.sender != minter) revert NotMinter(msg.sender);
        _mint(to, amount);
    }
}
