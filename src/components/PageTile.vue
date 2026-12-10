<script setup lang="ts">
import usePageTile from '../hooks/components/usePageTile'
import type { IPage } from '../types/device'
import GlobeIcon from './GlobeIcon.vue'
import PhoneGlobeIcon from './PhoneGlobeIcon.vue'

interface IPageTileProps {
  page: IPage
  webview: boolean
}

const props = defineProps<IPageTileProps>()
const { faviconUrl, onFaviconError } = usePageTile(() => props.page)
</script>

<template>
  <span class="tile" aria-hidden="true">
    <img
      v-if="faviconUrl" :src="faviconUrl" alt="" width="18" height="18" @error="onFaviconError"
    />
    <PhoneGlobeIcon v-else-if="webview" />
    <GlobeIcon v-else />
  </span>
</template>

<style scoped>
.tile {
  display: grid;
  flex: none;
  place-items: center;
  width: 34px;
  height: 34px;
  color: var(--muted);
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 8px;
}
</style>
