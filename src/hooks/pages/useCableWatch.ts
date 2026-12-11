import { invoke } from '@tauri-apps/api/core'
import { onMounted, onUnmounted } from 'vue'

import type { IDevice } from '../../types/device'
import { isUsable } from '../../utils/device'

const CHECK_EVERY_MS = 2000

/**
 * Watches for a phone plugged in by USB while a pair screen is open. Only a change counts, so a
 * phone that was already connected (Pair another device) or already waiting for Allow (back from
 * the USB screen) doesn't move the user away again.
 */
const useCableWatch = (onConnected: () => void, onUnauthorized: () => void): void => {
  // adb's state per serial at the last check; unset until the first check succeeds
  let seen: Map<string, string> | undefined
  let timer: number | undefined

  const check = async (): Promise<void> => {
    let devices: IDevice[]
    try {
      devices = await invoke<IDevice[]>('list_devices')
    } catch {
      return
    }
    const cabled = devices.filter((device) => !device.wireless)
    const changed = seen ? cabled.filter((device) => seen?.get(device.serial) !== device.state) : []
    seen = new Map(cabled.map((device) => [device.serial, device.state]))
    if (changed.some(isUsable)) {
      onConnected()
    } else if (changed.some((device) => device.state === 'unauthorized')) {
      onUnauthorized()
    }
  }

  onMounted(() => {
    check()
    timer = window.setInterval(check, CHECK_EVERY_MS)
  })
  onUnmounted(() => window.clearInterval(timer))
}

export default useCableWatch
