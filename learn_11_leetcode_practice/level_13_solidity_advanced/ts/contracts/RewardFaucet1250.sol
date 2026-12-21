// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {Ownable} from "@openzeppelin/contracts/access/Ownable.sol";

/// Given contract for problem 1250: an ERC-20 that only its `minter` can mint. The owner chooses the minter.
contract RewardToken1250 is ERC20, Ownable {
    address public minter;

    event MinterSet(address indexed minter);

    error NotMinter(address caller);

    constructor(address owner_) ERC20("Reward Token", "RWD") Ownable(owner_) {}

    function setMinter(address minter_) external onlyOwner {
        minter = minter_;
        emit MinterSet(minter_);
    }

    function mint(address to, uint256 amount) external {
        if (msg.sender != minter) revert NotMinter(msg.sender);
        _mint(to, amount);
    }
}

/// Given contract for problem 1250: hands out `dripAmount` reward tokens per call. It only works after the
/// token owner has made it the token's minter.
contract Faucet1250 {
    RewardToken1250 public immutable token;
    uint256 public immutable dripAmount;

    constructor(RewardToken1250 token_, uint256 dripAmount_) {
        token = token_;
        dripAmount = dripAmount_;
    }

    function drip() external {
        token.mint(msg.sender, dripAmount);
    }
}
