/**
 * Local bootstrap helper.
 *
 * After `anchor build` and `anchor test` (or a running validator + deployed program):
 *   yarn ts-node scripts/bootstrap.ts
 *
 * Prints PDAs and suggested pool parameters. It does not send transactions.
 */
import { PublicKey } from "@solana/web3.js";
import { poolPda, protocolPda, vaultPda } from "../sdk/src";

const programId = new PublicKey(
  process.env.INSURANCE_PROGRAM_ID ?? "Demo1nsurance111111111111111111111111111111",
);

const [protocol] = protocolPda(programId);
const [pool0] = poolPda(programId, 0);
const [vault0] = vaultPda(programId, pool0);

console.log("Solana DeFi Insurance Protocol bootstrap");
console.log("program     ", programId.toBase58());
console.log("protocol    ", protocol.toBase58());
console.log("pool 0      ", pool0.toBase58());
console.log("pool 0 vault", vault0.toBase58());
console.log("");
console.log("Suggested first pool");
console.log({
  name: "Smart Contract Cover",
  coverageType: "smartContract",
  basePremiumBps: 800,
  minSolvencyBps: 12_000,
  maxUtilizationBps: 8_000,
  defaultDeductibleBps: 1_000,
  withdrawalCooldownSecs: 86_400,
  claimVotingPeriodSecs: 259_200,
  assessorThreshold: 2,
});
