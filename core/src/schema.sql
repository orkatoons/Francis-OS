-- Francis-OS Ledger schema.
-- One SQLite file, everything queryable. Files are truth; the HUD is a lens.
-- Money is stored as integer paise (₹1.00 = 100). US tax in integer cents.

PRAGMA journal_mode = WAL;

CREATE TABLE IF NOT EXISTS settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

-- ───────────────────────── Finance ─────────────────────────

CREATE TABLE IF NOT EXISTS accounts (
    id     INTEGER PRIMARY KEY,
    name   TEXT NOT NULL UNIQUE,          -- "ICICI", "Kotak"
    last4  TEXT,
    role   TEXT NOT NULL,                 -- 'income_savings' | 'spend'
    notes  TEXT
);

CREATE TABLE IF NOT EXISTS categories (
    id                INTEGER PRIMARY KEY,
    name              TEXT NOT NULL UNIQUE,
    baseline_6mo_paise INTEGER NOT NULL DEFAULT 0,  -- Jan–Jun 2026 real spend
    baseline_note     TEXT,
    is_committed      INTEGER NOT NULL DEFAULT 0,   -- rent/subs/tax: outside daily budget
    is_savings_lever  INTEGER NOT NULL DEFAULT 0    -- flagged for Francis to push on
);

CREATE TABLE IF NOT EXISTS transactions (
    id               INTEGER PRIMARY KEY,
    ts               TEXT NOT NULL,        -- ISO 8601
    amount_paise     INTEGER NOT NULL,     -- always positive; direction says sign
    direction        TEXT NOT NULL CHECK (direction IN ('debit','credit')),
    account_id       INTEGER REFERENCES accounts(id),
    category_id      INTEGER REFERENCES categories(id),
    merchant         TEXT,
    note             TEXT,
    tags             TEXT NOT NULL DEFAULT '',   -- comma list: impulse, misc, reimbursable…
    is_self_transfer INTEGER NOT NULL DEFAULT 0, -- ICICI→Kotak etc: not income, not spend
    source           TEXT NOT NULL DEFAULT 'manual', -- manual | francis | import
    note_id          TEXT                          -- optional link into the Vault
);
CREATE INDEX IF NOT EXISTS idx_tx_ts ON transactions(ts);
CREATE INDEX IF NOT EXISTS idx_tx_cat ON transactions(category_id);

CREATE TABLE IF NOT EXISTS budgets (
    id           INTEGER PRIMARY KEY,
    scope        TEXT NOT NULL UNIQUE,     -- 'weekday' | 'weekend_day'
    amount_paise INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS goals (
    id           INTEGER PRIMARY KEY,
    name         TEXT NOT NULL UNIQUE,
    target_paise INTEGER NOT NULL,
    saved_paise  INTEGER NOT NULL DEFAULT 0,
    priority     INTEGER NOT NULL,          -- 1 = first
    due_date     TEXT,                      -- ISO date, nullable ("plan later")
    status       TEXT NOT NULL DEFAULT 'active', -- active | done | parked
    notes        TEXT
);

CREATE TABLE IF NOT EXISTS tax_obligations (
    id              INTEGER PRIMARY KEY,
    name            TEXT NOT NULL UNIQUE,  -- "US FY2024"
    currency        TEXT NOT NULL,         -- 'USD'
    total_due_cents INTEGER NOT NULL,
    paid_cents      INTEGER NOT NULL DEFAULT 0,
    status          TEXT NOT NULL DEFAULT 'open', -- open | filed | paid
    deadline        TEXT,
    notes           TEXT
);

CREATE TABLE IF NOT EXISTS subscriptions (
    id            INTEGER PRIMARY KEY,
    name          TEXT NOT NULL UNIQUE,
    amount_paise  INTEGER NOT NULL,
    currency      TEXT NOT NULL DEFAULT 'INR',
    period        TEXT NOT NULL,           -- 'monthly' | 'quarterly' | 'yearly'
    next_due      TEXT,
    needs_review  INTEGER NOT NULL DEFAULT 0,
    notes         TEXT
);

-- ─────────────────────── Calendar spine ───────────────────────

CREATE TABLE IF NOT EXISTS calendar_events (
    id         INTEGER PRIMARY KEY,
    title      TEXT NOT NULL,
    branch     TEXT NOT NULL,              -- health | work | content | finance | personal | routine
    kind       TEXT NOT NULL DEFAULT 'anchor', -- anchor | one_off | finance_date
    date       TEXT,                       -- one-off events: ISO date
    freq       TEXT,                       -- recurring: 'daily' | 'weekly' | 'monthly'
    byday      TEXT,                       -- 'MO,TU,WE,TH,FR' when freq='weekly'
    bymonthday INTEGER,                    -- when freq='monthly' (salary, rent…)
    start_time TEXT,                       -- 'HH:MM'
    end_time   TEXT,
    notes      TEXT
);

CREATE TABLE IF NOT EXISTS tasks (
    id       INTEGER PRIMARY KEY,
    title    TEXT NOT NULL,
    branch   TEXT NOT NULL DEFAULT 'routine',
    due_date TEXT,
    done     INTEGER NOT NULL DEFAULT 0,
    created  TEXT NOT NULL
);

-- ─────────────────────── Health & Training ───────────────────────

CREATE TABLE IF NOT EXISTS gym_split (
    dow   TEXT PRIMARY KEY,                -- 'MO'..'FR'
    focus TEXT NOT NULL                    -- Chest / Back / Legs / Shoulders / Arms
);

CREATE TABLE IF NOT EXISTS workouts (
    id           INTEGER PRIMARY KEY,
    date         TEXT NOT NULL,
    focus        TEXT NOT NULL,
    duration_min INTEGER,
    exercises    TEXT,                     -- JSON: [{name, sets, reps, kg}]
    note         TEXT
);

CREATE TABLE IF NOT EXISTS cycling_logs (
    id      INTEGER PRIMARY KEY,
    date    TEXT NOT NULL,
    km      REAL,
    minutes INTEGER,
    context TEXT NOT NULL DEFAULT 'gym_loop', -- gym_loop | commute | weekend
    note    TEXT
);

CREATE TABLE IF NOT EXISTS grocery_items (
    id            INTEGER PRIMARY KEY,
    name          TEXT NOT NULL,
    est_cost_paise INTEGER,
    needed_by     TEXT,
    bought        INTEGER NOT NULL DEFAULT 0
);

-- ─────────────────────── Content Engine ───────────────────────

CREATE TABLE IF NOT EXISTS content_items (
    id           INTEGER PRIMARY KEY,
    title        TEXT NOT NULL,
    platform     TEXT NOT NULL,            -- 'ig' | 'yt'
    stage        TEXT NOT NULL DEFAULT 'idea',
        -- idea | script | recording | clip_gathering | editing | publishing | tracking
    tags         TEXT NOT NULL DEFAULT '', -- hook/style/subject tags
    created      TEXT NOT NULL,
    published_at TEXT,
    note_id      TEXT                      -- script/idea note in the Vault
);

CREATE TABLE IF NOT EXISTS content_metrics (
    id          INTEGER PRIMARY KEY,
    content_id  INTEGER NOT NULL REFERENCES content_items(id),
    captured_at TEXT NOT NULL,
    views       INTEGER,
    retention   REAL,                      -- 0..1 average view %
    reach       INTEGER,
    saves       INTEGER,
    shares      INTEGER
);

CREATE TABLE IF NOT EXISTS experiments (
    id         INTEGER PRIMARY KEY,
    branch     TEXT NOT NULL,              -- 'content' | 'work'
    hypothesis TEXT NOT NULL,
    variant    TEXT,
    verdict    TEXT,                       -- null until concluded
    status     TEXT NOT NULL DEFAULT 'running', -- running | concluded
    note_id    TEXT,
    created    TEXT NOT NULL
);

-- ─────────────────────── Personal: Play + Learn ───────────────────────

CREATE TABLE IF NOT EXISTS watch_items (
    id       INTEGER PRIMARY KEY,
    title    TEXT NOT NULL,
    kind     TEXT NOT NULL,                -- show | movie | game | book
    progress TEXT,                         -- 'S1E8', 'ch. 12', '40%'
    rating   REAL,
    status   TEXT NOT NULL DEFAULT 'active' -- active | done | backlog | dropped
);

-- ─────────────────────── Skills & XP (gamification ON) ───────────────────────

CREATE TABLE IF NOT EXISTS skills (
    id     INTEGER PRIMARY KEY,
    name   TEXT NOT NULL,
    branch TEXT NOT NULL,
    xp     INTEGER NOT NULL DEFAULT 0,
    UNIQUE(name, branch)
);

CREATE TABLE IF NOT EXISTS xp_events (
    id       INTEGER PRIMARY KEY,
    skill_id INTEGER NOT NULL REFERENCES skills(id),
    xp       INTEGER NOT NULL,
    reason   TEXT,
    ts       TEXT NOT NULL
);

-- ─────────────────────── Daily tracker (extensible) ───────────────────────

CREATE TABLE IF NOT EXISTS trackers (
    id      INTEGER PRIMARY KEY,
    name    TEXT NOT NULL UNIQUE,          -- add a new one anytime; no rebuild
    unit    TEXT,                          -- 'ml', 'hrs', 'bool', '1-10'
    created TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tracker_values (
    id         INTEGER PRIMARY KEY,
    tracker_id INTEGER NOT NULL REFERENCES trackers(id),
    date       TEXT NOT NULL,
    value      TEXT NOT NULL,
    UNIQUE(tracker_id, date)
);

-- ─────────────────────── Captain's Log ───────────────────────
-- The narrative lives in the Vault (markdown). The row indexes it.

CREATE TABLE IF NOT EXISTS captains_log (
    date       TEXT PRIMARY KEY,           -- ISO date
    rating     INTEGER,                    -- 1..10
    mood       TEXT,
    highlights TEXT,                       -- JSON array of strings
    vault_path TEXT NOT NULL
);
