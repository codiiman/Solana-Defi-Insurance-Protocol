export const BPS = 10_000;
export const SECONDS_PER_YEAR = 365 * 24 * 60 * 60;
export const PROTOCOL_SEED = "protocol";
export const POOL_SEED = "pool";
export const VAULT_SEED = "vault";
export const POSITION_SEED = "position";
export const RISK_SEED = "risk";
export const POLICY_SEED = "policy";
export const CLAIM_SEED = "claim";

export const COVERAGE_TYPES = [
  "smartContract",
  "stablecoinDepeg",
  "oracleFailure",
  "bridge",
  "custom",
] as const;

export type CoverageTypeName = (typeof COVERAGE_TYPES)[number];
