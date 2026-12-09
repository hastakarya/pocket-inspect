import { onMounted, onUnmounted } from 'vue'

// Esc leaves the pair screen like the button does, as the design notes
const useBackButton = (onBack: () => void): Record<string, never> => {
  const onKeydown = (event: KeyboardEvent): void => {
    if (event.key === 'Escape') onBack()
  }

  onMounted(() => window.addEventListener('keydown', onKeydown))
  onUnmounted(() => window.removeEventListener('keydown', onKeydown))

  return {}
}

export default useBackButton
