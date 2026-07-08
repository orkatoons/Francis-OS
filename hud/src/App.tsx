import { useCallback, useEffect, useState } from "react";
import { fetchSnapshot, isDesktop } from "./bridge";
import type { Snapshot } from "./types";
import CommandBar from "./components/CommandBar";
import Overview from "./views/Overview";
import Finance from "./views/Finance";
import CalendarView from "./views/CalendarView";
import Content from "./views/Content";
import Health from "./views/Health";
import Personal from "./views/Personal";
import LogView from "./views/LogView";
import Tracker from "./views/Tracker";
import Skills from "./views/Skills";

const VIEWS = [
  { id: "overview", label: "Overview", ico: "◉", section: "Command" },
  { id: "calendar", label: "Calendar", ico: "▦", section: "Command" },
  { id: "log", label: "Captain's Log", ico: "✦", section: "Command" },
  { id: "finance", label: "Finances", ico: "₹", section: "Branches" },
  { id: "health", label: "Health", ico: "⚡", section: "Branches" },
  { id: "content", label: "Content", ico: "▶", section: "Branches" },
  { id: "personal", label: "Personal", ico: "♟", section: "Branches" },
  { id: "skills", label: "Skills / XP", ico: "◆", section: "Game" },
  { id: "tracker", label: "Daily Tracker", ico: "☰", section: "Game" },
] as const;

type ViewId = (typeof VIEWS)[number]["id"];

export default function App() {
  const [snap, setSnap] = useState<Snapshot | null>(null);
  const [view, setView] = useState<ViewId>("overview");
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(() => {
    fetchSnapshot()
      .then((s) => {
        setSnap(s);
        setError(null);
      })
      .catch((e) => setError(String(e)));
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  let sectionShown = "";

  return (
    <div className="app">
      <nav className="sidebar">
        <div className="brand">
          FRANCIS-OS
          <small>LIFE COMMAND CENTER</small>
        </div>
        {VIEWS.map((v) => {
          const header =
            v.section !== sectionShown ? (
              <div className="nav-section" key={`s-${v.section}`}>
                {v.section}
              </div>
            ) : null;
          sectionShown = v.section;
          return (
            <span key={v.id} style={{ display: "contents" }}>
              {header}
              <button
                className={`nav-btn ${view === v.id ? "active" : ""}`}
                onClick={() => setView(v.id)}
              >
                <span className="ico">{v.ico}</span>
                {v.label}
              </button>
            </span>
          );
        })}
        <div className="spacer" />
        <div className="mode">
          {isDesktop() ? (
            <>
              STORES <b>LOCAL</b> · LEDGER + VAULT
            </>
          ) : (
            <>BROWSER PREVIEW · MOCK DATA</>
          )}
        </div>
      </nav>

      <div className="main">
        <div className="view">
          {error && <div className="toast err">{error}</div>}
          {!snap ? (
            <div className="view-title">BOOTING…</div>
          ) : view === "overview" ? (
            <Overview snap={snap} />
          ) : view === "finance" ? (
            <Finance snap={snap} />
          ) : view === "calendar" ? (
            <CalendarView snap={snap} />
          ) : view === "content" ? (
            <Content snap={snap} />
          ) : view === "health" ? (
            <Health snap={snap} />
          ) : view === "personal" ? (
            <Personal snap={snap} />
          ) : view === "log" ? (
            <LogView snap={snap} />
          ) : view === "tracker" ? (
            <Tracker snap={snap} onChanged={refresh} />
          ) : (
            <Skills snap={snap} />
          )}
        </div>
        <CommandBar onDispatched={refresh} />
      </div>
    </div>
  );
}
