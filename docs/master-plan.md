# Francis-OS · Master Plan (consolidated)

Primary source: **v1.1** (build-ready, grounded in real transaction data).
v1.0 and v0.3 fill in anything v1.1 marks "unchanged". Raw extracts of all
three versions live in `docs/archive/`.

## 0. Vision

A local-first, cinematic, gamified command center — Stark/Batman HUD on
top, plain files underneath — that lets you see, plan, and log your whole
life from one desktop screen, operated by hand or by talking to Francis,
who plans your day, pushes you toward your goals using what it knows about
you, and asks the questions it needs answered.

## 1. Principles

1. Local-only — all data on your machine.
2. Files are truth; the HUD is a lens (no lock-in).
3. The calendar is the spine — every domain writes into one timeline.
4. Francis is proactive and personal.
5. Every branch → skills, gamified (XP), cinematic look.
6. Frictionless capture (voice/chat or HUD quick-forms).
7. Extensible — add daily-tracked items, skills, tags anytime, no rebuild.

## 2. Architecture

- **Vault** — markdown, wiki-linked: ideas, scripts, journals, hubs, skill
  pages, knowledge notes, client notes. The graph.
- **Ledger** — local SQLite: transactions, budgets, metrics, workout logs,
  watch/read progress, calendar events, daily-tracker values.
- Link convention: Ledger rows carry `note_id`; Vault notes carry
  frontmatter (`type`, `branch`, `ids`, `tags`).
- **HUD** — Tauri desktop app (RAM-light). Reads both stores, holds nothing.

## 3. How Francis works

- **Routing** by reasoning-depth × frequency. Local (~7B, 4-bit, Ollama) =
  frequent structured low-reasoning: quick logs, "today = X day", lookups.
  Cloud (Claude) = rare high-value: morning brief, cross-branch
  suggestions, experiment analysis, batch categorization, Captain's Log
  narrative. The HUD auto-routes; a "deep" button forces Claude.
- **Strain**: 7B Q4 ≈ 5 GB VRAM; wakes only to generate short JSON, Ollama
  auto-unloads on idle. Keep unloaded during games/video editing.
- **JSON ↔ store**: JSON is how Francis speaks, not where data lives.
  `"log ₹450 lunch"` → `{"action":"log_transaction","amount":450,…}` →
  deterministic write-tool runs the SQL INSERT. Markdown via `append_daily`.
- **Credit optimization**: local-first for routine; Claude reserved,
  batched, scheduled (~₹300–500/month).

## 4. Calendar spine — routine (FINAL, v1.1)

- Wake 07:30 → warm water ~15 min → **cycle casually to the gym near the
  PG** (easy pace, arrive un-sweaty) → workout → cycle back → bathe →
  breakfast → pack tiffin (fridge) + laptop → office.
- Office Mon–Fri 10:00–18:00 (Indiranagar). Leave ~19:00 (realistic) →
  home ~19:20–19:30.
- Gym 5 days Mon–Fri near PG. Split (default, confirm): Mon Chest · Tue
  Back · Wed Legs · Thu Shoulders · Fri Arms. Francis announces the day.
- Office commute: Rapido or cycle, by energy (gym cycle stays on the
  PG↔gym loop).
- Weekend cycling: 1 morning, spontaneous → Francis nudges Thu/Fri
  "Sat or Sun?"; often doubles as a content shoot (~08:00–13:00).
- Content blocks: weekday evenings; Fridays ≈ zero; weekends 2–3 hrs/day.
- Finance dates seed the spine: salary, rent, EMIs, renewals, tax deadlines.

## 5. Proactive layer — Briefing Loop

Morning Briefing (cloud) · Today panel (per-branch status, one upcoming
item each, progress, reminders) · Evening Wrap → Captain's Log · event
nudges (goal off-pace, video stuck, EMI/tax due) · in-HUD fun-fact bites.

## 6. Branches

### 6.1 🏋️ Health & Training (Cluster A)
Diet: easy breakfasts (fruit + juices, jam/cheese/PB sandwiches), tiffin
to office, almonds/walnuts, PG dinner some days; grocery share ~₹3k/mo.
Modules: training calendar, split tracker, meal-prep & grocery planner,
workout log, cycling log. Skills: Consistency, Strength, Cardio/Cycling,
Nutrition.

### 6.2 ✍️ Work — Copywriting pipeline (later; workflow TBD)
Task board Brief→Draft→Review→Delivered, client tracker, swipe file,
deadlines, experiment hooks. Skills: pieces shipped, frameworks, turnaround.

### 6.3 🎬 Content Engine (Cluster B)
Cadence: 1 IG/week + 1 YT/2 weeks; some long-form first. IG ≈ 5h
(ideation 30–45m · script 1.5h · record 30m · clips 30–45m · edit 1.5–2h);
YT: script ≥2h · storyboard 1–2h · edit 4–8h. Monthly 2–3h planning ritual
seeds the calendar. Modules: Idea Bank, Production Board (Idea → Script →
Recording → Clip Gathering → Editing → Publishing → Tracking), Publishing
Calendar, Metrics Tracker, Experiment Log. Skills: hook-writing,
retention/pacing, thumbnail, scripting speed, ideation volume, storyboarding.
Loop: Learn notes auto-suggest as reel ideas.

### 6.4 💰 Finances (Cluster A — FIRST; grounded in real data)

**Income**: Kite ₹75,000/mo net (tax applies — reserve). Previous-job
payout ₹90k–1L mid-July, one-time, incl. April incentive ₹27k, already
taxed → liquid. Occasional freelance credits.

**Set-aside & tax**: reserve 15.5% of income → ICICI (confirm rate).
Decision locked: pay US taxes, file both US + India. OS tracks, doesn't
strategize. US FY2024 ~$700 remaining (of ~$1,100, $405 paid, unfiled,
paper-file via DTDC ₹2–4k) — clear first, penalty accrues. US FY2025
~$400, one-go recommended. ≈ ₹94–98k total; payout ≈ covers it.

**Accounts**: ICICI (…5038) income + savings + tax reserve (balance fell
₹1.16L → ₹36k Jan–Jun — rebuild priority). Kotak (…8662) expenditure,
funded by self-transfers, GPay linked.

**Real baseline (Jan–Jun 2026)**: spend ₹3,59,267 / 6 mo ≈ ₹59.9k/mo ≈
income → breakeven, drawing down savings. "Received" ₹3.06L is mostly
self-transfers (₹2.36L). Category seeds: People/small vendors ₹1,41,223
(39%, 741 txns ~₹190) · Food & Dining ₹65,364 (18%) · Rent/PG ₹61,004 ·
Other merchants ₹21,112 · Travel ₹20,593 · Groceries/quick-com ₹15,841 ·
Entertainment ₹13,344 · Alcohol ₹9,905 · Subscriptions ₹8,634.
**Key insight**: money leaks through hundreds of small UPI payments,
mostly food (realistically ₹25–30k/mo) — the primary savings lever, and
why Finance + Diet are one cluster.

**Budgets**: ₹400/weekday, ₹1,500/weekend-day → ~₹21k/mo discretionary;
budget-left shown daily/weekly/monthly. Committed ≈ rent ₹12k + subs ~₹3k
+ tax reserve → surplus ₹30–35k/mo only if the budget holds.

**Subscriptions**: Google One 200GB ₹219/quarter (due end July) ·
Instagram verified ₹660/mo · F1TV ~₹400/mo (or split) · cloud $20/mo ·
Google Play recurring ~₹7k/6mo (review).

**Savings goals**: 1) Emergency fund ₹1L (rebuild first) · 2) second-hand
bike ₹1L first week Nov (₹55–65k by end-Oct, then EMI ~₹5k × 18) ·
3) GoPro ₹15–20k by year-end · 4) move-out Feb/Mar 2027 (plan later) ·
5) brother's birthday parcel.

**Finance-view features**: budget-left D/W/M · category tracking ·
goal-progress with dates · impulse/misc tagging · tax-obligation tracker ·
self-transfer detection (never income/spend).

### 6.5 🎮📚 Personal — Play + Learn
Play: The Studio S1E8 · The Orville S2E2 · Silicon Valley S1E7 · 48 Laws
of Power; ratings; skills: books finished, completion rate, backlog
burn-down. Learn: Knowledge Log tagged by interest (military, cars,
history), cross-links to Idea Bank; skills levelled by conscious consumption.

## 7. Experiment framework (Work + Content)
Hypothesis → variant → linked outcome metrics → verdict. Experiments are
notes linked to metrics rows; lessons permanent + queryable.

## 8–10. Graph, HUD views, Captain's Log
Skills are first-class nodes with XP/levels; graph = zoomable life-map.
HUD views: Overview dashboard · branch/skill view · calendar · logs ·
learning · work · content · tracking. Captain's Log: Francis-drafted daily
narrative, auto highlights, day rating/mood, retrospective, evening
post-day interview. Extensible daily tracker.

## 11. v1 "done"

- HUD boots with Today + Briefing across all branches.
- Branches render with real data; skills + XP visible.
- Francis-local logs by voice/chat; Francis-cloud briefs/analyses.
- Quick-forms + manual everywhere; all local; graph browsable;
  Captain's Log retrospective works.
- Finance: budgets + goals live, 6 months imported + categorized,
  budget-left tracking working.

## 12. Build sequence

1. **Skeleton**: HUD shell + dual store + Francis wiring. ✅
2. **Cluster A — Money & Fuel**: Finance framework (import + categorize
   when files land) + Diet/Meal-prep; EMI/rent/tax dates in spine. ✅ seeds
3. **Cluster B — Time & Output**: Content pipeline + gym/cycling routine. ✅ seeds
4. **Personal** (Play + Learn). ✅ seeds
5. **Work** — once agency workflow is known. ☐

## 13. Locked decisions

✅ Francis-OS · ✅ local-only · ✅ dual store (Vault + SQLite Ledger) ·
✅ Tauri HUD · ✅ Francis split (Qwen-class local + Claude cloud) ·
✅ gamification ON · ✅ extensible daily tracker · ✅ gym 5×/week Mon–Fri
near PG · ✅ pay US taxes, file both · ✅ bike budget ₹1L.

## 14. Confirm before / at build

1. ✅ Transactions received + analysed (baseline seeded).
2. ☐ 15.5% set-aside — confirm rate with filer now salaried.
3. ☐ FY2025 payment: one-go vs 2-part (one-go recommended).
4. ☐ Gym split — accept Chest/Back/Legs/Shoulders/Arms or reset.
5. ☐ Local model — pick current best ~7B tool-caller.
6. ☐ Subscriptions — F1TV plan choice + review Google Play ~₹7k.
