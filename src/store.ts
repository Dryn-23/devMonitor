import { create } from "zustand";
import { invoke } from "@tauri-apps/api/core";
import type { View, Settings } from "./model";
interface Store {
  view?: View;
  panel: string;
  notice: string;
  update: (panel: string) => void;
  load: () => Promise<void>;
  run: (action: string, payload?: unknown) => Promise<boolean>;
  save: (patch: Partial<Settings>) => Promise<boolean>;
}
let serial = 0;
let timer: ReturnType<typeof setTimeout>;
export const useApp = create<Store>((set, get) => ({
  panel: "",
  notice: "",
  update: (panel) => set({ panel, notice: "" }),
  load: async () => {
    const n = ++serial;
    try {
      const view = await invoke<View>("read_view");
      if (n === serial) set({ view });
    } catch {
      set({ notice: "Could not open local data. Restart DevMonitor." });
    }
  },
  run: async (action, payload = null) => {
    try {
      const message = await invoke<string>("perform", { action, payload });
      await get().load();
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
