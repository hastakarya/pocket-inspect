<script setup lang="ts">
import useBackButton from '../hooks/components/useBackButton'

interface IBackButtonProps {
  label?: string
}

defineProps<IBackButtonProps>()
const emit = defineEmits(['back'])
useBackButton(() => emit('back'))
</script>

<template>
  <button type="button" class="btn back" @click="emit('back')">
    <svg width="6" height="10" viewBox="0 0 6 10" aria-hidden="true">
      <path d="M5 1 1 5l4 4" />
    </svg>
    {{ label ?? 'Back to devices' }}
  </button>
</template>

<style scoped>
/* Sits in the corner so the centred pair layout doesn't move when it shows */
.back {
  position: absolute;
  top: 16px;
  left: 24px;
  padding: 7px 14px 7px 12px;
}

path {
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
