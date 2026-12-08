<script setup lang="ts">
import type { IDevice } from '../types/device'
import { describeDevice, isUsable } from '../utils/device'
import PhoneTile from './PhoneTile.vue'

interface IDeviceListItemProps {
  device: IDevice
  selected: boolean
}

defineProps<IDeviceListItemProps>()
const emit = defineEmits(['select'])
</script>

<template>
  <li>
    <button
      type="button"
      class="item"
      :class="{ selected, offline: !isUsable(device) }"
      :aria-current="selected"
      @click="emit('select')"
    >
      <PhoneTile size="small" :status="isUsable(device) ? 'online' : 'offline'" />
      <span class="text">
        <span class="name">{{ device.name }}</span>
        <span class="status">{{ describeDevice(device) }}</span>
      </span>
    </button>
  </li>
</template>

<style scoped>
.item {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  padding: 8px 10px 8px 8px;
  font: inherit;
  text-align: left;
  color: var(--text);
  background: none;
  border: 0;
  border-radius: 8px;
  cursor: pointer;
}

.item.selected {
  background: var(--selected);
}

.item:focus-visible {
  outline: 2px solid var(--accent);
}

.text {
  display: flex;
  flex-direction: column;
  gap: 1px;
  min-width: 0;
}

.name {
  font-size: 13px;
  font-weight: 600;
}

.status {
  font-size: 11.5px;
  color: var(--muted);
}

.offline .name {
  font-weight: 500;
  color: var(--muted);
}
</style>
