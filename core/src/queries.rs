//! Read-side: everything the HUD renders and the briefing prompts consume.
//! The HUD reads both stores, holds nothing — these are its lenses.

use chrono::{Datelike, Duration, NaiveDate};
use rusqlite::{params, Connection};
use serde::Serialize;

use crate::actions::todays_split;
use crate::db::{level_for_xp, xp_to_next_level};
use crate::Result;

// ─────────────────────── Budget-left (D / W / M) ───────────────────────

#[derive(Debug, Serialize)]
pub struct PeriodBudget {
    pub label: String,
    pub allocated_paise: i64,
    pub spent_paise: i64,
    pub left_paise: i64,
}

#[derive(Debug, Serialize)]
pub struct BudgetLeft {
    pub day: PeriodBudget,
    pub week: PeriodBudget,
    pub month: PeriodBudget,
}

fn budget_amounts(conn: &Connection) -> Result<(i64, i64)> {
    let get = |scope: &str| -> Result<i64> {
        Ok(conn
            .query_row(
                "SELECT amount_paise FROM budgets WHERE scope = ?1",
                [scope],
                |r| r.get(0),
            )
            .unwrap_or(0))
    };
    Ok((get("weekday")?, get("weekend_day")?))
}

fn allocated_between(weekday: i64, weekend: i64, from: NaiveDate, to: NaiveDate) -> i64 {
    let mut total = 0;
    let mut d = from;
    while d <= to {
        total += if d.weekday().num_days_from_monday() >= 5 { weekend } else { weekday };
        d += Duration::days(1);
    }
    total
}

/// Discretionary spend in [from, to]: debits that are neither self-transfers
/// nor committed categories (rent, subscriptions, tax reserve).
fn spent_between(conn: &Connection, from: NaiveDate, to: NaiveDate) -> Result<i64> {
    Ok(conn.query_row(
        "SELECT COALESCE(SUM(t.amount_paise), 0)
         FROM transactions t
         LEFT JOIN categories c ON c.id = t.category_id
         WHERE t.direction = 'debit'
           AND t.is_self_transfer = 0
           AND COALESCE(c.is_committed, 0) = 0
           AND date(t.ts) BETWEEN ?1 AND ?2",
        params![
            from.format("%Y-%m-%d").to_string(),
            to.format("%Y-%m-%d").to_string()
        ],
        |r| r.get(0),
    )?)
}

/// Budget-left for the day / ISO week (Mon-start) / calendar month of `date`.
pub fn budget_left(conn: &Connection, date: NaiveDate) -> Result<BudgetLeft> {
    let (wd, we) = budget_amounts(conn)?;
    let week_start = date - Duration::days(date.weekday().num_days_from_monday() as i64);
    let week_end = week_start + Duration::days(6);
    let month_start = date.with_day(1).unwrap();
    let month_end = if date.month() == 12 {
        NaiveDate::from_ymd_opt(date.year() + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(date.year(), date.month() + 1, 1).unwrap()
    } - Duration::days(1);

    let mk = |label: &str, from: NaiveDate, to: NaiveDate| -> Result<PeriodBudget> {
        let allocated = allocated_between(wd, we, from, to);
        let spent = spent_between(conn, from, to)?;
        Ok(PeriodBudget {
            label: label.into(),
            allocated_paise: allocated,
            spent_paise: spent,
            left_paise: allocated - spent,
        })
    };

    Ok(BudgetLeft {
        day: mk("today", date, date)?,
        week: mk("this week", week_start, week_end)?,
        month: mk("this month", month_start, month_end)?,
    })
}

// ─────────────────────── Today panel ───────────────────────

#[derive(Debug, Serialize)]
pub struct EventToday {
    pub title: String,
    pub branch: String,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TaskRow {
    pub id: i64,
    pub title: String,
    pub branch: String,
    pub due_date: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct GoalProgress {
    pub name: String,
    pub target_paise: i64,
    pub saved_paise: i64,
    pub pct: f64,
    pub due_date: Option<String>,
    pub priority: i64,
    pub off_pace: bool,
}

#[derive(Debug, Serialize)]
pub struct ContentCard {
    pub id: i64,
    pub title: String,
    pub platform: String,
    pub stage: String,
    pub tags: String,
}

#[derive(Debug, Serialize)]
pub struct TodayPanel {
    pub date: String,
    pub weekday: String,
    pub gym_focus: Option<String>,
    pub events: Vec<EventToday>,
    pub tasks_due: Vec<TaskRow>,
    pub budget: BudgetLeft,
    pub goals: Vec<GoalProgress>,
    pub content_in_flight: Vec<ContentCard>,
    pub nudges: Vec<String>,
}

/// Resolve which recurring/one-off events land on `date`.
pub fn events_on(conn: &Connection, date: NaiveDate) -> Result<Vec<EventToday>> {
    let dow = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"]
        [date.weekday().num_days_from_monday() as usize];
    let mut stmt = conn.prepare(
        "SELECT title, branch, start_time, end_time FROM calendar_events
         WHERE (freq = 'daily')
            OR (freq = 'weekly'  AND instr(COALESCE(byday,''), ?1) > 0)
            OR (freq = 'monthly' AND bymonthday = ?2)
            OR (date = ?3)
         ORDER BY COALESCE(start_time, '99')",
    )?;
    let rows = stmt
        .query_map(
            params![dow, date.day() as i64, date.format("%Y-%m-%d").to_string()],
            |r| {
                Ok(EventToday {
                    title: r.get(0)?,
                    branch: r.get(1)?,
                    start_time: r.get(2)?,
                    end_time: r.get(3)?,
                })
            },
        )?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn goals(conn: &Connection, today: NaiveDate) -> Result<Vec<GoalProgress>> {
    let mut stmt = conn.prepare(
        "SELECT name, target_paise, saved_paise, due_date, priority
         FROM goals WHERE status = 'active' ORDER BY priority",
    )?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, i64>(4)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(rows
        .into_iter()
        .map(|(name, target, saved, due, priority)| {
            let pct = if target > 0 { saved as f64 / target as f64 } else { 0.0 };
            // Off-pace: with a deadline, compare progress to time already elapsed
            // over a nominal 6-month runway ending at the deadline.
            let off_pace = match due
                .as_deref()
                .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
            {
                Some(deadline) if deadline > today => {
                    let window = 183.0;
                    let left = (deadline - today).num_days() as f64;
                    let expected = (1.0 - (left / window).min(1.0)).max(0.0);
                    pct + 0.10 < expected
                }
                Some(_) => pct < 1.0, // past due and unfinished
                None => false,
            };
            GoalProgress {
                name,
                target_paise: target,
                saved_paise: saved,
                pct,
                due_date: due,
                priority,
                off_pace,
            }
        })
        .collect())
}

pub fn today_panel(conn: &Connection, date: NaiveDate) -> Result<TodayPanel> {
    let weekday = date.format("%A").to_string();
    let gym_focus = todays_split(conn, date)?;
    let events = events_on(conn, date)?;

    let mut stmt = conn.prepare(
        "SELECT id, title, branch, due_date FROM tasks
         WHERE done = 0 AND (due_date IS NULL OR due_date <= ?1)
         ORDER BY due_date IS NULL, due_date",
    )?;
    let tasks_due = stmt
        .query_map([date.format("%Y-%m-%d").to_string()], |r| {
            Ok(TaskRow {
                id: r.get(0)?,
                title: r.get(1)?,
                branch: r.get(2)?,
                due_date: r.get(3)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;

    let budget = budget_left(conn, date)?;
    let goals = goals(conn, date)?;

    let mut stmt = conn.prepare(
        "SELECT id, title, platform, stage, tags FROM content_items
         WHERE stage NOT IN ('tracking') ORDER BY created DESC LIMIT 8",
    )?;
    let content_in_flight = stmt
        .query_map([], |r| {
            Ok(ContentCard {
                id: r.get(0)?,
                title: r.get(1)?,
                platform: r.get(2)?,
                stage: r.get(3)?,
                tags: r.get(4)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;

    let nudges = nudges_for(conn, date, &budget, &goals)?;

    Ok(TodayPanel {
        date: date.format("%Y-%m-%d").to_string(),
        weekday,
        gym_focus,
        events,
        tasks_due,
        budget,
        goals,
        content_in_flight,
        nudges,
    })
}

/// Rule-based event nudges (no model needed): weekend-cycle question on
/// Thu/Fri, subscriptions due within 7 days, off-pace goals, open tax.
fn nudges_for(
    conn: &Connection,
    date: NaiveDate,
    budget: &BudgetLeft,
    goals: &[GoalProgress],
) -> Result<Vec<String>> {
    let mut nudges = Vec::new();
    let dow = date.weekday().num_days_from_monday();

    if dow == 3 || dow == 4 {
        nudges.push("Weekend cycle: Saturday or Sunday? (often doubles as a shoot)".into());
    }
    if budget.day.left_paise < 0 {
        nudges.push(format!(
            "Over today's budget by ₹{:.0} — weekend headroom shrinks.",
            budget.day.left_paise.abs() as f64 / 100.0
        ));
    }
    for g in goals.iter().filter(|g| g.off_pace) {
        nudges.push(format!("Goal off-pace: {} ({:.0}% saved).", g.name, g.pct * 100.0));
    }

    let horizon = (date + Duration::days(7)).format("%Y-%m-%d").to_string();
    let mut stmt = conn.prepare(
        "SELECT name, amount_paise, currency, next_due FROM subscriptions
         WHERE next_due IS NOT NULL AND next_due <= ?1 ORDER BY next_due",
    )?;
    let subs = stmt
        .query_map([horizon], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    for (name, paise, cur, due) in subs {
        let amt = if cur == "USD" {
            format!("${:.0}", paise as f64 / 100.0)
        } else {
            format!("₹{:.0}", paise as f64 / 100.0)
        };
        nudges.push(format!("{name} renews {due} ({amt})."));
    }

    let open_tax: i64 = conn.query_row(
        "SELECT COALESCE(SUM(total_due_cents - paid_cents), 0)
         FROM tax_obligations WHERE status = 'open'",
        [],
        |r| r.get(0),
    )?;
    if open_tax > 0 {
        nudges.push(format!(
            "US tax outstanding: ~${:.0} across open years — FY2024 first (penalty accrues).",
            open_tax as f64 / 100.0
        ));
    }
    Ok(nudges)
}

// ─────────────────────── Skills / XP ───────────────────────

#[derive(Debug, Serialize)]
pub struct SkillRow {
    pub name: String,
    pub branch: String,
    pub xp: i64,
    pub level: i64,
    pub xp_to_next: i64,
}

pub fn skills_overview(conn: &Connection) -> Result<Vec<SkillRow>> {
    let mut stmt =
        conn.prepare("SELECT name, branch, xp FROM skills ORDER BY branch, xp DESC")?;
    let rows = stmt
        .query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(rows
        .into_iter()
        .map(|(name, branch, xp)| SkillRow {
            name,
            branch,
            xp,
            level: level_for_xp(xp),
            xp_to_next: xp_to_next_level(xp),
        })
        .collect())
}

// ─────────────────────── Finance view ───────────────────────

#[derive(Debug, Serialize)]
pub struct CategorySpend {
    pub name: String,
    pub baseline_6mo_paise: i64,
    pub this_month_paise: i64,
    pub is_savings_lever: bool,
    pub note: Option<String>,
}

pub fn category_spend(conn: &Connection, date: NaiveDate) -> Result<Vec<CategorySpend>> {
    let month_start = date.with_day(1).unwrap().format("%Y-%m-%d").to_string();
    let mut stmt = conn.prepare(
        "SELECT c.name, c.baseline_6mo_paise, c.is_savings_lever, c.baseline_note,
                COALESCE((SELECT SUM(t.amount_paise) FROM transactions t
                          WHERE t.category_id = c.id AND t.direction = 'debit'
                            AND t.is_self_transfer = 0
                            AND date(t.ts) >= ?1), 0)
         FROM categories c
         WHERE c.is_committed = 0
         ORDER BY c.baseline_6mo_paise DESC",
    )?;
    let rows = stmt
        .query_map([month_start], |r| {
            Ok(CategorySpend {
                name: r.get(0)?,
                baseline_6mo_paise: r.get(1)?,
                is_savings_lever: r.get::<_, i64>(2)? != 0,
                note: r.get(3)?,
                this_month_paise: r.get(4)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(rows)
}

// ─────────────────────── Full HUD snapshot ───────────────────────

/// One JSON blob with everything the HUD renders. The desktop shell exposes
/// this as a single `snapshot` command; the browser mock mirrors its shape.
pub fn hud_snapshot(conn: &Connection, date: NaiveDate) -> Result<serde_json::Value> {
    let panel = today_panel(conn, date)?;
    let skills = skills_overview(conn)?;
    let categories = category_spend(conn, date)?;

    let mut stmt = conn.prepare(
        "SELECT id, title, platform, stage, tags, published_at FROM content_items
         ORDER BY created DESC",
    )?;
    let content: Vec<serde_json::Value> = stmt
        .query_map([], |r| {
            Ok(serde_json::json!({
                "id": r.get::<_, i64>(0)?,
                "title": r.get::<_, String>(1)?,
                "platform": r.get::<_, String>(2)?,
                "stage": r.get::<_, String>(3)?,
                "tags": r.get::<_, String>(4)?,
                "published_at": r.get::<_, Option<String>>(5)?,
            }))
        })?
        .collect::<std::result::Result<_, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT title, kind, progress, rating, status FROM watch_items ORDER BY id",
    )?;
    let watch: Vec<serde_json::Value> = stmt
        .query_map([], |r| {
            Ok(serde_json::json!({
                "title": r.get::<_, String>(0)?,
                "kind": r.get::<_, String>(1)?,
                "progress": r.get::<_, Option<String>>(2)?,
                "rating": r.get::<_, Option<f64>>(3)?,
                "status": r.get::<_, String>(4)?,
            }))
        })?
        .collect::<std::result::Result<_, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT name, currency, amount_paise, period, next_due, needs_review, notes
         FROM subscriptions ORDER BY name",
    )?;
    let subs: Vec<serde_json::Value> = stmt
        .query_map([], |r| {
            Ok(serde_json::json!({
                "name": r.get::<_, String>(0)?,
                "currency": r.get::<_, String>(1)?,
                "amount_paise": r.get::<_, i64>(2)?,
                "period": r.get::<_, String>(3)?,
                "next_due": r.get::<_, Option<String>>(4)?,
                "needs_review": r.get::<_, i64>(5)? != 0,
                "notes": r.get::<_, Option<String>>(6)?,
            }))
        })?
        .collect::<std::result::Result<_, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT name, currency, total_due_cents, paid_cents, status, notes
         FROM tax_obligations ORDER BY name",
    )?;
    let tax: Vec<serde_json::Value> = stmt
        .query_map([], |r| {
            Ok(serde_json::json!({
                "name": r.get::<_, String>(0)?,
                "currency": r.get::<_, String>(1)?,
                "total_due_cents": r.get::<_, i64>(2)?,
                "paid_cents": r.get::<_, i64>(3)?,
                "status": r.get::<_, String>(4)?,
                "notes": r.get::<_, Option<String>>(5)?,
            }))
        })?
        .collect::<std::result::Result<_, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT t.name, t.unit, (SELECT value FROM tracker_values v
             WHERE v.tracker_id = t.id AND v.date = ?1)
         FROM trackers t ORDER BY t.id",
    )?;
    let trackers: Vec<serde_json::Value> = stmt
        .query_map([date.format("%Y-%m-%d").to_string()], |r| {
            Ok(serde_json::json!({
                "name": r.get::<_, String>(0)?,
                "unit": r.get::<_, Option<String>>(1)?,
                "today": r.get::<_, Option<String>>(2)?,
            }))
        })?
        .collect::<std::result::Result<_, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT date, rating, mood, highlights, vault_path FROM captains_log
         ORDER BY date DESC LIMIT 30",
    )?;
    let log: Vec<serde_json::Value> = stmt
        .query_map([], |r| {
            Ok(serde_json::json!({
                "date": r.get::<_, String>(0)?,
                "rating": r.get::<_, Option<i64>>(1)?,
                "mood": r.get::<_, Option<String>>(2)?,
                "highlights": r.get::<_, Option<String>>(3)?,
                "vault_path": r.get::<_, String>(4)?,
            }))
        })?
        .collect::<std::result::Result<_, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT t.ts, t.amount_paise, t.direction, c.name, t.merchant, t.tags
         FROM transactions t LEFT JOIN categories c ON c.id = t.category_id
         WHERE t.is_self_transfer = 0
         ORDER BY t.ts DESC LIMIT 25",
    )?;
    let recent_tx: Vec<serde_json::Value> = stmt
        .query_map([], |r| {
            Ok(serde_json::json!({
                "ts": r.get::<_, String>(0)?,
                "amount_paise": r.get::<_, i64>(1)?,
                "direction": r.get::<_, String>(2)?,
                "category": r.get::<_, Option<String>>(3)?,
                "merchant": r.get::<_, Option<String>>(4)?,
                "tags": r.get::<_, String>(5)?,
            }))
        })?
        .collect::<std::result::Result<_, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT title, branch, kind, date, freq, byday, bymonthday, start_time, end_time, notes
         FROM calendar_events ORDER BY id",
    )?;
    let calendar: Vec<serde_json::Value> = stmt
        .query_map([], |r| {
            Ok(serde_json::json!({
                "title": r.get::<_, String>(0)?,
                "branch": r.get::<_, String>(1)?,
                "kind": r.get::<_, String>(2)?,
                "date": r.get::<_, Option<String>>(3)?,
                "freq": r.get::<_, Option<String>>(4)?,
                "byday": r.get::<_, Option<String>>(5)?,
                "bymonthday": r.get::<_, Option<i64>>(6)?,
                "start_time": r.get::<_, Option<String>>(7)?,
                "end_time": r.get::<_, Option<String>>(8)?,
                "notes": r.get::<_, Option<String>>(9)?,
            }))
        })?
        .collect::<std::result::Result<_, _>>()?;

    let mut stmt = conn.prepare("SELECT dow, focus FROM gym_split")?;
    let gym_split: Vec<serde_json::Value> = stmt
        .query_map([], |r| {
            Ok(serde_json::json!({
                "dow": r.get::<_, String>(0)?,
                "focus": r.get::<_, String>(1)?,
            }))
        })?
        .collect::<std::result::Result<_, _>>()?;

    Ok(serde_json::json!({
        "today": panel,
        "skills": skills,
        "categories": categories,
        "content": content,
        "watch": watch,
        "subscriptions": subs,
        "tax": tax,
        "trackers": trackers,
        "captains_log": log,
        "recent_transactions": recent_tx,
        "calendar": calendar,
        "gym_split": gym_split,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    fn conn_with_budgets() -> Connection {
        let conn = db::open_in_memory().unwrap();
        conn.execute_batch(
            "INSERT INTO budgets (scope, amount_paise) VALUES ('weekday', 40000);
             INSERT INTO budgets (scope, amount_paise) VALUES ('weekend_day', 150000);",
        )
        .unwrap();
        conn
    }

    #[test]
    fn budget_left_day_week_month() {
        let conn = conn_with_budgets();
        // Wednesday 2026-07-08; spend ₹250 today, ₹1000 on Monday same week
        conn.execute_batch(
            "INSERT INTO transactions (ts, amount_paise, direction) VALUES
               ('2026-07-08T13:00:00', 25000, 'debit'),
               ('2026-07-06T09:00:00', 100000, 'debit');",
        )
        .unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 7, 8).unwrap();
        let b = budget_left(&conn, date).unwrap();
        assert_eq!(b.day.allocated_paise, 40_000);
        assert_eq!(b.day.spent_paise, 25_000);
        assert_eq!(b.day.left_paise, 15_000);
        // week: 5×400 + 2×1500 = ₹5000 allocated, ₹1250 spent
        assert_eq!(b.week.allocated_paise, 500_000);
        assert_eq!(b.week.spent_paise, 125_000);
        // July 2026: 23 weekdays ×400 + 8 weekend days ×1500 = 9200+12000 = ₹21,200
        assert_eq!(b.month.allocated_paise, 2_120_000);
    }

    #[test]
    fn self_transfers_and_committed_are_not_spend() {
        let conn = conn_with_budgets();
        conn.execute_batch(
            "INSERT INTO categories (name, is_committed) VALUES ('Rent / PG', 1);
             INSERT INTO transactions (ts, amount_paise, direction, is_self_transfer)
               VALUES ('2026-07-08T10:00:00', 500000, 'debit', 1);
             INSERT INTO transactions (ts, amount_paise, direction, category_id)
               VALUES ('2026-07-08T10:05:00', 1200000, 'debit', 1);",
        )
        .unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 7, 8).unwrap();
        let b = budget_left(&conn, date).unwrap();
        assert_eq!(b.day.spent_paise, 0, "ICICI→Kotak and rent must not eat the daily budget");
    }

    #[test]
    fn hud_snapshot_has_every_section() {
        let conn = db::open_in_memory().unwrap();
        crate::seed::seed(&conn).unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 7, 9).unwrap();
        let snap = hud_snapshot(&conn, date).unwrap();
        for key in [
            "today", "skills", "categories", "content", "watch",
            "subscriptions", "tax", "trackers", "captains_log", "recent_transactions",
        ] {
            assert!(snap.get(key).is_some(), "snapshot missing {key}");
        }
        assert_eq!(snap["watch"].as_array().unwrap().len(), 4);
        assert_eq!(snap["tax"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn weekly_event_resolution_and_thu_nudge() {
        let conn = conn_with_budgets();
        conn.execute_batch(
            "INSERT INTO calendar_events (title, branch, freq, byday, start_time, end_time)
               VALUES ('Office', 'work', 'weekly', 'MO,TU,WE,TH,FR', '10:00', '18:00');
             INSERT INTO calendar_events (title, branch, freq, bymonthday, start_time)
               VALUES ('Rent due', 'finance', 'monthly', 9, NULL);",
        )
        .unwrap();
        let thu = NaiveDate::from_ymd_opt(2026, 7, 9).unwrap();
        let events = events_on(&conn, thu).unwrap();
        let titles: Vec<_> = events.iter().map(|e| e.title.as_str()).collect();
        assert!(titles.contains(&"Office"));
        assert!(titles.contains(&"Rent due"));
        let sat = NaiveDate::from_ymd_opt(2026, 7, 11).unwrap();
        assert!(events_on(&conn, sat).unwrap().is_empty());

        let panel = today_panel(&conn, thu).unwrap();
        assert!(panel.nudges.iter().any(|n| n.contains("Saturday or Sunday")));
    }
}
