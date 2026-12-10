<script setup lang="ts">
import type { IDevice } from '../types/device'
import DeviceListItem from './DeviceListItem.vue'
import GearIcon from './GearIcon.vue'

interface IDeviceSidebarProps {
  devices: IDevice[]
  selectedSerial: string
}

defineProps<IDeviceSidebarProps>()
const emit = defineEmits(['select', 'pair', 'settings'])
</script>

<template>
  <aside class="sidebar">
    <h2 class="label">Devices</h2>
    <ul class="list">
      <DeviceListItem
        v-for="device in devices"
        :key="device.serial"
        :device="device"
        :selected="device.serial === selectedSerial"
        @select="emit('select', device.serial)"
      />
    </ul>
    <div class="footer">
      <button type="button" class="btn pair" @click="emit('pair')">
        <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
          <path d="M5 0v10M0 5h10" stroke="currentColor" stroke-width="1.5" />
        </svg>
        Pair device
      </button>
      <button
        type="button"
        class="btn settings"
        title="Settings"
        aria-label="Settings"
        @click="emit('settings')"
      >
        <GearIcon />
      </button>
    </div>
  </aside>
</template>

<style scoped>
.sidebar {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-height: 0;
  padding: 8px 10px 12px;
  background: var(--bg);
  border-right: 1px solid var(--border);
}

.label {
  padding: 14px 10px 6px;
  font-size: 11px;
  font-weight: 600;
  color: var(--muted);
}

.list {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 2px;
  padding: 0;
  overflow-y: auto;
  list-style: none;
}

.footer {
  display: flex;
  gap: 6px;
}

.pair {
  flex: 1;
}

.settings {
  width: 34px;
  padding: 0;
  color: var(--muted);
}
</style>
