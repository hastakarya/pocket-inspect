<script setup lang="ts">
import useQrCard from '../hooks/components/useQrCard'
import BaseCard from './BaseCard.vue'
import type { TPairingState } from '../types/pairing'

interface IQrCardProps {
  payload: string
  state: TPairingState
  status: string
}

const props = defineProps<IQrCardProps>()
const { qrImage } = useQrCard(() => props.payload)
</script>

<template>
  <BaseCard>
    <div class="qr-code">
      <img v-if="qrImage" :src="qrImage" alt="QR code for pairing" width="200" height="200">
    </div>
    <p class="status" :data-state="state" role="status">
      <span v-if="state === 'waiting' || state === 'pairing'" class="spinner" aria-hidden="true" />
      {{ status }}
    </p>
  </BaseCard>
</template>

<style scoped>
/* Stays dark on white in every theme: phone cameras read inverted QR codes poorly */
.qr-code {
  width: 232px;
  height: 232px;
  padding: 16px;
  background: #FFFFFF;
  border-radius: 10px;
}

.qr-code img {
  display: block;
}

.status {
  display: flex;
  align-items: center;
  gap: 8px;
  max-width: 232px;
  font-size: 13px;
  color: var(--muted);
}

.status[data-state='connected'] {
  color: var(--success);
}

.status[data-state='failed'] {
  color: var(--danger);
}

.spinner {
  flex: none;
  width: 14px;
  height: 14px;
  border: 2px solid var(--accent);
  border-right-color: transparent;
  border-radius: 50%;
  animation: spin 1s linear infinite;
}

@media (prefers-reduced-motion: reduce) {
  .spinner {
    animation: none;
  }
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}
</style>
