import { computed, ref, type ComputedRef } from 'vue'

import type { IPage } from '../../types/device'

interface IUsePageRow {
  faviconUrl: ComputedRef<string | null>
  onFaviconError: () => void
}

const usePageRow = (page: () => IPage): IUsePageRow => {
  // Remembered by URL, so a page whose favicon changes gets another try
  const failedUrl = ref<string>('')
  const faviconUrl = computed(() => {
    const url = page().faviconUrl
    return url && url !== failedUrl.value ? url : null
  })

  return {
    faviconUrl,
    onFaviconError: () => { failedUrl.value = page().faviconUrl ?? '' },
  }
}

export default usePageRow
