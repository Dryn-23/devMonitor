// WebView2's best-effort memory hint does not suspend the page or monitoring.
// Avoid a timer for every mouse move. Start a single quiet period per interaction.
export function trackActivity(setIdle: (idle: boolean) => void) {
  let timer: ReturnType<typeof setTimeout>;
  let idle = false;
  function pause() {
    clearTimeout(timer);
    if (!idle) setIdle(true);
    idle = true;
  }
  function active() {
    if (document.hidden) return;
    if (idle) setIdle(false);
    idle = false;
    clearTimeout(timer);
    timer = setTimeout(pause, 25000);
  }
  function visibility() {
    if (document.hidden) pause();
    else active();
  }
  const events = ["focus", "pointerdown", "pointerup", "keydown", "wheel"];
  for (const event of events)
    window.addEventListener(event, active, { passive: true });
  window.addEventListener("blur", pause);
  document.addEventListener("visibilitychange", visibility);
  visibility();
  return () => {
    clearTimeout(timer);
    for (const event of events) window.removeEventListener(event, active);
    window.removeEventListener("blur", pause);
    document.removeEventListener("visibilitychange", visibility);
  };
}
