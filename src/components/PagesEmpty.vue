<script setup lang="ts">
interface IPagesEmptyProps {
  deviceName: string
}

defineProps<IPagesEmptyProps>()
</script>

<template>
  <div class="empty">
    <span class="globe" aria-hidden="true" />
    <strong>No pages open in Chrome</strong>
    <p>Open your site in Chrome on {{ deviceName }}. It shows up here by itself.</p>
  </div>
</template>

<style scoped>
.empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 32px;
  font-size: 12.5px;
  color: var(--muted);
  text-align: center;
  background: var(--bg);
  border: 1px dashed var(--border);
  border-radius: 12px;
}

strong {
  margin-top: 10px;
  font-size: 13.5px;
  color: var(--text);
}

.globe {
  width: 34px;
  height: 34px;
  background: var(--surface)
    radial-gradient(circle, transparent 5px, var(--muted) 5.5px 6.5px, transparent 7px);
  border: 1px solid var(--border);
  border-radius: 8px;
}
</style>
