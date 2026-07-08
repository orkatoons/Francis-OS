import { useState } from "react";
import { readNote } from "../bridge";
import type { Snapshot } from "../types";

// Captain's Log: daily narratives (markdown in the Vault), rating + mood +
// highlights indexed in the Ledger. Scrollable retrospective.
export default function LogView({ snap }: { snap: Snapshot }) {
  const [open, setOpen] = useState<string | null>(null);
  const [body, setBody] = useState<string>("");

  const openEntry = async (path: string) => {
    if (open === path) {
      setOpen(null);
      return;
    }
    setOpen(path);
    setBody("Loading…");
    try {
      setBody(await readNote(path));
    } catch (e) {
      setBody(String(e));
    }
  };

  return (
    <>
      <div className="view-title">
        <em>CAPTAIN'S LOG</em> — evening wrap drafts it, you seal it with a rating
      </div>

      <div className="grid cols-2">
        <div>
          {snap.captains_log.map((e) => {
            let highlights: string[] = [];
            try {
              highlights = e.highlights ? JSON.parse(e.highlights) : [];
            } catch {
              /* stored as plain text — show nothing */
            }
            return (
              <div
                className="panel log-entry"
                key={e.date}
                style={{ marginBottom: 12 }}
                onClick={() => openEntry(e.vault_path)}
              >
                <h3>
                  {e.date}
                  <span className="tag">
                    {e.rating ? `${e.rating}/10` : "unrated"} {e.mood ? `· ${e.mood}` : ""}
                  </span>
                </h3>
                <ul className="plain-list">
                  {highlights.map((h, i) => (
                    <li key={i}><span className="dim">✦ {h}</span></li>
                  ))}
                  {highlights.length === 0 && <li><span className="faint">click to read the entry</span></li>}
                </ul>
              </div>
            );
          })}
          {snap.captains_log.length === 0 && (
            <div className="panel">
              <h3>No entries yet</h3>
              <div style={{ color: "var(--text-dim)", fontSize: 12.5 }}>
                Everything you log lands in today's journal automatically; the evening
                wrap turns it into a narrative. Try "rate the day 8, mood: charged".
              </div>
            </div>
          )}
        </div>

        <div className="panel">
          <h3>{open ?? "Entry"}</h3>
          <pre className="note">{open ? body : "Select an entry to read its journal file."}</pre>
        </div>
      </div>
    </>
  );
}
