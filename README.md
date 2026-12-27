# Solana DeFi Insurance Protocol

Decentralised insurance pools for on-chain risk. Capital providers underwrite coverage, buyers purchase time-bound policies, assessors score protocol risk, and claims settle against pool capital with solvency and utilization controls.

For technical support, questions, or collaboration opportunities, feel free to contact me at [gmail: brandnewbabygamer@gmail.com, telegram: https://t.me/codiiman].

## What this protocol does

| Area | Behaviour |
| --- | --- |
| **Insurance pools** | Isolated pools per coverage type (smart contract, depeg, oracle, bridge, custom). Each pool has its own vault, share accounting, assessors, and risk parameters. |
| **Capital management** | Underwriters deposit the payment mint and receive pool shares. Premiums accrue to share value. Withdrawals use a request → cooldown → execute flow and can only pull unlocked capital. |
| **Risk assessment** | Each covered entity has an on-chain risk profile: score (0–10,000 bps), max coverage, incident count, and last assessment time. Premiums and capacity scale with that score. |
| **Policies** | Buyers pay a duration- and utilization-adjusted premium for a coverage amount, deductible, and expiry. Active coverage locks pool capital so the pool stays solvent. |
| **Claims** | Policyholders submit a claim with an evidence hash. Appointed assessors vote during a window. A passing claim pays `min(requested, coverage) − deductible` from the vault. |

## Architecture

```
                    ┌─────────────┐
                    │  Protocol   │  admin, treasury, fee, pause
                    └──────┬──────┘
           ┌───────────────┼───────────────┐
           ▼               ▼               ▼
     ┌──────────┐   ┌────────────┐   ┌────────────┐
     │   Pool   │   │ RiskProfile│   │  Assessors │
     │  vault   │   │ score/cap  │   │   votes    │
     └────┬─────┘   └─────┬──────┘   └─────┬──────┘
          │               │                │
   ┌──────┴──────┐        │         ┌──────┴──────┐
   │ Underwriter │        │         │    Claim    │
   │   shares    │        │         └──────┬──────┘
   └─────────────┘        │                │
                    ┌─────┴─────┐          │
                    │  Policy   │──────────┘
                    └───────────┘
```

On-chain program: `programs/` (Anchor / Rust).  
Client SDK: `sdk/`.  
Web app: `app/` (Vite + React).  
Risk helper (off-chain scoring inputs): `sdk/src/risk.ts`.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and [docs/RISK_MODEL.md](docs/RISK_MODEL.md).

## Repository layout

```
programs/*/                 Anchor program
sdk/                        TypeScript client + premium/risk math
app/                        Pool, coverage, and claims UI
tests/                      Anchor integration tests
scripts/                    Local bootstrap helpers
docs/                       Architecture and risk model
```

## Prerequisites

- Rust 1.79+ and Solana CLI 1.18+
- Anchor 0.30.1
- Node.js 18+ and Yarn or npm
- A local validator (`solana-test-validator`) for development

This repository ships source only. Install toolchains and packages in your environment before building.

## Setup

```bash
# From the repo root
yarn install
cd app && yarn install && cd ..

# Build the program (generates target/idl and types)
anchor build

# Point the CLI at localnet, then:
anchor test
```

Copy `.env.example` to `.env` and set the RPC URL, program id (from `anchor keys list` after the first build), and payment mint.

## Program instructions

| Instruction | Who | Purpose |
| --- | --- | --- |
| `initialize_protocol` | Admin | Create protocol config, treasury, fee |
| `set_protocol_paused` | Admin | Halt new risk-taking |
| `create_pool` | Admin | Open a coverage pool and vault (`pool_id` must match `protocol.pool_count`) |
| `update_pool_params` | Admin | Premium, solvency, utilization, cooldowns |
| `set_assessor` | Admin | Add or remove a claims assessor |
| `upsert_risk_profile` | Assessor / admin | Publish or refresh an entity risk score |
| `deposit_capital` | Underwriter | Deposit mint, mint pool shares |
| `request_withdrawal` | Underwriter | Lock shares for cooldown |
| `cancel_withdrawal` | Underwriter | Abort a pending withdrawal |
| `execute_withdrawal` | Underwriter | Burn shares, withdraw unlocked capital |
| `buy_policy` | Buyer | Pay premium, lock coverage (`policy_id` must match `pool.next_policy_id`) |
| `expire_policy` | Anyone | Release locked capital after expiry |
| `submit_claim` | Policyholder | Open a claim with evidence hash |
| `vote_claim` | Assessor | Approve or reject |
| `finalize_claim` | Anyone | Tally votes and pay or close |

## Capital and solvency rules

- **Shares.** First deposit mints 1:1. Later deposits mint `amount * total_shares / total_capital`.
- **Locked capital.** Buying a policy increases `locked_capital` by the coverage amount. Expiry or a settled claim releases it.
- **Available capital.** `total_capital - locked_capital`. Withdrawals and new coverage cannot breach this.
- **Utilization.** `locked_capital / total_capital`. New policies are rejected above `max_utilization_bps`.
- **Solvency.** After a new policy, `total_capital * 10_000 / locked_capital` must stay at or above `min_solvency_bps`.
- **Premium.**  
  `coverage × (days / 365) × base_rate × risk_multiplier × utilization_multiplier`  
  plus the protocol fee. See the risk model doc for the exact integer math.

## Claims flow

1. Policy must be `Active` and inside its coverage window.
2. Claimant submits `amount_requested` and a 32-byte evidence hash (for example SHA-256 of an incident report stored off-chain).
3. Assessors vote once each until `voting_end_ts`.
4. Anyone may call `finalize_claim` after the window, or earlier if every assessor has voted.
5. Approval requires `yes_votes >= assessor_threshold`. Payout is capped by remaining coverage and vault balance. Deductible is applied in basis points of the approved gross amount.

## Local UI

```bash
cd app
yarn dev
```

The app talks to the SDK. Without a funded wallet it still renders pool, risk, and claims views from local mock snapshots so you can inspect the flows.

## Security notes

- PDAs bind pool, vault, position, policy, claim, and risk accounts to documented seeds.
- Token transfers check mint, owner, and vault authority.
- All premium, share, and payout math uses checked integer arithmetic.
- The protocol pause flag blocks deposits that increase risk, new policies, and new claims.
- This is a reference implementation. Audit before any mainnet use. Do not treat default parameters as production risk limits.

## Contact Information

- Gmail: brandnewbabygamer@gmail.com
- Telegram: https://t.me/codiiman
