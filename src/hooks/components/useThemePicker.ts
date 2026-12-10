import { ref, type Ref } from 'vue'

import { isMac } from '../../utils/platform'
import { saveTheme, savedTheme, THEMES, type TTheme } from '../../utils/theme'

interface IUseThemePicker {
  themes: TTheme[]
  theme: Ref<TTheme>
  systemName: string
  choose: (theme: TTheme) => void
}

const useThemePicker = (): IUseThemePicker => {
  const theme = ref<TTheme>(savedTheme())
  // System follows the OS, so the hint names the one this computer runs
  const systemName = isMac ? 'your Mac' : 'Windows'

  const choose = (next: TTheme): void => {
    theme.value = next
    saveTheme(next)
  }

  return { themes: THEMES, theme, systemName, choose }
}

export default useThemePicker
