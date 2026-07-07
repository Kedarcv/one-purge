import { create } from "zustand";
import { listen } from "@tauri-apps/api/event";
import type { SystemSnapshot } from "../types";
import * as api from "../api";

const MAX_HISTORY = 120; // 2 minutes of 1s ticks

interface MonitorState {
  snapshot: SystemSnapshot | null;
  history: SystemSnapshot[];
  isListening: boolean;
  startListening: () => Promise<void>;
  fetchSnapshot: () => Promise<void>;
}

export const useMonitorStore = create<MonitorState>((set, get) => ({
  snapshot: null,
  history: [],
  isListening: false,

  async startListening() {
    if (get().isListening) return;
    set({ isListening: true });

    await listen<SystemSnapshot>("system://tick", (event) => {
      const snapshot = event.payload;
      set((state) => {
        const history = [...state.history, snapshot].slice(-MAX_HISTORY);
        return { snapshot, history };
      });
    });
  },

  async fetchSnapshot() {
    const snapshot = await api.getSystemSnapshot();
    set((state) => {
      const history = [...state.history, snapshot].slice(-MAX_HISTORY);
      return { snapshot, history };
    });
  },
}));
