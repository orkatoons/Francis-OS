import type { CalendarAnchor, Snapshot } from "../types";

const DOWS = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];
const DOW_LABEL: Record<string, string> = {
  MO: "Mon", TU: "Tue", WE: "Wed", TH: "Thu", FR: "Fri", SA: "Sat", SU: "Sun",
};

function occursOn(a: CalendarAnchor, dow: string): boolean {
  if (a.freq === "daily") return true;
  if (a.freq === "weekly") return (a.byday ?? "").includes(dow);
  return false;
}

// The calendar is the spine: every domain writes into one timeline.
export default function CalendarView({ snap }: { snap: Snapshot }) {
  const weekly = snap.calendar.filter((a) => a.freq === "daily" || a.freq === "weekly");
  const monthly = snap.calendar.filter((a) => a.freq === "monthly");
  const oneOffs = snap.calendar
    .filter((a) => a.date !== null)
    .sort((x, y) => (x.date! < y.date! ? -1 : 1));
  const todayDow = DOWS[(new Date().getDay() + 6) % 7];

  return (
    <>
      <div className="view-title"><em>CALENDAR</em> — the spine every branch writes into</div>

      <div className="panel" style={{ marginBottom: 14 }}>
        <h3>Weekly Routine <span className="tag">v1.1 FINAL</span></h3>
        <div className="kanban" style={{ gridTemplateColumns: "repeat(7, 1fr)" }}>
          {DOWS.map((d) => (
            <div className="col" key={d} style={d === todayDow ? { borderColor: "var(--cyan-dim)" } : undefined}>
              <h4>
                {DOW_LABEL[d]}
                {d === todayDow && <span style={{ color: "var(--cyan)" }}>●</span>}
              </h4>
              {snap.gym_split
                .filter((g) => g.dow === d)
                .map((g) => (
                  <div className="card" key={g.focus}>
                    <span className="plat">GYM</span>
                    <div>{g.focus}</div>
                  </div>
                ))}
              {weekly
                .filter((a) => occursOn(a, d))
                .map((a) => (
                  <div className="card" key={a.title} title={a.notes ?? ""}>
                    <span className="plat">
                      {a.start_time ?? ""}{a.end_time ? `–${a.end_time}` : ""}
                    </span>
                    <div>{a.title}</div>
                  </div>
                ))}
            </div>
          ))}
        </div>
      </div>

      <div className="grid cols-2">
        <div className="panel">
          <h3>Monthly Anchors</h3>
          <ul className="plain-list">
            {monthly.map((a) => (
              <li key={a.title} title={a.notes ?? ""}>
                <span>{a.title}</span>
                <span className="dim">day {a.bymonthday}{a.start_time ? ` · ${a.start_time}` : ""}</span>
              </li>
            ))}
          </ul>
        </div>

        <div className="panel">
          <h3>Upcoming Dates <span className="tag">finance seeds the spine</span></h3>
          <ul className="plain-list">
            {oneOffs.map((a) => (
              <li key={a.title} title={a.notes ?? ""}>
                <span>{a.title}</span>
                <span className="dim num">{a.date}</span>
              </li>
            ))}
          </ul>
        </div>
      </div>
    </>
  );
}
