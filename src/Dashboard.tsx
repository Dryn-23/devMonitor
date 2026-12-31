import { useState } from "react";
import {
  Activity,
  ArrowRight,
  Check,
  ChevronDown,
  ChevronRight,
  Ellipsis,
  ExternalLink,
  EyeOff,
  History,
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
import { AnimatePresence, motion } from "motion/react";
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
        <b className={level}>{m.value}%</b>
      </div>
      <div
        className="track"
        role="meter"
        aria-label={m.bucket + " " + m.period + " remaining"}
        aria-valuenow={m.value}
        aria-valuemin={0}
        aria-valuemax={100}
      >
        <motion.i
          className={level}
          initial={false}
          animate={{ width: m.value + "%" }}
        />
      </div>
      {m.reset != null && (
        <small title={stamp(m.reset)}>Reset · {countdown(m.reset, now)}</small>
      )}
    </div>
  );
}
export function Card({ a, s, now }: { a: Account; s: Settings; now: number }) {
  const { run, update } = useApp();
  const [menu, open] = useState(false);
  const { data, status } = displayData(a, s, now);
  const quotas = data?.metrics.filter((m) => m.unit === "%") ?? [];
  const tokens = data?.metrics.find((m) => m.unit === "tokens");
  const ultra = s.mode === "Ultra" || a.collapsed;
  function patch(changes: Partial<Account>) {
    open(false);
    void run("profile", { id: a.id, ...changes });
  }
  return (
    <motion.article
      layout
      initial={{ opacity: 0, y: 3 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0 }}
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
          <SquareTerminal className="brand" />
          <strong className="truncate">{a.name}</strong>
          {a.pinned && <Pin size={10} />}
        </button>
        <button
          aria-label={"Options for " + a.name}
          onClick={() => open(!menu)}
        >
          <Ellipsis />
        </button>
      </div>
      {(!ultra || status !== "Connected") && <State status={status} />}
      {data && status !== "Connected" && (
        <small>Cached · {age(data.retrieved, now)}</small>
      )}
      {quotas
        .slice(0, ultra ? 1 : s.mode === "Detailed" ? undefined : 2)
        .map((m, i) => (
          <div key={i}>
            {(i === 0 || quotas[i - 1].bucket !== m.bucket) &&
              new Set(quotas.map((q) => q.bucket)).size > 1 && (
                <small className="block truncate">{m.bucket}</small>
              )}
            <Meter m={m} s={s} now={now} />
          </div>
        ))}
      {!ultra && tokens && (
        <div className="row">
          <small>Lifetime tokens</small>
          <b title={tokens.value.toLocaleString()}>{compact(tokens.value)}</b>
        </div>
      )}
      {!data && <p>{a.message || "Sign in to read usage."}</p>}
      {(!ultra || !data) && (
        <div className="row mt-auto">
          <small title={a.last ? stamp(a.last.retrieved) : undefined}>
            {a.last ? age(a.last.retrieved, now) : "No sync yet"}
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
        <div className="menu" onMouseLeave={() => open(false)}>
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
          <button onClick={() => update("detail/" + a.id)}>
            <History />
            Manage
          </button>
          <button onClick={() => open(false)}>
            <X />
            Close
          </button>
        </div>
      )}
    </motion.article>
  );
}
export function Heatmap({ days, weeks }: { days: Day[]; weeks: number }) {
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
}
function Contributions({ v, now }: { v: View; now: number }) {
  const { run, update, save } = useApp();
  const s = v.settings,
    a = v.accounts.find((a) => a.provider === "github");
  const { data, status } = a
    ? displayData(a, s, now)
    : { data: null, status: "Authorization required" as const };
  const metric = (k: string) =>
    data?.metrics.find((m) => m.kind === k)?.value?.toLocaleString() ?? "—";
  const closed = s.githubCollapsed || s.mode === "Ultra";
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
          aria-label="Toggle GitHub"
          onClick={() =>
            s.mode === "Ultra"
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
      <AnimatePresence>
        {!closed && data && (
          <motion.div
            initial={{ height: 0 }}
            animate={{ height: "auto" }}
            exit={{ height: 0 }}
            className="overflow-hidden"
          >
            {s.heatmap && <Heatmap days={data.days} weeks={s.weeks} />}
            <div className="row">
              <small>
                {metric("Year")} this year · {metric("Streak")}d streak
              </small>
              <button className="link" onClick={() => update("GitHub")}>
                Activity <ChevronRight />
              </button>
            </div>
          </motion.div>
        )}
      </AnimatePresence>
    </section>
  );
}
export function Dashboard({ v, now }: { v: View; now: number }) {
  const [group, filter] = useState("All");
  const { update, run, save } = useApp();
  const s = v.settings,
    accounts = visible(v, group);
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
          <Activity />
          {s.mode}
        </button>
      </nav>
      <section className="grid grid-cols-2 gap-[7px]">
        <AnimatePresence>
          {accounts.map((a) => (
            <div
              className="min-w-0"
              key={a.id}
              draggable
              onDragStart={(e) => e.dataTransfer.setData("text/plain", a.id)}
              onDragOver={(e) => e.preventDefault()}
              onDrop={(e) => {
                e.preventDefault();
                void run(
                  "order",
                  arrange(
                    v.accounts,
                    e.dataTransfer.getData("text/plain"),
                    a.id,
                  ),
                );
              }}
            >
              <Card a={a} s={s} now={now} />
            </div>
          ))}
        </AnimatePresence>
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
      <Contributions v={v} now={now} />
    </>
  );
}
