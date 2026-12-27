import { FormEvent, useMemo, useState } from "react";
import {
  claims as seedClaims,
  formatBps,
  formatUsd,
  policies as seedPolicies,
  pools,
  risks,
  ClaimSnapshot,
  PolicySnapshot,
} from "./data/mock";

type Tab = "overview" | "pools" | "cover" | "claims" | "risk";

const TABS: { id: Tab; label: string }[] = [
  { id: "overview", label: "Overview" },
  { id: "pools", label: "Capital pools" },
  { id: "cover", label: "Buy cover" },
  { id: "claims", label: "Claims" },
  { id: "risk", label: "Risk desk" },
];

function quotePremium(coverage: number, days: number, baseBps: number, riskScore: number, utilBps: number) {
  const duration = days / 365;
  const riskMult = 1 + riskScore / 10_000;
  const util = utilBps / 10_000;
  const utilMult = 1 + util * util;
  const gross = coverage * (baseBps / 10_000) * duration * riskMult * utilMult;
  const fee = gross * 0.01;
  return { premium: gross + fee, fee };
}

export default function App() {
  const [tab, setTab] = useState<Tab>("overview");
  const [selectedPool, setSelectedPool] = useState(0);
  const [deposit, setDeposit] = useState("25000");
  const [coverage, setCoverage] = useState("50000");
  const [days, setDays] = useState("30");
  const [notice, setNotice] = useState("Local snapshot — connect a validator to settle live instructions.");
  const [policies, setPolicies] = useState<PolicySnapshot[]>(seedPolicies);
  const [claims, setClaims] = useState<ClaimSnapshot[]>(seedClaims);

  const pool = pools[selectedPool];
  const tvl = pools.reduce((sum, item) => sum + item.totalCapital, 0);
  const locked = pools.reduce((sum, item) => sum + item.lockedCapital, 0);
  const openClaims = claims.filter((claim) => claim.status === "Open").length;

  const quote = useMemo(() => {
    const risk = risks.find((item) => item.pool === pool.name) ?? risks[0];
    return quotePremium(Number(coverage) || 0, Number(days) || 0, pool.basePremiumBps, risk.score, pool.utilizationBps);
  }, [coverage, days, pool]);

  function onDeposit(event: FormEvent) {
    event.preventDefault();
    setNotice(`Queued underwriting deposit of ${formatUsd(Number(deposit) || 0)} into ${pool.name}.`);
  }

  function onBuy(event: FormEvent) {
    event.preventDefault();
    const nextId = Math.max(...policies.map((item) => item.id)) + 1;
    const risk = risks.find((item) => item.pool === pool.name) ?? risks[0];
    setPolicies((current) => [
      {
        id: nextId,
        pool: pool.name,
        holder: "You",
        entity: risk.entity,
        coverage: Number(coverage) || 0,
        premium: Math.round(quote.premium),
        status: "Active",
        ends: "2027-01-21",
      },
      ...current,
    ]);
    setNotice(`Policy #${nextId} drafted for ${formatUsd(Number(coverage) || 0)} of ${pool.name}.`);
    setTab("cover");
  }

  function vote(claimId: string, approve: boolean) {
    setClaims((current) =>
      current.map((claim) => {
        if (claim.id !== claimId || claim.status !== "Open") return claim;
        const yes = claim.yes + (approve ? 1 : 0);
        const no = claim.no + (approve ? 0 : 1);
        const status = yes >= claim.threshold ? "Paid" : no >= claim.threshold ? "Rejected" : "Open";
        return { ...claim, yes, no, status };
      }),
    );
    setNotice(`${approve ? "Approval" : "Rejection"} recorded on ${claimId}.`);
  }

  return (
    <div className="shell">
      <header className="top">
        <div>
          <p className="eyebrow">Solana DeFi insurance</p>
          <h1>DeFi Insurance</h1>
        </div>
        <div className="top-meta">
          <span>Payment mint · USDC</span>
          <span>Cluster · local snapshot</span>
        </div>
      </header>

      <nav className="tabs">
        {TABS.map((item) => (
          <button
            key={item.id}
            className={tab === item.id ? "tab active" : "tab"}
            onClick={() => setTab(item.id)}
          >
            {item.label}
          </button>
        ))}
      </nav>

      <p className="notice">{notice}</p>

      {tab === "overview" && (
        <section className="grid stats">
          <article>
            <p>Pool capital</p>
            <strong>{formatUsd(tvl)}</strong>
          </article>
          <article>
            <p>Locked cover</p>
            <strong>{formatUsd(locked)}</strong>
          </article>
          <article>
            <p>Active policies</p>
            <strong>{pools.reduce((sum, item) => sum + item.activePolicies, 0)}</strong>
          </article>
          <article>
            <p>Open claims</p>
            <strong>{openClaims}</strong>
          </article>
        </section>
      )}

      {(tab === "overview" || tab === "pools") && (
        <section className="grid pools">
          {pools.map((item, index) => (
            <button
              key={item.id}
              className={selectedPool === index ? "pool selected" : "pool"}
              onClick={() => setSelectedPool(index)}
            >
              <div className="pool-head">
                <h2>{item.name}</h2>
                <span>{item.coverageType}</span>
              </div>
              <dl>
                <div>
                  <dt>Capital</dt>
                  <dd>{formatUsd(item.totalCapital)}</dd>
                </div>
                <div>
                  <dt>Utilization</dt>
                  <dd>{formatBps(item.utilizationBps)}</dd>
                </div>
                <div>
                  <dt>Solvency</dt>
                  <dd>{item.solvencyBps ? formatBps(item.solvencyBps) : "—"}</dd>
                </div>
                <div>
                  <dt>Base rate</dt>
                  <dd>{formatBps(item.basePremiumBps)}</dd>
                </div>
              </dl>
              <div className="bar">
                <span style={{ width: `${Math.min(item.utilizationBps / 100, 100)}%` }} />
              </div>
            </button>
          ))}
        </section>
      )}

      {tab === "pools" && (
        <section className="panel split">
          <div>
            <h2>Underwrite {pool.name}</h2>
            <p>
              Shares mint against pool capital. Premiums raise share value. Withdrawals wait through
              the cooldown and can only use unlocked capital.
            </p>
            <form onSubmit={onDeposit} className="stack">
              <label>
                Deposit amount (USDC)
                <input value={deposit} onChange={(event) => setDeposit(event.target.value)} />
              </label>
              <button type="submit">Deposit capital</button>
            </form>
          </div>
          <dl className="facts">
            <div>
              <dt>Available capital</dt>
              <dd>{formatUsd(pool.totalCapital - pool.lockedCapital)}</dd>
            </div>
            <div>
              <dt>Premiums accrued</dt>
              <dd>{formatUsd(pool.accruedPremiums)}</dd>
            </div>
            <div>
              <dt>Claims paid</dt>
              <dd>{formatUsd(pool.paidClaims)}</dd>
            </div>
            <div>
              <dt>Assessors</dt>
              <dd>{pool.assessors}</dd>
            </div>
          </dl>
        </section>
      )}

      {tab === "cover" && (
        <section className="panel split">
          <div>
            <h2>Buy cover from {pool.name}</h2>
            <p>Premium uses duration, published risk score, and current utilization.</p>
            <form onSubmit={onBuy} className="stack">
              <label>
                Pool
                <select
                  value={selectedPool}
                  onChange={(event) => setSelectedPool(Number(event.target.value))}
                >
                  {pools.map((item, index) => (
                    <option key={item.id} value={index}>
                      {item.name}
                    </option>
                  ))}
                </select>
              </label>
              <label>
                Coverage (USDC)
                <input value={coverage} onChange={(event) => setCoverage(event.target.value)} />
              </label>
              <label>
                Duration (days)
                <input value={days} onChange={(event) => setDays(event.target.value)} />
              </label>
              <button type="submit">Purchase policy</button>
            </form>
          </div>
          <div>
            <h3>Quote</h3>
            <p className="quote">{formatUsd(Math.round(quote.premium))}</p>
            <p>Includes 1% protocol fee of {formatUsd(Math.round(quote.fee))}.</p>
            <table>
              <thead>
                <tr>
                  <th>Policy</th>
                  <th>Cover</th>
                  <th>Status</th>
                </tr>
              </thead>
              <tbody>
                {policies.map((item) => (
                  <tr key={item.id}>
                    <td>#{item.id}</td>
                    <td>{formatUsd(item.coverage)}</td>
                    <td>{item.status}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      )}

      {tab === "claims" && (
        <section className="panel">
          <h2>Claims processing</h2>
          <p>Assessors vote during the window. Threshold approval pays coverage minus the deductible.</p>
          <table>
            <thead>
              <tr>
                <th>Claim</th>
                <th>Pool</th>
                <th>Requested</th>
                <th>Votes</th>
                <th>Status</th>
                <th></th>
              </tr>
            </thead>
            <tbody>
              {claims.map((claim) => (
                <tr key={claim.id}>
                  <td>{claim.id}</td>
                  <td>{claim.pool}</td>
                  <td>{formatUsd(claim.requested)}</td>
                  <td>
                    {claim.yes} yes / {claim.no} no
                  </td>
                  <td>{claim.status}</td>
                  <td className="row-actions">
                    <button disabled={claim.status !== "Open"} onClick={() => vote(claim.id, true)}>
                      Approve
                    </button>
                    <button disabled={claim.status !== "Open"} onClick={() => vote(claim.id, false)}>
                      Reject
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      )}

      {tab === "risk" && (
        <section className="panel">
          <h2>Published risk profiles</h2>
          <p>Scores are 0–10,000. Higher scores raise premium and usually tighten max coverage.</p>
          <div className="grid risks">
            {risks.map((item) => (
              <article key={item.entity} className="risk">
                <p className={`band ${item.band}`}>{item.band}</p>
                <h3>{item.entity}</h3>
                <p>{item.pool}</p>
                <strong>{item.score}</strong>
                <dl>
                  <div>
                    <dt>Max cover</dt>
                    <dd>{formatUsd(item.maxCoverage)}</dd>
                  </div>
                  <div>
                    <dt>Incidents</dt>
                    <dd>{item.incidents}</dd>
                  </div>
                </dl>
              </article>
            ))}
          </div>
        </section>
      )}
    </div>
  );
}
