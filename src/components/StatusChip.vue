<script setup lang="ts">
interface IStatusChipProps {
  label: string
  ok: boolean
}

defineProps<IStatusChipProps>()
</script>

<template>
  <span class="chip" :class="{ ok }">{{ label }}</span>
</template>

<style scoped>
.chip {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 3px 9px 3px 8px;
  font-size: 11.5px;
  font-weight: 500;
  color: var(--muted);
  border: 1px solid var(--border);
  border-radius: 99px;
}

.ok {
  color: var(--success);
}

.ok::before {
  width: 6px;
  height: 6px;
  content: '';
  background: currentColor;
  border-radius: 50%;
}
</style>
