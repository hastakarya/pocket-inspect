import { invoke } from '@tauri-apps/api/core'
import { computed, onMounted, onUnmounted, ref, type ComputedRef, type Ref } from 'vue'

import type { IDevice } from '../../types/device'
import type { TIphoneStatus } from '../../types/iphone'
import { isUsable } from '../../utils/device'

interface IUseUsbSetup {
  status: Ref<TIphoneStatus>
  statusText: ComputedRef<string>
}

// adb reports a phone that hasn't tapped Allow as `unauthorized`, without its model name
const STATUS_TEXT: Record<TIphoneStatus, string> = {
  none: 'Waiting for a phone on a cable…',
  untrusted: 'Phone found. Tap Allow on it.',
  trusted: 'Phone found',
}
const CHECK_EVERY_MS = 2000

const useUsbSetup = (onConnected: () => void): IUseUsbSetup => {
  const status = ref<TIphoneStatus>('none')
  const checkError = ref<string>('')
  let timer: number | undefined

  const statusText = computed<string>(() => checkError.value || STATUS_TEXT[status.value])

  const check = async (): Promise<void> => {
    try {
      const devices = await invoke<IDevice[]>('list_devices')
      const cabled = devices.filter((device) => !device.wireless)
      checkError.value = ''
      if (cabled.some(isUsable)) {
        status.value = 'trusted'
        onConnected()
        return
      }
      const waiting = cabled.some((device) => device.state === 'unauthorized')
      status.value = waiting ? 'untrusted' : 'none'
    } catch (err) {
      checkError.value = String(err)
    }
  }

  onMounted(() => {
    check()
    timer = window.setInterval(check, CHECK_EVERY_MS)
  })
  onUnmounted(() => window.clearInterval(timer))

  return { status, statusText }
}

export default useUsbSetup
