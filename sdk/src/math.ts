import { BPS, SECONDS_PER_YEAR } from "./constants";

function mulDiv(a: bigint, b: bigint, denom: bigint): bigint {
  if (denom === 0n) {
    throw new Error("division by zero");
  }
  return (a * b) / denom;
}

export function sharesForDeposit(
  amount: bigint,
  totalCapital: bigint,
  totalShares: bigint,
): bigint {
  if (totalShares === 0n || totalCapital === 0n) {
    return amount;
  }
  return mulDiv(amount, totalShares, totalCapital);
}

export function tokensForShares(
  shares: bigint,
  totalCapital: bigint,
  totalShares: bigint,
): bigint {
  if (totalShares === 0n) {
    throw new Error("no shares outstanding");
  }
  return mulDiv(shares, totalCapital, totalShares);
}

export function utilizationBps(lockedCapital: bigint, totalCapital: bigint): bigint {
  if (totalCapital === 0n) {
    return 0n;
  }
  return mulDiv(lockedCapital, BigInt(BPS), totalCapital);
}

export function solvencyBps(totalCapital: bigint, lockedCapital: bigint): bigint | null {
  if (lockedCapital === 0n) {
    return null;
  }
  return mulDiv(totalCapital, BigInt(BPS), lockedCapital);
}

export function quotePremium(params: {
  coverage: bigint;
  durationSecs: number;
  basePremiumBps: number;
  riskScore: number;
  lockedCapital: bigint;
  totalCapital: bigint;
  protocolFeeBps: number;
}): { premium: bigint; fee: bigint; net: bigint } {
  const durationFactor = mulDiv(
    BigInt(params.durationSecs),
    BigInt(BPS),
    BigInt(SECONDS_PER_YEAR),
  );
  const riskMultiplier = BigInt(BPS + params.riskScore);
  const capital = params.totalCapital > 0n ? params.totalCapital : 1n;
  const util = utilizationBps(params.lockedCapital, capital);
  const utilSquared = mulDiv(util, util, BigInt(BPS));
  const utilMultiplier = BigInt(BPS) + utilSquared;

  let gross = mulDiv(params.coverage, BigInt(params.basePremiumBps), BigInt(BPS));
  gross = mulDiv(gross, durationFactor, BigInt(BPS));
  gross = mulDiv(gross, riskMultiplier, BigInt(BPS));
  gross = mulDiv(gross, utilMultiplier, BigInt(BPS));

  const fee = mulDiv(gross, BigInt(params.protocolFeeBps), BigInt(BPS));
  return { premium: gross + fee, fee, net: gross };
}

export function claimPayout(
  amountRequested: bigint,
  coverageAmount: bigint,
  deductibleBps: number,
): bigint {
  const gross = amountRequested < coverageAmount ? amountRequested : coverageAmount;
  const deductible = mulDiv(gross, BigInt(deductibleBps), BigInt(BPS));
  return gross - deductible;
}

export function availableCapital(totalCapital: bigint, lockedCapital: bigint): bigint {
  return totalCapital - lockedCapital;
}
