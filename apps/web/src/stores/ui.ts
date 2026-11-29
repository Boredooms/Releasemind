import { create } from 'zustand'
import { persist } from 'zustand/middleware'

interface UiState {
  activeOrgId: string | null
  sidebarCollapsed: boolean
  setActiveOrg: (id: string | null) => void
  toggleSidebar: () => void
}

export const useUi = create<UiState>()(
  persist(
    (set) => ({
      activeOrgId: null,
      sidebarCollapsed: false,
      setActiveOrg: (id) => set({ activeOrgId: id }),
      toggleSidebar: () => set((s) => ({ sidebarCollapsed: !s.sidebarCollapsed })),
    }),
    { name: 'rm-ui' },
  ),
)