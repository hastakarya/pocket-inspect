<script setup lang="ts">
import type { IPage } from '../types/device'
import PageTile from './PageTile.vue'

interface IPageRowProps {
  page: IPage
  webview: boolean
}

defineProps<IPageRowProps>()
const emit = defineEmits(['inspect'])
</script>

<template>
  <li class="row" :class="{ active: page.active }">
    <span v-if="page.active" class="ribbon">Active</span>
    <PageTile :page="page" :webview="webview" />
    <span class="text">
      <span class="title">{{ page.title }}</span>
      <span class="url mono">{{ page.url }}</span>
    </span>
    <button
      type="button"
      class="btn"
      :disabled="!page.devtoolsUrl"
      :title="page.devtoolsUrl ? undefined : 'Already open in another DevTools window'"
      @click="emit('inspect')"
    >
      Inspect
    </button>
  </li>
</template>

<style scoped>
.row {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 11px 12px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 10px;
}

.row:hover {
  background: var(--bg);
}

.text {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.title,
.url {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.title {
  font-size: 13.5px;
  font-weight: 500;
}

/* The page on the phone's screen: a ribbon on the card's top-left corner */
.row.active {
  position: relative;
  padding-top: 26px;
  border-color: var(--accent);
}

.ribbon {
  position: absolute;
  top: -1px;
  left: -1px;
  padding: 2px 8px;
  font-size: 10.5px;
  font-weight: 600;
  color: var(--on-accent);
  background: var(--accent);
  border-radius: 10px 0 8px;
}

.url {
  color: var(--muted);
}

/* Same look as .btn-primary: the design highlights Inspect on the row under the pointer */
.row:hover .btn:enabled {
  font-weight: 600;
  color: var(--on-accent);
  background: var(--accent);
  border-color: var(--accent);
}
</style>
