<script setup lang="ts">
interface IPhoneTileProps {
  size: 'small' | 'large'
  status?: 'online' | 'offline'
}

defineProps<IPhoneTileProps>()
</script>

<template>
  <span class="tile" :class="[size, status]" aria-hidden="true">
    <span class="phone" />
    <span v-if="status === 'online'" class="dot" />
  </span>
</template>

<style scoped>
.tile {
  position: relative;
  display: grid;
  flex: none;
  place-items: center;
}

.small {
  width: 30px;
  height: 30px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 8px;
}

.small .phone {
  width: 10px;
  height: 16px;
  border: 1.5px solid currentColor;
  border-radius: 2.5px;
}

.large {
  width: 48px;
  height: 48px;
  background: var(--selected);
  border-radius: 12px;
}

.large .phone {
  width: 16px;
  height: 26px;
  border: 2px solid var(--accent);
  border-radius: 4px;
}

.offline {
  color: var(--muted);
  opacity: 0.6;
}

.dot {
  position: absolute;
  right: -2px;
  bottom: -2px;
  width: 10px;
  height: 10px;
  background: var(--success);
  border: 2px solid var(--selected);
  border-radius: 50%;
}
</style>
