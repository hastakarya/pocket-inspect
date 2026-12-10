import { invoke } from '@tauri-apps/api/core'
import { openUrl } from '@tauri-apps/plugin-opener'
import { computed, onMounted, onUnmounted, ref, watch, type ComputedRef, type Ref } from 'vue'

import type { IDevice, IPage, IPageGroup } from '../../types/device'
import { isUsable } from '../../utils/device'
import useScreenMirror from './useScreenMirror'

// Matches the empty state's promise that new pages show up by themselves
const POLL_MS = 3000

interface IUseConnectedView {
  devices: Ref<IDevice[]>
  selected: ComputedRef<IDevice | undefined>
  androidVersion: Ref<string>
  pageGroups: Ref<IPageGroup[]>
  pageCount: ComputedRef<number>
  pagesError: Ref<string>
  isRefreshing: Ref<boolean>
  select: (serial: string) => void
  refresh: () => Promise<void>
  disconnect: () => Promise<void>
  inspect: (page: IPage) => Promise<void>
  isMirroring: ComputedRef<boolean>
  hint: ComputedRef<string>
  toggleMirror: () => Promise<void>
}

const useConnectedView = (onNoDevices: () => void): IUseConnectedView => {
  const devices = ref<IDevice[]>([])
  const selectedSerial = ref<string>('')
  const androidVersion = ref<string>('')
  const pageGroups = ref<IPageGroup[]>([])
  const pagesError = ref<string>('')
  const isRefreshing = ref<boolean>(false)
  const pageCount = computed(() => pageGroups.value.reduce((sum, g) => sum + g.pages.length, 0))
  const selected = computed(() => devices.value.find((d) => d.serial === selectedSerial.value))
  const { isMirroring, hint, toggleMirror, stopMirror } = useScreenMirror(() => selected.value)
  let isPolling = false
  let timer: ReturnType<typeof setInterval> | undefined

  const loadPages = async (): Promise<void> => {
    const device = selected.value
    if (!device || !isUsable(device)) {
      pageGroups.value = []
      return
    }
    pageGroups.value = await invoke<IPageGroup[]>('list_pages', { serial: device.serial })
    pagesError.value = ''
  }

  const poll = async (): Promise<void> => {
    if (isPolling) return
    isPolling = true
    try {
      devices.value = await invoke<IDevice[]>('list_devices')
      if (devices.value.length === 0) return onNoDevices()
      if (!selected.value) {
        selectedSerial.value = (devices.value.find(isUsable) ?? devices.value[0]).serial
      }
      await loadPages()
    } catch (error) {
      pagesError.value = String(error)
    } finally {
      isPolling = false
    }
  }

  const refresh = async (): Promise<void> => {
    isRefreshing.value = true
    await poll()
    isRefreshing.value = false
  }

  const disconnect = async (): Promise<void> => {
    await stopMirror(selectedSerial.value).catch(() => undefined)
    await invoke('disconnect_device', { serial: selectedSerial.value })
    selectedSerial.value = ''
    await poll()
  }

  const inspect = async (page: IPage): Promise<void> => {
    if (!page.devtoolsUrl) return
    // DevTools only runs in Chromium browsers, so try Chrome before the default browser
    for (const app of ['Google Chrome', 'chrome', undefined]) {
      try {
        return await openUrl(page.devtoolsUrl, app)
      } catch {
        continue
      }
    }
  }

  watch(selectedSerial, async (serial) => {
    pageGroups.value = []
    androidVersion.value = ''
    if (!serial) return
    loadPages().catch((error) => { pagesError.value = String(error) })
    androidVersion.value = await invoke<string>('android_version', { serial }).catch(() => '')
  })

  onMounted(() => {
    poll()
    timer = setInterval(poll, POLL_MS)
  })
  onUnmounted(() => clearInterval(timer))

  return {
    devices, selected, androidVersion, pageGroups, pageCount, pagesError, isRefreshing,
    select: (serial: string) => { selectedSerial.value = serial },
    refresh, disconnect, inspect, isMirroring, hint, toggleMirror,
  }
}

export default useConnectedView
