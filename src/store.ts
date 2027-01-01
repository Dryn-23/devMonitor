import { create } from "zustand";
import { invoke } from "@tauri-apps/api/core";
import { syncPatch, type View, type Settings, type Account } from "./model";
interface Store {
  view?: View;
  panel: string;
  notice: string;
  update: (panel: string) => void;
  load: () => Promise<void>;
  sync: (change: Account | string[]) => void;
  run: (action: string, payload?: unknown) => Promise<boolean>;
  save: (patch: Partial<Settings>) => Promise<boolean>;
}
let loading = false;
let dirty = false;
let timer: ReturnType<typeof setTimeout>;
export const useApp = create<Store>((set, get) => ({
  panel: "",
  notice: "",
  update: (panel) => set({ panel, notice: "" }),
  sync: (change) => {
    const view = get().view;
    if (loading) {
      dirty = true;
      return;
    }
    if (
      !view ||
      (!Array.isArray(change) && !view.accounts.some((a) => a.id === change.id))
    ) {
      void get().load();
      return;
    }
    set({ view: syncPatch(view, change) });
  },
  load: async () => {
    if (loading) {
      dirty = true;
      return;
    }
    loading = true;
    try {
      do {
        dirty = false;
        const view = await invoke<View>("read_view");
        if (!dirty) set({ view });
      } while (dirty);
    } catch {
      set({ notice: "Could not open local data. Restart DevMonitor." });
    } finally {
      loading = false;
    }
  },
  run: async (action, payload = null) => {
    try {
      const message = await invoke<string>("perform", { action, payload });
      // Native notifications are authoritative, including tray commands.
      if (message) {
        set({ notice: message });
        clearTimeout(timer);
        timer = setTimeout(() => set({ notice: "" }), 6000);
      }
      return true;
    } catch (e) {
      set({
        notice: typeof e === "string" ? e : "Operation failed. Please retry.",
      });
      await get().load();
      return false;
    }
  },
  save: (patch) => get().run("settings", patch),
}));
