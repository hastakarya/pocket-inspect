import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'

export type TTheme =
  | 'System' | 'Light' | 'Dark' | 'Forest' | 'Neon Lime' | 'Neon Purple' | 'Cyber Yellow'

export const THEMES: TTheme[] = [
  'System', 'Light', 'Dark', 'Forest', 'Neon Lime', 'Neon Purple', 'Cyber Yellow',
]
const LIGHT_THEMES: TTheme[] = ['Light', 'Forest']
const STORAGE_KEY = 'theme'
const systemDark = window.matchMedia('(prefers-color-scheme: dark)')

export const savedTheme = (): TTheme => {
  const stored = localStorage.getItem(STORAGE_KEY)
  return THEMES.find((theme) => theme === stored) ?? 'System'
}

const applyTheme = (): void => {
  const theme = savedTheme()
  const isSystem = theme === 'System'
  document.documentElement.dataset.theme = isSystem
    ? (systemDark.matches ? 'Dark' : 'Light')
    : theme
  if (!isTauri()) return
  // The native title bar matches too; null hands it back to the OS for System
  const titleBar = isSystem ? null : LIGHT_THEMES.includes(theme) ? 'light' : 'dark'
  getCurrentWindow().setTheme(titleBar).catch(() => {})
}

export const saveTheme = (theme: TTheme): void => {
  localStorage.setItem(STORAGE_KEY, theme)
  applyTheme()
}

// Settings and the main window share localStorage, so a change in one reaches the other
export const followTheme = (): void => {
  applyTheme()
  window.addEventListener('storage', (event) => {
    if (event.key === STORAGE_KEY) applyTheme()
  })
  systemDark.addEventListener('change', applyTheme)
}
