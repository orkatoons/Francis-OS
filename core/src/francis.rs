//! Francis wiring: routing (local vs cloud), the local Ollama client,
//! and context assembly for the cloud briefing prompts.
//!
//! Routing rule (by reasoning-depth × frequency):
//! - **Local** (Qwen-class 7B, 4-bit, Ollama): frequent, structured,
//!   low-reasoning — quick logs, "today = X day", lookups. Free, offline.
//! - **Cloud** (Claude): rare, high-value — morning brief, cross-branch
//!   suggestions, experiment analysis, batch categorization, Captain's Log
//!   narrative. Batched and scheduled so daily credits stay tiny.

use chrono::NaiveDate;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::queries;
use crate::{Error, Result};

#[derive(Debug, PartialEq, Eq, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Route {
    Local,
    Cloud,
}

/// Heuristic intent router. The HUD auto-routes simple/known intents to
/// local; the "deep" button forces Cloud regardless of what this says.
pub fn route(utterance: &str) -> Route {
    let u = utterance.to_lowercase();
    const CLOUD_MARKERS: &[&str] = &[
        "brief", "briefing", "analyse", "analyze", "analysis", "why", "plan my",
        "suggest", "strategy", "review my", "categorize", "categorise",
        "wrap", "retrospective", "how am i doing", "trade-off", "tradeoff",
    ];
    if CLOUD_MARKERS.iter().any(|m| u.contains(m)) {
        Route::Cloud
    } else {
        Route::Local
    }
}

// ─────────────────────── Local: Ollama ───────────────────────

pub struct OllamaClient {
    pub base_url: String, // http://localhost:11434
    pub model: String,    // pick current best ~7B tool-caller at build
}

impl Default for OllamaClient {
    fn default() -> Self {
        Self {
            base_url: "http://localhost:11434".into(),
            model: "qwen2.5:7b-instruct-q4_K_M".into(),
        }
    }
}

#[derive(Serialize)]
struct GenerateReq<'a> {
    model: &'a str,
    system: &'a str,
    prompt: &'a str,
    stream: bool,
    format: &'a str, // "json" — Ollama constrains output to valid JSON
}

#[derive(Deserialize)]
struct GenerateResp {
    response: String,
}

impl OllamaClient {
    /// Utterance → one strict-JSON action string (to feed `actions::dispatch_json`).
    /// The model wakes only for this short generation; Ollama unloads on idle.
    pub fn action_for(&self, system_prompt: &str, utterance: &str) -> Result<String> {
        let req = GenerateReq {
            model: &self.model,
            system: system_prompt,
            prompt: utterance,
            stream: false,
            format: "json",
        };
        let resp: GenerateResp = ureq::post(&format!("{}/api/generate", self.base_url))
            .send_json(&req)
            .map_err(|e| Error::Backend(format!("ollama: {e}")))?
            .into_json()
            .map_err(|e| Error::Backend(format!("ollama response: {e}")))?;
        Ok(resp.response)
    }
}

// ─────────────────────── Cloud: briefing context ───────────────────────

/// Everything the Morning Briefing / Evening Wrap prompt needs, as one JSON
/// blob. The shell pipes this + the prompt template to Claude (one batched
/// call), keeping run-time credits small.
pub fn brief_context(conn: &Connection, date: NaiveDate) -> Result<serde_json::Value> {
    let panel = queries::today_panel(conn, date)?;
    let skills = queries::skills_overview(conn)?;
    let categories = queries::category_spend(conn, date)?;
    Ok(serde_json::json!({
        "date": date.format("%Y-%m-%d").to_string(),
        "today": panel,
        "skills": skills,
        "category_spend": categories,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routing_by_depth() {
        assert_eq!(route("log ₹450 lunch"), Route::Local);
        assert_eq!(route("today = what day?"), Route::Local);
        assert_eq!(route("morning briefing please"), Route::Cloud);
        assert_eq!(route("analyse my spending this month"), Route::Cloud);
        assert_eq!(route("why am I over budget?"), Route::Cloud);
    }
}
