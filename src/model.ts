export type Provider = "codex" | "claude" | "claudeCode" | "google" | "github";
export type Status =
  | "Connected"
  | "Synchronizing"
  | "Cached"
  | "Stale"
  | "Offline"
  | "Authorization required"
  | "Unsupported"
  | "Unavailable"
  | "Error";
export interface Capability {
  id: Provider;
  name: string;
  group: string;
  method: string | null;
  metrics: string[];
  reason: string;
  minimum: number;
}
export interface Metric {
  kind: string;
  value: number;
  unit: string;
  period: string;
  reset: number | null;
  bucket: string;
}
export interface Day {
  date: string;
  count: number;
  level: number;
}
export interface Activity {
  repo: string;
  action: string;
  date: string;
  private: boolean;
}
export interface Snapshot {
  provider: Provider;
  account: string;
  source: string;
  quality: "Measured" | "Estimated" | "Manual";
  retrieved: number;
  freshness: Status;
  metrics: Metric[];
  days: Day[];
  activity: Activity[];
}
export interface Account {
  id: string;
  linked: boolean;
  provider: Provider;
  name: string;
  pinned: boolean;
  hidden: boolean;
  collapsed: boolean;
  enabled: boolean;
  status: Status;
  message: string;
  last: Snapshot | null;
  next: number;
}
export type CardStyle = {
  accent?: string;
  noSecondary?: boolean;
  noTokens?: boolean;
  noResets?: boolean;
};
export interface Settings {
  checkReleases: boolean;
  githubMode: string;
  showActivity: boolean;
  notifications: boolean;
  quiet: boolean;
  quietStart: number;
  quietEnd: number;
  cooldown: number;
  rules: Record<string, { enabled: boolean; low: number; critical: number }>;
  backdrop: string;
  customBg: string;
  bar: number;
  speed: number;
  borders: boolean;
  shadow: boolean;
  cardOpacity: number;
  heatColor: string;
  codexColor: string;
  tight: boolean;
  placement: string;
  magnet: number;
  cards?: Record<string, CardStyle>;
  mode: "Standard" | "Ultra" | "Detailed";
  layout: "Narrow" | "Widget" | "Wide";
  maxHeight: number;
  peek: boolean;
  theme: "Dark" | "Light" | "System" | "OLED" | "Custom";
  top: boolean;
  tray: boolean;
  startup: boolean;
  minimized: boolean;
  monitor: string;
  opacity: number;
  dense: boolean;
  font: number;
  radius: number;
  animate: boolean;
  accent: string;
  interval: number;
  overrides: Partial<Record<Provider, number>>;
  auto: boolean;
  cache: boolean;
  pauseOffline: boolean;
  low: number;
  critical: number;
  alerts: string[];
  username: string;
  weeks: number;
  heatmap: boolean;
  privateActivity: boolean;
  githubCollapsed: boolean;
  retention: number;
  fit: boolean;
  snap: boolean;
  shortcut: boolean;
}
export interface View {
  isolated?: boolean;
  brave: boolean;
  settings: Settings;
  accounts: Account[];
  providers: Capability[];
  monitors: string[];
  location: string;
  version: string;
  shortcutReady: boolean;
  through: boolean;
}
export const nowSec = () => Math.floor(Date.now() / 1000);
export function countdown(reset: number | null, now: number) {
  if (reset == null) return "Unknown";
  const m = Math.ceil((reset - now) / 60);
  if (m <= 0) return "Due";
  if (m >= 1440)
    return Math.floor(m / 1440) + "d " + Math.floor((m % 1440) / 60) + "h";
  return m >= 60 ? Math.floor(m / 60) + "h " + (m % 60) + "m" : m + "m";
}
export function visible(view: View, group: string) {
  return view.accounts
    .filter(
      (a) =>
        a.provider !== "github" &&
        !a.hidden &&
        (group === "All" ||
          view.providers.find((p) => p.id === a.provider)?.group === group),
    )
    .sort((a, b) => Number(b.pinned) - Number(a.pinned));
}
export function age(t: number, now: number) {
  const s = Math.max(0, now - t);
  return s < 60
    ? "Just now"
    : s < 3600
      ? Math.floor(s / 60) + "m ago"
      : s < 86400
        ? Math.floor(s / 3600) + "h ago"
        : Math.floor(s / 86400) + "d ago";
}
export function tone(n: number, s: Settings) {
  return n < s.critical ? "critical" : n < s.low ? "warning" : "success";
}
export function stamp(t: number) {
  return new Date(t * 1000).toLocaleString();
}
export function displayData(a: Account, s: Settings, now: number) {
  const expired = a.last?.metrics.some(
    (m) => m.reset != null && m.reset <= now,
  );
  const old =
    a.last &&
    (a.last.freshness !== "Connected" ||
      expired ||
      (a.provider === "github" && a.last.days?.at(-1)?.date !== utcDay(now)) ||
      now - a.last.retrieved >
        2 *
          Math.max(
            a.provider === "github" ? 300 : 60,
            s.overrides[a.provider] || s.interval,
          ));
  const status = old && a.status === "Connected" ? "Stale" : a.status;
  return { status, data: !old || s.cache ? a.last : null };
}
export function utcDay(seconds: number) {
  return new Date(seconds * 1000).toISOString().slice(0, 10);
}
export function arrange(accounts: Account[], from: string, to: string) {
  const ids = accounts.map((a) => a.id);
  if (ids.includes(from) && ids.includes(to))
    ids.splice(ids.indexOf(to), 0, ...ids.splice(ids.indexOf(from), 1));
  return ids;
}
const formatting = new Intl.NumberFormat("en", {
  notation: "compact",
  maximumFractionDigits: 1,
});
export const compact = (n: number) => formatting.format(n);

// Wake only when a displayed age/reset can change, when data becomes stale,
// or at midnight UTC. The minute ceiling bounds drift after a clock change.
export function nextTick(v: View, now: number) {
  let delay = Math.min(60, 86400 - (now % 86400));
  for (const a of v.accounts) {
    if (!a.last) continue;
    const age = now - a.last.retrieved;
    if (age >= 0) delay = Math.min(delay, 60 - (age % 60));
    const stale =
      2 *
        Math.max(
          a.provider === "github" ? 300 : 60,
          v.settings.overrides[a.provider] || v.settings.interval,
        ) +
      1 -
      age;
    if (stale > 0) delay = Math.min(delay, stale);
    for (const m of a.last.metrics) {
      if (m.reset && m.reset > now)
        delay = Math.min(delay, ((m.reset - now - 1) % 60) + 1);
    }
  }
  return delay;
}
export function syncPatch(v: View, change: string[] | Account): View {
  const accounts = v.accounts.map((a) => {
    if (Array.isArray(change)) {
      if (!change.includes(a.id)) return a;
      return {
        ...a,
        status: "Synchronizing" as const,
        message: "",
        last: a.last && { ...a.last, freshness: "Cached" as const },
      };
    }
    if (
      change.id !== a.id ||
      change.provider !== a.provider ||
      (change.last &&
        (change.last.account !== a.id || change.last.provider !== a.provider))
    )
      return a;
    return change;
  });
  return { ...v, accounts };
}
