import QRCode from 'qrcode'
import { ref, watchEffect, type Ref } from 'vue'

interface IUseQrCard {
  qrImage: Ref<string>
}

const useQrCard = (payload: () => string): IUseQrCard => {
  const qrImage = ref<string>('')

  watchEffect(async () => {
    const text = payload()
    if (!text) {
      qrImage.value = ''
      return
    }
    qrImage.value = await QRCode.toDataURL(text, {
      margin: 0,
      width: 400,
      color: { dark: '#1F2328', light: '#FFFFFF' },
    })
  })

  return { qrImage }
}

export default useQrCard
