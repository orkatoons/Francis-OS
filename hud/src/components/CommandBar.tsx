import { useEffect, useRef, useState } from "react";
import { francisSay } from "../bridge";

// Talk to Francis: quick logs go local (Ollama → JSON action → dispatch);
// "Deep" (or a deep-sounding ask) prepares context for the cloud pass.
export default function CommandBar({ onDispatched }: { onDispatched: () => void }) {
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  const [toast, setToast] = useState<{ msg: string; err: boolean } | null>(null);
  const timer = useRef<number | undefined>(undefined);

  useEffect(() => () => window.clearTimeout(timer.current), []);

  const show = (msg: string, err = false) => {
    setToast({ msg, err });
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setToast(null), 5000);
  };

  const send = async (deep: boolean) => {
    const utterance = text.trim();
    if (!utterance || busy) return;
    setBusy(true);
    try {
      const res = await francisSay(utterance, deep);
      if (res.route === "cloud") {
        show(
          "Deep request — context assembled for cloud Francis (batched Claude call).",
        );
      } else {
        show(res.summary ?? "Done.");
        onDispatched();
      }
      setText("");
    } catch (e) {
      show(String(e), true);
    } finally {
      setBusy(false);
    }
  };

  return (
    <>
      {toast && <div className={`toast ${toast.err ? "err" : ""}`}>{toast.msg}</div>}
      <div className="command-bar">
        <div className="orb" title="Francis" />
        <input
          placeholder='Tell Francis — "log 450 lunch from swiggy" · "chest day done, 55 min" · "idea: sloped tank armor, yt"'
          value={text}
          disabled={busy}
          onChange={(e) => setText(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && send(false)}
        />
        <button onClick={() => send(false)} disabled={busy}>
          SEND
        </button>
        <button className="deep" onClick={() => send(true)} disabled={busy} title="Force the cloud (Claude) path">
          DEEP
        </button>
      </div>
    </>
  );
}
