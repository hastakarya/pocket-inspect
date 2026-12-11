import { invoke } from '@tauri-apps/api/core'
import { onMounted, ref, type Ref } from 'vue'

import type { IDevice } from '../../types/device'

export type TAppView =
  | 'loading'
  | 'qr'
  | 'code'
  | 'connected'
  | 'settings'
  | 'iphone'
  | 'iphone-ready'
  | 'usb'

interface IUseAppView {
  view: Ref<TAppView>
  connectHost: Ref<string>
  canGoBack: Ref<boolean>
  showCodeView: (host?: string) => void
  pairAnother: () => void
  pairFirst: () => void
}

const useAppView = (): IUseAppView => {
  const view = ref<TAppView>('loading')
  // Set when QR pairing knows the phone's IP but not its connect port
  const connectHost = ref<string>('')
  // The pair screens offer a way back only while a phone is still connected
  const canGoBack = ref<boolean>(false)

  const showCodeView = (host: string = ''): void => {
    connectHost.value = host
    view.value = 'code'
  }

  const pairAnother = (): void => {
    canGoBack.value = true
    view.value = 'qr'
  }

  const pairFirst = (): void => {
    canGoBack.value = false
    view.value = 'qr'
  }

  // A phone that is still connected from last time skips pairing
  onMounted(async () => {
    const devices = await invoke<IDevice[]>('list_devices').catch((): IDevice[] => [])
    view.value = devices.length ? 'connected' : 'qr'
  })

  return { view, connectHost, canGoBack, showCodeView, pairAnother, pairFirst }
}

export default useAppView
