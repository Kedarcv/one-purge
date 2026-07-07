import { create } from "zustand";
import type { ProcessInfo, MemoryDataPoint } from "../types";
import * as api from "../api";

interface RamState {
  processes: ProcessInfo[];
  sortBy: "cpu" | "memory" | "name" | "pid";
  memoryHistory: MemoryDataPoint[];
  isLoadingProcesses: boolean;
  isPurging: boolean;
  fetchProcesses: () => Promise<void>;
  setSortBy: (sort: "cpu" | "memory" | "name" | "pid") => void;
  killProcess: (pid: number) => Promise<void>;
  fetchMemoryHistory: (hours?: number) => Promise<void>;
  purgeMemory: () => Promise<string>;
}

export const useRamStore = create<RamState>((set, get) => ({
  processes: [],
  sortBy: "cpu",
  memoryHistory: [],
  isLoadingProcesses: false,
  isPurging: false,

  async fetchProcesses() {
    set({ isLoadingProcesses: true });
    try {
      const processes = await api.getProcessList(get().sortBy, 50);
      set({ processes });
    } finally {
      set({ isLoadingProcesses: false });
    }
  },

  setSortBy(sort) {
    set({ sortBy: sort });
    get().fetchProcesses();
  },

  async killProcess(pid: number) {
    await api.killProcess(pid);
    // Refresh after kill
    await get().fetchProcesses();
  },

  async fetchMemoryHistory(hours = 1) {
    const memoryHistory = await api.getMemoryHistory(hours);
    set({ memoryHistory });
  },

  async purgeMemory() {
    set({ isPurging: true });
    try {
      return await api.purgeInactiveMemory();
    } finally {
      set({ isPurging: false });
    }
  },
}));
