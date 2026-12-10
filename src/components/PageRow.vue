<script setup lang="ts">
import usePageRow from '../hooks/components/usePageRow'
import type { IPage } from '../types/device'
import GlobeIcon from './GlobeIcon.vue'
import PhoneGlobeIcon from './PhoneGlobeIcon.vue'

interface IPageRowProps {
  page: IPage
  webview: boolean
}

const props = defineProps<IPageRowProps>()
const emit = defineEmits(['inspect'])
const { faviconUrl, onFaviconError } = usePageRow(() => props.page)
</script>

<template>
  <li class="row">
    <span class="tile" aria-hidden="true">
      <img
        v-if="faviconUrl" :src="faviconUrl" alt="" width="18" height="18" @error="onFaviconError"
      />
      <PhoneGlobeIcon v-else-if="webview" />
      <GlobeIcon v-else />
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
  background: var(--bg);
  border: 1px solid var(--border);
  color: var(--muted);
  border-radius: 8px;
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
