<script setup lang="ts">
import BackButton from '../components/BackButton.vue'
import PairInstructions from '../components/PairInstructions.vue'
import PairStep from '../components/PairStep.vue'
import PhoneCard from '../components/PhoneCard.vue'
import useUsbSetup from '../hooks/pages/useUsbSetup'
import { isWindows } from '../utils/platform'

const emit = defineEmits(['back', 'connected'])
const { status, statusText } = useUsbSetup(() => emit('connected'))
</script>

<template>
  <main class="pair-view">
    <BackButton label="Back" @back="emit('back')" />
    <PhoneCard android :state="status" :text="statusText" />
    <PairInstructions title="Connect with a USB cable">
      <template #subtitle>
        No Wi-Fi or pairing code needed. Mirror screen also runs smoother on a cable.
      </template>
      <PairStep title="Turn on USB debugging" :done="status !== 'none'">
        <template v-if="status !== 'none'">Done.</template>
        <template v-else>
          Settings → Developer options → USB debugging. No Developer options? In About phone,
          tap Build number 7 times.
        </template>
      </PairStep>
      <PairStep title="Plug the phone into this computer" :done="status !== 'none'">
        <template v-if="status !== 'none'">Done. The phone is on the cable.</template>
        <template v-else>Use a cable that carries data. Some cables only charge.</template>
      </PairStep>
      <PairStep title="Tap Allow on the phone">
        The phone asks once whether to allow USB debugging. Tick Always allow from this computer.
      </PairStep>
      <template #actions>
        <p class="note">
          The phone joins the device list once you tap Allow.
          <template v-if="isWindows">
            Not showing up? Windows may need the USB driver from your phone’s maker.
          </template>
        </p>
      </template>
    </PairInstructions>
  </main>
</template>
