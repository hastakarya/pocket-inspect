<script setup lang="ts">
import PairInstructions from '../components/PairInstructions.vue'
import QrCard from '../components/QrCard.vue'
import usePairDevice from '../hooks/pages/usePairDevice'

const { qrPayload, pairingState, statusText } = usePairDevice()
</script>

<template>
  <main class="pair-device">
    <QrCard :payload="qrPayload" :state="pairingState" :status="statusText" />
    <PairInstructions />
  </main>
</template>

<style scoped>
.pair-device {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 64px;
  min-height: 100%;
  padding: 56px;
}
</style>
