import { lazy, Suspense, useState, useEffect } from "react";
import {
  ChevronLeft,
  ChevronRight,
  ArrowUp,
  ArrowDown,
  RefreshCw,
  ShieldCheck,
} from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import { State, Heatmap } from "./Dashboard";
import {
  arrange,
  displayData,
  stamp,
  type Account,
  type Settings,
  type Snapshot,
  type View,
} from "./model";
import { useApp } from "./store";
const Analytics = lazy(() => import("./AnalyticsPanel"));
function NoticeList({ v }: { v: View }) {
  const [entries, set] = useState<[number, string, string][]>([]);
  const save = useApp((s) => s.save),
    s = v.settings;
  function refresh() {
    void invoke<[number, string, string][]>("notices")
      .then(set)
      .catch(() => set([]));
  }
  useEffect(refresh, []);
  return (
    <>
      <h3>Account overrides</h3>
      {v.accounts.map((a) => {
        const rule = s.rules[a.id] ?? {
          enabled: true,
          low: s.low,
          critical: s.critical,
        };
        function apply(p: Partial<typeof rule>) {
          void save({ rules: { ...s.rules, [a.id]: { ...rule, ...p } } });
        }
        return (
          <details key={a.id}>
            <summary>
              {a.name} · {rule.enabled ? "Enabled" : "Muted"}
            </summary>
            <label>
              Allow alerts
              <input
                type="checkbox"
                checked={rule.enabled}
                onChange={() => apply({ enabled: !rule.enabled })}
              />
            </label>
            {a.provider === "codex" &&
              (["low", "critical"] as const).map((k) => (
                <label key={k}>
                  {k} below %
                  <input
                    type="number"
                    key={rule[k]}
                    min={1}
                    max={100}
                    defaultValue={rule[k]}
                    onBlur={(e) => {
                      if (e.target.valueAsNumber !== rule[k])
                        apply({ [k]: e.target.valueAsNumber });
                    }}
                  />
                </label>
              ))}
            <button
              className="link"
              onClick={() => {
                const rules = { ...s.rules };
                delete rules[a.id];
                void save({ rules });
              }}
            >
              Use defaults
            </button>
          </details>
        );
      })}
      <button
        className="action"
        onClick={() => void useApp.getState().run("testNotice").then(refresh)}
      >
        Send a test notification
      </button>
      <h3>Recent requests</h3>
      {!entries.length && <small>No notification history.</small>}
      {entries.map(([t, id, k], i) => (
        <p key={i}>
          {stamp(t)} ·{" "}
          {v.accounts.find((a) => a.id === id)?.name ?? "DevMonitor"} · {k}
        </p>
      ))}
    </>
  );
}
const categories = [
  "Analytics",
  "General",
  "Position",
  "Appearance",
  "Accounts",
  "Synchronization",
  "Notifications",
  "GitHub",
  "About",
];
function History({ a, v }: { a: Account; v: View }) {
  const [history, set] = useState<Snapshot[]>([]);
  const [key, choose] = useState("");
  useEffect(() => {
    let current = true;
    invoke<Snapshot[]>("history", { id: a.id })
      .then((rows) => {
        if (current) set(rows);
      })
      .catch(() => {
        if (current) set([]);
      });
    return () => {
      current = false;
    };
  }, [a.id, a.last?.retrieved]);
  const label = (m: Snapshot["metrics"][number]) =>
    m.bucket + " · " + m.kind + " · " + m.period;
  const options = [...new Set(history.flatMap((h) => h.metrics.map(label)))];
  const selected = key || options[0];
  const points = history.flatMap((h) =>
    h.metrics
      .filter((m) => label(m) === selected)
      .map((m) => ({ ...m, t: h.retrieved })),
  );
  if (!options.length) return <p>No recorded history.</p>;
  const max =
    points[0]?.unit === "%" ? 100 : Math.max(1, ...points.map((m) => m.value));
  return (
    <>
      <h3>Recent readings</h3>
      <select
        aria-label="History metric"
        value={selected}
        onChange={(e) => choose(e.target.value)}
      >
        {options.map((k) => (
          <option key={k}>{k}</option>
        ))}
      </select>
      <div className="chart">
        {points.map((m) => (
          <i
            key={m.t}
            title={stamp(m.t) + " · " + m.value + " " + m.unit}
            style={{ height: (100 * m.value) / max + "%" }}
          />
        ))}
      </div>
      <small>Latest {points.length} matching samples · oldest first</small>
      <h3>Latest by account</h3>
      {v.accounts
        .filter((b) => b.provider === a.provider)
        .map((b) => {
          const m = b.last?.metrics.find((m) => label(m) === selected);
          return (
            <div className="row" key={b.id}>
              {b.name}
              <small>{b.status}</small>
              {m ? m.value + " " + m.unit : "—"}
            </div>
          );
        })}
    </>
  );
}
function Opacity({ value }: { value: number }) {
  const [pending, preview] = useState(value);
  const save = useApp((s) => s.save);
  function commit(n: number) {
    if (n !== value)
      void save({ opacity: n }).then((ok) => {
        if (!ok) preview(value);
      });
  }
  return (
    <label className="opacity">
      Window opacity
      <input
        type="range"
        min={45}
        max={100}
        value={pending}
        aria-valuetext={pending + "%"}
        onChange={(e) => preview(e.target.valueAsNumber)}
        onPointerUp={(e) => commit(e.currentTarget.valueAsNumber)}
        onKeyUp={(e) => commit(e.currentTarget.valueAsNumber)}
        onPointerCancel={() => preview(value)}
      />
      <output>{pending}%</output>
    </label>
  );
}
export function Panel({ v, now }: { v: View; now: number }) {
  const panel = useApp((state) => state.panel);
  const { update, save, run } = useApp.getState();
  const [tab, arg] = panel.split("/");
  const s = v.settings,
    gh = tab === "GitHub",
    add = tab === "add";
  const a = v.accounts.find((a) =>
    gh ? a.provider === "github" : a.id === arg,
  );
  const ai = v.accounts
    .filter((b) => b.provider !== "github")
    .sort((a, b) => Number(b.pinned) - Number(a.pinned));
  const [name, rename] = useState(
    gh ? s.username : add ? arg || "" : a?.name || "",
  );
  const [confirm, ask] = useState(tab === "remove" ? "remove" : "");
  const [provider, pick] = useState("codex");
  const cap = v.providers.find((p) => p.id === provider);
  const { status, data } = a
    ? displayData(a, s, now)
    : { status: "Authorization required" as const, data: null };
  function toggle(k: keyof Settings, title: string) {
    return (
      <label>
        {title}
        <input
          type="checkbox"
          checked={!!s[k]}
          onChange={() => void save({ [k]: !s[k] })}
        />
      </label>
    );
  }
  function choice(k: keyof Settings, title: string, list: string[]) {
    return (
      <label>
        {title}
        <select
          value={String(s[k])}
          onChange={(e) => void save({ [k]: e.target.value })}
        >
          {list.map((x) => (
            <option key={x}>{x}</option>
          ))}
        </select>
      </label>
    );
  }
  function num(k: keyof Settings, title: string, min: number, max: number) {
    return (
      <label>
        {title}
        <input
          key={String(s[k])}
          type="number"
          defaultValue={Number(s[k])}
          min={min}
          max={max}
          onBlur={(e) => {
            const n = e.target.valueAsNumber;
            if (n !== s[k])
              void save({ [k]: n }).then((ok) => {
                if (!ok) e.target.value = String(s[k]);
              });
          }}
        />
      </label>
    );
  }
  function confirmButton(id: string, text: string) {
    return (
      <button
        className="danger action"
        onClick={async () => {
          if (confirm !== id) return ask(id);
          if (await run(id, a?.id ?? null)) {
            ask("");
            if (id === "remove") update("Accounts");
          }
        }}
      >
        {confirm === id ? "Confirm · " : ""}
        {text}
      </button>
    );
  }
  const back =
    tab === "Settings" ? "" : add || tab === "detail" ? "Accounts" : "Settings";
  return (
    <section className="panel surface">
      <div className="row heading">
        <button onClick={() => update(back)} title="Back">
          <ChevronLeft />
        </button>
        <strong>
          {add ? "Add account" : tab === "detail" ? a?.name : tab}
        </strong>
        <button className="link" onClick={() => update("")}>
          Done
        </button>
      </div>
      {tab === "Settings" &&
        categories.map((c) => (
          <button key={c} className="row category" onClick={() => update(c)}>
            {c}
            <ChevronRight />
          </button>
        ))}
      {tab === "Settings" && (
        <button
          className="row category danger"
          onClick={() => void run("exit")}
        >
          Exit DevMonitor
        </button>
      )}
      {tab === "Analytics" && (
        <Suspense fallback={<p>Opening…</p>}>
          <Analytics v={v} id={arg} />
        </Suspense>
      )}
      {tab === "General" && (
        <>
          {toggle("startup", "Launch at Windows startup")}
          {toggle("minimized", "Start minimized")}
          {toggle("tray", "Close to tray")}
          {toggle("top", "Always on top")}
          {toggle("fit", "Fit height to content")}
          {choice("layout", "Dashboard width", ["Narrow", "Widget", "Wide"])}
          {num("maxHeight", "Max auto height", 180, 760)}
          {toggle("peek", "Show title on hover")}

          {choice("mode", "Layout", ["Standard", "Ultra", "Detailed"])}
        </>
      )}
      {tab === "Position" && (
        <>
          {choice("placement", "Anchor", [
            "Custom",
            "Top left",
            "Top center",
            "Top right",
            "Middle left",
            "Middle right",
            "Bottom left",
            "Bottom center",
            "Bottom right",
          ])}
          {toggle("snap", "Snap to edges")}
          {num("magnet", "Snap distance (px)", 1, 64)}
          <p>
            Choose Custom to keep a dragged position. Anchors follow the
            available work area.
          </p>
          {choice("monitor", "Monitor", ["Primary", ...v.monitors])}
          <button className="link" onClick={() => void run("resetWindow")}>
            Restore default width and position
          </button>
          {toggle("shortcut", "Ctrl + Alt + D to show and unlock")}
          <p>
            Click-through lasts until you show the widget from the tray or press
            the shortcut.
          </p>
          <button
            className="action"
            disabled={!v.shortcutReady}
            onClick={() => void run("through")}
          >
            {v.shortcutReady ? "Enable click-through" : "Shortcut unavailable"}
          </button>
        </>
      )}
      {tab === "Appearance" && (
        <>
          {choice("theme", "Theme", [
            "Dark",
            "Light",
            "System",
            "OLED",
            "Custom",
          ])}
          {choice("backdrop", "Backdrop", ["Solid", "Translucent", "Mica"])}
          <div className="card swatch">
            <div className="row">
              <b>Preview</b>
              <span className="link">Accent</span>
            </div>
            <div className="track">
              <i style={{ width: "65%", color: "var(--codex)" }} />
            </div>
          </div>
          <Opacity key={s.opacity} value={s.opacity} />
          {num("cardOpacity", "Card opacity %", 35, 100)}
          <label>
            Density
            <select
              value={
                s.tight ? "Ultra-compact" : s.dense ? "Compact" : "Comfortable"
              }
              onChange={(e) =>
                void save({
                  tight: e.target.value === "Ultra-compact",
                  dense: e.target.value !== "Comfortable",
                })
              }
            >
              {["Ultra-compact", "Compact", "Comfortable"].map((t) => (
                <option key={t}>{t}</option>
              ))}
            </select>
          </label>
          {num("font", "Text size %", 90, 125)}
          {num("radius", "Card corners (px)", 0, 16)}
          {num("bar", "Meter (px)", 2, 9)}
          {toggle("borders", "Card borders")}
          {toggle("shadow", "Window shadow")}
          {toggle("animate", "Animations")}
          {num("speed", "Meter duration (ms)", 80, 700)}
          {(["accent", "codexColor", "heatColor", "customBg"] as const).map(
            (key, i) =>
              key !== "customBg" || s.theme === "Custom" ? (
                <label key={key}>
                  {["Accent", "Codex icon", "Heatmap", "Custom base"][i]}
                  <input
                    key={s[key]}
                    type="color"
                    defaultValue={s[key]}
                    onBlur={(e) => void save({ [key]: e.target.value })}
                  />
                </label>
              ) : null,
          )}
          <p>
            Mica depends on Windows support. Custom uses a dark tint for
            contrast.
          </p>
          <button
            className="action"
            onClick={() =>
              void save({
                theme: "Dark",
                accent: "#818CF8",
                opacity: 100,
                dense: true,
                font: 100,
                radius: 8,
                animate: true,
                backdrop: "Solid",
                customBg: "#141629",
                bar: 4,
                speed: 320,
                borders: true,
                shadow: false,
                cardOpacity: 100,
                heatColor: "#4ade80",
                codexColor: "#818cf8",
                tight: false,
              })
            }
          >
            Restore appearance
          </button>
        </>
      )}
      {tab === "Accounts" && (
        <>
          <button className="action" onClick={() => update("add")}>
            + Add AI account
          </button>
          {ai.map((b, i) => (
            <div className="row" key={b.id}>
              <button
                className="truncate"
                onClick={() => update("detail/" + b.id)}
              >
                {b.name}
                {b.hidden ? " · Hidden" : ""}
              </button>
              <State status={b.status} />
              {[-1, 1].map((d) => (
                <button
                  key={d}
                  disabled={!ai[i + d] || ai[i + d].pinned !== b.pinned}
                  title={d < 0 ? "Move up" : "Move down"}
                  onClick={() =>
                    void run("order", arrange(v.accounts, b.id, ai[i + d].id))
                  }
                >
                  {d < 0 ? <ArrowUp /> : <ArrowDown />}
                </button>
              ))}
            </div>
          ))}
          <button className="category row" onClick={() => update("GitHub")}>
            GitHub · {s.username}
            <ChevronRight />
          </button>
          {v.providers
            .filter((p) => !p.method)
            .map((p) => (
              <p key={p.id}>{p.name} · Unsupported</p>
            ))}
        </>
      )}
      {add && (
        <>
          <label>
            Provider
            <select value={provider} onChange={(e) => pick(e.target.value)}>
              {v.providers
                .filter((p) => p.id !== "github")
                .map((p) => (
                  <option value={p.id} key={p.id} disabled={!p.method}>
                    {p.name}
                    {!p.method ? " · Unsupported" : ""}
                  </option>
                ))}
            </select>
          </label>
          <label>
            Nickname
            <input
              value={name}
              maxLength={30}
              onChange={(e) => rename(e.target.value)}
            />
          </label>
          <h3 className="identity">
            <ShieldCheck />
            {cap?.method}
          </h3>
          <p>{cap?.reason}</p>
          <p>
            Each profile uses a separate sign-in. Choose a different account for
            each profile. Use only an authorized account with guardian
            permission where required.
          </p>
          {provider === "codex" && v.brave && (
            <>
              <button
                className="action"
                disabled={!name.trim() || !cap?.method}
                onClick={async () => {
                  if (await run("addBrave", { provider, name: name.trim() }))
                    update("");
                }}
              >
                Sign in with Brave
              </button>
              <small>
                Open the desired Brave profile first. Check the account shown by
                OpenAI before approving.
              </small>
            </>
          )}
          <button
            className="action"
            disabled={!name.trim() || !cap?.method}
            onClick={async () => {
              if (await run("add", { provider, name: name.trim() })) update("");
            }}
          >
            Create profile using default browser
          </button>
        </>
      )}
      {tab === "Card" && a && (
        <>
          <strong>{a.name}</strong>
          <label>
            Card accent
            <input
              type="color"
              defaultValue={s.cards?.[a.id]?.accent || s.accent}
              onBlur={(e) =>
                void save({
                  cards: {
                    ...s.cards,
                    [a.id]: { ...s.cards?.[a.id], accent: e.target.value },
                  },
                })
              }
            />
          </label>
          {(["noSecondary", "noResets", "noTokens"] as const).map((k, i) => (
            <label key={k}>
              {["Secondary limits", "Reset countdowns", "Lifetime tokens"][i]}
              <input
                type="checkbox"
                checked={!s.cards?.[a.id]?.[k]}
                onChange={(e) =>
                  void save({
                    cards: {
                      ...s.cards,
                      [a.id]: { ...s.cards?.[a.id], [k]: !e.target.checked },
                    },
                  })
                }
              />
            </label>
          ))}
          <button
            className="link"
            onClick={() => void save({ cards: { ...s.cards, [a.id]: {} } })}
          >
            Reset card style
          </button>
          <button className="action" onClick={() => update("detail/" + a.id)}>
            Manage profile
          </button>
        </>
      )}
      {tab === "remove" && a && (
        <>
          <p>
            Remove {a.name}? This deletes its local history and disconnects this
            profile.
          </p>
          {confirmButton("remove", "Remove")}
          <button onClick={() => update("")}>Cancel</button>
        </>
      )}
      {(gh || (tab === "detail" && a)) && (
        <>
          <label>
            {gh ? "GitHub username" : "Nickname"}
            <input
              value={name}
              maxLength={gh ? 39 : 30}
              onChange={(e) => rename(e.target.value)}
            />
          </label>
          {name !== (gh ? s.username : a?.name) && (
            <button
              className="action"
              onClick={async () => {
                if (!gh) return void run("profile", { id: a?.id, name });
                if (a && confirm !== "retarget") return ask("retarget");
                if (await save({ username: name })) ask("");
              }}
            >
              {confirm === "retarget"
                ? "Confirm change and clear old history"
                : "Save name"}
            </button>
          )}
          <div className="row">
            <State status={status} />
            <small>{a?.last ? stamp(a.last.retrieved) : "No sync yet"}</small>
          </div>
          {a?.message && <p>{a.message}</p>}
          {a?.provider === "codex" && !a.linked && v.brave && (
            <>
              <button
                className="action"
                disabled={status === "Synchronizing"}
                onClick={() => void run("connectBrave", a.id)}
              >
                Sign in with Brave
              </button>
              <small>
                Open the desired Brave profile first.{" "}
                {a.hidden
                  ? "Clear Hidden to show this card after signing in."
                  : ""}
              </small>
            </>
          )}
          {gh && (
            <>
              {!a?.enabled && (
                <>
                  <p>
                    Use a public read-only fine-grained GitHub token in Windows
                    Credential Manager. Add a generic credential named{" "}
                    <b>DevMonitor/GitHub</b> with your GitHub login and the
                    token in the password field. Never enter your account
                    password.
                  </p>
                  <button
                    className="link"
                    onClick={() => void run("credentials")}
                  >
                    Open Windows Credential Manager ↗
                  </button>
                </>
              )}
              {toggle("privateActivity", "Include private activity details")}
              {choice("githubMode", "Dashboard", [
                "Hidden",
                "Daily",
                "Compact",
                "Detailed",
              ])}
              {toggle("showActivity", "Show public activity in Detailed")}
              {toggle("heatmap", "Show contribution calendar")}
              {num("weeks", "Calendar weeks", 12, 53)}
              <small>
                UTC dates · Monday start · streaks within the returned year.
                GitHub may include private totals.
              </small>
            </>
          )}
          {a &&
            !gh &&
            (["hidden", "pinned", "collapsed"] as const).map((k) => (
              <label key={k} className="capitalize">
                {k}
                <input
                  type="checkbox"
                  checked={a[k]}
                  onChange={() => void run("profile", { id: a.id, [k]: !a[k] })}
                />
              </label>
            ))}
          <div className="row wrap">
            <button
              disabled={
                status === "Synchronizing" || (gh && name !== s.username)
              }
              className="action"
              onClick={() => void run("connect", gh ? "github" : a?.id)}
            >
              {a?.enabled ? "Reconnect" : "Connect"}
            </button>
            {a?.enabled && (
              <>
                <button
                  className="link"
                  onClick={() => void run("refresh", a.id)}
                >
                  <RefreshCw />
                  Refresh
                </button>
                {confirmButton("disconnect", "Disconnect")}
              </>
            )}
            {a && !gh && confirmButton("remove", "Remove")}
          </div>
          {confirm && confirm !== "retarget" && (
            <p>
              {confirm === "remove"
                ? "Removes the profile and local history."
                : "Disconnect clears the app credential and pauses refresh."}
            </p>
          )}
          {data && (
            <>
              <small>
                {data.source} · {data.quality} · {status}
              </small>
              {gh && <Heatmap weeks={s.weeks} days={data.days} />}
              {data.metrics.map((m, i) => (
                <div key={i}>
                  <div className="row">
                    <span>
                      {m.bucket} {m.period} {m.kind}
                    </span>
                    <b>
                      {m.value.toLocaleString()} {m.unit}
                    </b>
                  </div>
                  {m.reset != null && <small>Resets {stamp(m.reset)}</small>}
                </div>
              ))}
              {data.activity.map((item, i) => (
                <div className="row" key={i}>
                  <span>
                    {item.repo} · {item.action}
                  </span>
                  <small>{item.date}</small>
                </div>
              ))}
            </>
          )}
          {a && !gh && (
            <button
              className="action"
              onClick={() => update("Analytics/" + a.id)}
            >
              View analytics
            </button>
          )}
          {a && !gh && s.cache && <History a={a} v={v} />}
        </>
      )}
      {tab === "Synchronization" && (
        <>
          {toggle("auto", "Auto-sync")}
          {num("interval", "Default seconds", 60, 86400)}
          {v.providers
            .filter((p) => p.method)
            .map((p) => (
              <label key={p.id}>
                {p.name} · min {p.minimum}s
                <input
                  type="number"
                  placeholder="Auto"
                  defaultValue={s.overrides[p.id]}
                  min={p.minimum}
                  max={86400}
                  onBlur={(e) =>
                    void save({
                      overrides: {
                        ...s.overrides,
                        [p.id]: e.target.value
                          ? Number(e.target.value)
                          : undefined,
                      },
                    })
                  }
                />
              </label>
            ))}
          {toggle("pauseOffline", "Pause when offline")}
          {toggle("cache", "Display cached readings")}
          {num("retention", "History days", 1, 365)}
          <button className="action" onClick={() => void run("refresh")}>
            Refresh all
          </button>
        </>
      )}
      {tab === "Notifications" && (
        <>
          {toggle("notifications", "Allow selected alerts")}
          <p>
            Off until you select events. Thresholds use verified allowances.
          </p>
          {num("cooldown", "Cooldown (min)", 1, 1440)}
          {toggle("quiet", "Quiet hours · local")}
          {s.quiet && (
            <>
              {num("quietStart", "From hour", 0, 23)}
              {num("quietEnd", "Until hour", 0, 23)}
            </>
          )}
          {num("low", "Low below %", s.critical + 1, 100)}
          {num("critical", "Critical below %", 1, s.low - 1)}
          {[
            "Low",
            "Critical",
            "Reset",
            "Authorization",
            "Failure",
            "Restored",
          ].map((k) => (
            <label key={k}>
              {k}
              <input
                type="checkbox"
                checked={s.alerts.includes(k)}
                onChange={() =>
                  void save({
                    alerts: s.alerts.includes(k)
                      ? s.alerts.filter((x) => x !== k)
                      : [...s.alerts, k],
                  })
                }
              />
            </label>
          ))}
          <NoticeList v={v} />
        </>
      )}
      {tab === "About" && (
        <>
          <b>DevMonitor {v.version} · Windows x64</b>
          <p>
            Unsigned preview · Install updates manually after verifying their
            checksums.
          </p>
          {toggle("checkReleases", "Check GitHub at launch (daily)")}
          <div className="row wrap">
            <button
              className="action"
              onClick={() => void run("checkReleases")}
            >
              Check now
            </button>
            <button className="link" onClick={() => void run("releases")}>
              Releases ↗
            </button>
          </div>
          <p>{v.location}</p>
          {v.providers.map((p) => (
            <p key={p.id}>
              <b>{p.name}</b> · {p.reason}
            </p>
          ))}
          <p>
            Data stays on this device. Exports include numeric history only.
            Restoring a backup replaces history and preferences. Removed
            accounts stay removed.
          </p>
          <div className="row wrap">
            <button className="action" onClick={() => void run("export")}>
              Export JSON
            </button>
            <button className="action" onClick={() => void run("backup")}>
              Backup
            </button>
            {confirmButton("restore", "Restore")}
          </div>
          <button className="link" onClick={() => void run("docs")}>
            User guide ↗
          </button>
        </>
      )}
    </section>
  );
}
