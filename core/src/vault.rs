//! The Vault: plain markdown, wiki-linked, frontmatter-tagged.
//! Any editor (or model) can operate on it — no lock-in.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use chrono::NaiveDate;

use crate::Result;

/// Folders every vault has. Branch → module → atomic note.
pub const VAULT_DIRS: &[&str] = &[
    "00-hub",
    "10-health",
    "20-work",
    "30-content/ideas",
    "30-content/scripts",
    "40-finance",
    "50-personal/knowledge",
    "50-personal/play",
    "60-skills",
    "70-journal",       // Captain's Log entries, one file per day
    "80-experiments",
];

pub struct Vault {
    root: PathBuf,
}

impl Vault {
    /// Open a vault rooted at `root`, creating the folder skeleton if needed.
    pub fn open<P: AsRef<Path>>(root: P) -> Result<Self> {
        let root = root.as_ref().to_path_buf();
        for dir in VAULT_DIRS {
            fs::create_dir_all(root.join(dir))?;
        }
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Create (or overwrite) a note with YAML frontmatter.
    /// `rel_path` is relative to the vault root, e.g. `30-content/ideas/hook-tests.md`.
    /// Returns the note id (the relative path without extension).
    pub fn write_note(
        &self,
        rel_path: &str,
        frontmatter: &[(&str, &str)],
        body: &str,
    ) -> Result<String> {
        let path = self.root.join(rel_path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut content = String::from("---\n");
        for (k, v) in frontmatter {
            content.push_str(&format!("{k}: {v}\n"));
        }
        content.push_str("---\n\n");
        content.push_str(body);
        if !body.ends_with('\n') {
            content.push('\n');
        }
        fs::write(&path, content)?;
        Ok(rel_path.trim_end_matches(".md").to_string())
    }

    /// Append a timestamped line to today's Captain's Log entry,
    /// creating the file (with frontmatter) on first write of the day.
    /// Returns the vault-relative path of the entry.
    pub fn append_daily(&self, date: NaiveDate, time: &str, text: &str) -> Result<String> {
        let rel = format!("70-journal/{}.md", date.format("%Y-%m-%d"));
        let path = self.root.join(&rel);
        if !path.exists() {
            let header = format!(
                "---\ntype: captains-log\ndate: {}\n---\n\n# Captain's Log — {}\n\n",
                date.format("%Y-%m-%d"),
                date.format("%A, %d %B %Y"),
            );
            fs::write(&path, header)?;
        }
        let mut f = fs::OpenOptions::new().append(true).open(&path)?;
        writeln!(f, "- **{time}** — {text}")?;
        Ok(rel)
    }

    pub fn read_note(&self, rel_path: &str) -> Result<String> {
        Ok(fs::read_to_string(self.root.join(rel_path))?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vault_scaffold_note_and_daily_append() {
        let tmp = tempfile::tempdir().unwrap();
        let vault = Vault::open(tmp.path()).unwrap();
        assert!(tmp.path().join("70-journal").is_dir());

        let id = vault
            .write_note(
                "30-content/ideas/tank-video.md",
                &[("type", "idea"), ("branch", "content"), ("tags", "military, hook")],
                "Why tank armor is sloped — 60s explainer.",
            )
            .unwrap();
        assert_eq!(id, "30-content/ideas/tank-video");

        let date = NaiveDate::from_ymd_opt(2026, 7, 8).unwrap();
        vault.append_daily(date, "08:10", "Gym done — chest day.").unwrap();
        vault.append_daily(date, "21:40", "Logged ₹450 lunch.").unwrap();
        let entry = vault.read_note("70-journal/2026-07-08.md").unwrap();
        assert!(entry.contains("type: captains-log"));
        assert!(entry.contains("Gym done"));
        assert!(entry.contains("Logged ₹450 lunch."));
    }
}
