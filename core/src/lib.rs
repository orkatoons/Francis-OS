//! francis-core — the brain of Francis-OS.
//!
//! Dual store, local-first:
//! - **Ledger**: a single SQLite file for everything queryable
//!   (transactions, budgets, goals, calendar, workouts, tracker, XP…).
//! - **Vault**: plain markdown with frontmatter — ideas, scripts,
//!   journals, skill pages. The graph.
//!
//! Francis (local 7B or Claude cloud) never touches the stores directly:
//! it emits JSON actions, and the deterministic dispatcher in [`actions`]
//! performs the writes. JSON is how Francis speaks, not where data lives.

pub mod actions;
pub mod db;
pub mod error;
pub mod francis;
pub mod queries;
pub mod seed;
pub mod vault;

pub use error::{Error, Result};

// Re-exported so shells (Tauri) use the exact same rusqlite build.
pub use rusqlite;
