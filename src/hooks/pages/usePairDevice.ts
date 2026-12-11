import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { computed, onMounted, onUnmounted, ref, type ComputedRef, type Ref } from 'vue'

import type { TPairingState, TPairingStatus } from '../../types/pairing'
import useCableWatch from './useCableWatch'

interface IUsePairDevice {
  qrPayload: Ref<string>
  pairingState: ComputedRef<TPairingState>
  statusText: ComputedRef<string>
}

const describe = (status: TPairingStatus): string => {
  switch (status.state) {
    case 'waiting':
      return 'Waiting for your phone to scan…'
    case 'pairing':
      return 'Pairing…'
    case 'connected':
      return `Connected to ${status.address}`
    case 'paired':
      return `Paired with ${status.host}`
    case 'failed':
      return status.message
  }
}

const usePairDevice = (
  onConnected: () => void,
  onPaired: (host: string) => void,
  onCableUnauthorized: () => void,
): IUsePairDevice => {
  const qrPayload = ref<string>('')
  const status = ref<TPairingStatus>({ state: 'waiting' })
  let unlisten: UnlistenFn | undefined
  useCableWatch(onConnected, onCableUnauthorized)

  onMounted(async () => {
    unlisten = await listen<TPairingStatus>('pairing-status', (event) => {
      status.value = event.payload
      if (event.payload.state === 'connected') onConnected()
      if (event.payload.state === 'paired') onPaired(event.payload.host)
    })
    try {
      qrPayload.value = await invoke<string>('start_pairing')
    } catch (error) {
      status.value = { state: 'failed', message: String(error) }
    }
  })

  onUnmounted(() => unlisten?.())

  return {
    qrPayload,
    pairingState: computed(() => status.value.state),
    statusText: computed(() => describe(status.value)),
  }
}

export default usePairDevice
