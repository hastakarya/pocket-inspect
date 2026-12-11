import { invoke } from '@tauri-apps/api/core'

import type { TMacApp } from '../types/iphone'

export const isMac = navigator.userAgent.includes('Mac')

export const isWindows = navigator.userAgent.includes('Windows')

export const openMacApp = (app: TMacApp): Promise<void> => invoke('open_mac_app', { app })
