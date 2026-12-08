import { invoke } from '@tauri-apps/api/core'
import { onMounted, ref, type Ref } from 'vue'

import type { IDevice } from '../../types/device'

export type TAppView = 'loading' | 'qr' | 'code' | 'connected'

interface IUseAppView {
  view: Ref<TAppView>
}

const useAppView = (): IUseAppView => {
  const view = ref<TAppView>('loading')

  // A phone that is still connected from last time skips pairing
  onMounted(async () => {
    const devices = await invoke<IDevice[]>('list_devices').catch((): IDevice[] => [])
    view.value = devices.length ? 'connected' : 'qr'
  })

  return { view }
}

export default useAppView
