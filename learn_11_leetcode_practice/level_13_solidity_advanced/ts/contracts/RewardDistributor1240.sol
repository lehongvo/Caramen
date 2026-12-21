// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {RewardToken1240} from "./RewardToken1240.sol";

/// Given contract for problem 1240: every address can claim `rewardPerClaim` tokens once. It can only pay out
/// after the token's owner has made it the token's minter.
contract RewardDistributor1240 {
    error AlreadyClaimed(address account);

    event Claimed(address indexed account, uint256 amount);

    RewardToken1240 public immutable token;
    uint256 public immutable rewardPerClaim;
    mapping(address account => bool done) public claimed;

    constructor(RewardToken1240 token_, uint256 rewardPerClaim_) {
        token = token_;
        rewardPerClaim = rewardPerClaim_;
    }

    function claim() external {
        if (claimed[msg.sender]) revert AlreadyClaimed(msg.sender);
        claimed[msg.sender] = true;
        token.mint(msg.sender, rewardPerClaim);
        emit Claimed(msg.sender, rewardPerClaim);
    }
}
