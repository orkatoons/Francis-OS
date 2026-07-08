import type { Snapshot } from "../types";

const DOW_LABEL: Record<string, string> = {
  MO: "Mon", TU: "Tue", WE: "Wed", TH: "Thu", FR: "Fri",
};

export default function Health({ snap }: { snap: Snapshot }) {
  const t = snap.today;
  const healthSkills = snap.skills.filter((s) => s.branch === "health");

  return (
    <>
      <div className="view-title">
        <em>HEALTH &amp; TRAINING</em> — gym near PG · cycle casually · 5 days Mon–Fri
      </div>

      <div className="grid cols-3" style={{ marginBottom: 14 }}>
        <div className="panel">
          <h3>The Split <span className="tag">Francis announces the day</span></h3>
          <ul className="plain-list">
            {snap.gym_split.map((g) => (
              <li key={g.dow}>
                <span>
                  {DOW_LABEL[g.dow] ?? g.dow}
                  {t.gym_focus === g.focus && <span className="badge focus" style={{ marginLeft: 8 }}>TODAY</span>}
                </span>
                <span className="dim">{g.focus}</span>
              </li>
            ))}
          </ul>
        </div>

        <div className="panel">
          <h3>Routine</h3>
          <ul className="timeline">
            <li><span className="time">07:30</span><span className="what">Wake · warm water · ~15 min</span></li>
            <li><span className="time">~07:50</span><span className="what">Cycle casually to gym<div className="branch">easy pace — arrive un-sweaty</div></span></li>
            <li><span className="time">08:00</span><span className="what">Workout{t.gym_focus ? ` — ${t.gym_focus}` : ""}</span></li>
            <li><span className="time">~09:05</span><span className="what">Cycle back · bathe · breakfast<div className="branch">pack tiffin (fridge) + laptop</div></span></li>
            <li><span className="time">10:00</span><span className="what">Office<div className="branch">Rapido or cycle, by energy — gym cycle stays on the PG↔gym loop</div></span></li>
          </ul>
        </div>

        <div className="panel">
          <h3>Health XP</h3>
          {healthSkills.map((s) => (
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

      <div className="grid cols-2">
        <div className="panel">
          <h3>Diet &amp; Meal-prep <span className="tag">planned with Finance — one cluster</span></h3>
          <ul className="plain-list">
            <li><span>Breakfast</span><span className="dim">fruits + fresh juices (watermelon, butterfruit), jam + cheese spread, PB open</span></li>
            <li><span>Office lunch</span><span className="dim">tiffin from fridge — assemble-style sandwiches (bread ₹50–60/loaf)</span></li>
            <li><span>Snacks</span><span className="dim">almonds + walnuts (from mum)</span></li>
            <li><span>Dinner</span><span className="dim">at PG some days · rice/chapati</span></li>
            <li><span>Grocery share</span><span className="dim">~₹3k/mo to Varun (maid + housemates)</span></li>
          </ul>
        </div>
        <div className="panel">
          <h3>Cycling</h3>
          <ul className="plain-list">
            <li><span>PG ↔ gym loop</span><span className="dim">daily, casual — the default context</span></li>
            <li><span>Office commute</span><span className="dim">Rapido or cycle, by energy</span></li>
            <li><span>Weekend ride</span><span className="dim">1 morning, spontaneous — Francis asks Thu/Fri: Sat or Sun? Often a shoot (~08:00–13:00)</span></li>
          </ul>
        </div>
      </div>
    </>
  );
}
