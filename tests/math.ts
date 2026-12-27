import { expect } from "chai";
import { assessRisk, claimPayout, quotePremium, sharesForDeposit, tokensForShares } from "../sdk/src";

describe("sdk math", () => {
  it("mints first-deposit shares 1:1 and later shares pro rata", () => {
    expect(sharesForDeposit(1_000n, 0n, 0n)).to.equal(1_000n);
    expect(sharesForDeposit(500n, 1_000n, 1_000n)).to.equal(500n);
    expect(tokensForShares(500n, 1_500n, 1_500n)).to.equal(500n);
  });

  it("prices premium with risk, duration, and fee", () => {
    const quote = quotePremium({
      coverage: 100_000_000_000n,
      durationSecs: 365 * 24 * 60 * 60,
      basePremiumBps: 800,
      riskScore: 0,
      lockedCapital: 0n,
      totalCapital: 1_000_000_000_000n,
      protocolFeeBps: 100,
    });
    expect(quote.net).to.equal(8_000_000_000n);
    expect(quote.fee).to.equal(80_000_000n);
    expect(quote.premium).to.equal(8_080_000_000n);
  });

  it("applies the deductible to claim payouts", () => {
    expect(claimPayout(50_000n, 80_000n, 1_000)).to.equal(45_000n);
  });

  it("scores unaudited upgradeable bridges as high risk", () => {
    const assessment = assessRisk({
      audited: false,
      auditCount: 0,
      protocolAgeDays: 40,
      tvlUsd: 400_000,
      incidentCount: 1,
      upgradeable: true,
      timelockHours: 0,
      multisig: false,
      dependsOnOracle: true,
      dependsOnBridge: true,
    });
    expect(assessment.score).to.be.greaterThan(7_000);
    expect(assessment.band).to.equal("high");
  });
});
