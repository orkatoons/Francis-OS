// Shapes mirror francis-core's queries::hud_snapshot exactly.

export interface PeriodBudget {
  label: string;
  allocated_paise: number;
  spent_paise: number;
  left_paise: number;
}

export interface BudgetLeft {
  day: PeriodBudget;
  week: PeriodBudget;
  month: PeriodBudget;
}

export interface EventToday {
  title: string;
  branch: string;
  start_time: string | null;
  end_time: string | null;
}

export interface TaskRow {
  id: number;
  title: string;
  branch: string;
  due_date: string | null;
}

export interface GoalProgress {
  name: string;
  target_paise: number;
  saved_paise: number;
  pct: number;
  due_date: string | null;
  priority: number;
  off_pace: boolean;
}

export interface ContentCard {
  id: number;
  title: string;
  platform: string;
  stage: string;
  tags: string;
  published_at?: string | null;
}

export interface TodayPanel {
  date: string;
  weekday: string;
  gym_focus: string | null;
  events: EventToday[];
  tasks_due: TaskRow[];
  budget: BudgetLeft;
  goals: GoalProgress[];
  content_in_flight: ContentCard[];
  nudges: string[];
}

export interface SkillRow {
  name: string;
  branch: string;
  xp: number;
  level: number;
  xp_to_next: number;
}

export interface CategorySpend {
  name: string;
  baseline_6mo_paise: number;
  this_month_paise: number;
  is_savings_lever: boolean;
  note: string | null;
}

export interface WatchItem {
  title: string;
  kind: string;
  progress: string | null;
  rating: number | null;
  status: string;
}

export interface Subscription {
  name: string;
  currency: string;
  amount_paise: number;
  period: string;
  next_due: string | null;
  needs_review: boolean;
  notes: string | null;
}

export interface TaxObligation {
  name: string;
  currency: string;
  total_due_cents: number;
  paid_cents: number;
  status: string;
  notes: string | null;
}

export interface TrackerRow {
  name: string;
  unit: string | null;
  today: string | null;
}

export interface LogEntry {
  date: string;
  rating: number | null;
  mood: string | null;
  highlights: string | null;
  vault_path: string;
}

export interface RecentTx {
  ts: string;
  amount_paise: number;
  direction: string;
  category: string | null;
  merchant: string | null;
  tags: string;
}

export interface CalendarAnchor {
  title: string;
  branch: string;
  kind: string;
  date: string | null;
  freq: string | null;
  byday: string | null;
  bymonthday: number | null;
  start_time: string | null;
  end_time: string | null;
  notes: string | null;
}

export interface GymSplitDay {
  dow: string;
  focus: string;
}

export interface Snapshot {
  today: TodayPanel;
  skills: SkillRow[];
  categories: CategorySpend[];
  content: ContentCard[];
  watch: WatchItem[];
  subscriptions: Subscription[];
  tax: TaxObligation[];
  trackers: TrackerRow[];
  captains_log: LogEntry[];
  recent_transactions: RecentTx[];
  calendar: CalendarAnchor[];
  gym_split: GymSplitDay[];
}

export const rupees = (paise: number): string =>
  "₹" + Math.round(paise / 100).toLocaleString("en-IN");

export const dollars = (cents: number): string =>
  "$" + Math.round(cents / 100).toLocaleString("en-US");

export const money = (paise: number, currency: string): string =>
  currency === "USD" ? dollars(paise) : rupees(paise);
