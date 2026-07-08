import type { Snapshot } from "../types";

const BRANCH_LABEL: Record<string, string> = {
  health: "🏋️ Health & Training",
  content: "🎬 Content Engine",
  finance: "💰 Finances",
  personal: "🎮📚 Personal",
  work: "✍️ Work",
};

// Skills are first-class nodes with XP/levels — the game layer.
export default function Skills({ snap }: { snap: Snapshot }) {
  const branches = [...new Set(snap.skills.map((s) => s.branch))];

  return (
    <>
      <div className="view-title"><em>SKILLS</em> — every branch levels up</div>
      <div className="grid cols-2">
        {branches.map((b) => (
          <div className="panel" key={b}>
            <h3>{BRANCH_LABEL[b] ?? b}</h3>
            {snap.skills
              .filter((s) => s.branch === b)
              .map((s) => (
                <div className="meter" key={s.name}>
                  <div className="row">
                    <span className="lbl">
                      {s.name} <span className="badge lvl">LV {s.level}</span>
                    </span>
                    <span className="val">
                      {s.xp} XP <span style={{ color: "var(--text-faint)" }}>· {s.xp_to_next} to next</span>
                    </span>
                  </div>
                  <div className="bar">
                    <i className="xp" style={{ width: `${(s.xp / (s.xp + s.xp_to_next)) * 100}%` }} />
                  </div>
                </div>
              ))}
          </div>
        ))}
      </div>
    </>
  );
}
