import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { collect, day, group, rate, shift, type Series } from "./analytics";
import { stamp, type Snapshot, type View } from "./model";
const ranges = [
  "Today",
  "Yesterday",
  "Last 7 days",
  "Last 30 days",
  "Last 90 days",
  "Custom",
];
const epoch = (d: string) => new Date(d + "T00:00:00").getTime() / 1000;
export default function Analytics({ v, id }: { v: View; id?: string }) {
  const today = day(new Date());
  const [range, choose] = useState("Last 7 days"),
    [from, first] = useState(shift(today, -6)),
    [to, last] = useState(today),
    [by, groupBy] = useState("Daily");
  const [filter, select] = useState(id ? "Selected" : "All"),
    [picked, pick] = useState(id ? [id] : []),
    [metric, setMetric] = useState(""),
    [message, show] = useState("");
  const accounts = v.accounts.filter(
    (a) =>
      filter === "All" ||
      (filter === "Selected" ? picked.includes(a.id) : filter === a.provider),
  );
  const ids = accounts.map((a) => a.id),
    request = JSON.stringify(
      accounts.map((a) => [
        a.id,
        v.settings.overrides[a.provider] ?? v.settings.interval,
      ]),
    );
  const a =
      range === "Custom"
        ? from
        : shift(
            today,
            range === "Yesterday"
              ? -1
              : 1 - (Number.parseInt(range.split(" ")[1]) || 1),
          ),
    b = range === "Custom" ? to : range === "Yesterday" ? a : today;
  const start = epoch(a),
    end = epoch(shift(b, 1)),
    valid =
      end > start && end - start <= 367 * 86400 && b <= today && ids.length > 0;
  const [results, finish] = useState<Map<string, Series>[] | null>(null);
  useEffect(() => {
    let active = true;
    finish(null);
    show("");
    if (!valid) return;
    async function load() {
      const data = [];
      for (const [id, interval] of JSON.parse(request) as [string, number][]) {
        let cursor = start;
        const agg = collect(by, interval);
        while (active) {
          const rows: Snapshot[] = await invoke("readings", {
            id,
            start: cursor,
            end,
          });
          if (!active) return;
          for (const row of rows) agg.add(row);
          if (rows.length < 512) break;
          cursor = rows[rows.length - 1].retrieved + 1;
        }
        if (!active) return;
        data.push(agg.finish());
      }
      if (active) finish(data);
    }
    void load().catch(() => {
      if (active) show("History unavailable.");
    });
    return () => {
      active = false;
    };
  }, [start, end, by, request, valid]);
  const options = new Map(results?.flatMap((m) => Array.from(m)));
  const key = options.has(metric)
    ? metric
    : ([...options.keys()].find((k) => options.get(k)?.token) ??
      [...options.keys()][0]);
  const rows = accounts.map((account, i) => ({
    account,
    s: results?.[i]?.get(key),
  }));
  const labels = new Set<string>();
  if (valid)
    for (let d = a; d <= b; d = shift(d, 1)) labels.add(group(epoch(d), by));
  const latest = rows.map(({ s }) =>
    s?.token
      ? s.points.size
        ? [...s.points.values()].reduce((n, m) => n + m.value, 0)
        : undefined
      : [...(s?.points.values() ?? [])].at(-1)?.value,
  );
  const max =
    options.get(key)?.unit === "%"
      ? 100
      : Math.max(
          1,
          ...rows.flatMap(({ s }) =>
            [...(s?.points.values() ?? [])].map((p) => p.value),
          ),
        );
  const compareMax = Math.max(1, ...latest.map((v) => v ?? 0));
  return (
    <div className="analytics">
      <label>
        Range
        <select value={range} onChange={(e) => choose(e.target.value)}>
          {ranges.map((n) => (
            <option key={n}>{n}</option>
          ))}
        </select>
      </label>
      {range === "Custom" && (
        <>
          <label>
            Start
            <input
              type="date"
              max={to}
              value={from}
              onChange={(e) => first(e.target.value)}
            />
          </label>
          <label>
            End
            <input
              type="date"
              min={from}
              max={today}
              value={to}
              onChange={(e) => last(e.target.value)}
            />
          </label>
        </>
      )}
      <label>
        Compare
        <select value={filter} onChange={(e) => select(e.target.value)}>
          <option>All</option>
          <option>Selected</option>
          {[...new Set(v.accounts.map((x) => x.provider))].map((p) => (
            <option key={p}>{p}</option>
          ))}
        </select>
      </label>
      {filter === "Selected" &&
        v.accounts.map((x) => (
          <label key={x.id}>
            {x.name}
            <input
              type="checkbox"
              checked={picked.includes(x.id)}
              onChange={(e) =>
                pick(
                  e.target.checked
                    ? [...picked, x.id]
                    : picked.filter((i) => i !== x.id),
                )
              }
            />
          </label>
        ))}
      <label>
        Group
        <select value={by} onChange={(e) => groupBy(e.target.value)}>
          {["Daily", "Weekly", "Monthly"].map((x) => (
            <option key={x}>{x}</option>
          ))}
        </select>
      </label>
      {!valid ? (
        <p>
          Select accounts and a range of up to 366 days ending today or earlier.
        </p>
      ) : !results ? (
        <p>{message || "Reading history…"}</p>
      ) : !options.size ? (
        <p>No readings for this range.</p>
      ) : (
        <>
          <select
            aria-label="Metric"
            value={key}
            onChange={(e) => setMetric(e.target.value)}
          >
            {[...options].map(([k, s]) => (
              <option key={k} value={k}>
                {s.title}
              </option>
            ))}
          </select>
          <small>
            {a} — {b} · Local dates ·{" "}
            {options.get(key)?.token
              ? "Observed increases only"
              : "Last reading per period"}
          </small>
          {rows.map(({ account, s }, i) => (
            <section key={account.id}>
              <h3 className="row">
                <span className="truncate">{account.name}</span>
                <b>
                  {latest[i]?.toLocaleString() ?? "—"} {s?.unit}
                </b>
              </h3>
              {latest[i] != null && (
                <div
                  className="compare-bar"
                  style={{ width: (100 * latest[i]!) / compareMax + "%" }}
                />
              )}
              {s && (
                <>
                  <div className="chart">
                    {[...labels].map((l) => {
                      const p = s.points.get(l);
                      return (
                        <i
                          key={l}
                          title={
                            l +
                            " · " +
                            (p
                              ? p.value.toLocaleString() +
                                " " +
                                s.unit +
                                " · " +
                                stamp(p.at)
                              : "No data")
                          }
                          style={{
                            height: p
                              ? "max(2px," + (100 * p.value) / max + "%)"
                              : "0",
                            opacity: p?.value === 0 ? 0.4 : 1,
                          }}
                        />
                      );
                    })}
                  </div>
                  {!s.points.size && <small>No comparable samples.</small>}
                  {s.token && (
                    <small>
                      {s.intervals} measured intervals · {s.gaps} excluded{" "}
                      {rate(s) != null
                        ? " · Est. " + rate(s)?.toLocaleString() + " tokens/h"
                        : ""}
                    </small>
                  )}
                  {s.resets.length > 0 && (
                    <details>
                      <summary>
                        {s.resets.length} confirmed window changes
                      </summary>
                      {s.resets.map((t) => (
                        <p key={t}>{stamp(t)}</p>
                      ))}
                    </details>
                  )}
                </>
              )}
            </section>
          ))}
          <p>
            Provider account readings. Blank slots lack comparable data. Token
            changes exclude gaps, counter drops and period boundaries. Input,
            output, cache, model and local session breakdowns unavailable.
          </p>
          <h3>Export all metrics in selection</h3>
          <div className="row">
            {["csv", "json"].map((format) => (
              <button
                className="action"
                key={format}
                onClick={() =>
                  void invoke<string>("export_readings", {
                    format,
                    ids,
                    start,
                    end,
                  })
                    .then((path) => show("Saved " + path))
                    .catch(() => show("Export failed. Try again."))
                }
              >
                {format.toUpperCase()}
              </button>
            ))}
          </div>
          <small role="status">{message}</small>
        </>
      )}
    </div>
  );
}
