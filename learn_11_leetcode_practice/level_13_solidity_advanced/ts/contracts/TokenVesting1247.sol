// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {VestingWallet} from "@openzeppelin/contracts/finance/VestingWallet.sol";
import {VestingWalletCliff} from "@openzeppelin/contracts/finance/VestingWalletCliff.sol";

/// Given contract for problem 1247: an ERC-20 whose deployer receives the whole supply.
contract VestingToken1247 is ERC20 {
    constructor(uint256 initialSupply) ERC20("Team Token", "TEAM") {
        _mint(msg.sender, initialSupply);
    }
}

/// Given contract for problem 1247: OpenZeppelin's linear vesting with a cliff. The schedule starts at
/// `startTimestamp`, runs for `durationSeconds`, and nothing is releasable before `startTimestamp + cliffSeconds`.
/// The beneficiary owns the wallet; anyone can call `release(token)`, which pays the beneficiary.
contract TokenVesting1247 is VestingWalletCliff {
    constructor(address beneficiary, uint64 startTimestamp, uint64 durationSeconds, uint64 cliffSeconds)
        VestingWallet(beneficiary, startTimestamp, durationSeconds)
        VestingWalletCliff(cliffSeconds)
    {}
}
