<script setup lang="ts">
import type { IPage } from '../types/device'
import { siteInitial } from '../utils/device'

interface IPageRowProps {
  page: IPage
}

defineProps<IPageRowProps>()
const emit = defineEmits(['inspect'])
</script>

<template>
  <li class="row">
    <span class="tile" :class="{ inner: !siteInitial(page) }" aria-hidden="true">
      {{ siteInitial(page) }}
    </span>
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

.tile {
  display: grid;
  flex: none;
  place-items: center;
  width: 34px;
  height: 34px;
  font-size: 14px;
  font-weight: 700;
  color: var(--accent);
  background: var(--selected);
  border-radius: 8px;
}

.tile.inner {
  background: var(--bg)
    radial-gradient(circle, transparent 5px, var(--muted) 5.5px 6.5px, transparent 7px);
  border: 1px solid var(--border);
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
