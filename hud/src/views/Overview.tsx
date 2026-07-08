import type { Snapshot } from "../types";
import { rupees } from "../types";
import BudgetMeters from "../components/BudgetMeters";

export default function Overview({ snap }: { snap: Snapshot }) {
  const t = snap.today;
  const branchStatus = [
    {
      name: "Finances",
      line: `${rupees(t.budget.day.left_paise)} left today · ${rupees(t.budget.month.left_paise)} this month`,
    },
    {
      name: "Health",
      line: t.gym_focus ? `Today = ${t.gym_focus} day · gym near PG, cycle casually` : "Rest / weekend — cycle morning?",
    },
    {
      name: "Content",
      line: t.content_in_flight.length
        ? `${t.content_in_flight.length} in flight · next: ${t.content_in_flight[0].title} (${t.content_in_flight[0].stage})`
        : "Board clear — bank an idea",
    },
    {
      name: "Personal",
      line: `${snap.watch.filter((w) => w.status === "active").length} active in Play · Learn feeds the Idea Bank`,
    },
    {
      name: "Work",
      line: "Copywriting pipeline — pending agency workflow",
    },
  ];

  return (
    <>
      <div className="day-header">
        <span className="date">{t.weekday.toUpperCase()} · {t.date}</span>
        {t.gym_focus && <span className="badge focus">TODAY = {t.gym_focus.toUpperCase()} DAY</span>}
        <span className="sub">wake 07:30 · office 10:00–18:00 · home ~19:20</span>
      </div>

      {t.nudges.length > 0 && (
        <div style={{ marginBottom: 14 }}>
          {t.nudges.map((n, i) => (
            <div className="nudge" key={i}>{n}</div>
          ))}
        </div>
      )}

      <div className="grid cols-3">
        <div className="panel">
          <h3>Today's Spine <span className="tag">calendar</span></h3>
          <ul className="timeline">
            {t.events.map((e, i) => (
              <li key={i}>
                <span className="time">
                  {e.start_time ?? "—"}{e.end_time ? `–${e.end_time}` : ""}
                </span>
                <span className="what">
                  {e.title}
                  <div className="branch">{e.branch}</div>
                </span>
              </li>
            ))}
            {t.events.length === 0 && <li><span className="what">Open day.</span></li>}
          </ul>
        </div>

        <div className="panel">
          <h3>Budget Left <span className="tag">₹400 wd / ₹1,500 we</span></h3>
          <BudgetMeters b={t.budget} />
        </div>

        <div className="panel">
          <h3>Branch Status</h3>
          <ul className="plain-list">
            {branchStatus.map((b) => (
              <li key={b.name}>
                <span>{b.name}</span>
                <span className="dim" style={{ textAlign: "right" }}>{b.line}</span>
              </li>
            ))}
          </ul>
        </div>

        <div className="panel">
          <h3>Goals <span className="tag">priority order</span></h3>
          {t.goals.map((g) => (
            <div className="meter" key={g.name}>
              <div className="row">
                <span className="lbl">
                  {g.priority}. {g.name} {g.off_pace && <span className="badge warn">off-pace</span>}
                </span>
                <span className="val">
                  {rupees(g.saved_paise)} / {rupees(g.target_paise)}
                  {g.due_date ? ` · ${g.due_date}` : ""}
                </span>
              </div>
              <div className="bar">
                <i className={g.off_pace ? "warn" : ""} style={{ width: `${Math.min(100, g.pct * 100)}%` }} />
              </div>
            </div>
          ))}
        </div>

        <div className="panel">
          <h3>Micro-tasks Due</h3>
          <ul className="plain-list">
            {t.tasks_due.map((task) => (
              <li key={task.id}>
                <span>{task.title}</span>
                <span className="faint">{task.branch}{task.due_date ? ` · ${task.due_date}` : ""}</span>
              </li>
            ))}
            {t.tasks_due.length === 0 && <li><span className="dim">Nothing pending. Rare.</span></li>}
          </ul>
        </div>

        <div className="panel">
          <h3>Content In Flight</h3>
          <ul className="plain-list">
            {t.content_in_flight.map((c) => (
              <li key={c.id}>
                <span>
                  <span className="badge" style={{ marginRight: 8 }}>{c.platform.toUpperCase()}</span>
                  {c.title}
                </span>
                <span className="dim">{c.stage.replace("_", " ")}</span>
              </li>
            ))}
            {t.content_in_flight.length === 0 && <li><span className="dim">Board clear.</span></li>}
          </ul>
        </div>
      </div>
    </>
  );
}
