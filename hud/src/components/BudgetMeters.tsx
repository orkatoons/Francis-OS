import type { BudgetLeft, PeriodBudget } from "../types";
import { rupees } from "../types";

function Meter({ p }: { p: PeriodBudget }) {
  const frac = p.allocated_paise > 0 ? p.spent_paise / p.allocated_paise : 0;
  const cls = frac > 1 ? "over" : frac > 0.75 ? "warn" : "";
  return (
    <div className="meter">
      <div className="row">
        <span className="lbl">{p.label}</span>
        <span className={`val ${p.left_paise < 0 ? "neg" : ""}`}>
          {rupees(p.left_paise)} left <span style={{ color: "var(--text-faint)" }}>/ {rupees(p.allocated_paise)}</span>
        </span>
      </div>
      <div className="bar">
        <i className={cls} style={{ width: `${Math.min(100, frac * 100)}%` }} />
      </div>
    </div>
  );
}

// Budget-left daily / weekly / monthly — on the dashboard AND the finance
// view, so weekday-vs-weekend trade-offs are visible at a glance.
export default function BudgetMeters({ b }: { b: BudgetLeft }) {
  return (
    <>
      <Meter p={b.day} />
      <Meter p={b.week} />
      <Meter p={b.month} />
    </>
  );
}
