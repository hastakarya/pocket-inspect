import { invoke } from '@tauri-apps/api/core'
import { onMounted, ref, type Ref } from 'vue'

import type { IDevice } from '../../types/device'

export type TAppView = 'loading' | 'qr' | 'code' | 'connected'

interface IUseAppView {
  view: Ref<TAppView>
  connectHost: Ref<string>
  showCodeView: (host?: string) => void
}

const useAppView = (): IUseAppView => {
  const view = ref<TAppView>('loading')
  // Set when QR pairing knows the phone's IP but not its connect port
  const connectHost = ref<string>('')

  const showCodeView = (host: string = ''): void => {
    connectHost.value = host
    view.value = 'code'
  }

  // A phone that is still connected from last time skips pairing
  onMounted(async () => {
    const devices = await invoke<IDevice[]>('list_devices').catch((): IDevice[] => [])
    view.value = devices.length ? 'connected' : 'qr'
  })

  return { view, connectHost, showCodeView }
}

export default useAppView
