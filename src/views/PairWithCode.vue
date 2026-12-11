<script setup lang="ts">
import BackButton from '../components/BackButton.vue'
import IphoneOption from '../components/IphoneOption.vue'
import ManualPairForm from '../components/ManualPairForm.vue'
import PairInstructions from '../components/PairInstructions.vue'
import PairStep from '../components/PairStep.vue'
import useCableWatch from '../hooks/pages/useCableWatch'

interface IPairWithCodeProps {
  connectHost: string
  canGoBack: boolean
}

defineProps<IPairWithCodeProps>()
const emit = defineEmits(['switch', 'usb', 'iphone', 'connected', 'back'])
useCableWatch(
  () => emit('connected'),
  () => emit('usb'),
)
</script>

<template>
  <main class="pair-view">
    <BackButton v-if="canGoBack" @back="emit('back')" />
    <ManualPairForm :connect-host="connectHost" @connected="emit('connected')" />
    <PairInstructions
      title="Pair with a code"
    >
      <template #subtitle>
        Use this when the QR code keeps loading, like on office Wi-Fi where devices can’t
        find each other.
      </template>
      <PairStep title="Open Wireless debugging">
        Settings → Developer options → Wireless debugging. Type its IP address & Port as
        the connect address.
      </PairStep>
      <PairStep title="Tap Pair device with pairing code">
        Type the IP address & port it shows as the pairing address, then the 6-digit code.
      </PairStep>
      <PairStep title="Press Pair">
        The app pairs, then connects. Paired before? Leave the pairing fields empty and
        press Connect.
      </PairStep>
      <template #actions>
        <button type="button" class="btn" @click="emit('switch')">Use the QR code</button>
        <button type="button" class="btn" @click="emit('usb')">Use a USB cable</button>
        <IphoneOption @iphone="emit('iphone')" />
      </template>
    </PairInstructions>
  </main>
</template>
