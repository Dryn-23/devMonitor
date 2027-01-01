import { it, expect, vi } from "vitest";
import { trackActivity } from "../src/activity";
it("requests low memory once while passive and restores normal on input", () => {
  vi.useFakeTimers();
  const hint = vi.fn();
  const dispose = trackActivity(hint);
  try {
    vi.advanceTimersByTime(24999);
    expect(hint).not.toHaveBeenCalled();
    vi.advanceTimersByTime(60000);
    expect(hint.mock.calls).toEqual([[true]]);
    window.dispatchEvent(new Event("pointerdown"));
    expect(hint.mock.calls).toEqual([[true], [false]]);
    window.dispatchEvent(new Event("blur"));
    window.dispatchEvent(new Event("blur"));
    expect(hint.mock.calls).toEqual([[true], [false], [true]]);
  } finally {
    dispose();
    vi.useRealTimers();
  }
  window.dispatchEvent(new Event("focus"));
  expect(hint).toHaveBeenCalledTimes(3);
});
