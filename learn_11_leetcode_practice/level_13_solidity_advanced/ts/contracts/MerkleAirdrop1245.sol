// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";
import {MerkleProof} from "@openzeppelin/contracts/utils/cryptography/MerkleProof.sol";

/// Given contract for problem 1245: an ERC-20 whose deployer receives the whole supply.
contract AirdropToken1245 is ERC20 {
    constructor(uint256 initialSupply) ERC20("Airdrop Token", "DROP") {
        _mint(msg.sender, initialSupply);
    }
}

/// Given contract for problem 1245: a Merkle airdrop in the style of Uniswap's MerkleDistributor.
/// Leaf = keccak256(bytes.concat(keccak256(abi.encode(index, account, amount)))).
/// Inner nodes are hashed with sorted pairs (OpenZeppelin MerkleProof).
contract MerkleAirdrop1245 {
    using SafeERC20 for IERC20;

    IERC20 public immutable token;
    bytes32 public immutable merkleRoot;
    mapping(uint256 wordIndex => uint256 bits) private _claimedBitMap;

    event Claimed(uint256 indexed index, address indexed account, uint256 amount);

    error AlreadyClaimed(uint256 index);
    error InvalidProof();

    constructor(IERC20 token_, bytes32 merkleRoot_) {
        token = token_;
        merkleRoot = merkleRoot_;
    }

    function isClaimed(uint256 index) public view returns (bool) {
        return _claimedBitMap[index / 256] & (1 << (index % 256)) != 0;
    }

    /// Anyone may submit the claim; the tokens always go to `account`.
    function claim(uint256 index, address account, uint256 amount, bytes32[] calldata proof) external {
        if (isClaimed(index)) revert AlreadyClaimed(index);
        bytes32 leaf = keccak256(bytes.concat(keccak256(abi.encode(index, account, amount))));
        if (!MerkleProof.verifyCalldata(proof, merkleRoot, leaf)) revert InvalidProof();
        _claimedBitMap[index / 256] |= 1 << (index % 256);
        token.safeTransfer(account, amount);
        emit Claimed(index, account, amount);
    }
}
