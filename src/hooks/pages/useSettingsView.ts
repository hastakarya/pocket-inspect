import { ref, type Ref } from 'vue'

export type TSettingsTab = 'general' | 'about'

interface ISettingsTab {
  id: TSettingsTab
  label: string
}

interface IUseSettingsView {
  tabs: ISettingsTab[]
  tab: Ref<TSettingsTab>
}

const useSettingsView = (): IUseSettingsView => {
  const tab = ref<TSettingsTab>('general')
  const tabs: ISettingsTab[] = [
    { id: 'general', label: 'General' },
    { id: 'about', label: 'About' },
  ]

  return { tabs, tab }
}

export default useSettingsView
