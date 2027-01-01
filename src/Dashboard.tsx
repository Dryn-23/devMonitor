import { useState, memo, useRef } from "react";
import {
  PanelsTopLeft,
  TimerReset,
  Terminal,
  ArrowRight,
  Check,
  ChevronDown,
  ChevronRight,
  Ellipsis,
  ExternalLink,
  EyeOff,
  History,
  GripVertical,
  Settings2,
  Pencil,
  Trash2,
  KeyRound,
  Link2,
  LoaderCircle,
  Pin,
  RefreshCw,
  TriangleAlert,
  Unplug,
  X,
  Github,
  SquareTerminal,
} from "lucide-react";

import {
  age,
  arrange,
  compact,
  countdown,
  displayData,
  stamp,
  tone,
  visible,
  utcDay,
  type View,
  type Account,
  type Day,
  type Metric,
  type Status,
  type Settings,
} from "./model";
import { useApp } from "./store";
export function State({ status }: { status: Status }) {
  const I =
    status === "Synchronizing"
      ? LoaderCircle
      : status === "Connected"
        ? Check
        : status === "Authorization required"
          ? KeyRound
          : TriangleAlert;
  return (
    <span
      className={
        "state " +
        (status === "Connected"
          ? "success"
          : status === "Synchronizing"
            ? "busy"
            : "warning")
      }
    >
      <I size={11} />
      {status}
    </span>
  );
}
export function Meter({ m, s, now }: { m: Metric; s: Settings; now: number }) {
  const level = tone(m.value, s);
  return (
    <div className="meter">
      <div className="row">
        <span className="truncate" title={m.bucket}>
          {m.period} left
        </span>
        <b className={level}>
          {m.value < s.low && (
            <span aria-label={m.value < s.critical ? "Critical" : "Low"}>
              {m.value < s.critical ? "!! " : "! "}
            </span>
          )}
          {m.value}%
        </b>
      </div>
      <div
        className="track"
        role="meter"
        aria-label={m.bucket + " " + m.period + " remaining"}
        aria-valuenow={m.value}
        aria-valuemin={0}
        aria-valuemax={100}
      >
        <i
          className={level}
          style={{ transform: "scaleX(" + m.value / 100 + ")" }}
        />
      </div>
      {m.reset != null && (
        <small className="reset-time" title={"Reset · " + stamp(m.reset)}>
          <TimerReset aria-hidden="true" /> {countdown(m.reset, now)}{" "}
          <span className="sr-only">until reset</span>
        </small>
      )}
    </div>
  );
}
export const Card = memo(function Card({
  a,
  s,
  now,
}: {
  a: Account;
  s: Settings;
  now: number;
}) {
  const { run, update } = useApp.getState();
  const [menu, open] = useState(false);
  const { data, status } = displayData(a, s, now);
  const prefs = s.cards?.[a.id];
  const quotas = data?.metrics.filter((m) => m.unit === "%") ?? [];
  const tokens = data?.metrics.find((m) => m.unit === "tokens");
  const ultra = s.mode === "Ultra" || a.collapsed;
  const multi = quotas.some((q) => q.bucket !== quotas[0].bucket);
  function patch(changes: Partial<Account>) {
    open(false);
    void run("profile", { id: a.id, ...changes });
  }
  return (
    <article
      style={
        prefs?.accent
          ? ({ "--brand": prefs.accent } as React.CSSProperties)
          : undefined
      }
      data-ultra={ultra}
      className="card"
      onContextMenu={(e) => {
        e.preventDefault();
        open(true);
      }}
    >
      <div className="row">
        <button
          className="identity"
          onClick={() => update("detail/" + a.id)}
          title={"Codex · " + a.name}
        >
          <span className="terminal-icon">
            <Terminal />
          </span>
          <strong className="truncate">{a.name}</strong>
          {a.pinned && <Pin size={10} />}
          {status === "Synchronizing" && data && (
            <span
              title="Syncing · showing cached values"
              aria-label="Synchronizing"
              className="busy sub"
            >
              <LoaderCircle />
            </span>
          )}
          {status === "Connected" && (
            <span
              role="img"
              aria-label="Connected"
              title="Connected"
              className="dot success"
            />
          )}
        </button>
        <button
          aria-label={"Options for " + a.name}
          onClick={() => open(!menu)}
        >
          <Ellipsis />
        </button>
      </div>
      {status !== "Connected" && !(status === "Synchronizing" && data) && (
        <div className="row status-row">
          <State status={status} />
        </div>
      )}
      {data && status !== "Connected" && status !== "Synchronizing" && (
        <small>Cached · {age(data.retrieved, now)}</small>
      )}
      {quotas
        .slice(
          0,
          ultra || prefs?.noSecondary
            ? 1
            : s.mode === "Detailed"
              ? undefined
              : 2,
        )
        .map((m, i) => (
          <div key={i}>
            {(i === 0 || quotas[i - 1].bucket !== m.bucket) && multi && (
              <small className="block truncate">{m.bucket}</small>
            )}
            <Meter
              m={!ultra && prefs?.noResets ? { ...m, reset: null } : m}
              s={s}
              now={now}
            />
          </div>
        ))}
      {!ultra && !prefs?.noTokens && tokens && (
        <div className="row total">
          <small>Lifetime tokens</small>
          <b title={tokens.value.toLocaleString()}>{compact(tokens.value)}</b>
        </div>
      )}
      {!data && <p>{a.message || "Sign in to read usage."}</p>}
      {(!ultra || !data) && (
        <div className="row mt-auto">
          <small title={a.last ? stamp(a.last.retrieved) : undefined}>
            {status === "Synchronizing" && data
              ? "Cached"
              : a.last
                ? age(a.last.retrieved, now)
                : "No sync yet"}
          </small>
          <button
            className="link"
            onClick={() =>
              !a.enabled || status === "Authorization required"
                ? void run("connect", a.id)
                : update("detail/" + a.id)
            }
          >
            {!a.enabled || status === "Authorization required"
              ? "Sign in"
              : "Details"}
            <ChevronRight />
          </button>
        </div>
      )}
      {menu && (
        <div
          className="menu"
          role="group"
          aria-label={"Manage " + a.name}
          onKeyDown={(e) => {
            if (e.key === "Escape") open(false);
          }}
        >
          <button onClick={() => update("Analytics/" + a.id)}>
            <History />
            Analytics
          </button>
          <button onClick={() => update("detail/" + a.id)}>
            <Pencil />
            Rename
          </button>
          <button onClick={() => update("Card/" + a.id)}>
            <Settings2 />
            Customize
          </button>
          <button onClick={() => patch({ pinned: !a.pinned })}>
            <Pin />
            {a.pinned ? "Unpin" : "Pin"}
          </button>
          <button onClick={() => patch({ collapsed: !a.collapsed })}>
            <ChevronDown />
            {a.collapsed ? "Expand" : "Collapse"}
          </button>
          <button onClick={() => patch({ hidden: true })}>
            <EyeOff />
            Hide
          </button>
          <button
            onClick={() => {
              open(false);
              void run("refresh", a.id);
            }}
          >
            <RefreshCw />
            Refresh
          </button>
          <button
            onClick={() => {
              open(false);
              void run("connect", a.id);
            }}
            disabled={status === "Synchronizing"}
          >
            <Link2 />
            Reconnect
          </button>
          <button className="danger" onClick={() => update("remove/" + a.id)}>
            <Trash2 />
            Remove…
          </button>
          <button onClick={() => open(false)}>
            <X />
            Close
          </button>
        </div>
      )}
    </article>
  );
});
export const Heatmap = memo(function Heatmap({
  days,
  weeks,
}: {
  days: Day[];
  weeks: number;
}) {
  const last = days.at(-1);
  if (!last) return null;
  const end = Date.parse(last.date + "T00:00:00Z");
  const first = end - ((weeks - 1) * 7 + new Date(end).getUTCDay()) * 86400000;
  const byDate = new Map(days.map((d) => [d.date, d]));
  return (
    <div
      className="heatmap"
      aria-label="Contributions by UTC day"
      style={{ gridTemplateColumns: "repeat(" + weeks + ",1fr)" }}
    >
      {Array.from({ length: weeks * 7 }, (_, i) => {
        const date = new Date(first + i * 86400000).toISOString().slice(0, 10);
        const day = byDate.get(date);
        return day ? (
          <i
            key={date}
            className={"l" + day.level}
            title={date + " · " + day.count + " contributions"}
          />
        ) : (
          <i key={date} title={date + " · Unavailable"} />
        );
      })}
    </div>
  );
});
const Contributions = memo(function Contributions({
  a,
  s,
  now,
}: {
  a?: Account;
  s: Settings;
  now: number;
}) {
  const { run, update, save } = useApp.getState();

  const { data, status } = a
    ? displayData(a, s, now)
    : { data: null, status: "Authorization required" as const };
  const metric = (k: string) =>
    data?.metrics.find((m) => m.kind === k)?.value?.toLocaleString() ?? "—";
  if (s.githubMode === "Hidden") return null;
  const daily = s.githubMode === "Daily";
  const closed = daily || s.githubCollapsed || s.mode === "Ultra";
  return (
    <section className="github surface">
      <div className="row">
        <button className="identity" onClick={() => update("GitHub")}>
          <Github />
          <strong>GitHub</strong>
          <span className="sub truncate">· {s.username}</span>
        </button>
        {data && (
          <b>
            {metric("Today")}{" "}
            {data.days.at(-1)?.date === utcDay(now)
              ? "today"
              : data.days.at(-1)?.date}
          </b>
        )}
        <button
          title="Open GitHub profile"
          onClick={() => void run("openGithub")}
        >
          <ExternalLink />
        </button>
        <button
          aria-label={
            daily || s.mode === "Ultra" ? "GitHub details" : "Toggle GitHub"
          }
          aria-expanded={!closed}
          onClick={() =>
            daily || s.mode === "Ultra"
              ? update("GitHub")
              : void save({ githubCollapsed: !closed })
          }
        >
          {closed ? <ChevronRight /> : <ChevronDown />}
        </button>
      </div>
      {status !== "Connected" && (data || !closed) && (
        <div className="row">
          <State status={status} />
          {data && <small>Cached · {age(data.retrieved, now)}</small>}
          {!data && (
            <button className="link" onClick={() => update("GitHub")}>
              Set up <ArrowRight />
            </button>
          )}
        </div>
      )}
      {!closed && data && (
        <div className="calendar overflow-hidden">
          {s.githubMode === "Detailed" && (
            <>
              <div className="row wrap">
                <small>Week {metric("Week")}</small>
                <small>Month {metric("Month")}</small>
                <small>Longest {metric("Longest")}d</small>
              </div>
              <div className="row">
                <small title={stamp(data.retrieved)}>
                  UTC · Synced {age(data.retrieved, now)}
                </small>
                <button
                  title="Refresh GitHub"
                  disabled={status === "Synchronizing"}
                  onClick={() => void run("refresh", a?.id)}
                >
                  <RefreshCw />
                </button>
              </div>
              {s.showActivity &&
                data.activity
                  .filter((x) => !x.private)
                  .slice(0, 3)
                  .map((x, i) => (
                    <small className="block truncate" key={i}>
                      {x.action} · {x.repo}
                    </small>
                  ))}
            </>
          )}
          {s.heatmap && <Heatmap days={data.days} weeks={s.weeks} />}
          <div className="row">
            <small>
              {metric("Year")} this year · {metric("Streak")}d streak
            </small>
            <button className="link" onClick={() => update("GitHub")}>
              Activity <ChevronRight />
            </button>
          </div>
        </div>
      )}
    </section>
  );
});
export function Dashboard({ v, now }: { v: View; now: number }) {
  const [edit, editing] = useState(false);
  const [reset, ask] = useState(false);
  const [group, filter] = useState("All");
  const { update, run, save } = useApp.getState();
  const s = v.settings,
    accounts = visible(v, group);
  const dragId = useRef("");
  function reorder(from: string, to: string) {
    const source = accounts.find((a) => a.id === from);
    const target = accounts.find((a) => a.id === to);
    if (!source || !target || from === to || source.pinned !== target.pinned)
      return;
    void run("order", arrange(v.accounts, from, to));
  }
  const groups = [
    "All",
    ...new Set(
      v.providers.filter((p) => p.id !== "github").map((p) => p.group),
    ),
  ];
  const match = v.providers.find((p) => p.group === group);
  return (
    <>
      <nav className="row filters">
        <button
          title="Edit layout"
          aria-pressed={edit}
          onClick={() => {
            editing(!edit);
            ask(false);
          }}
        >
          <Settings2 />
        </button>
        {groups.map((g) => (
          <button aria-pressed={g === group} key={g} onClick={() => filter(g)}>
            {g}
          </button>
        ))}
        <button
          title="Switch layout"
          onClick={() =>
            void save({
              mode:
                s.mode === "Standard"
                  ? "Ultra"
                  : s.mode === "Ultra"
                    ? "Detailed"
                    : "Standard",
            })
          }
        >
          <PanelsTopLeft />
          {s.mode}
        </button>
      </nav>
      {edit && (
        <div className="edit-strip row wrap">
          <small>Drag cards · Alt + ← or →</small>
          <button
            className="link"
            onClick={() => {
              if (!reset) return ask(true);
              void run("resetLayout");
              ask(false);
            }}
          >
            {reset ? "Confirm reset and unhide" : "Reset cards"}
          </button>
          <button onClick={() => update("Accounts")}>Hidden cards</button>
        </div>
      )}
      <section
        className="cards grid grid-cols-2 gap-[6px]"
        data-layout={s.layout || "Widget"}
      >
        {accounts.map((a, index) => (
          <div
            className="min-w-0"
            key={a.id}
            draggable={edit}
            tabIndex={0}
            aria-label={
              a.name + " · Alt + Left or Right to move within pin group"
            }
            aria-keyshortcuts="Alt+ArrowLeft Alt+ArrowRight"
            onKeyDown={(e) => {
              if (!e.altKey || !["ArrowLeft", "ArrowRight"].includes(e.key))
                return;
              e.preventDefault();
              const next = accounts[index + (e.key === "ArrowLeft" ? -1 : 1)];
              if (next) reorder(a.id, next.id);
            }}
            onDragStart={(e) => {
              if (!edit) {
                e.preventDefault();
                return;
              }
              dragId.current = a.id;
              e.dataTransfer.effectAllowed = "move";
              e.dataTransfer.setData("application/x-devmonitor-card", a.id);
            }}
            onDragOver={(e) => {
              if (
                dragId.current === a.id ||
                !accounts.some(
                  (b) => b.id === dragId.current && b.pinned === a.pinned,
                )
              )
                return;
              e.preventDefault();
              e.currentTarget.classList.add("drop-target");
            }}
            onDragLeave={(e) => e.currentTarget.classList.remove("drop-target")}
            onDragEnd={() => {
              dragId.current = "";
            }}
            onDrop={(e) => {
              e.preventDefault();
              e.currentTarget.classList.remove("drop-target");
              const id = e.dataTransfer.getData(
                "application/x-devmonitor-card",
              );
              if (id === dragId.current) reorder(id, a.id);
              dragId.current = "";
            }}
          >
            {edit ? (
              <div className="surface edit-card">
                <span className="identity">
                  <GripVertical />
                  <strong className="truncate">{a.name}</strong>
                </span>
                <div className="row">
                  <button
                    aria-label={"Pin " + a.name}
                    aria-pressed={a.pinned}
                    onClick={() =>
                      void run("profile", { id: a.id, pinned: !a.pinned })
                    }
                  >
                    <Pin />
                  </button>
                  <button
                    title="Customize"
                    onClick={() => update("Card/" + a.id)}
                  >
                    <Settings2 />
                  </button>
                  <button
                    title="Hide"
                    onClick={() =>
                      void run("profile", { id: a.id, hidden: true })
                    }
                  >
                    <EyeOff />
                  </button>
                </div>
              </div>
            ) : (
              <Card a={a} s={s} now={now} />
            )}
          </div>
        ))}

        {!accounts.length &&
          (match && !match.method ? (
            <div className="surface col-span-2">
              <div className="identity">
                <Unplug />
                <strong>{group} · Unsupported</strong>
              </div>
              <p>{match.reason}</p>
            </div>
          ) : v.accounts.some((a) => a.provider !== "github" && a.hidden) ? (
            <button
              className="surface col-span-2"
              onClick={() => update("Accounts")}
            >
              <EyeOff /> Profiles hidden · Manage accounts
            </button>
          ) : (
            ["Personal", "Secondary"].map((label) => (
              <button
                key={label}
                className="slot surface"
                onClick={() => update("add/" + label)}
              >
                <span className="identity">
                  <SquareTerminal className="brand" />
                  <strong>{label}</strong>
                </span>
                <span className="sub">Codex profile</span>
                <span className="link">
                  <Link2 /> Connect
                </span>
              </button>
            ))
          ))}
      </section>
      <Contributions
        a={v.accounts.find((a) => a.provider === "github")}
        s={s}
        now={now}
      />
    </>
  );
}
