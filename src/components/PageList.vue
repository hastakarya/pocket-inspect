<script setup lang="ts">
import type { IDevice, IPageGroup } from '../types/device'
import PageGroup from './PageGroup.vue'
import PagesEmpty from './PagesEmpty.vue'

interface IPageListProps {
  device: IDevice
  groups: IPageGroup[]
  count: number
  error: string
  refreshing: boolean
}

defineProps<IPageListProps>()
const emit = defineEmits(['refresh', 'inspect'])
</script>

<template>
  <section class="section">
    <header class="section-header">
      <h2>Open pages <span class="count">{{ count }}</span></h2>
      <button type="button" class="btn btn-link" :disabled="refreshing" @click="emit('refresh')">
        <span class="arc" :class="{ spinning: refreshing }" aria-hidden="true" />
        Refresh
      </button>
    </header>
    <p v-if="error" class="error" role="alert">{{ error }}</p>
    <div v-if="groups.length" class="groups">
      <PageGroup
        v-for="group in groups"
        :key="group.app"
        :group="group"
        @inspect="(page) => emit('inspect', page)"
      />
    </div>
    <PagesEmpty v-else :device-name="device.name" />
  </section>
</template>

<style scoped>
.section {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.section-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

h2 {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 14px;
  font-weight: 600;
}

.count {
  padding: 1px 7px;
  font-size: 11px;
  color: var(--muted);
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 99px;
}

.arc {
  width: 12px;
  height: 12px;
  border: 1.5px solid currentColor;
  border-top-color: transparent;
  border-radius: 50%;
}

.groups {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.error {
  font-size: 13px;
  color: var(--danger);
}
</style>
