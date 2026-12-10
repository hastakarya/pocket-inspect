<script setup lang="ts">
import useDeviceSidebar from '../hooks/components/useDeviceSidebar'
import type { IDevice } from '../types/device'
import DeviceListItem from './DeviceListItem.vue'

interface IDeviceSidebarProps {
  devices: IDevice[]
  selectedSerial: string
}

defineProps<IDeviceSidebarProps>()
const emit = defineEmits(['select', 'pair'])
const { openSettings } = useDeviceSidebar()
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
        @click="openSettings"
      >
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <circle cx="12" cy="12" r="3" stroke="currentColor" stroke-width="2" />
          <path
            d="M12 2v3m0 14v3M2 12h3m14 0h3M4.9 4.9 7 7m10 10 2.1 2.1M4.9 19.1 7 17M17 7l2.1-2.1"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
          />
        </svg>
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
