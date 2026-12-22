// Android: the sidebar is an off-canvas drawer instead of a permanent column.
import { create } from "zustand";

interface DrawerState {
  open: boolean;
  set: (open: boolean) => void;
  toggle: () => void;
}

export const useDrawer = create<DrawerState>((set) => ({
  open: false,
  set: (open) => set({ open }),
  toggle: () => set((s) => ({ open: !s.open })),
}));
