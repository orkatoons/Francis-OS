//! Seed the Ledger with the v1.1 master-plan baseline — the real numbers.
//! Idempotent: safe to run on every boot (INSERT OR IGNORE throughout).
//!
//! Sources: Master Plan v1.1 §4 (routine FINAL), §6.4 (finance grounded in
//! Jan–Jun 2026 GPay/Kotak data), v1.0 §6 (branches, skills).

use rusqlite::Connection;

use crate::Result;

pub fn seed(conn: &Connection) -> Result<()> {
    conn.execute_batch(SEED_SQL)?;
    Ok(())
}

const SEED_SQL: &str = r#"
-- ── Settings ─────────────────────────────────────────────────────────
INSERT OR IGNORE INTO settings (key, value) VALUES
  ('tax_reserve_rate', '0.155'),          -- confirm exact rate with filer now salaried
  ('income_monthly_paise', '7500000'),    -- Kite ₹75,000/mo net
  ('spend_baseline_monthly_paise', '5990000'), -- ~₹59.9k/mo avg Jan–Jun (breakeven!)
  ('week_starts', 'monday'),
  ('cloud_budget_note', '₹300–500/month, batched + scheduled');

-- ── Accounts ─────────────────────────────────────────────────────────
INSERT OR IGNORE INTO accounts (name, last4, role, notes) VALUES
  ('ICICI', '5038', 'income_savings',
   'Income lands here; savings + tax reserve. Balance fell ₹1.16L → ₹36k Jan–Jun — thin cushion, rebuild is priority.'),
  ('Kotak', '8662', 'spend',
   'Expenditure; funded by self-transfers from ICICI; GPay linked here.');

-- ── Categories: real 6-month baseline (Jan–Jun 2026, ₹3,59,267 total) ─
INSERT OR IGNORE INTO categories
  (name, baseline_6mo_paise, baseline_note, is_committed, is_savings_lever) VALUES
  ('People / small vendors', 14122300,
   '39% — 741 txns, ~₹190 avg: daily food/auto/tea/vendors + friends. Real food+transport hides here.', 0, 1),
  ('Food & Dining', 6536400,
   '18% — Swiggy/Zomato/eating out, ~₹10.9k/mo. Primary savings lever with vendors+grocery: food is realistically ₹25–30k/mo.', 0, 1),
  ('Rent / PG (Stanza)', 6100400, '17% — now ₹12k/mo confirmed', 1, 0),
  ('Other merchants', 2111200, '6%', 0, 0),
  ('Travel', 2059300, '6% — IndiGo, Air India Express', 0, 0),
  ('Groceries / quick-com', 1584100, '4% — Zepto/Blinkit', 0, 1),
  ('Entertainment', 1334400, '4%', 0, 0),
  ('Alcohol', 990500, '3%', 0, 0),
  ('Subscriptions / Digital', 863400, '2% — Google Play etc. (review the ~₹7k)', 1, 0),
  ('Tax reserve', 0, '15.5% of income → ICICI, every salary', 1, 0);

-- ── Budgets: ₹400/weekday, ₹1,500/weekend-day (~₹21k/mo discretionary) ─
INSERT OR IGNORE INTO budgets (scope, amount_paise) VALUES
  ('weekday', 40000),
  ('weekend_day', 150000);

-- ── Savings goals (priority order, with runway) ───────────────────────
INSERT OR IGNORE INTO goals (name, target_paise, saved_paise, priority, due_date, status, notes) VALUES
  ('Emergency fund', 10000000, 0, 1, NULL, 'active',
   'Rebuild first — ~4–6 mo at target surplus (₹30–35k/mo if budget held).'),
  ('Second-hand bike', 10000000, 0, 2, '2026-11-07', 'active',
   'First week Nov: down ₹30–35k + gear ₹20k + on-road ₹5–12k → need ₹55–65k by end-Oct, then EMI ~₹5k/mo × 18 + service.'),
  ('GoPro', 2000000, 0, 3, '2026-12-31', 'active', '₹15–20k, before year-end — for content.'),
  ('Move-out fund', 0, 0, 4, NULL, 'parked',
   'Feb/Mar 2027: last-month rent (keep ₹12k bonus) + new deposit (SBI). Plan later.'),
  ('Brother''s birthday parcel', 50000, 0, 5, NULL, 'active', 'A few hundred — t-shirts.');

-- ── US tax obligations (decision locked: pay US, file both) ───────────
INSERT OR IGNORE INTO tax_obligations (name, currency, total_due_cents, paid_cents, status, deadline, notes) VALUES
  ('US FY2024', 'USD', 110000, 40500, 'open', NULL,
   'Unfiled — paper-file; India↔US postal disruption, courier via DTDC ₹2–4k. Clear FIRST: penalty/interest accrues. Confirm accrual with filer.'),
  ('US FY2025', 'USD', 40000, 0, 'open', NULL,
   'One-go recommended; splitting defers only ~₹17k. Mid-July payout ≈ covers both years (₹94–98k total).');

-- ── Subscriptions (confirmed, v1.1) ───────────────────────────────────
INSERT OR IGNORE INTO subscriptions (name, amount_paise, currency, period, next_due, needs_review, notes) VALUES
  ('Google One 200GB', 21900, 'INR', 'quarterly', '2026-07-31', 0, 'Quarterly, not monthly (~₹73/mo amortized); may upsize later.'),
  ('Instagram verified', 66000, 'INR', 'monthly', NULL, 0, NULL),
  ('F1TV', 40000, 'INR', 'monthly', NULL, 1, 'Or bulk plan, possibly split with friends — confirm.'),
  ('Cloud (AI)', 2000, 'USD', 'monthly', NULL, 0, '$20/mo.'),
  ('Google Play (recurring)', 116700, 'INR', 'monthly', NULL, 1, '~₹7k over 6 mo — review what this actually is.');

-- ── Gym split (FINAL default — Mon–Fri, gym near PG) ─────────────────
INSERT OR IGNORE INTO gym_split (dow, focus) VALUES
  ('MO', 'Chest'), ('TU', 'Back'), ('WE', 'Legs'), ('TH', 'Shoulders'), ('FR', 'Arms');

-- ── Calendar spine: routine anchors (v1.1 FINAL) ─────────────────────
INSERT OR IGNORE INTO calendar_events (id, title, branch, kind, freq, byday, bymonthday, start_time, end_time, notes) VALUES
  (1, 'Wake + warm water', 'routine', 'anchor', 'daily', NULL, NULL, '07:30', '07:45', '~15 min, then cycle casually to gym'),
  (2, 'Gym (near PG)', 'health', 'anchor', 'weekly', 'MO,TU,WE,TH,FR', NULL, '08:00', '09:00',
   'Cycle casually there (arrive un-sweaty), workout, cycle back → bathe → breakfast → pack tiffin + laptop'),
  (3, 'Office (Indiranagar)', 'work', 'anchor', 'weekly', 'MO,TU,WE,TH,FR', NULL, '10:00', '18:00',
   'Commute: Rapido or cycle, by energy. Leave ~19:00 realistic → home ~19:20–19:30.'),
  (4, 'Content block', 'content', 'anchor', 'weekly', 'MO,TU,WE,TH', NULL, '19:45', '21:45',
   'Weekday evenings; Fridays ≈ zero.'),
  (5, 'Content block (weekend)', 'content', 'anchor', 'weekly', 'SA,SU', NULL, '15:00', '17:30', '2–3 hrs/day.'),
  (6, 'Monthly content planning ritual', 'content', 'anchor', 'monthly', NULL, 1, '11:00', '13:30',
   'Plan the whole month''s videos → seeds this calendar.'),
  (7, 'Salary — Kite ₹75k → ICICI', 'finance', 'finance_date', 'monthly', NULL, 1, NULL, NULL,
   'Reserve 15.5% for tax immediately.'),
  (8, 'Rent ₹12k (Stanza)', 'finance', 'finance_date', 'monthly', NULL, 5, NULL, NULL, 'Confirm exact due day.');

INSERT OR IGNORE INTO calendar_events (id, title, branch, kind, date, notes) VALUES
  (20, 'Previous-job payout lands (₹90k–1L)', 'finance', 'finance_date', '2026-07-15',
   'Includes April incentive ₹27k; already tax-paid → net/liquid. Earmark: US tax ₹94–98k.'),
  (21, 'Google One renewal ₹219', 'finance', 'finance_date', '2026-07-31', 'Quarterly.'),
  (22, 'Bike purchase window', 'finance', 'finance_date', '2026-11-07',
   'Need ₹55–65k saved by end-Oct (down + gear + on-road).');

-- ── Skills: first-class nodes, per branch ─────────────────────────────
INSERT OR IGNORE INTO skills (name, branch) VALUES
  ('Consistency', 'health'), ('Strength', 'health'),
  ('Cardio / Cycling', 'health'), ('Nutrition', 'health'),
  ('Hook-writing', 'content'), ('Retention / Pacing', 'content'),
  ('Thumbnail', 'content'), ('Scripting Speed', 'content'),
  ('Ideation Volume', 'content'), ('Storyboarding', 'content'),
  ('Savings Rate', 'finance'), ('Budget Adherence', 'finance'),
  ('Category Discipline', 'finance'),
  ('Books Finished', 'personal'), ('Completion Rate', 'personal'),
  ('Backlog Burn-down', 'personal'),
  ('Military', 'personal'), ('Automotive', 'personal'), ('History', 'personal'),
  ('Pieces Shipped', 'work'), ('Frameworks Learned', 'work'), ('Turnaround', 'work');

-- ── Play: currently watching / reading ────────────────────────────────
INSERT OR IGNORE INTO watch_items (id, title, kind, progress, status) VALUES
  (1, 'The Studio', 'show', 'S1E8', 'active'),
  (2, 'The Orville', 'show', 'S2E2', 'active'),
  (3, 'Silicon Valley', 'show', 'S1E7', 'active'),
  (4, '48 Laws of Power', 'book', 'reading', 'active');

-- ── Daily trackers (extensible — add more anytime) ────────────────────
INSERT OR IGNORE INTO trackers (name, unit, created) VALUES
  ('Mood', '1-10', '2026-07-08T00:00:00'),
  ('Wake by 07:30', 'bool', '2026-07-08T00:00:00'),
  ('Content hours', 'hrs', '2026-07-08T00:00:00');

-- ── Confirm-at-build tasks (Master Plan §14) ──────────────────────────
INSERT OR IGNORE INTO tasks (id, title, branch, due_date, done, created) VALUES
  (1, 'Confirm 15.5% tax set-aside rate with filer (now salaried)', 'finance', '2026-07-31', 0, '2026-07-08T00:00:00'),
  (2, 'Decide FY2025 US tax: one-go vs 2-part (one-go recommended)', 'finance', '2026-07-31', 0, '2026-07-08T00:00:00'),
  (3, 'Confirm gym split: Chest/Back/Legs/Shoulders/Arms or reset', 'health', NULL, 0, '2026-07-08T00:00:00'),
  (4, 'Review Google Play ~₹7k recurring spend', 'finance', NULL, 0, '2026-07-08T00:00:00'),
  (5, 'Confirm F1TV plan (solo vs split with friends)', 'finance', NULL, 0, '2026-07-08T00:00:00'),
  (6, 'Import 6-month transaction export into Ledger', 'finance', NULL, 0, '2026-07-08T00:00:00');
"#;

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use crate::{db, queries};

    #[test]
    fn seed_is_idempotent_and_renders_today() {
        let conn = db::open_in_memory().unwrap();
        super::seed(&conn).unwrap();
        super::seed(&conn).unwrap(); // run twice: no dupes, no errors

        let cats: i64 =
            conn.query_row("SELECT count(*) FROM categories", [], |r| r.get(0)).unwrap();
        assert_eq!(cats, 10);

        // Wednesday after seed: gym says Legs, office + gym + content on panel
        let wed = NaiveDate::from_ymd_opt(2026, 7, 8).unwrap();
        let panel = queries::today_panel(&conn, wed).unwrap();
        assert_eq!(panel.gym_focus.as_deref(), Some("Legs"));
        let titles: Vec<_> = panel.events.iter().map(|e| e.title.as_str()).collect();
        assert!(titles.iter().any(|t| t.contains("Gym")));
        assert!(titles.iter().any(|t| t.contains("Office")));
        assert!(titles.iter().any(|t| t.contains("Content block")));

        // Budget: ₹400 weekday allocated, nothing spent yet
        assert_eq!(panel.budget.day.allocated_paise, 40_000);
        assert_eq!(panel.budget.day.left_paise, 40_000);

        // Tax nudge should mention the ~$1,095 outstanding
        assert!(panel.nudges.iter().any(|n| n.contains("US tax outstanding")));

        // Goals in priority order, bike has its Nov date
        assert_eq!(panel.goals[0].name, "Emergency fund");
        assert_eq!(panel.goals[1].due_date.as_deref(), Some("2026-11-07"));

        // Skills across all five branches
        let skills = queries::skills_overview(&conn).unwrap();
        for branch in ["health", "content", "finance", "personal", "work"] {
            assert!(skills.iter().any(|s| s.branch == branch), "missing {branch}");
        }
    }

    #[test]
    fn payout_event_lands_on_july_15() {
        let conn = db::open_in_memory().unwrap();
        super::seed(&conn).unwrap();
        let d = NaiveDate::from_ymd_opt(2026, 7, 15).unwrap();
        let events = queries::events_on(&conn, d).unwrap();
        assert!(events.iter().any(|e| e.title.contains("payout")));
    }
}
