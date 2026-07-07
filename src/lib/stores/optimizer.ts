import { create } from "zustand";
import type { StartupItem, LaunchAgent, MaintenanceResult } from "../types";
import * as api from "../api";

interface OptimizerState {
  startupItems: StartupItem[];
  launchAgents: LaunchAgent[];
  maintenanceResults: MaintenanceResult[];
  isLoadingStartup: boolean;
  isLoadingAgents: boolean;
  isRunningMaintenance: boolean;
  fetchStartupItems: () => Promise<void>;
  fetchLaunchAgents: () => Promise<void>;
  runMaintenance: (scripts: string[]) => Promise<void>;
  flushDns: () => Promise<string>;
}

export const useOptimizerStore = create<OptimizerState>((set) => ({
  startupItems: [],
  launchAgents: [],
  maintenanceResults: [],
  isLoadingStartup: false,
  isLoadingAgents: false,
  isRunningMaintenance: false,

  async fetchStartupItems() {
    set({ isLoadingStartup: true });
    try {
      const startupItems = await api.getStartupItems();
      set({ startupItems });
    } finally {
      set({ isLoadingStartup: false });
    }
  },

  async fetchLaunchAgents() {
    set({ isLoadingAgents: true });
    try {
      const launchAgents = await api.getLaunchAgents();
      set({ launchAgents });
    } finally {
      set({ isLoadingAgents: false });
    }
  },

  async runMaintenance(scripts: string[]) {
    set({ isRunningMaintenance: true });
    try {
      const maintenanceResults = await api.runMaintenance(scripts);
      set({ maintenanceResults });
    } finally {
      set({ isRunningMaintenance: false });
    }
  },

  async flushDns() {
    return api.flushDnsCache();
  },
}));
