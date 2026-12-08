<script setup lang="ts">
import type { IDevice, IPage } from '../types/device'
import PageRow from './PageRow.vue'
import PagesEmpty from './PagesEmpty.vue'

interface IPageListProps {
  device: IDevice
  pages: IPage[]
  error: string
  refreshing: boolean
}

defineProps<IPageListProps>()
const emit = defineEmits(['refresh', 'inspect'])
</script>

<template>
  <section class="section">
    <header class="section-header">
      <h2>Open pages in Chrome <span class="count">{{ pages.length }}</span></h2>
      <button type="button" class="btn btn-link" :disabled="refreshing" @click="emit('refresh')">
        <span class="arc" :class="{ spinning: refreshing }" aria-hidden="true" />
        Refresh
      </button>
    </header>
    <p v-if="error" class="error" role="alert">{{ error }}</p>
    <ul v-if="pages.length" class="list">
      <PageRow v-for="page in pages" :key="page.id" :page="page" @inspect="emit('inspect', page)" />
    </ul>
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

.list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 0;
  list-style: none;
}

.error {
  font-size: 13px;
  color: var(--danger);
}
</style>
