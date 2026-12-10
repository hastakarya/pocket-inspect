import { ref, type Ref } from 'vue'

import { openMacApp } from '../../utils/platform'

interface IUseIphoneReady {
  error: Ref<string>
  openSafari: () => Promise<void>
}

const useIphoneReady = (): IUseIphoneReady => {
  const error = ref<string>('')

  const openSafari = async (): Promise<void> => {
    try {
      await openMacApp('Safari')
      error.value = ''
    } catch (err) {
      error.value = String(err)
    }
  }

  return { error, openSafari }
}

export default useIphoneReady
