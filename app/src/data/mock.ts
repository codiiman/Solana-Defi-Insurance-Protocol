export type CoverageType =
  | "Smart contract"
  | "Stablecoin depeg"
  | "Oracle failure"
  | "Bridge";

export interface PoolSnapshot {
  id: number;
  name: string;
  coverageType: CoverageType;
  totalCapital: number;
  lockedCapital: number;
  accruedPremiums: number;
  paidClaims: number;
  basePremiumBps: number;
  utilizationBps: number;
  solvencyBps: number | null;
  activePolicies: number;
  assessors: number;
}

export interface RiskSnapshot {
  entity: string;
  pool: string;
  score: number;
  maxCoverage: number;
  incidents: number;
  band: "low" | "moderate" | "elevated" | "high";
}

export interface PolicySnapshot {
  id: number;
  pool: string;
  holder: string;
  entity: string;
  coverage: number;
  premium: number;
  status: "Active" | "Expired" | "Claimed";
  ends: string;
}

export interface ClaimSnapshot {
  id: string;
  policyId: number;
  pool: string;
  requested: number;
  yes: number;
  no: number;
  threshold: number;
  status: "Open" | "Paid" | "Rejected";
}

export const pools: PoolSnapshot[] = [
  {
    id: 0,
    name: "Smart Contract Cover",
    coverageType: "Smart contract",
    totalCapital: 4_820_000,
    lockedCapital: 2_140_000,
    accruedPremiums: 186_400,
    paidClaims: 92_000,
    basePremiumBps: 800,
    utilizationBps: 4440,
    solvencyBps: 22523,
    activePolicies: 37,
    assessors: 3,
  },
  {
    id: 1,
    name: "USD Stable Depeg",
    coverageType: "Stablecoin depeg",
    totalCapital: 6_150_000,
    lockedCapital: 3_980_000,
    accruedPremiums: 241_200,
    paidClaims: 410_000,
    basePremiumBps: 450,
    utilizationBps: 6472,
    solvencyBps: 15452,
    activePolicies: 54,
    assessors: 3,
  },
  {
    id: 2,
    name: "Oracle Failure",
    coverageType: "Oracle failure",
    totalCapital: 1_940_000,
    lockedCapital: 620_000,
    accruedPremiums: 71_800,
    paidClaims: 18_500,
    basePremiumBps: 950,
    utilizationBps: 3196,
    solvencyBps: 31290,
    activePolicies: 16,
    assessors: 3,
  },
  {
    id: 3,
    name: "Bridge Halt Cover",
    coverageType: "Bridge",
    totalCapital: 2_310_000,
    lockedCapital: 1_760_000,
    accruedPremiums: 133_050,
    paidClaims: 275_000,
    basePremiumBps: 1_200,
    utilizationBps: 7619,
    solvencyBps: 13125,
    activePolicies: 21,
    assessors: 3,
  },
];

export const risks: RiskSnapshot[] = [
  {
    entity: "Marinade-style stake pool",
    pool: "Smart Contract Cover",
    score: 2180,
    maxCoverage: 750_000,
    incidents: 0,
    band: "low",
  },
  {
    entity: "Cross-chain USDC route",
    pool: "Bridge Halt Cover",
    score: 6420,
    maxCoverage: 400_000,
    incidents: 1,
    band: "elevated",
  },
  {
    entity: "LST / USD market",
    pool: "USD Stable Depeg",
    score: 3910,
    maxCoverage: 1_200_000,
    incidents: 0,
    band: "moderate",
  },
  {
    entity: "Pyth-dependent perp DEX",
    pool: "Oracle Failure",
    score: 4550,
    maxCoverage: 350_000,
    incidents: 0,
    band: "moderate",
  },
];

export const policies: PolicySnapshot[] = [
  {
    id: 18,
    pool: "Smart Contract Cover",
    holder: "7xKX…gAsU",
    entity: "Marinade-style stake pool",
    coverage: 120_000,
    premium: 1_184,
    status: "Active",
    ends: "2027-01-18",
  },
  {
    id: 41,
    pool: "USD Stable Depeg",
    holder: "9WzD…AWWM",
    entity: "LST / USD market",
    coverage: 250_000,
    premium: 1_642,
    status: "Active",
    ends: "2027-02-02",
  },
  {
    id: 9,
    pool: "Bridge Halt Cover",
    holder: "3Kzv…uQ7",
    entity: "Cross-chain USDC route",
    coverage: 80_000,
    premium: 1_910,
    status: "Claimed",
    ends: "2026-12-11",
  },
];

export const claims: ClaimSnapshot[] = [
  {
    id: "CLM-104",
    policyId: 9,
    pool: "Bridge Halt Cover",
    requested: 80_000,
    yes: 3,
    no: 0,
    threshold: 2,
    status: "Paid",
  },
  {
    id: "CLM-111",
    policyId: 41,
    pool: "USD Stable Depeg",
    requested: 40_000,
    yes: 1,
    no: 0,
    threshold: 2,
    status: "Open",
  },
];

export function formatUsd(value: number): string {
  return new Intl.NumberFormat("en-US", {
    style: "currency",
    currency: "USD",
    maximumFractionDigits: 0,
  }).format(value);
}

export function formatBps(bps: number): string {
  return `${(bps / 100).toFixed(2)}%`;
}
