import type { Snapshot } from "../types";
import { dollars, money, rupees } from "../types";
import BudgetMeters from "../components/BudgetMeters";

export default function Finance({ snap }: { snap: Snapshot }) {
  const t = snap.today;

  return (
    <>
      <div className="view-title">
        <em>FINANCES</em> — grounded in the Jan–Jun baseline (₹3,59,267 / 6 mo ≈ ₹59.9k/mo: breakeven)
      </div>

      <div className="grid cols-2" style={{ marginBottom: 14 }}>
        <div className="panel">
          <h3>Budget Left <span className="tag">daily / weekly / monthly</span></h3>
          <BudgetMeters b={t.budget} />
          <div style={{ fontSize: 11.5, color: "var(--text-faint)" }}>
            Committed ≈ rent ₹12k + subs ~₹3k + 15.5% tax reserve. Hold ₹21k discretionary →
            surplus ₹30–35k/mo; at the ₹60k baseline, surplus is zero.
          </div>
        </div>

        <div className="panel">
          <h3>Savings Goals</h3>
          {t.goals.map((g) => (
            <div className="meter" key={g.name}>
              <div className="row">
                <span className="lbl">
                  {g.priority}. {g.name} {g.off_pace && <span className="badge warn">off-pace</span>}
                </span>
                <span className="val">
                  {rupees(g.saved_paise)} / {rupees(g.target_paise)}{g.due_date ? ` · ${g.due_date}` : ""}
                </span>
              </div>
              <div className="bar">
                <i className={g.off_pace ? "warn" : ""} style={{ width: `${Math.min(100, g.pct * 100)}%` }} />
              </div>
            </div>
          ))}
        </div>
      </div>

      <div className="grid cols-2" style={{ marginBottom: 14 }}>
        <div className="panel">
          <h3>Category Tracking <span className="tag">seeded from real data</span></h3>
          <table className="data">
            <thead>
              <tr>
                <th>Category</th>
                <th className="num">6-mo baseline</th>
                <th className="num">≈/mo</th>
                <th className="num">this month</th>
              </tr>
            </thead>
            <tbody>
              {snap.categories.map((c) => (
                <tr key={c.name} title={c.note ?? ""}>
                  <td>
                    {c.name} {c.is_savings_lever && <span className="lever" title="primary savings lever">◆</span>}
                  </td>
                  <td className="num">{rupees(c.baseline_6mo_paise)}</td>
                  <td className="num">{rupees(Math.round(c.baseline_6mo_paise / 6))}</td>
                  <td className="num">{rupees(c.this_month_paise)}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <div style={{ fontSize: 11.5, color: "var(--text-faint)", marginTop: 10 }}>
            ◆ The money leaks through hundreds of small UPI payments, mostly food — vendors +
            delivery + dining + grocery is realistically ₹25–30k/mo. That's the lever.
          </div>
        </div>

        <div className="panel alert">
          <h3>US Tax Tracker <span className="tag">pay US · file both</span></h3>
          {snap.tax.map((o) => {
            const remaining = o.total_due_cents - o.paid_cents;
            const frac = o.total_due_cents > 0 ? o.paid_cents / o.total_due_cents : 0;
            return (
              <div className="meter" key={o.name}>
                <div className="row">
                  <span className="lbl">{o.name} <span className="badge">{o.status}</span></span>
                  <span className="val">
                    {dollars(o.paid_cents)} paid · {dollars(remaining)} remaining
                  </span>
                </div>
                <div className="bar">
                  <i className={frac < 1 ? "warn" : ""} style={{ width: `${frac * 100}%` }} />
                </div>
                {o.notes && <div style={{ fontSize: 11, color: "var(--text-faint)", marginTop: 4 }}>{o.notes}</div>}
              </div>
            );
          })}
          <div style={{ fontSize: 11.5, color: "var(--amber)" }}>
            ≈ ₹94–98k total — the mid-July payout roughly covers it.
          </div>
        </div>
      </div>

      <div className="grid cols-2">
        <div className="panel">
          <h3>Subscriptions</h3>
          <ul className="plain-list">
            {snap.subscriptions.map((s) => (
              <li key={s.name} title={s.notes ?? ""}>
                <span>
                  {s.name} {s.needs_review && <span className="badge warn">review</span>}
                </span>
                <span className="dim num">
                  {money(s.amount_paise, s.currency)} / {s.period}
                  {s.next_due ? ` · due ${s.next_due}` : ""}
                </span>
              </li>
            ))}
          </ul>
        </div>

        <div className="panel">
          <h3>Recent Transactions <span className="tag">self-transfers hidden</span></h3>
          <ul className="plain-list">
            {snap.recent_transactions.map((tx, i) => (
              <li key={i}>
                <span>
                  {tx.merchant ?? tx.category ?? "—"}
                  {tx.tags.includes("impulse") && <span className="badge warn" style={{ marginLeft: 7 }}>impulse</span>}
                  <div className="faint">{tx.category ?? "uncategorised"} · {tx.ts.replace("T", " ").slice(0, 16)}</div>
                </span>
                <span className={`num ${tx.direction === "debit" ? "" : ""}`} style={{ color: tx.direction === "credit" ? "var(--green)" : undefined }}>
                  {tx.direction === "debit" ? "−" : "+"}{rupees(tx.amount_paise)}
                </span>
              </li>
            ))}
            {snap.recent_transactions.length === 0 && (
              <li><span className="dim">Nothing yet — tell Francis "log 450 lunch".</span></li>
            )}
          </ul>
        </div>
      </div>
    </>
  );
}
