import { ref, type Ref } from 'vue'

export type TPairView = 'qr' | 'code'

interface IUseAppView {
  view: Ref<TPairView>
}

const useAppView = (): IUseAppView => {
  const view = ref<TPairView>('qr')

  return { view }
}

export default useAppView
