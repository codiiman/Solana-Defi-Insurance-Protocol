import { PublicKey } from "@solana/web3.js";
import { CoverageTypeName } from "./constants";

export interface ProtocolAccount {
  admin: PublicKey;
  treasury: PublicKey;
  paymentMint: PublicKey;
  poolCount: bigint;
  protocolFeeBps: number;
  paused: boolean;
  bump: number;
}

export interface PoolAccount {
  poolId: bigint;
  authority: PublicKey;
  name: string;
  coverageType: CoverageTypeName;
  vault: PublicKey;
  totalCapital: bigint;
  lockedCapital: bigint;
  totalShares: bigint;
  accruedPremiums: bigint;
  paidClaims: bigint;
  nextPolicyId: bigint;
  activePolicies: number;
  basePremiumBps: number;
  minSolvencyBps: number;
  maxUtilizationBps: number;
  defaultDeductibleBps: number;
  withdrawalCooldownSecs: bigint;
  claimVotingPeriodSecs: bigint;
  assessorThreshold: number;
  assessors: PublicKey[];
  status: "active" | "paused" | "closed";
}

export interface PositionAccount {
  owner: PublicKey;
  pool: PublicKey;
  shares: bigint;
  deposited: bigint;
  pendingWithdrawShares: bigint;
  withdrawUnlockTs: bigint;
}

export interface RiskProfileAccount {
  pool: PublicKey;
  entity: PublicKey;
  riskScore: number;
  maxCoverage: bigint;
  incidentCount: number;
  lastAssessedTs: bigint;
  assessor: PublicKey;
  active: boolean;
}

export interface PolicyAccount {
  policyId: bigint;
  pool: PublicKey;
  holder: PublicKey;
  coveredEntity: PublicKey;
  coverageAmount: bigint;
  premiumPaid: bigint;
  deductibleBps: number;
  startTs: bigint;
  endTs: bigint;
  status: "active" | "expired" | "claimed" | "cancelled";
}

export interface ClaimAccount {
  policy: PublicKey;
  pool: PublicKey;
  claimant: PublicKey;
  amountRequested: bigint;
  amountApproved: bigint;
  evidenceHash: Uint8Array;
  submittedTs: bigint;
  votingEndTs: bigint;
  yesVotes: number;
  noVotes: number;
  voteCount: number;
  status: "open" | "approved" | "rejected" | "paid";
}
