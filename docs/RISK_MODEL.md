# Risk and premium model

All rates use basis points (`10_000 = 100%`). Token amounts are integer base units of the payment mint.

## Risk score

`risk_score` is stored on `RiskProfile` in `[0, 10_000]`.

Off-chain assessors (or the SDK helper) may compute a suggested score from:

| Factor | Weight | Notes |
| --- | --- | --- |
| Audit posture | 25% | Unaudited scores high; multiple reputable audits score low |
| Age and TVL stability | 15% | Young or rapidly changing TVL scores higher |
| Incident history | 25% | Each confirmed incident adds score, capped |
| Admin key / upgrade risk | 20% | Multisig and timelocks reduce score |
| Oracle / dependency risk | 15% | External price or bridge dependency |

The chain stores the published score. It does not recompute the weighted model. Assessors remain accountable for the number they write.

## Capacity

A policy cannot exceed `risk_profile.max_coverage`. The pool also requires:

```
locked_capital + coverage <= total_capital * max_utilization_bps / 10_000
total_capital * 10_000 / (locked_capital + coverage) >= min_solvency_bps
```

If `locked_capital + coverage == 0`, solvency is treated as unbounded.

## Premium

```
duration_factor_bps = duration_secs * 10_000 / SECONDS_PER_YEAR
risk_multiplier_bps = 10_000 + risk_score          // 1.0x … 2.0x
util = locked_capital * 10_000 / max(total_capital, 1)
util_multiplier_bps = 10_000 + util * util / 10_000 // convex in utilization

gross = coverage
      * base_premium_bps / 10_000
      * duration_factor_bps / 10_000
      * risk_multiplier_bps / 10_000
      * util_multiplier_bps / 10_000

fee = gross * protocol_fee_bps / 10_000
premium = gross + fee
```

Integer division truncates toward zero. The program recomputes this on `buy_policy` and requires the buyer to have at least `premium` tokens. The quoted premium is the amount charged.

## Deductible and payout

```
gross_payout = min(amount_requested, coverage_amount)
deductible   = gross_payout * deductible_bps / 10_000
net_payout   = gross_payout - deductible
```

`net_payout` cannot exceed vault balance or `total_capital`. After payout, locked capital for that policy is released in full.

## Withdrawal haircut

None, other than share-price movement from premiums and claims. A withdrawal can only redeem shares whose token value fits in `available_capital`. If utilization is high, underwriters wait until policies expire or claims settle.
