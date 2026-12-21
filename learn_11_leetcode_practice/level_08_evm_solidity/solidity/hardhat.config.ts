import hardhatToolboxViem from "@nomicfoundation/hardhat-toolbox-viem";
import { defineConfig } from "hardhat/config";

// Hardhat 3 runs the same Solidity tests as Foundry:
//   npx hardhat test solidity                     -> your files in src/practice
//   VARIANT=solutions npx hardhat test solidity   -> the reference solutions
const variant = process.env.VARIANT === "solutions" ? "solutions" : "practice";

export default defineConfig({
  plugins: [hardhatToolboxViem],
  paths: { sources: "./hardhat", tests: { solidity: `./src/${variant}` } },
  solidity: { version: "0.8.33" },
});
