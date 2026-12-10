import { getVersion } from '@tauri-apps/api/app'
import { onMounted, ref, type Ref } from 'vue'

interface IUseAboutPanel {
  version: Ref<string>
  showLicenses: Ref<boolean>
}

const useAboutPanel = (): IUseAboutPanel => {
  const version = ref<string>('')
  const showLicenses = ref<boolean>(false)

  onMounted(async () => {
    version.value = await getVersion().catch((): string => '')
  })

  return { version, showLicenses }
}

export default useAboutPanel
