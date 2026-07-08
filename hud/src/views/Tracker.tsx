import { useState } from "react";
import { dispatchAction } from "../bridge";
import type { Snapshot } from "../types";

// Extensible daily tracker: a configurable list of things tracked every
// day. Add a new one anytime — it joins the list without a rebuild.
export default function Tracker({ snap, onChanged }: { snap: Snapshot; onChanged: () => void }) {
  const [values, setValues] = useState<Record<string, string>>({});
  const [newName, setNewName] = useState("");
  const [newUnit, setNewUnit] = useState("");

  const save = async (tracker: string) => {
    const value = values[tracker];
    if (!value) return;
    await dispatchAction({ action: "track_daily", tracker, value });
    onChanged();
  };

  const addTracker = async () => {
    if (!newName.trim()) return;
    await dispatchAction({
      action: "add_tracker",
      name: newName.trim(),
      ...(newUnit.trim() ? { unit: newUnit.trim() } : {}),
    });
    setNewName("");
    setNewUnit("");
    onChanged();
  };

  return (
    <>
      <div className="view-title"><em>DAILY TRACKER</em> — extensible by design</div>

      <div className="grid cols-2">
        <div className="panel">
          <h3>Today</h3>
          <ul className="plain-list">
            {snap.trackers.map((t) => (
              <li key={t.name}>
                <span>
                  {t.name} <span className="faint">{t.unit ? `(${t.unit})` : ""}</span>
                </span>
                <span style={{ display: "flex", gap: 6, alignItems: "center" }}>
                  <span className="dim num">{t.today ?? "—"}</span>
                  <input
                    style={{
                      width: 90, background: "#0a1420", border: "1px solid var(--line-bright)",
                      color: "var(--text)", borderRadius: 6, padding: "4px 8px", font: "12px var(--mono)",
                    }}
                    placeholder="value"
                    value={values[t.name] ?? ""}
                    onChange={(e) => setValues({ ...values, [t.name]: e.target.value })}
                    onKeyDown={(e) => e.key === "Enter" && save(t.name)}
                  />
                </span>
              </li>
            ))}
          </ul>
        </div>

        <div className="panel">
          <h3>Add a tracked item <span className="tag">no rebuild needed</span></h3>
          <div style={{ display: "flex", gap: 8 }}>
            <input
              style={{
                flex: 2, background: "#0a1420", border: "1px solid var(--line-bright)",
                color: "var(--text)", borderRadius: 6, padding: "8px 10px", font: "13px var(--sans)",
              }}
              placeholder="name — e.g. Water"
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
            />
            <input
              style={{
                flex: 1, background: "#0a1420", border: "1px solid var(--line-bright)",
                color: "var(--text)", borderRadius: 6, padding: "8px 10px", font: "13px var(--sans)",
              }}
              placeholder="unit — ml, hrs, bool"
              value={newUnit}
              onChange={(e) => setNewUnit(e.target.value)}
            />
            <button
              style={{
                background: "rgba(64,224,255,0.1)", color: "var(--cyan)",
                border: "1px solid var(--cyan-dim)", borderRadius: 6, padding: "8px 14px",
                font: "600 12px var(--mono)", cursor: "pointer",
              }}
              onClick={addTracker}
            >
              ADD
            </button>
          </div>
          <div style={{ fontSize: 11.5, color: "var(--text-faint)", marginTop: 10 }}>
            Or just tell Francis: "track water daily in ml" · "water 1500".
          </div>
        </div>
      </div>
    </>
  );
}
