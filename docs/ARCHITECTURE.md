# Architecture

Solana DeFi Insurance Protocol is a single Anchor program that owns protocol config and every pool, policy, claim, and risk account. Payment tokens sit in per-pool vaults. The program is the vault authority.

## Accounts

### Protocol (PDA `["protocol"]`)

Global admin, treasury token account, payment mint, protocol fee in bps, pool counter, pause flag.

### InsurancePool (PDA `["pool", pool_id_le]`)

Coverage type, vault, share supply, capital totals, pricing and solvency parameters, assessor set, status.

### Pool vault (PDA `["vault", pool]`)

SPL token account for the protocol payment mint. Authority is the pool PDA.

### UnderwriterPosition (PDA `["position", pool, owner]`)

Share balance, lifetime deposited amount, pending withdrawal shares, unlock timestamp.

### RiskProfile (PDA `["risk", pool, entity]`)

Score, max coverage, incident count, assessor, active flag.

### Policy (PDA `["policy", pool, policy_id_le]`)

Holder, covered entity, coverage, premium, deductible, window, status.

### Claim (PDA `["claim", policy]`)

One open or historical claim account per policy. Requested and approved amounts, evidence hash, votes, status.

## Capital accounting

`total_capital` tracks tokens that economically belong to underwriters: vault balance minus unpaid protocol fees already transferred, kept in sync on every deposit, premium, payout, and withdrawal.

On deposit:

```
shares = amount                         if total_shares == 0
shares = amount * total_shares / total_capital   otherwise
```

On withdrawal the inverse is used, rounded down in favour of remaining LPs.

Premiums (net of protocol fee) increase `total_capital` without minting shares, so share price rises. Claim payouts decrease `total_capital`.

`locked_capital` is the sum of coverage on active policies. It is a reservation, not a second vault. Tokens stay in the same vault until a claim pays out.

## Authorization

| Action | Signer |
| --- | --- |
| Protocol and pool admin | `protocol.admin` |
| Risk upsert | admin or a pool assessor |
| Deposit / withdraw | position owner |
| Buy policy | buyer |
| Submit claim | policy holder |
| Vote | pool assessor |
| Expire / finalize | any signer (permissionless crank) |

## Pause

When `protocol.paused` is true the program rejects deposits, new policies, and new claims. Withdrawals, expiry, voting, and finalization still run so capital and open claims can unwind.

## Events

The program emits events for pool creation, deposits, withdrawals, policy purchase, risk updates, claim submission, votes, and settlement. Indexers can rebuild TVL, utilization, and claims history from these logs plus account state.
