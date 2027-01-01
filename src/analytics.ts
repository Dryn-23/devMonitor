import type { Snapshot } from "./model";
export function day(d: Date) {
  return [
    d.getFullYear(),
    String(d.getMonth() + 1).padStart(2, "0"),
    String(d.getDate()).padStart(2, "0"),
  ].join("-");
}
export function shift(date: string, n: number) {
  const d = new Date(date + "T00:00:00");
  d.setDate(d.getDate() + n);
  return day(d);
}
export function group(t: number, by: string) {
  const d = new Date(t * 1000);
  if (by === "Weekly") d.setDate(d.getDate() - ((d.getDay() + 6) % 7));
  return day(d).slice(0, by === "Monthly" ? 7 : 10);
}
export type Point = { at: number; value: number; reset: number | null };
export type Series = {
  title: string;
  unit: string;
  token: boolean;
  points: Map<string, Point>;
  previous?: Point;
  seconds: number;
  intervals: number;
  gaps: number;
  resets: number[];
};
export function collect(by: string, interval: number) {
  const series = new Map<string, Series>();
  let pending: Snapshot | undefined,
    conflict = false;
  function append(row: Snapshot) {
    if (row.quality !== "Measured") return;
    for (const m of row.metrics) {
      const token =
        m.unit === "tokens" &&
        m.period === "Lifetime" &&
        m.bucket === "Account" &&
        m.kind === "Usage";
      if (
        (m.unit === "tokens" && !token) ||
        !Number.isSafeInteger(m.value) ||
        m.value < 0
      )
        continue;
      const title = [m.bucket, m.kind, m.period, m.unit].join(" · ");
      const key = JSON.stringify([
        row.provider,
        row.source,
        m.kind,
        m.unit,
        m.bucket,
        m.period,
      ]);
      let s = series.get(key);
      if (!s) {
        s = {
          title,
          unit: m.unit,
          token,
          points: new Map(),
          seconds: 0,
          intervals: 0,
          gaps: 0,
          resets: [],
        };
        series.set(key, s);
      }
      const cur = { at: row.retrieved, value: m.value, reset: m.reset },
        prev = s.previous;
      if (!token && cur.reset != null && cur.reset <= cur.at) continue;
      s.previous = cur;
      const label = group(cur.at, by);
      if (token) {
        if (!prev) continue;
        const dt = cur.at - prev.at;
        if (
          dt <= 0 ||
          dt > interval * 2 ||
          group(prev.at, by) !== label ||
          cur.value < prev.value
        ) {
          s.gaps++;
          continue;
        }
        s.points.set(label, {
          ...cur,
          value: (s.points.get(label)?.value ?? 0) + cur.value - prev.value,
        });
        s.seconds += dt;
        s.intervals++;
      } else {
        if (
          prev?.reset &&
          cur.reset &&
          prev.reset > prev.at &&
          prev.reset <= cur.at &&
          cur.reset > cur.at &&
          m.unit === "%" &&
          m.kind === "Remaining"
        )
          s.resets.push(prev.reset);
        if (!cur.reset || cur.reset > cur.at) s.points.set(label, cur);
      }
    }
  }
  function flush() {
    if (pending && !conflict) append(pending);
    if (conflict)
      series.forEach((s) => {
        s.previous = undefined;
        s.gaps++;
      });
    pending = undefined;
    conflict = false;
  }
  return {
    add(row: Snapshot) {
      if (pending?.retrieved === row.retrieved) {
        conflict ||= JSON.stringify(row) !== JSON.stringify(pending);
        return;
      }
      flush();
      pending = row;
    },
    finish() {
      flush();
      return series;
    },
  };
}
export function rate(s: Series) {
  if (!s.token || s.intervals < 5 || s.seconds < 600) return null;
  let n = 0;
  s.points.forEach((p) => (n += p.value));
  return Math.round((n * 3600) / s.seconds);
}
