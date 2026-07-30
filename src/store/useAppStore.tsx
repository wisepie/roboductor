import { create } from "zustand";

interface AppState {
  activeTab: string;
  setTab: (tab: string) => void;
  appMode: "Automatic" | "Manual";
  setAppMode: (mode: "Automatic" | "Manual") => void;
}

export const useAppStore = create<AppState>((set) => ({
  activeTab: "auto",
  setTab: (tab) => set({ activeTab: tab }),
  appMode: "Automatic",
  setAppMode: (mode) => set({ appMode: mode }),
}));
