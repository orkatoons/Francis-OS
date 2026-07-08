//! The Francis action dispatcher.
//!
//! JSON is how Francis speaks, not where data lives. A model (local 7B or
//! Claude) emits `{"action": "...", ...}`; this module deterministically
//! turns it into SQL INSERTs and markdown appends. The model never touches
//! the stores directly, so a small model only has to produce valid JSON.

use chrono::{Datelike, NaiveDate, NaiveDateTime};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Deserialize;

use crate::vault::Vault;
use crate::{Error, Result};

/// Every action Francis can take. `action` is the serde tag, snake_case —
/// mirrored in `francis/actions.schema.json` for prompting.
#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum FrancisAction {
    /// "log ₹450 lunch" — amounts in rupees; stored as paise.
    LogTransaction {
        amount: f64,
        #[serde(default)]
        direction: Option<String>, // debit (default) | credit
        #[serde(default)]
        category: Option<String>,
        #[serde(default)]
        merchant: Option<String>,
        #[serde(default)]
        note: Option<String>,
        #[serde(default)]
        tags: Option<String>, // "impulse,misc"
        #[serde(default)]
        account: Option<String>,
        #[serde(default)]
        self_transfer: Option<bool>,
    },
    /// Free-text line into today's Captain's Log.
    AppendDaily { text: String },
    LogWorkout {
        #[serde(default)]
        focus: Option<String>, // defaults to today's split day
        #[serde(default)]
        duration_min: Option<i64>,
        #[serde(default)]
        exercises: Option<serde_json::Value>,
        #[serde(default)]
        note: Option<String>,
    },
    LogCycling {
        #[serde(default)]
        km: Option<f64>,
        #[serde(default)]
        minutes: Option<i64>,
        #[serde(default)]
        context: Option<String>, // gym_loop | commute | weekend
        #[serde(default)]
        note: Option<String>,
    },
    AddTask {
        title: String,
        #[serde(default)]
        branch: Option<String>,
        #[serde(default)]
        due_date: Option<String>,
    },
    CompleteTask {
        #[serde(default)]
        id: Option<i64>,
        #[serde(default)]
        title: Option<String>,
    },
    /// Extensible daily tracker: value for a named tracker, today.
    TrackDaily {
        tracker: String,
        value: String,
        #[serde(default)]
        date: Option<String>,
    },
    /// Add a new daily-tracked item — joins the list, no rebuild.
    AddTracker {
        name: String,
        #[serde(default)]
        unit: Option<String>,
    },
    /// Content Idea Bank: creates a Vault note + a board card at `idea`.
    AddIdea {
        title: String,
        #[serde(default)]
        platform: Option<String>, // ig | yt
        #[serde(default)]
        tags: Option<String>, // hook/style/subject
        #[serde(default)]
        body: Option<String>,
    },
    MoveContentStage {
        #[serde(default)]
        id: Option<i64>,
        #[serde(default)]
        title: Option<String>,
        stage: String,
    },
    /// Play: update progress on a show/book/game ("Orville S2E3").
    LogWatch {
        title: String,
        #[serde(default)]
        kind: Option<String>,
        #[serde(default)]
        progress: Option<String>,
        #[serde(default)]
        rating: Option<f64>,
        #[serde(default)]
        status: Option<String>,
    },
    AddXp {
        skill: String,
        #[serde(default)]
        branch: Option<String>,
        xp: i64,
        #[serde(default)]
        reason: Option<String>,
    },
    AddGrocery {
        name: String,
        #[serde(default)]
        est_cost: Option<f64>,
    },
    /// Update a savings goal's saved amount (rupees).
    SetGoalSaved { name: String, saved: f64 },
    /// End-of-day: rating/mood/highlights onto today's log row.
    RateDay {
        #[serde(default)]
        rating: Option<i64>,
        #[serde(default)]
        mood: Option<String>,
        #[serde(default)]
        highlights: Option<Vec<String>>,
    },
}

/// What a dispatch did, for the HUD toast / Francis's confirmation line.
#[derive(Debug, serde::Serialize)]
pub struct Outcome {
    pub summary: String,
}

/// Parse a raw JSON string from a model and execute it.
pub fn dispatch_json(
    conn: &Connection,
    vault: &Vault,
    now: NaiveDateTime,
    json: &str,
) -> Result<Outcome> {
    let action: FrancisAction = serde_json::from_str(json)?;
    dispatch(conn, vault, now, action)
}

pub fn dispatch(
    conn: &Connection,
    vault: &Vault,
    now: NaiveDateTime,
    action: FrancisAction,
) -> Result<Outcome> {
    let date = now.date();
    let hm = now.format("%H:%M").to_string();
    match action {
        FrancisAction::LogTransaction {
            amount,
            direction,
            category,
            merchant,
            note,
            tags,
            account,
            self_transfer,
        } => {
            if amount <= 0.0 {
                return Err(Error::InvalidAction("amount must be > 0".into()));
            }
            let paise = (amount * 100.0).round() as i64;
            let direction = direction.unwrap_or_else(|| "debit".into());
            if direction != "debit" && direction != "credit" {
                return Err(Error::InvalidAction("direction must be debit|credit".into()));
            }
            let category_id = category
                .as_deref()
                .map(|c| find_or_create_category(conn, c))
                .transpose()?;
            let account_id = account
                .as_deref()
                .map(|a| {
                    conn.query_row(
                        "SELECT id FROM accounts WHERE name = ?1 COLLATE NOCASE",
                        [a],
                        |r| r.get::<_, i64>(0),
                    )
                    .optional()
                })
                .transpose()?
                .flatten();
            conn.execute(
                "INSERT INTO transactions
                   (ts, amount_paise, direction, account_id, category_id, merchant,
                    note, tags, is_self_transfer, source)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,'francis')",
                params![
                    now.format("%Y-%m-%dT%H:%M:%S").to_string(),
                    paise,
                    direction,
                    account_id,
                    category_id,
                    merchant,
                    note,
                    tags.unwrap_or_default(),
                    self_transfer.unwrap_or(false) as i64,
                ],
            )?;
            let summary = format!(
                "Logged ₹{amount:.0} {} ({})",
                if direction == "debit" { "spend" } else { "in" },
                category.as_deref().unwrap_or("uncategorised"),
            );
            vault.append_daily(date, &hm, &summary)?;
            Ok(Outcome { summary })
        }

        FrancisAction::AppendDaily { text } => {
            vault.append_daily(date, &hm, &text)?;
            Ok(Outcome { summary: "Noted in Captain's Log".into() })
        }

        FrancisAction::LogWorkout { focus, duration_min, exercises, note } => {
            let focus = match focus {
                Some(f) => f,
                None => todays_split(conn, date)?.unwrap_or_else(|| "General".into()),
            };
            conn.execute(
                "INSERT INTO workouts (date, focus, duration_min, exercises, note)
                 VALUES (?1,?2,?3,?4,?5)",
                params![
                    date.format("%Y-%m-%d").to_string(),
                    focus,
                    duration_min,
                    exercises.map(|e| e.to_string()),
                    note,
                ],
            )?;
            award_xp(conn, now, "Consistency", "health", 20, "workout logged")?;
            award_xp(conn, now, "Strength", "health", 10, "workout logged")?;
            let summary = format!("Workout logged — {focus} day (+20 Consistency, +10 Strength XP)");
            vault.append_daily(date, &hm, &summary)?;
            Ok(Outcome { summary })
        }

        FrancisAction::LogCycling { km, minutes, context, note } => {
            let context = context.unwrap_or_else(|| "gym_loop".into());
            conn.execute(
                "INSERT INTO cycling_logs (date, km, minutes, context, note)
                 VALUES (?1,?2,?3,?4,?5)",
                params![date.format("%Y-%m-%d").to_string(), km, minutes, context, note],
            )?;
            let xp = km.map(|k| (k.max(1.0)) as i64 * 5).unwrap_or(5);
            award_xp(conn, now, "Cardio / Cycling", "health", xp, "ride logged")?;
            let summary = match km {
                Some(k) => format!("Ride logged — {k:.1} km ({context}, +{xp} Cardio XP)"),
                None => format!("Ride logged ({context}, +{xp} Cardio XP)"),
            };
            vault.append_daily(date, &hm, &summary)?;
            Ok(Outcome { summary })
        }

        FrancisAction::AddTask { title, branch, due_date } => {
            conn.execute(
                "INSERT INTO tasks (title, branch, due_date, created) VALUES (?1,?2,?3,?4)",
                params![
                    title,
                    branch.unwrap_or_else(|| "routine".into()),
                    due_date,
                    now.format("%Y-%m-%dT%H:%M:%S").to_string(),
                ],
            )?;
            Ok(Outcome { summary: format!("Task added: {title}") })
        }

        FrancisAction::CompleteTask { id, title } => {
            let n = match (id, title.as_deref()) {
                (Some(id), _) => {
                    conn.execute("UPDATE tasks SET done = 1 WHERE id = ?1", [id])?
                }
                (None, Some(t)) => conn.execute(
                    "UPDATE tasks SET done = 1
                     WHERE done = 0 AND title LIKE '%' || ?1 || '%' COLLATE NOCASE",
                    [t],
                )?,
                (None, None) => {
                    return Err(Error::InvalidAction("complete_task needs id or title".into()))
                }
            };
            if n == 0 {
                return Err(Error::InvalidAction("no matching open task".into()));
            }
            Ok(Outcome { summary: format!("Ticked off {n} task(s)") })
        }

        FrancisAction::TrackDaily { tracker, value, date: d } => {
            let d = parse_date_or(d.as_deref(), date)?;
            let tracker_id: Option<i64> = conn
                .query_row(
                    "SELECT id FROM trackers WHERE name = ?1 COLLATE NOCASE",
                    [&tracker],
                    |r| r.get(0),
                )
                .optional()?;
            let tracker_id = tracker_id.ok_or_else(|| {
                Error::InvalidAction(format!(
                    "unknown tracker '{tracker}' — use add_tracker first"
                ))
            })?;
            conn.execute(
                "INSERT INTO tracker_values (tracker_id, date, value) VALUES (?1,?2,?3)
                 ON CONFLICT(tracker_id, date) DO UPDATE SET value = excluded.value",
                params![tracker_id, d.format("%Y-%m-%d").to_string(), value],
            )?;
            Ok(Outcome { summary: format!("{tracker} = {value}") })
        }

        FrancisAction::AddTracker { name, unit } => {
            conn.execute(
                "INSERT OR IGNORE INTO trackers (name, unit, created) VALUES (?1,?2,?3)",
                params![name, unit, now.format("%Y-%m-%dT%H:%M:%S").to_string()],
            )?;
            Ok(Outcome { summary: format!("Now tracking '{name}' daily") })
        }

        FrancisAction::AddIdea { title, platform, tags, body } => {
            let slug: String = title
                .to_lowercase()
                .chars()
                .map(|c| if c.is_alphanumeric() { c } else { '-' })
                .collect::<String>()
                .split('-')
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("-");
            let tags_s = tags.clone().unwrap_or_default();
            let note_id = vault.write_note(
                &format!("30-content/ideas/{slug}.md"),
                &[("type", "idea"), ("branch", "content"), ("tags", &tags_s)],
                body.as_deref().unwrap_or(&title),
            )?;
            conn.execute(
                "INSERT INTO content_items (title, platform, stage, tags, created, note_id)
                 VALUES (?1,?2,'idea',?3,?4,?5)",
                params![
                    title,
                    platform.unwrap_or_else(|| "ig".into()),
                    tags_s,
                    now.format("%Y-%m-%dT%H:%M:%S").to_string(),
                    note_id,
                ],
            )?;
            award_xp(conn, now, "Ideation Volume", "content", 10, "idea banked")?;
            Ok(Outcome { summary: format!("Idea banked: {title} (+10 Ideation XP)") })
        }

        FrancisAction::MoveContentStage { id, title, stage } => {
            const STAGES: &[&str] = &[
                "idea", "script", "recording", "clip_gathering",
                "editing", "publishing", "tracking",
            ];
            if !STAGES.contains(&stage.as_str()) {
                return Err(Error::InvalidAction(format!(
                    "stage must be one of {STAGES:?}"
                )));
            }
            let n = match (id, title.as_deref()) {
                (Some(id), _) => conn.execute(
                    "UPDATE content_items SET stage = ?1,
                       published_at = CASE WHEN ?1 = 'publishing' THEN ?2 ELSE published_at END
                     WHERE id = ?3",
                    params![stage, now.format("%Y-%m-%dT%H:%M:%S").to_string(), id],
                )?,
                (None, Some(t)) => conn.execute(
                    "UPDATE content_items SET stage = ?1,
                       published_at = CASE WHEN ?1 = 'publishing' THEN ?2 ELSE published_at END
                     WHERE title LIKE '%' || ?3 || '%' COLLATE NOCASE",
                    params![stage, now.format("%Y-%m-%dT%H:%M:%S").to_string(), t],
                )?,
                (None, None) => {
                    return Err(Error::InvalidAction("move_content_stage needs id or title".into()))
                }
            };
            if n == 0 {
                return Err(Error::InvalidAction("no matching content item".into()));
            }
            let summary = format!("Moved to {stage}");
            vault.append_daily(date, &hm, &format!("Content: {summary}"))?;
            Ok(Outcome { summary })
        }

        FrancisAction::LogWatch { title, kind, progress, rating, status } => {
            let existing: Option<i64> = conn
                .query_row(
                    "SELECT id FROM watch_items WHERE title LIKE '%' || ?1 || '%' COLLATE NOCASE",
                    [&title],
                    |r| r.get(0),
                )
                .optional()?;
            match existing {
                Some(id) => {
                    conn.execute(
                        "UPDATE watch_items SET
                           progress = COALESCE(?1, progress),
                           rating   = COALESCE(?2, rating),
                           status   = COALESCE(?3, status)
                         WHERE id = ?4",
                        params![progress, rating, status.clone(), id],
                    )?;
                }
                None => {
                    conn.execute(
                        "INSERT INTO watch_items (title, kind, progress, rating, status)
                         VALUES (?1,?2,?3,?4,?5)",
                        params![
                            title,
                            kind.unwrap_or_else(|| "show".into()),
                            progress,
                            rating,
                            status.clone().unwrap_or_else(|| "active".into()),
                        ],
                    )?;
                }
            }
            if status.as_deref() == Some("done") {
                award_xp(conn, now, "Completion Rate", "personal", 30, "finished")?;
            }
            Ok(Outcome { summary: format!("Updated: {title}") })
        }

        FrancisAction::AddXp { skill, branch, xp, reason } => {
            let branch = branch.unwrap_or_else(|| "personal".into());
            award_xp(conn, now, &skill, &branch, xp, reason.as_deref().unwrap_or("manual"))?;
            Ok(Outcome { summary: format!("+{xp} XP → {skill}") })
        }

        FrancisAction::AddGrocery { name, est_cost } => {
            conn.execute(
                "INSERT INTO grocery_items (name, est_cost_paise) VALUES (?1,?2)",
                params![name, est_cost.map(|c| (c * 100.0).round() as i64)],
            )?;
            Ok(Outcome { summary: format!("On the grocery list: {name}") })
        }

        FrancisAction::SetGoalSaved { name, saved } => {
            let n = conn.execute(
                "UPDATE goals SET saved_paise = ?1 WHERE name LIKE '%' || ?2 || '%' COLLATE NOCASE",
                params![(saved * 100.0).round() as i64, name],
            )?;
            if n == 0 {
                return Err(Error::InvalidAction(format!("no goal matching '{name}'")));
            }
            Ok(Outcome { summary: format!("{name}: ₹{saved:.0} saved") })
        }

        FrancisAction::RateDay { rating, mood, highlights } => {
            let rel = vault.append_daily(date, &hm, "Day closed.")?;
            conn.execute(
                "INSERT INTO captains_log (date, rating, mood, highlights, vault_path)
                 VALUES (?1,?2,?3,?4,?5)
                 ON CONFLICT(date) DO UPDATE SET
                   rating     = COALESCE(excluded.rating, rating),
                   mood       = COALESCE(excluded.mood, mood),
                   highlights = COALESCE(excluded.highlights, highlights)",
                params![
                    date.format("%Y-%m-%d").to_string(),
                    rating,
                    mood,
                    highlights.map(|h| serde_json::to_string(&h).unwrap_or_default()),
                    rel,
                ],
            )?;
            Ok(Outcome { summary: "Captain's Log sealed for today".into() })
        }
    }
}

fn parse_date_or(s: Option<&str>, default: NaiveDate) -> Result<NaiveDate> {
    match s {
        None => Ok(default),
        Some(s) => NaiveDate::parse_from_str(s, "%Y-%m-%d")
            .map_err(|_| Error::InvalidAction(format!("bad date '{s}', want YYYY-MM-DD"))),
    }
}

fn find_or_create_category(conn: &Connection, name: &str) -> Result<i64> {
    if let Some(id) = conn
        .query_row(
            "SELECT id FROM categories WHERE name = ?1 COLLATE NOCASE",
            [name],
            |r| r.get::<_, i64>(0),
        )
        .optional()?
    {
        return Ok(id);
    }
    conn.execute("INSERT INTO categories (name) VALUES (?1)", [name])?;
    Ok(conn.last_insert_rowid())
}

/// "today = X day" — the split focus for a date, from the gym_split table.
pub fn todays_split(conn: &Connection, date: NaiveDate) -> Result<Option<String>> {
    let dow = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"]
        [date.weekday().num_days_from_monday() as usize];
    Ok(conn
        .query_row("SELECT focus FROM gym_split WHERE dow = ?1", [dow], |r| r.get(0))
        .optional()?)
}

fn award_xp(
    conn: &Connection,
    now: NaiveDateTime,
    skill: &str,
    branch: &str,
    xp: i64,
    reason: &str,
) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO skills (name, branch) VALUES (?1, ?2)",
        params![skill, branch],
    )?;
    conn.execute(
        "UPDATE skills SET xp = xp + ?1 WHERE name = ?2 AND branch = ?3",
        params![xp, skill, branch],
    )?;
    let skill_id: i64 = conn.query_row(
        "SELECT id FROM skills WHERE name = ?1 AND branch = ?2",
        params![skill, branch],
        |r| r.get(0),
    )?;
    conn.execute(
        "INSERT INTO xp_events (skill_id, xp, reason, ts) VALUES (?1,?2,?3,?4)",
        params![skill_id, xp, reason, now.format("%Y-%m-%dT%H:%M:%S").to_string()],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    fn setup() -> (Connection, Vault, tempfile::TempDir, NaiveDateTime) {
        let conn = db::open_in_memory().unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let vault = Vault::open(tmp.path()).unwrap();
        let now = NaiveDate::from_ymd_opt(2026, 7, 8) // a Wednesday
            .unwrap()
            .and_hms_opt(13, 30, 0)
            .unwrap();
        (conn, vault, tmp, now)
    }

    #[test]
    fn log_transaction_from_model_json() {
        let (conn, vault, _tmp, now) = setup();
        let out = dispatch_json(
            &conn,
            &vault,
            now,
            r#"{"action":"log_transaction","amount":450,"category":"Food & Dining","merchant":"Swiggy","tags":"impulse"}"#,
        )
        .unwrap();
        assert!(out.summary.contains("₹450"));
        let (paise, tags): (i64, String) = conn
            .query_row("SELECT amount_paise, tags FROM transactions", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        assert_eq!(paise, 45_000);
        assert_eq!(tags, "impulse");
        // and it landed in the Captain's Log
        let log = vault.read_note("70-journal/2026-07-08.md").unwrap();
        assert!(log.contains("₹450"));
    }

    #[test]
    fn workout_defaults_to_split_day_and_awards_xp() {
        let (conn, vault, _tmp, now) = setup();
        conn.execute("INSERT INTO gym_split (dow, focus) VALUES ('WE','Legs')", [])
            .unwrap();
        let out = dispatch_json(&conn, &vault, now, r#"{"action":"log_workout"}"#).unwrap();
        assert!(out.summary.contains("Legs"), "{}", out.summary);
        let xp: i64 = conn
            .query_row(
                "SELECT xp FROM skills WHERE name='Consistency'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(xp, 20);
    }

    #[test]
    fn idea_creates_vault_note_and_board_card() {
        let (conn, vault, _tmp, now) = setup();
        dispatch_json(
            &conn,
            &vault,
            now,
            r#"{"action":"add_idea","title":"Why tank armor is sloped","platform":"yt","tags":"military,hook"}"#,
        )
        .unwrap();
        let (stage, note_id): (String, String) = conn
            .query_row("SELECT stage, note_id FROM content_items", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        assert_eq!(stage, "idea");
        assert!(vault.read_note(&format!("{note_id}.md")).is_ok());
    }

    #[test]
    fn unknown_action_is_a_clean_error() {
        let (conn, vault, _tmp, now) = setup();
        let err = dispatch_json(&conn, &vault, now, r#"{"action":"rm_rf_slash"}"#);
        assert!(err.is_err());
    }

    #[test]
    fn tracker_roundtrip_and_upsert() {
        let (conn, vault, _tmp, now) = setup();
        dispatch_json(&conn, &vault, now, r#"{"action":"add_tracker","name":"Water","unit":"ml"}"#)
            .unwrap();
        dispatch_json(&conn, &vault, now, r#"{"action":"track_daily","tracker":"water","value":"1500"}"#)
            .unwrap();
        dispatch_json(&conn, &vault, now, r#"{"action":"track_daily","tracker":"Water","value":"2000"}"#)
            .unwrap();
        let v: String = conn
            .query_row("SELECT value FROM tracker_values", [], |r| r.get(0))
            .unwrap();
        assert_eq!(v, "2000");
    }
}
