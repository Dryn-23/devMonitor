import { useState, useEffect, useRef } from "react";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";

import {
  Activity,
  Settings,
  Pin,
  Minus,
  X,
  Plus,
  RefreshCw,
} from "lucide-react";
import { Dashboard } from "./Dashboard";
import { lazy, Suspense } from "react";
const Panel = lazy(() => import("./Panel").then((m) => ({ default: m.Panel })));
import { trackActivity } from "./activity";
import { useApp } from "./store";
import { nowSec, nextTick, type Account } from "./model";
export default function App() {
  const { view: v, panel, notice, run, save, load, update, sync } = useApp();
  const [now, tick] = useState(nowSec);
  const inside = useRef<HTMLDivElement>(null);
  const drag = useRef<{
    id: number;
    x: number;
    y: number;
    frame: number;
  } | null>(null);
  function move(e: React.PointerEvent<HTMLElement>, final = false) {
    const d = drag.current;
    if (!d || d.id !== e.pointerId) return;
    if (final) drag.current = null;
    cancelAnimationFrame(d.frame);
    const send = () => void invoke("drag_widget", { x: d.x, y: d.y });
    if (final) send();
    else d.frame = requestAnimationFrame(send);
  }
  const s = v?.settings;
  const checked = useRef(false);
  useEffect(() => {
    if (!s?.checkReleases || checked.current) return;
    checked.current = true;
    const now = Date.now();
    try {
      if (now - Number(localStorage.getItem("releaseCheck")) < 86400000) return;
      localStorage.setItem("releaseCheck", String(now));
    } catch {
      return;
    }
    void run("checkReleases");
  }, [run, s?.checkReleases]);
  useEffect(
    () =>
      trackActivity((idle) => {
        void invoke("webview_idle", { idle });
      }),
    [],
  );
  useEffect(() => {
    let cancelled = false;
    const events = [
      listen("changed", () => {
        if (!document.hidden) void load();
      }),
      listen<string[]>("sync-start", (e) => {
        if (!document.hidden) sync(e.payload);
      }),
      listen<Account>("sync-done", (e) => {
        if (!document.hidden) sync(e.payload);
      }),
      listen("settings", () => update("Settings")),
    ];
    void Promise.all(events).then(() => {
      if (!cancelled && !document.hidden) void load();
    });
    function key(e: KeyboardEvent) {
      if (e.key === "Escape") update("");
    }
    window.addEventListener("keydown", key);
    return () => {
      cancelled = true;
      window.removeEventListener("keydown", key);
      events.forEach((e) => void e.then((off) => off()));
    };
  }, [load, update, sync]);
  useEffect(() => {
    if (!v) {
      const onShow = () => {
        if (!document.hidden) void load();
      };
      document.addEventListener("visibilitychange", onShow);
      return () => document.removeEventListener("visibilitychange", onShow);
    }
    let timer: ReturnType<typeof setTimeout>;
    function schedule() {
      clearTimeout(timer);
      if (document.hidden || !v) return;
      const at = nowSec();
      tick(at);
      timer = setTimeout(
        schedule,
        (at + nextTick(v, at)) * 1000 - Date.now() + 20,
      );
    }
    function visible() {
      schedule();
      if (!document.hidden) void load();
    }
    schedule();
    document.addEventListener("visibilitychange", visible);
    return () => {
      clearTimeout(timer);
      document.removeEventListener("visibilitychange", visible);
    };
  }, [v, load]);
  useEffect(() => {
    if (
      !inside.current ||
      !s?.animate ||
      window.matchMedia("(prefers-reduced-motion: reduce)").matches
    )
      return;
    const transition = inside.current.animate(
      [{ opacity: 0.55 }, { opacity: 1 }],
      { duration: Math.min(s.speed ?? 130, 160) },
    );
    return () => {
      transition.cancel();
    };
  }, [panel, s?.animate, s?.speed]);
  useEffect(() => {
    if (!s?.fit || !inside.current || typeof ResizeObserver === "undefined")
      return;
    let timer: ReturnType<typeof setTimeout>;
    const ob = new ResizeObserver(() => {
      clearTimeout(timer);
      timer = setTimeout(() => {
        if (inside.current)
          void invoke("fit", {
            height: Math.min(
              s?.maxHeight ?? 760,
              Math.ceil(inside.current.getBoundingClientRect().height) +
                (inside.current.closest("main")?.querySelector("header")
                  ?.clientHeight ?? 28) +
                (inside.current.closest("main")?.querySelector("footer")
                  ?.clientHeight ?? 30) +
                5,
            ),
          });
      }, 100);
    });
    ob.observe(inside.current);
    return () => {
      clearTimeout(timer);
      ob.disconnect();
    };
  }, [s?.fit, s?.maxHeight, s?.mode, panel]);
  if (!v || !s) return <p role="status">{notice || "Opening DevMonitor…"}</p>;
  const busy = v.accounts.some((a) => a.status === "Synchronizing");
  return (
    <main
      data-theme={s.theme}
      data-backdrop={s.backdrop}
      data-tight={s.tight}
      data-borders={s.borders}
      data-layout={s.layout}
      data-peek={s.peek && !panel}
      data-dense={s.dense}
      data-mode={panel ? "Panel" : s.mode}
      data-static={!s.animate}
      style={
        {
          "--accent": s.accent,
          "--speed": s.speed + "ms",
          "--thickness": s.bar + "px",
          "--custom": s.customBg,
          "--heat": s.heatColor,
          "--codex": s.codexColor,
          "--card-fill": s.cardOpacity + "%",
          "--radius": s.radius + "px",
          fontSize: (11.7 * s.font) / 100,
        } as React.CSSProperties
      }
    >
      <header
        onPointerDown={(e) => {
          if (
            e.button !== 0 ||
            !e.isPrimary ||
            (e.target as Element).closest("button")
          )
            return;
          e.currentTarget.setPointerCapture(e.pointerId);
          drag.current = {
            id: e.pointerId,
            x: e.clientX,
            y: e.clientY,
            frame: 0,
          };
        }}
        onPointerMove={(e) => move(e)}
        onPointerUp={(e) => move(e, true)}
        onLostPointerCapture={() => {
          if (drag.current) cancelAnimationFrame(drag.current.frame);
          drag.current = null;
        }}
      >
        <Activity className="logo" />
        <strong>{v.isolated ? "Isolated preview" : "DevMonitor"}</strong>
        {!panel && s.mode === "Ultra" && (
          <button
            className="ultra-exit"
            title="Switch layout"
            onClick={() => void save({ mode: "Detailed" })}
          >
            Ultra
          </button>
        )}
        <span className="grow h-full" />
        <button
          title="Always on top"
          aria-pressed={s.top}
          onClick={() => void save({ top: !s.top })}
        >
          <Pin />
        </button>
        <button
          title="Settings"
          aria-pressed={!!panel}
          onClick={() => update(panel ? "" : "Settings")}
        >
          <Settings />
        </button>
        <button title="Minimize to tray" onClick={() => void run("hide")}>
          <Minus />
        </button>
        <button
          title={s.tray ? "Close to tray" : "Exit"}
          className="close"
          onClick={() => void run("close")}
        >
          <X />
        </button>
      </header>
      <div className="scroll" key={panel}>
        <div ref={inside} className="inside">
          {panel ? (
            <Suspense fallback={<small role="status">Opening…</small>}>
              <Panel v={v} now={now} />
            </Suspense>
          ) : (
            <Dashboard v={v} now={now} />
          )}
        </div>
      </div>
      {v.through && (
        <div role="status" className="toast">
          Click-through · Ctrl + Alt + D to unlock
        </div>
      )}
      {notice && !v.through && (
        <button role="status" className="toast" onClick={() => update(panel)}>
          {notice}
        </button>
      )}
      <footer>
        <button
          className={busy ? "busy" : ""}
          title="Refresh all"
          onClick={() => void run("refresh")}
        >
          <RefreshCw />
        </button>
        <button
          title="Toggle synchronization"
          onClick={() => void save({ auto: !s.auto })}
        >
          {busy ? "Syncing…" : s.auto ? "Auto-sync" : "Sync paused"}
          <i className={"dot " + (s.auto ? "success" : "")} />
        </button>
        <span className="grow" />
        <button className="link" onClick={() => update("add")}>
          <Plus />
          Account
        </button>
      </footer>
    </main>
  );
}
