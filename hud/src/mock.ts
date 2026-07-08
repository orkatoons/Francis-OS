// Browser-mode mock bridge: lets `npm run dev` show the HUD with
// seed-shaped data when no Tauri shell is present. Mirrors francis-core's
// seed.rs — if you change the seed, change this.

import type { Snapshot } from "./types";

const today = new Date();
const iso = today.toISOString().slice(0, 10);
const weekday = today.toLocaleDateString("en-GB", { weekday: "long" });
const dow = (today.getDay() + 6) % 7; // 0 = Monday
const isWeekend = dow >= 5;
const splits = ["Chest", "Back", "Legs", "Shoulders", "Arms"];

export const mockSnapshot: Snapshot = {
  today: {
    date: iso,
    weekday,
    gym_focus: isWeekend ? null : splits[dow],
    events: isWeekend
      ? [
          { title: "Content block (weekend)", branch: "content", start_time: "15:00", end_time: "17:30" },
        ]
      : [
          { title: "Wake + warm water", branch: "routine", start_time: "07:30", end_time: "07:45" },
          { title: "Gym (near PG)", branch: "health", start_time: "08:00", end_time: "09:00" },
          { title: "Office (Indiranagar)", branch: "work", start_time: "10:00", end_time: "18:00" },
          ...(dow < 4
            ? [{ title: "Content block", branch: "content", start_time: "19:45", end_time: "21:45" }]
            : []),
        ],
    tasks_due: [
      { id: 1, title: "Confirm 15.5% tax set-aside rate with filer (now salaried)", branch: "finance", due_date: "2026-07-31" },
      { id: 2, title: "Decide FY2025 US tax: one-go vs 2-part (one-go recommended)", branch: "finance", due_date: "2026-07-31" },
      { id: 3, title: "Confirm gym split: Chest/Back/Legs/Shoulders/Arms or reset", branch: "health", due_date: null },
      { id: 6, title: "Import 6-month transaction export into Ledger", branch: "finance", due_date: null },
    ],
    budget: {
      day: {
        label: "today",
        allocated_paise: isWeekend ? 150000 : 40000,
        spent_paise: 25000,
        left_paise: (isWeekend ? 150000 : 40000) - 25000,
      },
      week: { label: "this week", allocated_paise: 500000, spent_paise: 168000, left_paise: 332000 },
      month: { label: "this month", allocated_paise: 2120000, spent_paise: 743000, left_paise: 1377000 },
    },
    goals: [
      { name: "Emergency fund", target_paise: 10000000, saved_paise: 1200000, pct: 0.12, due_date: null, priority: 1, off_pace: false },
      { name: "Second-hand bike", target_paise: 10000000, saved_paise: 800000, pct: 0.08, due_date: "2026-11-07", priority: 2, off_pace: true },
      { name: "GoPro", target_paise: 2000000, saved_paise: 0, pct: 0, due_date: "2026-12-31", priority: 3, off_pace: false },
      { name: "Brother's birthday parcel", target_paise: 50000, saved_paise: 0, pct: 0, due_date: null, priority: 5, off_pace: false },
    ],
    content_in_flight: [
      { id: 1, title: "Why tank armor is sloped", platform: "yt", stage: "script", tags: "military,hook" },
      { id: 2, title: "Cycling Bangalore at 6am", platform: "ig", stage: "editing", tags: "lifestyle" },
    ],
    nudges: [
      ...(dow === 3 || dow === 4
        ? ["Weekend cycle: Saturday or Sunday? (often doubles as a shoot)"]
        : []),
      "Goal off-pace: Second-hand bike (8% saved).",
      "Google One 200GB renews 2026-07-31 (₹219).",
      "US tax outstanding: ~$1,095 across open years — FY2024 first (penalty accrues).",
    ],
  },
  skills: [
    { name: "Consistency", branch: "health", xp: 260, level: 3, xp_to_next: 340 },
    { name: "Strength", branch: "health", xp: 130, level: 2, xp_to_next: 170 },
    { name: "Cardio / Cycling", branch: "health", xp: 95, level: 1, xp_to_next: 5 },
    { name: "Nutrition", branch: "health", xp: 40, level: 1, xp_to_next: 60 },
    { name: "Ideation Volume", branch: "content", xp: 120, level: 2, xp_to_next: 180 },
    { name: "Hook-writing", branch: "content", xp: 60, level: 1, xp_to_next: 40 },
    { name: "Scripting Speed", branch: "content", xp: 30, level: 1, xp_to_next: 70 },
    { name: "Retention / Pacing", branch: "content", xp: 0, level: 1, xp_to_next: 100 },
    { name: "Storyboarding", branch: "content", xp: 0, level: 1, xp_to_next: 100 },
    { name: "Thumbnail", branch: "content", xp: 0, level: 1, xp_to_next: 100 },
    { name: "Budget Adherence", branch: "finance", xp: 80, level: 1, xp_to_next: 20 },
    { name: "Savings Rate", branch: "finance", xp: 45, level: 1, xp_to_next: 55 },
    { name: "Category Discipline", branch: "finance", xp: 20, level: 1, xp_to_next: 80 },
    { name: "Completion Rate", branch: "personal", xp: 90, level: 1, xp_to_next: 10 },
    { name: "Books Finished", branch: "personal", xp: 30, level: 1, xp_to_next: 70 },
    { name: "Backlog Burn-down", branch: "personal", xp: 15, level: 1, xp_to_next: 85 },
    { name: "Military", branch: "personal", xp: 70, level: 1, xp_to_next: 30 },
    { name: "Automotive", branch: "personal", xp: 55, level: 1, xp_to_next: 45 },
    { name: "History", branch: "personal", xp: 25, level: 1, xp_to_next: 75 },
    { name: "Pieces Shipped", branch: "work", xp: 0, level: 1, xp_to_next: 100 },
    { name: "Frameworks Learned", branch: "work", xp: 0, level: 1, xp_to_next: 100 },
    { name: "Turnaround", branch: "work", xp: 0, level: 1, xp_to_next: 100 },
  ],
  categories: [
    { name: "People / small vendors", baseline_6mo_paise: 14122300, this_month_paise: 412000, is_savings_lever: true, note: "39% — 741 txns, ~₹190 avg: daily food/auto/tea/vendors + friends. Real food+transport hides here." },
    { name: "Food & Dining", baseline_6mo_paise: 6536400, this_month_paise: 218000, is_savings_lever: true, note: "18% — Swiggy/Zomato/eating out, ~₹10.9k/mo. Primary savings lever." },
    { name: "Other merchants", baseline_6mo_paise: 2111200, this_month_paise: 45000, is_savings_lever: false, note: "6%" },
    { name: "Travel", baseline_6mo_paise: 2059300, this_month_paise: 0, is_savings_lever: false, note: "6% — IndiGo, Air India Express" },
    { name: "Groceries / quick-com", baseline_6mo_paise: 1584100, this_month_paise: 61000, is_savings_lever: true, note: "4% — Zepto/Blinkit" },
    { name: "Entertainment", baseline_6mo_paise: 1334400, this_month_paise: 30000, is_savings_lever: false, note: "4%" },
    { name: "Alcohol", baseline_6mo_paise: 990500, this_month_paise: 0, is_savings_lever: false, note: "3%" },
  ],
  content: [
    { id: 1, title: "Why tank armor is sloped", platform: "yt", stage: "script", tags: "military,hook", published_at: null },
    { id: 2, title: "Cycling Bangalore at 6am", platform: "ig", stage: "editing", tags: "lifestyle", published_at: null },
    { id: 3, title: "How turbochargers actually work", platform: "ig", stage: "idea", tags: "automotive", published_at: null },
  ],
  watch: [
    { title: "The Studio", kind: "show", progress: "S1E8", rating: null, status: "active" },
    { title: "The Orville", kind: "show", progress: "S2E2", rating: null, status: "active" },
    { title: "Silicon Valley", kind: "show", progress: "S1E7", rating: null, status: "active" },
    { title: "48 Laws of Power", kind: "book", progress: "reading", rating: null, status: "active" },
  ],
  subscriptions: [
    { name: "Cloud (AI)", currency: "USD", amount_paise: 2000, period: "monthly", next_due: null, needs_review: false, notes: "$20/mo." },
    { name: "F1TV", currency: "INR", amount_paise: 40000, period: "monthly", next_due: null, needs_review: true, notes: "Or bulk plan, possibly split with friends — confirm." },
    { name: "Google One 200GB", currency: "INR", amount_paise: 21900, period: "quarterly", next_due: "2026-07-31", needs_review: false, notes: "Quarterly (~₹73/mo amortized)." },
    { name: "Google Play (recurring)", currency: "INR", amount_paise: 116700, period: "monthly", next_due: null, needs_review: true, notes: "~₹7k over 6 mo — review what this actually is." },
    { name: "Instagram verified", currency: "INR", amount_paise: 66000, period: "monthly", next_due: null, needs_review: false, notes: null },
  ],
  tax: [
    { name: "US FY2024", currency: "USD", total_due_cents: 110000, paid_cents: 40500, status: "open", notes: "Unfiled — paper-file via DTDC ₹2–4k. Clear FIRST: penalty/interest accrues." },
    { name: "US FY2025", currency: "USD", total_due_cents: 40000, paid_cents: 0, status: "open", notes: "One-go recommended; splitting defers only ~₹17k." },
  ],
  trackers: [
    { name: "Mood", unit: "1-10", today: null },
    { name: "Wake by 07:30", unit: "bool", today: "yes" },
    { name: "Content hours", unit: "hrs", today: null },
  ],
  captains_log: [
    {
      date: iso,
      rating: null,
      mood: null,
      highlights: JSON.stringify(["Gym done — mock day", "₹250 logged"]),
      vault_path: `70-journal/${iso}.md`,
    },
  ],
  recent_transactions: [
    { ts: `${iso}T13:10:00`, amount_paise: 25000, direction: "debit", category: "Food & Dining", merchant: "Swiggy", tags: "impulse" },
    { ts: `${iso}T08:40:00`, amount_paise: 4000, direction: "debit", category: "People / small vendors", merchant: "chai", tags: "" },
  ],
  calendar: [
    { title: "Wake + warm water", branch: "routine", kind: "anchor", date: null, freq: "daily", byday: null, bymonthday: null, start_time: "07:30", end_time: "07:45", notes: "~15 min, then cycle casually to gym" },
    { title: "Gym (near PG)", branch: "health", kind: "anchor", date: null, freq: "weekly", byday: "MO,TU,WE,TH,FR", bymonthday: null, start_time: "08:00", end_time: "09:00", notes: "Cycle casually there (arrive un-sweaty), workout, cycle back → bathe → breakfast → pack tiffin + laptop" },
    { title: "Office (Indiranagar)", branch: "work", kind: "anchor", date: null, freq: "weekly", byday: "MO,TU,WE,TH,FR", bymonthday: null, start_time: "10:00", end_time: "18:00", notes: "Commute: Rapido or cycle, by energy. Leave ~19:00 realistic → home ~19:20–19:30." },
    { title: "Content block", branch: "content", kind: "anchor", date: null, freq: "weekly", byday: "MO,TU,WE,TH", bymonthday: null, start_time: "19:45", end_time: "21:45", notes: "Weekday evenings; Fridays ≈ zero." },
    { title: "Content block (weekend)", branch: "content", kind: "anchor", date: null, freq: "weekly", byday: "SA,SU", bymonthday: null, start_time: "15:00", end_time: "17:30", notes: "2–3 hrs/day." },
    { title: "Monthly content planning ritual", branch: "content", kind: "anchor", date: null, freq: "monthly", byday: null, bymonthday: 1, start_time: "11:00", end_time: "13:30", notes: "Plan the whole month's videos → seeds this calendar." },
    { title: "Salary — Kite ₹75k → ICICI", branch: "finance", kind: "finance_date", date: null, freq: "monthly", byday: null, bymonthday: 1, start_time: null, end_time: null, notes: "Reserve 15.5% for tax immediately." },
    { title: "Rent ₹12k (Stanza)", branch: "finance", kind: "finance_date", date: null, freq: "monthly", byday: null, bymonthday: 5, start_time: null, end_time: null, notes: "Confirm exact due day." },
    { title: "Previous-job payout lands (₹90k–1L)", branch: "finance", kind: "finance_date", date: "2026-07-15", freq: null, byday: null, bymonthday: null, start_time: null, end_time: null, notes: "Already tax-paid → net/liquid. Earmark: US tax ₹94–98k." },
    { title: "Google One renewal ₹219", branch: "finance", kind: "finance_date", date: "2026-07-31", freq: null, byday: null, bymonthday: null, start_time: null, end_time: null, notes: "Quarterly." },
    { title: "Bike purchase window", branch: "finance", kind: "finance_date", date: "2026-11-07", freq: null, byday: null, bymonthday: null, start_time: null, end_time: null, notes: "Need ₹55–65k saved by end-Oct (down + gear + on-road)." },
  ],
  gym_split: [
    { dow: "MO", focus: "Chest" },
    { dow: "TU", focus: "Back" },
    { dow: "WE", focus: "Legs" },
    { dow: "TH", focus: "Shoulders" },
    { dow: "FR", focus: "Arms" },
  ],
};

export function mockDispatch(actionJson: string): { summary: string } {
  const a = JSON.parse(actionJson);
  return { summary: `mock: ${a.action} accepted (running without the Tauri shell — nothing was written)` };
}
