<script setup lang="ts">
import BaseCard from './BaseCard.vue'
import type { TIphoneCardState } from '../types/iphone'

interface IPhoneCardProps {
  state: TIphoneCardState
  text: string
  /** Draws a camera hole instead of the iPhone’s island */
  android?: boolean
}

defineProps<IPhoneCardProps>()
</script>

<template>
  <BaseCard>
    <svg width="232" height="232" viewBox="0 0 232 232" aria-hidden="true">
      <rect x="67" y="9" width="98" height="190" rx="19" class="body" />
      <circle v-if="android" cx="116" cy="24.5" r="4.5" class="part" />
      <rect v-else x="100" y="20" width="32" height="9" rx="4.5" class="part" />
      <rect v-if="state !== 'ready'" x="113" y="200" width="6" height="32" class="part" />
    </svg>
    <p class="status" :data-state="state" role="status">
      <span
        v-if="state === 'none' || state === 'untrusted'"
        class="spinner spinning"
        aria-hidden="true"
      />
      <span v-else class="dot" aria-hidden="true" />
      {{ text }}
    </p>
  </BaseCard>
</template>

<style scoped>
.body {
  fill: var(--bg);
  stroke: var(--muted);
  stroke-width: 2;
}

.part {
  fill: var(--muted);
}

.status {
  display: flex;
  align-items: center;
  gap: 8px;
  max-width: 232px;
  font-size: 13px;
  color: var(--muted);
}

.status[data-state='trusted'],
.status[data-state='ready'] {
  font-weight: 500;
  color: var(--text);
}

.dot {
  flex: none;
  width: 8px;
  height: 8px;
  background: var(--success);
  border-radius: 50%;
}
</style>
