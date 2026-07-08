import type { Snapshot } from "../types";

const STAGES = [
  "idea", "script", "recording", "clip_gathering", "editing", "publishing", "tracking",
] as const;

// Production board: Idea → Script → Recording → Clip Gathering → Editing →
// Publishing → Tracking. Cadence: 1 IG/week + 1 YT/2 weeks.
export default function Content({ snap }: { snap: Snapshot }) {
  return (
    <>
      <div className="view-title">
        <em>CONTENT ENGINE</em> — 1 IG / week · 1 YT / 2 weeks · monthly planning ritual seeds the calendar
      </div>

      <div className="panel" style={{ marginBottom: 14 }}>
        <h3>Production Board <span className="tag">say "idea: …" to bank one</span></h3>
        <div className="kanban">
          {STAGES.map((s) => {
            const cards = snap.content.filter((c) => c.stage === s);
            return (
              <div className="col" key={s}>
                <h4>
                  {s.replace("_", " ")}
                  <span>{cards.length || ""}</span>
                </h4>
                {cards.map((c) => (
                  <div className="card" key={c.id}>
                    <span className="plat">{c.platform.toUpperCase()}</span>
                    <div>{c.title}</div>
                    {c.tags && <div className="tags">{c.tags}</div>}
                  </div>
                ))}
              </div>
            );
          })}
        </div>
      </div>

      <div className="grid cols-2">
        <div className="panel">
          <h3>Pipeline Timeboxes</h3>
          <ul className="plain-list">
            <li><span>IG reel (~5h)</span><span className="dim">ideation 30–45m · script 1.5h · record 30m · clips 30–45m · edit 1.5–2h</span></li>
            <li><span>YT video</span><span className="dim">ideation 30–45m · script ≥2h · storyboard 1–2h · record ~30m · edit 4–8h</span></li>
            <li><span>Weekday evenings</span><span className="dim">IG work, home ~19:20 · Fridays ≈ zero</span></li>
            <li><span>Weekends</span><span className="dim">2–3 hrs/day · shoot often rides with the weekend cycle (~08:00–13:00)</span></li>
          </ul>
        </div>
        <div className="panel">
          <h3>Experiment Framework <span className="tag">hypothesis → variant → verdict</span></h3>
          <div style={{ fontSize: 12.5, color: "var(--text-dim)", lineHeight: 1.6 }}>
            Every experiment is a Vault note linked to its metrics row, so lessons
            (e.g. "facts mid-video &gt; up-front") stay permanent and queryable.
            Analyse on demand via cloud Francis — the Learn log auto-suggests reel ideas.
          </div>
        </div>
      </div>
    </>
  );
}
