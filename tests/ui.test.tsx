import { describe, it, expect, vi } from "vitest";
import { Panel } from "../src/Panel";
import { useApp } from "../src/store";
import { render, screen, fireEvent } from "@testing-library/react";
import { Card, Dashboard, Heatmap } from "../src/Dashboard";
import {
  nextTick,
  syncPatch,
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
describe("0.2.0 event-driven widget", () => {
  it("refreshes only the addressed account without copying an unrelated calendar", () => {
    const started = syncPatch(view, ["a"]);
    expect(started.accounts[0].last?.freshness).toBe("Cached");
    expect(started.accounts[1]).toBe(view.accounts[1]);
    expect(view.accounts[0].last?.freshness).toBe("Connected");
    const complete = syncPatch(started, a);
    expect(complete.accounts[0]).toBe(a);
    expect(complete.accounts[1]).toBe(view.accounts[1]);
  });
  it("rejects a mismatched result or a deleted account", () => {
    const bad = { ...a, last: { ...a.last!, account: "b" } };
    expect(syncPatch(view, bad).accounts[0]).toBe(a);
    expect(syncPatch(view, { ...a, id: "missing" }).accounts).toEqual(
      view.accounts,
    );
  });
  it("wakes on age, reset, stale, and date boundaries", () => {
    expect(nextTick(view, 64)).toBe(1);
    expect(nextTick(view, 399)).toBe(1);
    expect(nextTick(view, 125)).toBe(1);
    expect(nextTick({ ...view, accounts: [] }, 86399)).toBe(1);
    expect(nextTick({ ...view, accounts: [] }, 10)).toBe(60);
  });
  it("can reorder by keyboard but cannot jump the pinned group", () => {
    const saved = useApp.getState(),
      run = vi.fn().mockResolvedValue(true);
    useApp.setState({ run });
    const { container, rerender, unmount } = render(
      <Dashboard v={view} now={10} />,
    );
    const move = () =>
      fireEvent.keyDown(container.querySelector("[draggable]")!, {
        altKey: true,
        key: "ArrowRight",
      });
    move();
    expect(run).toHaveBeenCalledWith("order", ["b", "a"]);
    rerender(
      <Dashboard
        v={{ ...view, accounts: [{ ...a, pinned: true }, view.accounts[1]] }}
        now={10}
      />,
    );
    move();
    expect(run).toHaveBeenCalledTimes(1);
    unmount();
    useApp.setState(saved);
  });
  it("previews opacity locally and commits one value on release", () => {
    const saved = useApp.getState(),
      save = vi.fn().mockResolvedValue(true);
    useApp.setState({ panel: "Appearance", save });
    const { unmount } = render(
      <Panel
        v={{
          ...view,
          settings: {
            ...settings,
            opacity: 100,
            accent: "#333333",
            font: 100,
            radius: 9,
          },
        }}
        now={10}
      />,
    );
    const range = screen.getByRole("slider");
    fireEvent.change(range, { target: { value: "70" } });
    expect(save).not.toHaveBeenCalled();
    fireEvent.pointerUp(range);
    expect(save).toHaveBeenCalledWith({ opacity: 70 });
    expect(save).toHaveBeenCalledTimes(1);
    unmount();
    useApp.setState(saved);
  });
  it("collapses GitHub without deleting its last calendar", () => {
    const saved = useApp.getState(),
      save = vi.fn().mockResolvedValue(true);
    useApp.setState({ save });
    const day = { date: "1970-01-01", level: 1, count: 2 };
    const v: View = {
      ...view,
      settings: { ...settings, weeks: 12, heatmap: true },
      accounts: [
        { ...a, provider: "github", last: { ...a.last!, days: [day] } },
      ],
    };
    const { rerender, unmount } = render(<Dashboard v={v} now={10} />);
    expect(screen.getByTitle(/2 contributions/)).toBeTruthy();
    fireEvent.click(screen.getByLabelText("Toggle GitHub"));
    expect(save).toHaveBeenCalledWith({ githubCollapsed: true });
    rerender(
      <Dashboard
        v={{ ...v, settings: { ...v.settings, githubCollapsed: true } }}
        now={10}
      />,
    );
    expect(screen.queryByTitle(/2 contributions/)).toBeNull();
    expect(v.accounts[0].last?.days[0]).toBe(day);
    unmount();
    useApp.setState(saved);
  });
  it("keeps the actual meter value visible during refresh and hides expired data when requested", () => {
    const current = syncPatch(view, ["a"]).accounts[0];
    const { rerender } = render(<Card a={current} s={settings} now={10} />);
    expect(screen.getByLabelText("Synchronizing")).toBeTruthy();
    expect(screen.getAllByRole("meter")[1].getAttribute("aria-valuenow")).toBe(
      "42",
    );
    rerender(<Card a={current} s={{ ...settings, cache: false }} now={10} />);
    expect(screen.queryByRole("meter")).toBeNull();
  });
});
it("isolates card preferences and enables drag only when editing", () => {
  const { container } = render(
    <Dashboard
      v={{
        ...view,
        settings: { ...settings, cards: { a: { noSecondary: true } } },
      }}
      now={10}
    />,
  );
  expect(screen.getAllByRole("meter")).toHaveLength(3);
  expect(container.querySelector("[draggable=true]")).toBeNull();
  fireEvent.click(screen.getByTitle("Edit layout"));
  expect(container.querySelectorAll("[draggable=true]")).toHaveLength(2);
  expect(screen.getByText("Hidden cards")).toBeTruthy();
});
it("hides the calendar independently from the saved account", () => {
  const { rerender } = render(
    <Dashboard
      v={{ ...view, settings: { ...settings, githubMode: "Hidden" } }}
      now={10}
    />,
  );
  expect(screen.queryByTitle("Open GitHub profile")).toBeNull();
  rerender(
    <Dashboard
      v={{ ...view, settings: { ...settings, githubMode: "Daily" } }}
      now={10}
    />,
  );
  expect(screen.getByLabelText("GitHub details")).toBeTruthy();
});
