import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { computed, onMounted, onUnmounted, ref, type ComputedRef, type Ref } from 'vue'

import type { IDevice, IMirrorStopped } from '../../types/device'

const INSPECT_HINT = 'Inspect opens DevTools for that page in Chrome on this computer.'
const MIRROR_HINT =
  'The phone’s screen is open in its own window. Click and type there to use the phone.'

interface IUseScreenMirror {
  isMirroring: ComputedRef<boolean>
  mirrorError: Ref<string>
  hint: ComputedRef<string>
  toggleMirror: () => Promise<void>
  stopMirror: (serial: string) => Promise<void>
}

const useScreenMirror = (selected: () => IDevice | undefined): IUseScreenMirror => {
  const mirrored = ref<string[]>([])
  const mirrorError = ref<string>('')
  let unlisten: UnlistenFn | undefined

  const isMirroring = computed<boolean>(() => {
    const serial = selected()?.serial
    return !!serial && mirrored.value.includes(serial)
  })
  const hint = computed<string>(() => {
    if (mirrorError.value) return mirrorError.value
    return isMirroring.value ? MIRROR_HINT : INSPECT_HINT
  })

  const forget = (serial: string): void => {
    mirrored.value = mirrored.value.filter((item) => item !== serial)
  }

  const stopMirror = async (serial: string): Promise<void> => {
    if (!mirrored.value.includes(serial)) return
    forget(serial)
    await invoke('stop_mirror', { serial })
  }

  const toggleMirror = async (): Promise<void> => {
    const serial = selected()?.serial
    if (!serial) return
    mirrorError.value = ''
    try {
      if (isMirroring.value) return await stopMirror(serial)
      await invoke('start_mirror', { serial })
      mirrored.value = [...mirrored.value, serial]
    } catch (error) {
      mirrorError.value = String(error)
    }
  }

  // The user can also close the mirror window, or scrcpy can stop when the phone drops
  onMounted(async () => {
    unlisten = await listen<IMirrorStopped>('mirror-stopped', ({ payload }) => {
      forget(payload.serial)
      if (payload.error) mirrorError.value = `Mirror screen stopped: ${payload.error}`
    })
  })
  onUnmounted(() => unlisten?.())

  return { isMirroring, mirrorError, hint, toggleMirror, stopMirror }
}

export default useScreenMirror
