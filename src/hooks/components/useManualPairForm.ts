import { invoke } from '@tauri-apps/api/core'
import { computed, ref, type ComputedRef, type Ref } from 'vue'

import type { TPairingStatus } from '../../types/pairing'

interface IUseManualPairForm {
  connectAddress: Ref<string>
  pairAddress: Ref<string>
  code: Ref<string>
  status: Ref<TPairingStatus>
  statusText: ComputedRef<string>
  canSubmit: ComputedRef<boolean>
  submit: () => Promise<void>
}

const useManualPairForm = (onConnected: () => void): IUseManualPairForm => {
  const connectAddress = ref<string>('')
  const pairAddress = ref<string>('')
  const code = ref<string>('')
  const status = ref<TPairingStatus>({ state: 'waiting' })

  const canSubmit = computed<boolean>(() =>
    status.value.state !== 'pairing'
    && connectAddress.value.trim() !== ''
    && pairAddress.value.trim() !== ''
    && /^\d{6}$/.test(code.value),
  )

  const statusText = computed<string>(() => {
    switch (status.value.state) {
      case 'waiting':
        return ''
      case 'pairing':
        return 'Pairing…'
      case 'connected':
        return `Connected to ${status.value.address}`
      case 'failed':
        return status.value.message
    }
  })

  const submit = async (): Promise<void> => {
    status.value = { state: 'pairing' }
    try {
      const address = await invoke<string>('pair_manually', {
        pairAddress: pairAddress.value,
        code: code.value,
        connectAddress: connectAddress.value,
      })
      status.value = { state: 'connected', address }
      onConnected()
    } catch (error) {
      status.value = { state: 'failed', message: String(error) }
    }
  }

  return { connectAddress, pairAddress, code, status, statusText, canSubmit, submit }
}

export default useManualPairForm
