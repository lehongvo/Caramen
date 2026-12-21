import hardhatToolboxViem from "@nomicfoundation/hardhat-toolbox-viem";
import { defineConfig } from "hardhat/config";

// The contracts the TypeScript problems deploy live in contracts/ (given code, not problems).
// Run `npx hardhat build` once, then run a problem's tests with `node --test src/practice/<file>.ts`.
export default defineConfig({
  plugins: [hardhatToolboxViem],
  paths: { sources: "./contracts" },
  solidity: { version: "0.8.33" },
});
