import type { Snapshot } from "../types";

const KIND_ICO: Record<string, string> = { show: "▶", movie: "🎬", game: "◆", book: "▤" };

export default function Personal({ snap }: { snap: Snapshot }) {
  const learn = snap.skills.filter(
    (s) => s.branch === "personal" && ["Military", "Automotive", "History"].includes(s.name),
  );
  const play = snap.skills.filter(
    (s) => s.branch === "personal" && !["Military", "Automotive", "History"].includes(s.name),
  );

  return (
    <>
      <div className="view-title"><em>PERSONAL</em> — Play + Learn</div>

      <div className="grid cols-2" style={{ marginBottom: 14 }}>
        <div className="panel">
          <h3>Play <span className="tag">say "finished orville s2e4"</span></h3>
          <ul className="plain-list">
            {snap.watch.map((w) => (
              <li key={w.title}>
                <span>
                  <span style={{ marginRight: 8, color: "var(--cyan)" }}>{KIND_ICO[w.kind] ?? "•"}</span>
                  {w.title}
                </span>
                <span className="dim num">
                  {w.progress ?? "—"} {w.rating ? `· ${w.rating}★` : ""} · {w.status}
                </span>
              </li>
            ))}
          </ul>
        </div>

        <div className="panel">
          <h3>Learn <span className="tag">conscious consumption</span></h3>
          <div style={{ fontSize: 12.5, color: "var(--text-dim)", lineHeight: 1.6, marginBottom: 12 }}>
            Knowledge Log lives in the Vault (<span className="num">50-personal/knowledge</span>),
            tagged by interest — military scenarios / equipment / history, cars — types /
            mechanics. Notes join the graph and cross-link into the Content Idea Bank.
          </div>
          {learn.map((s) => (
            <div className="meter" key={s.name}>
              <div className="row">
                <span className="lbl">{s.name} <span className="badge lvl">LV {s.level}</span></span>
                <span className="val">{s.xp} XP</span>
              </div>
              <div className="bar">
                <i className="xp" style={{ width: `${(s.xp / (s.xp + s.xp_to_next)) * 100}%` }} />
              </div>
            </div>
          ))}
        </div>
      </div>

      <div className="panel">
        <h3>Play Skills</h3>
        <div className="grid cols-3">
          {play.map((s) => (
            <div className="meter" key={s.name}>
              <div className="row">
                <span className="lbl">{s.name} <span className="badge lvl">LV {s.level}</span></span>
                <span className="val">{s.xp} XP</span>
              </div>
              <div className="bar">
                <i className="xp" style={{ width: `${(s.xp / (s.xp + s.xp_to_next)) * 100}%` }} />
              </div>
            </div>
          ))}
        </div>
      </div>
    </>
  );
}
