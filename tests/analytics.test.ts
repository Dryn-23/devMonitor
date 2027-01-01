import { it, expect } from "vitest";
import { collect, group, rate, shift } from "../src/analytics";
import type { Snapshot } from "../src/model";
const base = new Date(2026, 11, 31, 12).getTime() / 1000;
function sample(t: number, n: number): Snapshot {
  return {
    retrieved: base + t,
    account: "sample",
    provider: "codex",
    quality: "Measured",
    freshness: "Cached",
    activity: [],
    days: [],
    source: "fixture",
    metrics: [
      {
        kind: "Usage",
        bucket: "Account",
        period: "Lifetime",
        unit: "tokens",
        reset: null,
        value: n,
      },
    ],
  };
}
it("separates missing, repeated and reset counters from observed zero", () => {
  const c = collect("Daily", 60);
  for (const [t, n] of [
    [0, 10],
    [60, 10],
    [60, 10],
    [120, 14],
    [180, 2],
    [600, 9],
    [660, 11],
  ])
    c.add(sample(t, n));
  const [s] = [...c.finish().values()];
  expect([...s.points.values()][0].value).toBe(6);
  expect(s.gaps).toBe(2);
  expect(rate(s)).toBeNull();
});
it("does not interpolate across calendar boundaries or conflicting duplicates", () => {
  const c = collect("Daily", 60);
  for (const [t, n] of [
    [0, 1],
    [60, 2],
    [60, 3],
    [120, 5],
    [86400, 15],
  ])
    c.add(sample(t, n));
  expect([...c.finish().values()][0].points.size).toBe(0);
  expect(group(base, "Weekly")).toBe("2026-12-28");
  expect(shift("2026-12-31", 1)).toBe("2027-01-01");
});
it("requires repeated confirmed reads before estimating a rate", () => {
  const c = collect("Monthly", 120);
  for (let i = 0; i <= 5; i++) c.add(sample(i * 120, i * 10));
  expect(rate([...c.finish().values()][0])).toBe(300);
});
it("only confirms a reset when a fresh provider reading advances the window", () => {
  const c = collect("Daily", 60);
  for (const [t, reset] of [
    [0, 30],
    [60, 30],
    [120, 180],
  ]) {
    const r = sample(t, 0);
    r.metrics = [
      {
        kind: "Remaining",
        value: 5,
        period: "5h",
        bucket: "Core",
        reset: base + reset,
        unit: "%",
      },
    ];
    c.add(r);
  }
  const [s] = [...c.finish().values()];
  expect(s.resets).toEqual([base + 30]);
  expect(rate(s)).toBeNull();
});
