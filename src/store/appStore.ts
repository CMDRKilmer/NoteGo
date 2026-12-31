import { create } from "zustand";

export type BootStatus = "booting" | "ready" | "error";

interface AppState {
  status: BootStatus;
  coreVersion: string | null;
  setReady: (coreVersion: string) => void;
  setError: () => void;
  reset: () => void;
}

const initialState = {
  status: "booting" as const,
  coreVersion: null,
};

export const useAppStore = create<AppState>((set) => ({
  ...initialState,
  setReady: (coreVersion) => set({ status: "ready", coreVersion }),
  setError: () => set({ status: "error" }),
  reset: () => set(initialState),
}));
