import { useState, useEffect, useRef } from "react";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { MotionConfig, motion } from "motion/react";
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
import { Panel } from "./Panel";
import { useApp } from "./store";
import { nowSec } from "./model";
export default function App() {
  const { view: v, panel, notice, run, save, load, update } = useApp();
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
  useEffect(() => {
    const events = [
      listen("changed", () => void load()),
      listen("settings", () => update("Settings")),
    ];
    void load();
    const timer = setInterval(() => {
      if (!document.hidden) tick(nowSec());
    }, 15000);
    function key(e: KeyboardEvent) {
      if (e.key === "Escape") update("");
    }
    window.addEventListener("keydown", key);
    return () => {
      clearInterval(timer);
      window.removeEventListener("keydown", key);
      events.forEach((e) => void e.then((off) => off()));
    };
  }, [load, update]);
  useEffect(() => {
    if (!s?.fit || !inside.current || typeof ResizeObserver === "undefined")
      return;
    let timer: ReturnType<typeof setTimeout>;
    const ob = new ResizeObserver(() => {
      clearTimeout(timer);
      timer = setTimeout(() => {
        if (inside.current)
          void invoke("fit", {
            height:
              Math.ceil(inside.current.getBoundingClientRect().height) + 65,
          });
      }, 100);
    });
    ob.observe(inside.current);
    return () => {
      clearTimeout(timer);
      ob.disconnect();
    };
  }, [s?.fit, panel]);
  if (!v || !s) return <p role="status">{notice || "Opening DevMonitor…"}</p>;
  const busy = v.accounts.some((a) => a.status === "Synchronizing");
  return (
    <MotionConfig
      reducedMotion={s.animate ? "user" : "always"}
      transition={{ duration: s.animate ? 0.16 : 0 }}
    >
      <main
        data-theme={s.theme}
        data-dense={s.dense}
        data-static={!s.animate}
        style={
          {
            "--accent": s.accent,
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
          <strong>DevMonitor</strong>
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
          <motion.div
            ref={inside}
            className="inside"
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
          >
            {panel ? <Panel v={v} now={now} /> : <Dashboard v={v} now={now} />}
          </motion.div>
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
    </MotionConfig>
  );
}
