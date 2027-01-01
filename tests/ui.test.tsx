import { describe, it, expect, vi } from "vitest";
import { Panel } from "../src/Panel";
import { useApp } from "../src/store";
import { render, screen, fireEvent } from "@testing-library/react";
import { Card, Dashboard, Heatmap } from "../src/Dashboard";
import {
  visible,
  arrange,
  countdown,
  displayData,
  tone,
  type Account,
  type Settings,
  type View,
} from "../src/model";
const settings = {
  mode: "Standard",
  low: 30,
  critical: 10,
  cache: true,
  username: "Dryn-23",
  interval: 60,
  overrides: {},
} as Settings;
const a: Account = {
  id: "a",
  linked: true,
  pinned: false,
  hidden: false,
  collapsed: false,
  message: "",
  next: 0,
  name: "Alpha",
  provider: "codex",
  status: "Connected",
  enabled: true,
  last: {
    activity: [],
    days: [],
    quality: "Measured",
    source: "test",
    provider: "codex",
    account: "a",
    retrieved: 5,
    freshness: "Connected",
    metrics: [
      {
        kind: "Remaining",
        unit: "%",
        value: 0,
        period: "5h",
        reset: 400,
        bucket: "Core",
      },
      {
        kind: "Remaining",
        unit: "%",
        value: 42,
        period: "Weekly",
        reset: null,
        bucket: "Core",
      },
    ],
  },
};
const view = {
  accounts: [a, { ...a, id: "b", name: "Beta" }],
  settings,
  providers: [
    { id: "codex", group: "Codex", method: "Browser" },
    { id: "google", group: "Google", method: null, reason: "Unavailable" },
  ],
} as View;
describe("data integrity", () => {
  it("marks yesterday's GitHub calendar as stale across UTC midnight", () => {
    const last = {
      ...a.last!,
      retrieved: 86390,
      metrics: [],
      days: [{ date: "1970-01-01", count: 1, level: 1 }],
    };
    const github = { ...a, provider: "github" as const, last };
    expect(displayData(github, settings, 86399).status).toBe("Connected");
    expect(displayData(github, settings, 86400).status).toBe("Stale");
  });
  it("uses reset timestamps and explicit boundaries", () => {
    expect([null, 30, 61, 7201, 86401].map((t) => countdown(t, 1))).toEqual([
      "Unknown",
      "1m",
      "1m",
      "2h 0m",
      "1d 0h",
    ]);
    expect(countdown(1, 1)).toBe("Due");
    expect([0, 9, 10, 29, 30].map((n) => tone(n, settings))).toEqual([
      "critical",
      "critical",
      "warning",
      "warning",
      "success",
    ]);
  });
  it("does not conceal stale or expired authorization", () => {
    expect(displayData(a, settings, 401).status).toBe("Stale");
    expect(displayData(a, { ...settings, cache: false }, 201).data).toBe(null);
    expect(
      displayData({ ...a, status: "Authorization required" }, settings, 1000)
        .status,
    ).toBe("Authorization required");
  });
  it("reorders independently without changing the inputs", () => {
    expect(arrange(view.accounts, "b", "a")).toEqual(["b", "a"]);
    expect(visible(view, "Codex").map((a) => a.id)).toEqual(["a", "b"]);
  });
});
describe("compact dashboard", () => {
  it("routes new profiles to Brave only when explicitly selected", () => {
    const previous = useApp.getState();
    const run = vi.fn().mockResolvedValue(false);
    useApp.setState({ panel: "add/Example", run });
    const { unmount } = render(<Panel v={{ ...view, brave: true }} now={5} />);
    fireEvent.click(screen.getByRole("button", { name: "Sign in with Brave" }));
    expect(run).toHaveBeenCalledWith("addBrave", {
      provider: "codex",
      name: "Example",
    });
    unmount();
    useApp.setState(previous);
  });
  it("offers Brave retries only for unbound Codex identities", () => {
    const previous = useApp.getState();
    const run = vi.fn().mockResolvedValue(false);
    useApp.setState({ panel: "detail/a", run });
    const unbound = { ...a, linked: false, enabled: false, last: null };
    const v = { ...view, settings: { ...settings, cache: false }, brave: true };
    const { rerender, unmount } = render(
      <Panel v={{ ...v, accounts: [unbound] }} now={5} />,
    );
    fireEvent.click(screen.getByRole("button", { name: "Sign in with Brave" }));
    expect(run).toHaveBeenCalledWith("connectBrave", "a");
    rerender(<Panel v={v} now={5} />);
    expect(screen.queryByText("Sign in with Brave")).toBeNull();
    unmount();
    useApp.setState(previous);
  });
  it("never presents hidden profiles as new setup slots", () => {
    render(
      <Dashboard
        v={{ ...view, accounts: [{ ...a, hidden: true }] }}
        now={10}
      />,
    );
    expect(screen.getByText(/Profiles hidden/)).toBeTruthy();
    expect(screen.queryByText("Connect")).toBeNull();
  });
  it("keeps favorite profiles before other profiles within the filter", () => {
    const favorites = {
      ...view,
      accounts: [a, { ...a, id: "b", pinned: true }],
    };
    expect(visible(favorites, "Codex").map((b) => b.id)).toEqual(["b", "a"]);
    expect(visible(favorites, "Google")).toEqual([]);
  });
  it("renders zero and never invents token data", () => {
    render(<Card a={a} s={settings} now={10} />);
    expect(screen.getAllByRole("meter")).toHaveLength(2);
    expect(screen.getByText("0%")).toBeTruthy();
    expect(screen.queryByText(/tokens/)).toBeNull();
  });
  it("limits ultra layout to one window", () => {
    render(<Card a={a} s={{ ...settings, mode: "Ultra" }} now={10} />);
    expect(screen.getAllByRole("meter")).toHaveLength(1);
  });
  it("filters two columns and identifies unsupported providers", () => {
    const { container } = render(<Dashboard v={view} now={10} />);
    expect(container.querySelectorAll(".grid-cols-2 article")).toHaveLength(2);
    fireEvent.click(screen.getByText("Google"));
    expect(screen.getByText(/Google · Unsupported/)).toBeTruthy();
  });
  it("does not supply preview metrics in an empty profile", () => {
    render(<Dashboard v={{ ...view, accounts: [] }} now={10} />);
    expect(screen.queryAllByRole("meter")).toHaveLength(0);
    expect(screen.getAllByText("Connect")).toHaveLength(2);
  });
  it("keeps calendar dates and missing cells distinct", () => {
    render(
      <Heatmap
        weeks={12}
        days={[{ date: "2025-01-01", level: 0, count: 0 }]}
      />,
    );
    expect(screen.getByTitle("2025-01-01 · 0 contributions")).toBeTruthy();
    expect(screen.getByTitle("2024-12-31 · Unavailable")).toBeTruthy();
  });
});
