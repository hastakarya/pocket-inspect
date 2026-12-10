<script setup lang="ts">
import type { IDevice } from '../types/device'
import { describeDevice, isUsable } from '../utils/device'
import MirrorButton from './MirrorButton.vue'
import PhoneTile from './PhoneTile.vue'
import StatusChip from './StatusChip.vue'

interface IDeviceHeaderProps {
  device: IDevice
  androidVersion: string
  mirroring: boolean
}

defineProps<IDeviceHeaderProps>()
const emit = defineEmits(['mirror', 'disconnect'])
</script>

<template>
  <header class="header">
    <div class="identity">
      <PhoneTile size="large" />
      <div class="text">
        <div class="name-row">
          <h1>{{ device.name }}</h1>
          <StatusChip
            :ok="isUsable(device)"
            :label="isUsable(device) ? 'Connected' : describeDevice(device)"
          />
        </div>
        <p class="meta">
          <span v-if="androidVersion">Android {{ androidVersion }}</span>
          <span v-if="androidVersion" class="sep" aria-hidden="true" />
          <span class="mono">{{ device.serial }}</span>
        </p>
      </div>
    </div>
    <div class="actions">
      <MirrorButton v-if="isUsable(device)" :active="mirroring" @toggle="emit('mirror')" />
      <button v-if="device.wireless" type="button" class="btn" @click="emit('disconnect')">
        Disconnect
      </button>
    </div>
  </header>
</template>

<style scoped>
.header,
.identity,
.name-row,
.meta,
.actions {
  display: flex;
  align-items: center;
}

.header {
  justify-content: space-between;
  gap: 16px;
}

.actions {
  flex: none;
  gap: 8px;
}

.identity {
  gap: 14px;
  min-width: 0;
}

.text {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.name-row {
  gap: 10px;
}

h1 {
  font-size: 22px;
  font-weight: 600;
}

.meta {
  gap: 8px;
  font-size: 12.5px;
  color: var(--muted);
}

.sep {
  width: 3px;
  height: 3px;
  background: currentColor;
  border-radius: 50%;
}
</style>
