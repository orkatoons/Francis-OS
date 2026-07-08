// The HUD's only door to the stores. Inside the Tauri shell it calls the
// Rust commands; in a plain browser (npm run dev) it serves the mock so
// the HUD is developable anywhere.

import type { Snapshot } from "./types";
import { mockDispatch, mockSnapshot } from "./mock";

type TauriGlobal = {
  core: { invoke: (cmd: string, args?: Record<string, unknown>) => Promise<unknown> };
};

const tauri = (): TauriGlobal | null =>
  (window as unknown as { __TAURI__?: TauriGlobal }).__TAURI__ ?? null;

export const isDesktop = (): boolean => tauri() !== null;

export async function fetchSnapshot(): Promise<Snapshot> {
  const t = tauri();
  if (t) return (await t.core.invoke("snapshot")) as Snapshot;
  return structuredClone(mockSnapshot);
}

export async function dispatchAction(action: Record<string, unknown>): Promise<string> {
  const t = tauri();
  const json = JSON.stringify(action);
  if (t) {
    const out = (await t.core.invoke("dispatch", { actionJson: json })) as { summary: string };
    return out.summary;
  }
  return mockDispatch(json).summary;
}

export interface SayResult {
  route: "local" | "cloud";
  summary?: string;
  context?: unknown;
}

export async function francisSay(utterance: string, forceDeep = false): Promise<SayResult> {
  const t = tauri();
  if (t) {
    return (await t.core.invoke("francis_say", {
      utterance,
      forceDeep,
    })) as SayResult;
  }
  return {
    route: forceDeep ? "cloud" : "local",
    summary: `mock: heard "${utterance}" (running without the Tauri shell)`,
  };
}

export async function readNote(relPath: string): Promise<string> {
  const t = tauri();
  if (t) return (await t.core.invoke("read_note", { relPath })) as string;
  return `---\ntype: captains-log\n---\n\n(mock) Vault note ${relPath} — run inside the desktop shell to read real files.`;
}
