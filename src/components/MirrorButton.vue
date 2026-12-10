<script setup lang="ts">
interface IMirrorButtonProps {
  active: boolean
}

defineProps<IMirrorButtonProps>()
const emit = defineEmits(['toggle'])
</script>

<template>
  <button type="button" class="btn" :class="{ active }" @click="emit('toggle')">
    <svg width="11" height="16" viewBox="0 0 11 16" aria-hidden="true">
      <rect x="1" y="1" width="9" height="14" rx="2" />
    </svg>
    {{ active ? 'Stop mirroring' : 'Mirror screen' }}
  </button>
</template>

<style scoped>
rect {
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
}

.active {
  color: var(--accent);
  background: var(--selected);
  border-color: var(--accent);
}
</style>
