export interface RiskInputs {
  audited: boolean;
  auditCount: number;
  protocolAgeDays: number;
  tvlUsd: number;
  incidentCount: number;
  upgradeable: boolean;
  timelockHours: number;
  multisig: boolean;
  dependsOnOracle: boolean;
  dependsOnBridge: boolean;
}

export interface RiskAssessment {
  score: number;
  band: "low" | "moderate" | "elevated" | "high";
  factors: Record<string, number>;
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}

/**
 * Off-chain helper that suggests a 0–10_000 risk score.
 * Assessors publish the final score on chain; this does not replace that step.
 */
export function assessRisk(inputs: RiskInputs): RiskAssessment {
  const audit = inputs.audited
    ? clamp(2_500 - inputs.auditCount * 600, 400, 2_500)
    : 9_000;

  const age = inputs.protocolAgeDays < 90 ? 8_000 : inputs.protocolAgeDays < 365 ? 4_500 : 2_000;
  const tvl = inputs.tvlUsd < 1_000_000 ? 7_000 : inputs.tvlUsd < 50_000_000 ? 4_000 : 2_500;
  const ageTvl = Math.round(age * 0.55 + tvl * 0.45);

  const incidents = clamp(inputs.incidentCount * 2_500, 0, 10_000);

  let admin = 2_000;
  if (inputs.upgradeable) admin += 3_500;
  if (!inputs.multisig) admin += 2_500;
  if (inputs.timelockHours < 24) admin += 2_000;
  admin = clamp(admin, 0, 10_000);

  let dependency = 1_500;
  if (inputs.dependsOnOracle) dependency += 3_500;
  if (inputs.dependsOnBridge) dependency += 4_000;
  dependency = clamp(dependency, 0, 10_000);

  const factors = {
    audit,
    ageAndTvl: ageTvl,
    incidents,
    adminKeys: admin,
    dependencies: dependency,
  };

  const score = Math.round(
    audit * 0.25 + ageTvl * 0.15 + incidents * 0.25 + admin * 0.2 + dependency * 0.15,
  );

  const band =
    score < 2_500 ? "low" : score < 5_000 ? "moderate" : score < 7_500 ? "elevated" : "high";

  return { score: clamp(score, 0, 10_000), band, factors };
}
