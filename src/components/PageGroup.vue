<script setup lang="ts">
import type { IPageGroup } from '../types/device'
import PageRow from './PageRow.vue'

interface IPageGroupProps {
  group: IPageGroup
}

defineProps<IPageGroupProps>()
const emit = defineEmits(['inspect'])
</script>

<template>
  <section class="group" :aria-label="`Pages in ${group.app}`">
    <h3 class="label">
      {{ group.app }}
      <span v-if="group.webview" class="tag">WebView</span>
    </h3>
    <ul class="list">
      <PageRow
        v-for="page in group.pages"
        :key="page.id"
        :page="page"
        :webview="group.webview"
        @inspect="emit('inspect', page)"
      />
    </ul>
  </section>
</template>

<style scoped>
.group {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.label {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 0 2px;
  font-size: 12px;
  font-weight: 600;
  color: var(--muted);
}

.tag {
  padding: 1px 6px;
  font-size: 10.5px;
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 99px;
}

.list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 0;
  list-style: none;
}
</style>
