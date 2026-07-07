import { create } from "zustand";
import { listen } from "@tauri-apps/api/event";
import type { ChatMessage, AiConnectionStatus } from "../types";
import * as api from "../api";

interface AiState {
  messages: ChatMessage[];
  isLoading: boolean;
  connectionStatus: AiConnectionStatus | null;
  analysisResult: string | null;
  isAnalyzing: boolean;
  insights: string[];
  sendMessage: (message: string) => Promise<void>;
  checkConnection: () => Promise<void>;
  analyzeSystem: () => Promise<void>;
  setApiKey: (key: string) => Promise<void>;
  clearChat: () => void;
  startListeningForInsights: () => Promise<void>;
}

// Listen for background agent insights pushed from Rust
let insightsListenerStarted = false;

export const useAiStore = create<AiState>((set, get) => ({
  messages: [],
  isLoading: false,
  connectionStatus: null,
  analysisResult: null,
  isAnalyzing: false,
  insights: [],

  async sendMessage(message: string) {
    const userMsg: ChatMessage = { role: "user", content: message };
    set((state) => ({
      messages: [...state.messages, userMsg],
      isLoading: true,
    }));

    try {
      const history = get().messages.filter((m) => m.role !== "system");
      const response = await api.aiChat(message, history.slice(-20)); // Keep last 20 messages for context
      const assistantMsg: ChatMessage = {
        role: "assistant",
        content: response,
      };
      set((state) => ({
        messages: [...state.messages, assistantMsg],
      }));
    } catch (err) {
      const errorMsg: ChatMessage = {
        role: "assistant",
        content: `Error: ${err instanceof Error ? err.message : String(err)}`,
      };
      set((state) => ({
        messages: [...state.messages, errorMsg],
      }));
    } finally {
      set({ isLoading: false });
    }
  },

  async checkConnection() {
    const connectionStatus = await api.aiCheckConnection();
    set({ connectionStatus });
  },

  async analyzeSystem() {
    set({ isAnalyzing: true, analysisResult: null });
    try {
      const analysisResult = await api.aiAnalyzeSystem();
      set({ analysisResult });
    } catch (err) {
      set({
        analysisResult: `Error: ${err instanceof Error ? err.message : String(err)}`,
      });
    } finally {
      set({ isAnalyzing: false });
    }
  },

  async setApiKey(key: string) {
    await api.aiSetApiKey(key);
    await get().checkConnection();
  },

  clearChat() {
    set({ messages: [], insights: [] });
  },

  async startListeningForInsights() {
    if (insightsListenerStarted) return;
    insightsListenerStarted = true;

    await listen<string>("agent://insight", (event) => {
      const insight = event.payload;
      if (insight && insight !== "OK") {
        set((state) => ({
          insights: [...state.insights.slice(-9), insight], // Keep last 10
        }));
      }
    });
  },
}));
