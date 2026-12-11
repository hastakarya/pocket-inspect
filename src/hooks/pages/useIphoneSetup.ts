import { invoke } from '@tauri-apps/api/core'
import { computed, onMounted, onUnmounted, ref, type ComputedRef, type Ref } from 'vue'

import type { TMacApp } from '../../types/iphone'
import type { TPhoneStatus } from '../../types/phone'
import { openMacApp } from '../../utils/platform'

interface IUseIphoneSetup {
  status: Ref<TPhoneStatus>
  statusText: ComputedRef<string>
  openApp: (app: TMacApp) => Promise<void>
}

const STATUS_TEXT: Record<TPhoneStatus, string> = {
  none: 'Waiting for an iPhone on a cable…',
  untrusted: 'iPhone found. Tap Trust on it.',
  trusted: 'iPhone found',
}
const CHECK_EVERY_MS = 2000

const useIphoneSetup = (): IUseIphoneSetup => {
  const status = ref<TPhoneStatus>('none')
  const checkError = ref<string>('')
  const openError = ref<string>('')
  let timer: number | undefined

  const statusText = computed<string>(
    () => openError.value || checkError.value || STATUS_TEXT[status.value],
  )

  const check = async (): Promise<void> => {
    try {
      status.value = await invoke<TPhoneStatus>('iphone_status')
      checkError.value = ''
    } catch (err) {
      checkError.value = String(err)
    }
  }

  const openApp = async (app: TMacApp): Promise<void> => {
    try {
      await openMacApp(app)
      openError.value = ''
    } catch (err) {
      openError.value = String(err)
    }
  }

  // Polled, because macOS sends no event that the web view could listen to
  onMounted(() => {
    check()
    timer = window.setInterval(check, CHECK_EVERY_MS)
  })
  onUnmounted(() => window.clearInterval(timer))

  return { status, statusText, openApp }
}

export default useIphoneSetup
