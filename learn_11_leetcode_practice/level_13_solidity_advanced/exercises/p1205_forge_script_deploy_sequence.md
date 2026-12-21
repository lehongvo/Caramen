# Problem 1205: A `forge script` Deployment with Deterministic Addresses

- **Difficulty:** Medium
- **Topics:** `forge script`, `vm.startBroadcast`, CREATE2 deployments with salts, address prediction, idempotent and resumable scripts, wiring contracts together, ownership hand-over, environment variables
- **Source:** Original · [Foundry: scripting](https://getfoundry.sh/forge/scripting), [Foundry: deploying](https://getfoundry.sh/forge/deploying), [Foundry: computeCreate2Address](https://getfoundry.sh/reference/cheatcodes/compute-create2-address)

## Real-world context

**From job descriptions:** a protocol engineering role at Morpho that asks for "2+ years of smart contract development on contracts securing significant TVL" ([Morpho: Senior Protocol Engineer](https://jobs.ashbyhq.com/morpho/4d0d5b42-caca-47cc-8131-12cccd5691a5)).

A protocol that holds real funds is deployed by a reviewed script, not by hand: the same script runs against a local chain, a testnet and mainnet, its addresses are known before anything is broadcast, and a half-finished run can be repeated safely. Deterministic CREATE2 addresses also let other contracts, front ends and audit reports refer to a deployment before it exists.

## Problem

The system has three contracts (given): `Token1205` (an ERC-20 with an owner and a `minter`), `Router1205` (owner, `vault`) and `Vault1205` (immutable `token`, owner, `router`). Each is constructed with its initial owner, and `Vault1205` also with the token address. After a correct deployment:

- `token.minter() == router`, `router.vault() == vault`, `vault.router() == router`.
- All three contracts are owned by `ADMIN`, an address read from the environment. The deployer key owns nothing any more.

Write the `Deploy1205` script, which has three functions.

`predict(address deployer)` returns the three addresses (`Deployment{token, router, vault}`) without deploying anything. Each contract is created by the standard CREATE2 factory `CREATE2_FACTORY` (`0x4e59b44847b379578588920cA78FbF26c0B4956C`) with the salt constants given in the file. The init code of each contract is its creation code followed by its constructor arguments: the deployer address for `Token1205` and `Router1205`, and `(token, deployer)` for `Vault1205`. The address therefore depends on the salt, the deployer and the contracts' code, and not on any nonce or chain.

`run()` is the entry point of `forge script`. It reads `DEPLOYER_KEY` (a private key, `vm.envUint`) and `ADMIN` (`vm.envAddress`) and returns `deploy(key, admin)`. Scripts are usually split like this so that tests can call `deploy` with explicit arguments instead of changing the process environment.

`deploy(uint256 key, address admin)` does the work:

1. Reverts with `ZeroAdmin()` if `admin` is the zero address, before anything is broadcast.
2. Inside `vm.startBroadcast(key)`, deploys each contract with `new X{salt: ...}(...)` in the order token, router, vault, but **skips a contract that already has code at its predicted address**. The deployer is `vm.addr(key)`.
3. Wires the contracts, each call only if the value is not already set: `token.setMinter(router)`, `router.setVault(vault)`, `vault.setRouter(router)`.
4. Hands ownership of each contract to `admin`, only if `admin` is not the owner yet.
5. Calls `vm.stopBroadcast()` and returns the three addresses.

Running the script a second time must change nothing and must not revert, even though the deployer no longer owns the contracts. If a previous run stopped after deploying only some contracts, the next run must finish the job.

Most tests call `deploy` directly; one sets the two variables with `vm.setEnv` and calls `run()`. The same script works from the command line (it needs the two variables and a funded key on a real network):

```text
DEPLOYER_KEY=0x... ADMIN=0x... forge script src/solutions/p1205_forge_script_deploy_sequence.sol:Deploy1205 --sig 'run()' --rpc-url $RPC_URL --broadcast
```

## Examples

```text
predict(D).token == CREATE2(0x4e59..., TOKEN_SALT, keccak256(creationCode(Token1205) ++ abi.encode(D)))
deploy(key, admin) on a fresh chain  -> three contracts at the predicted addresses, wired, owned by admin
deploy(key, admin) again             -> same addresses, no transaction, no revert
deploy(...) after only the token exists (deployed earlier by hand)
                                     -> router and vault are deployed, everything is wired and handed over
deploy(key, address(0))              -> revert ZeroAdmin()
```

## Constraints

- Use `new X{salt: ...}`, not `vm.etch`, `deployCodeTo` or `CREATE`. Inside `vm.startBroadcast`, Foundry sends a salted `new` through the CREATE2 factory, so the address does not depend on the deployer's nonce.
- Do not hard-code addresses: derive them from `predict`.
- Do not change the given contracts, salts or errors.

## Hints

1. `vm.computeCreate2Address(salt, initCodeHash, deployer)` takes the factory as its third argument; the two-argument overload assumes a different deployer. `bytes.concat(type(Token1205).creationCode, abi.encode(arg))` builds the init code.
2. The constructor of a contract created through the factory sees the factory as `msg.sender`, which is why the owner is a constructor argument.
3. After `transferOwnership` the deployer can no longer call `setMinter`, `setVault` or `setRouter`. Check the current value before each call, and wire before you hand over ownership.

## Starter code

Write your code in [`solidity/src/practice/p1205_forge_script_deploy_sequence.sol`](../solidity/src/practice/p1205_forge_script_deploy_sequence.sol) (replace every `revert("Write your solution here");`, keep the tests unchanged), then run:

```bash
cd solidity
forge test --match-path src/practice/p1205_forge_script_deploy_sequence.sol -vv
```

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Script} from "forge-std/Script.sol";
import {Test} from "forge-std/Test.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {Ownable} from "@openzeppelin/contracts/access/Ownable.sol";

/// ERC-20 that only its `minter` can mint. Given.
contract Token1205 is ERC20, Ownable {
    error NotMinter(address caller);

    address public minter;

    constructor(address owner_) ERC20("Reward", "RWD") Ownable(owner_) {}

    function setMinter(address minter_) external onlyOwner {
        minter = minter_;
    }

    function mint(address to, uint256 amount) external {
        if (msg.sender != minter) revert NotMinter(msg.sender);
        _mint(to, amount);
    }
}

/// Mints through the token and reports to the vault. Given.
contract Router1205 is Ownable {
    error VaultNotSet();

    Vault1205 public vault;

    constructor(address owner_) Ownable(owner_) {}

    function setVault(Vault1205 vault_) external onlyOwner {
        vault = vault_;
    }

    function requestMint(address to, uint256 amount) external {
        if (address(vault) == address(0)) revert VaultNotSet();
        vault.token().mint(to, amount);
        vault.record(amount);
    }
}

/// Counts what the router minted. Given.
contract Vault1205 is Ownable {
    error NotRouter(address caller);

    Token1205 public immutable token;
    address public router;
    uint256 public totalMinted;

    constructor(Token1205 token_, address owner_) Ownable(owner_) {
        token = token_;
    }

    function setRouter(address router_) external onlyOwner {
        router = router_;
    }

    function record(uint256 amount) external {
        if (msg.sender != router) revert NotRouter(msg.sender);
        totalMinted += amount;
    }
}

/// YOU write `predict`, `run` and `deploy`.
contract Deploy1205 is Script {
    struct Deployment {
        Token1205 token;
        Router1205 router;
        Vault1205 vault;
    }

    error ZeroAdmin();

    bytes32 public constant TOKEN_SALT = keccak256("rwd.token.v1");
    bytes32 public constant ROUTER_SALT = keccak256("rwd.router.v1");
    bytes32 public constant VAULT_SALT = keccak256("rwd.vault.v1");

    function predict(address deployer) public pure returns (Deployment memory d) {
        revert("Write your solution here");
    }

    function run() external returns (Deployment memory) {
        revert("Write your solution here");
    }

    function deploy(uint256 key, address admin) public returns (Deployment memory d) {
        revert("Write your solution here");
    }
}
```

## Tests

<details>
<summary>Show the tests used to check your solution</summary>

```solidity
contract DeployScriptTest1205 is Test {
    address internal constant ADMIN = address(0xAD41);
    uint256 internal constant KEY = 0xA11CE;
    address internal constant USER = address(0xBEEF);

    Deploy1205 internal script;
    address internal deployer;

    function setUp() public {
        script = new Deploy1205();
        deployer = vm.addr(KEY);
        vm.deal(deployer, 10 ether);
    }

    function _create2(bytes32 salt, bytes memory initCode) internal pure returns (address) {
        return vm.computeCreate2Address(salt, keccak256(initCode), CREATE2_FACTORY);
    }

    function test_addresses_follow_the_create2_formula_and_predict_matches() public {
        address token = _create2(script.TOKEN_SALT(), bytes.concat(type(Token1205).creationCode, abi.encode(deployer)));
        address router =
            _create2(script.ROUTER_SALT(), bytes.concat(type(Router1205).creationCode, abi.encode(deployer)));
        address vault = _create2(
            script.VAULT_SALT(), bytes.concat(type(Vault1205).creationCode, abi.encode(Token1205(token), deployer))
        );

        Deploy1205.Deployment memory predicted = script.predict(deployer);
        assertEq(address(predicted.token), token, "predicted token");
        assertEq(address(predicted.router), router, "predicted router");
        assertEq(address(predicted.vault), vault, "predicted vault");
        assertEq(token.code.length, 0, "predict must not deploy");

        Deploy1205.Deployment memory d = script.deploy(KEY, ADMIN);
        assertEq(address(d.token), token);
        assertEq(address(d.router), router);
        assertEq(address(d.vault), vault);
        assertGt(token.code.length, 0, "token deployed");
        assertGt(router.code.length, 0, "router deployed");
        assertGt(vault.code.length, 0, "vault deployed");
    }

    function test_the_system_is_wired_and_owned_by_the_admin() public {
        Deploy1205.Deployment memory d = script.deploy(KEY, ADMIN);
        assertEq(d.token.minter(), address(d.router));
        assertEq(address(d.router.vault()), address(d.vault));
        assertEq(d.vault.router(), address(d.router));
        assertEq(address(d.vault.token()), address(d.token));
        assertEq(d.token.owner(), ADMIN);
        assertEq(d.router.owner(), ADMIN);
        assertEq(d.vault.owner(), ADMIN);
    }

    function test_the_wired_system_mints_end_to_end() public {
        Deploy1205.Deployment memory d = script.deploy(KEY, ADMIN);
        d.router.requestMint(USER, 25e18);
        assertEq(d.token.balanceOf(USER), 25e18);
        assertEq(d.vault.totalMinted(), 25e18);
        vm.prank(USER);
        vm.expectRevert(abi.encodeWithSelector(Token1205.NotMinter.selector, USER));
        d.token.mint(USER, 1);
    }

    function test_the_addresses_do_not_depend_on_the_deployer_nonce_or_the_chain() public {
        uint256 snapshot = vm.snapshotState();
        Deploy1205.Deployment memory first = script.deploy(KEY, ADMIN);
        vm.revertToState(snapshot);
        assertEq(address(first.token).code.length, 0, "the snapshot was taken before the first run");

        vm.chainId(10);
        vm.setNonce(deployer, 57);
        Deploy1205.Deployment memory second = script.deploy(KEY, ADMIN);
        assertEq(address(second.token), address(first.token));
        assertEq(address(second.router), address(first.router));
        assertEq(address(second.vault), address(first.vault));
        assertGt(address(second.vault).code.length, 0);
    }

    function test_a_second_run_changes_nothing_and_does_not_revert() public {
        Deploy1205.Deployment memory first = script.deploy(KEY, ADMIN);
        vm.recordLogs();
        uint256 nonceBefore = vm.getNonce(deployer);
        Deploy1205.Deployment memory second = script.deploy(KEY, ADMIN);
        assertEq(address(second.token), address(first.token));
        assertEq(address(second.router), address(first.router));
        assertEq(address(second.vault), address(first.vault));
        assertEq(vm.getRecordedLogs().length, 0, "the second run must not send any transaction");
        assertEq(vm.getNonce(deployer), nonceBefore, "the second run must not use the deployer nonce");
        assertEq(second.token.owner(), ADMIN);
    }

    function test_a_run_after_a_partial_deployment_finishes_the_job() public {
        vm.startBroadcast(KEY);
        Token1205 early = new Token1205{salt: script.TOKEN_SALT()}(deployer);
        early.setMinter(address(0x1234));
        vm.stopBroadcast();
        assertEq(address(early), address(script.predict(deployer).token));

        Deploy1205.Deployment memory d = script.deploy(KEY, ADMIN);
        assertEq(address(d.token), address(early), "the existing token is reused");
        assertEq(d.token.minter(), address(d.router), "the stale minter is replaced");
        assertEq(d.vault.router(), address(d.router));
        assertEq(d.token.owner(), ADMIN);
        assertEq(d.router.owner(), ADMIN);
        assertEq(d.vault.owner(), ADMIN);
        d.router.requestMint(USER, 1);
        assertEq(d.token.balanceOf(USER), 1);
    }

    function test_a_zero_admin_is_rejected_before_anything_is_deployed() public {
        vm.expectRevert(Deploy1205.ZeroAdmin.selector);
        script.deploy(KEY, address(0));
        assertEq(address(script.predict(deployer).token).code.length, 0);

        Deploy1205.Deployment memory d = script.deploy(KEY, ADMIN);
        assertEq(d.token.owner(), ADMIN);
    }

    /// Only this test touches the process environment (`vm.setEnv` is global to the test process).
    function test_run_reads_the_key_and_the_admin_from_the_environment() public {
        vm.setEnv("DEPLOYER_KEY", vm.toString(KEY));
        vm.setEnv("ADMIN", vm.toString(address(0)));
        vm.expectRevert(Deploy1205.ZeroAdmin.selector);
        script.run();

        vm.setEnv("ADMIN", vm.toString(ADMIN));
        Deploy1205.Deployment memory d = script.run();
        assertEq(address(d.token), address(script.predict(deployer).token));
        assertEq(d.token.owner(), ADMIN);
        assertEq(d.vault.router(), address(d.router));
    }
}
```

</details>

## Answer

<details>
<summary>Show the answer</summary>

**Idea:** `predict` is the CREATE2 formula applied to three init-code hashes; because the vault's constructor takes the token address, the token is predicted first. `deploy` derives its addresses from `predict`, so a re-run, a different nonce or a different chain lead to the same addresses. Each step checks the current state first (code at the address, the stored minter, vault or router, the current owner): that is what makes the script idempotent and lets it resume after a partial run. Wiring is done while the deployer is still the owner and ownership moves last, so the final state does not depend on how many runs it took. `ZeroAdmin` is checked before `vm.startBroadcast`, so a bad configuration never produces a transaction. `run()` only translates the environment into arguments, which keeps the tests free of process-wide state.

**Solidity concepts:**

- `new X{salt: s}(args)` creates a contract with CREATE2; the address is `keccak256(0xff ++ factory ++ salt ++ keccak256(initCode))[12:]`
  ([salted creation](https://docs.soliditylang.org/en/latest/control-structures.html#salted-contract-creations-create2)).
- `vm.startBroadcast(key)` and `vm.stopBroadcast()` mark the calls that a script turns into real transactions; `vm.envUint` and `vm.envAddress` read configuration
  ([scripting](https://getfoundry.sh/forge/scripting), [broadcast](https://getfoundry.sh/reference/cheatcodes/broadcast), [env cheatcodes](https://getfoundry.sh/reference/cheatcodes/env-address)).
- `vm.computeCreate2Address` predicts the address without deploying
  ([computeCreate2Address](https://getfoundry.sh/reference/cheatcodes/compute-create2-address)).
- `Ownable.transferOwnership` is immediate in OpenZeppelin's `Ownable`; `Ownable2Step` needs a second transaction from the new owner
  ([Ownable](https://docs.openzeppelin.com/contracts/5.x/api/access#Ownable)).

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.28;

import {Script} from "forge-std/Script.sol";
import {Test} from "forge-std/Test.sol";
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import {Ownable} from "@openzeppelin/contracts/access/Ownable.sol";

/// ERC-20 that only its `minter` can mint. Given.
contract Token1205 is ERC20, Ownable {
    error NotMinter(address caller);

    address public minter;

    constructor(address owner_) ERC20("Reward", "RWD") Ownable(owner_) {}

    function setMinter(address minter_) external onlyOwner {
        minter = minter_;
    }

    function mint(address to, uint256 amount) external {
        if (msg.sender != minter) revert NotMinter(msg.sender);
        _mint(to, amount);
    }
}

/// Mints through the token and reports to the vault. Given.
contract Router1205 is Ownable {
    error VaultNotSet();

    Vault1205 public vault;

    constructor(address owner_) Ownable(owner_) {}

    function setVault(Vault1205 vault_) external onlyOwner {
        vault = vault_;
    }

    function requestMint(address to, uint256 amount) external {
        if (address(vault) == address(0)) revert VaultNotSet();
        vault.token().mint(to, amount);
        vault.record(amount);
    }
}

/// Counts what the router minted. Given.
contract Vault1205 is Ownable {
    error NotRouter(address caller);

    Token1205 public immutable token;
    address public router;
    uint256 public totalMinted;

    constructor(Token1205 token_, address owner_) Ownable(owner_) {
        token = token_;
    }

    function setRouter(address router_) external onlyOwner {
        router = router_;
    }

    function record(uint256 amount) external {
        if (msg.sender != router) revert NotRouter(msg.sender);
        totalMinted += amount;
    }
}

/// YOU write `predict`, `run` and `deploy`.
contract Deploy1205 is Script {
    struct Deployment {
        Token1205 token;
        Router1205 router;
        Vault1205 vault;
    }

    error ZeroAdmin();

    bytes32 public constant TOKEN_SALT = keccak256("rwd.token.v1");
    bytes32 public constant ROUTER_SALT = keccak256("rwd.router.v1");
    bytes32 public constant VAULT_SALT = keccak256("rwd.vault.v1");

    function predict(address deployer) public pure returns (Deployment memory d) {
        d.token = Token1205(
            vm.computeCreate2Address(
                TOKEN_SALT, keccak256(bytes.concat(type(Token1205).creationCode, abi.encode(deployer))), CREATE2_FACTORY
            )
        );
        d.router = Router1205(
            vm.computeCreate2Address(
                ROUTER_SALT,
                keccak256(bytes.concat(type(Router1205).creationCode, abi.encode(deployer))),
                CREATE2_FACTORY
            )
        );
        d.vault = Vault1205(
            vm.computeCreate2Address(
                VAULT_SALT,
                keccak256(bytes.concat(type(Vault1205).creationCode, abi.encode(d.token, deployer))),
                CREATE2_FACTORY
            )
        );
    }

    function run() external returns (Deployment memory) {
        return deploy(vm.envUint("DEPLOYER_KEY"), vm.envAddress("ADMIN"));
    }

    function deploy(uint256 key, address admin) public returns (Deployment memory d) {
        if (admin == address(0)) revert ZeroAdmin();
        address deployer = vm.addr(key);
        d = predict(deployer);

        vm.startBroadcast(key);
        if (address(d.token).code.length == 0) new Token1205{salt: TOKEN_SALT}(deployer);
        if (address(d.router).code.length == 0) new Router1205{salt: ROUTER_SALT}(deployer);
        if (address(d.vault).code.length == 0) new Vault1205{salt: VAULT_SALT}(d.token, deployer);

        if (d.token.minter() != address(d.router)) d.token.setMinter(address(d.router));
        if (address(d.router.vault()) != address(d.vault)) d.router.setVault(d.vault);
        if (d.vault.router() != address(d.router)) d.vault.setRouter(address(d.router));

        if (d.token.owner() != admin) d.token.transferOwnership(admin);
        if (d.router.owner() != admin) d.router.transferOwnership(admin);
        if (d.vault.owner() != admin) d.vault.transferOwnership(admin);
        vm.stopBroadcast();
    }
}
```

Full tested solution: [`solidity/src/solutions/p1205_forge_script_deploy_sequence.sol`](../solidity/src/solutions/p1205_forge_script_deploy_sequence.sol)

</details>
