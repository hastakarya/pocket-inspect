<script setup lang="ts">
import BackButton from '../components/BackButton.vue'
import PairInstructions from '../components/PairInstructions.vue'
import PairStep from '../components/PairStep.vue'
import QrCard from '../components/QrCard.vue'
import usePairDevice from '../hooks/pages/usePairDevice'

interface IPairDeviceProps {
  canGoBack: boolean
}

defineProps<IPairDeviceProps>()
const emit = defineEmits(['switch', 'connected', 'paired', 'back'])
const { qrPayload, pairingState, statusText } = usePairDevice(
  () => emit('connected'),
  (host) => emit('paired', host),
)
</script>

<template>
  <main class="pair-view">
    <BackButton v-if="canGoBack" @back="emit('back')" />
    <QrCard :payload="qrPayload" :state="pairingState" :status="statusText" />
    <PairInstructions
      title="Pair an Android phone"
      switch-label="Pair with a code instead"
      @switch="emit('switch')"
    >
      <template #subtitle>
        Android 11 or later. Your phone and this computer need to be on the same Wi-Fi network.
      </template>
      <PairStep title="Turn on Wireless debugging">
        Settings → Developer options → Wireless debugging. No Developer options?
        In About phone, tap Build number 7 times.
      </PairStep>
      <PairStep title="Tap Pair device with QR code">
        It’s on the Wireless debugging screen.
      </PairStep>
      <PairStep title="Scan the code on the left">
        The phone connects by itself. You pair once per computer.
      </PairStep>
    </PairInstructions>
  </main>
</template>
