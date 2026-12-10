import { WebviewWindow } from '@tauri-apps/api/webviewWindow'

interface IUseDeviceSidebar {
  openSettings: () => Promise<void>
}

const useDeviceSidebar = (): IUseDeviceSidebar => {
  const openSettings = async (): Promise<void> => {
    const open = await WebviewWindow.getByLabel('settings')
    if (open) return open.setFocus()
    // Same page as the main window; main.ts mounts Settings for this hash
    new WebviewWindow('settings', {
      url: 'index.html#settings',
      title: 'Settings',
      width: 720,
      height: 300,
      resizable: false,
      minimizable: false,
      maximizable: false,
    })
  }

  return { openSettings }
}

export default useDeviceSidebar
