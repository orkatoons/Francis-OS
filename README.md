# Francis-OS

A local-first, cinematic, gamified **life command center** — Stark/Batman
HUD on the surface, plain files underneath. See, plan, and log your whole
life from one desktop screen, by hand or by talking to **Francis**.

> Files are truth; the HUD is a lens. The calendar is the spine.
> Full spec: [`docs/master-plan.md`](docs/master-plan.md).

## Architecture

```
┌─────────────────────────── HUD (Tauri, hud/) ───────────────────────────┐
│  Overview · Calendar · Captain's Log · Finance · Health · Content ·     │
│  Personal · Skills/XP · Daily Tracker · Francis command bar             │
└──────────────────────────────┬───────────────────────────────────────────┘
                    thin commands (src-tauri/)
┌──────────────────────────────┴───────────────────────────────────────────┐
│                      francis-core (core/) — all logic, tested            │
│  actions: model JSON → deterministic writes    queries: HUD lenses       │
│  francis: local/cloud routing + Ollama client  seed: v1.1 baseline       │
└──────────┬──────────────────────────────────────────────┬────────────────┘
   Ledger (SQLite)                                 Vault (markdown)
   transactions · budgets · goals · tax ·          ideas · scripts · journal
   calendar · workouts · content · skills/XP ·     (Captain's Log) · skills ·
   trackers · watch/read                           knowledge — the graph
```

**Francis** is split by reasoning-depth × frequency:

- **Francis-local** — a ~7B model (4-bit, Ollama) emits strict-JSON actions
  for quick logs: `"log 450 lunch from swiggy"` →
  `{"action":"log_transaction","amount":450,…}` → the dispatcher runs the
  SQL. Free, offline, instant; the model sleeps between uses.
- **Francis-cloud** — Claude, batched and scheduled: morning brief, evening
  wrap → Captain's Log, experiment analysis, batch transaction
  categorization. Prompts live in [`francis/prompts/`](francis/prompts/),
  the action contract in [`francis/actions.schema.json`](francis/actions.schema.json).

## Repository layout

| Path | What |
|---|---|
| `core/` | `francis-core` Rust crate — schema, dispatcher, queries, seed, vault, routing. Fully unit-tested (`cargo test`). |
| `src-tauri/` | Desktop shell — thin Tauri commands over the core. |
| `hud/` | Vite + React HUD. Runs in a browser with mock data, or inside Tauri against the real stores. |
| `francis/` | Prompts (local system, morning brief, evening wrap, batch categorization) + JSON action schema. |
| `vault/` | Vault template — hub notes and folder structure copied to your data dir on first run. |
| `docs/` | Consolidated master plan + raw extracts of v0.3/v1.0/v1.1. |

## Quickstart

### Desktop (the real thing)

Prereqs: Rust, Node 20+, [Tauri v2 system deps](https://v2.tauri.app/start/prerequisites/)
(webkit2gtk on Linux), and [Ollama](https://ollama.com) for Francis-local.

```bash
ollama pull qwen2.5:7b-instruct-q4_K_M   # or the current best ~7B tool-caller
npm --prefix hud install
cd src-tauri && cargo run                # dev window; `cargo tauri build` to bundle
```

First boot creates `ledger.db` + `vault/` in the app data dir and seeds the
v1.1 baseline (categories from the real Jan–Jun data, budgets ₹400/₹1,500,
goals, US tax tracker, subscriptions, the full routine spine, gym split,
skills, watching list).

### Browser preview (no Tauri, mock data)

```bash
npm --prefix hud install
npm --prefix hud run dev                 # http://localhost:5173
```

### Tests

```bash
cargo test          # francis-core — dispatcher, budgets, spine, seed
npm --prefix hud run build   # strict tsc + vite
```

## Status vs the build sequence

1. ✅ **Skeleton** — HUD shell, dual store, Francis wiring.
2. ✅ **Cluster A (Money & Fuel)** — finance framework live with real seeds:
   budget-left D/W/M, category baselines, goals, tax tracker, self-transfer
   detection. Diet/meal-prep view. *(6-month import lands via
   `francis/prompts/categorize-batch.md` when the export file arrives.)*
3. ✅ **Cluster B (Time & Output)** — production board, pipeline timeboxes,
   routine + gym split populate the calendar spine.
4. ✅ **Personal** — Play (watching/reading) + Learn (knowledge → Idea Bank).
5. ☐ **Work** — copywriting pipeline, once the agency workflow is known.

Gamification is ON throughout: skills are first-class rows, XP flows from
logged actions (workout → Consistency/Strength, rides → Cardio by km,
ideas → Ideation Volume), levels cost 100 XP more per level.
