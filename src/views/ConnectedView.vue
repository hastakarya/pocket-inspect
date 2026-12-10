<script setup lang="ts">
import DeviceHeader from '../components/DeviceHeader.vue'
import DeviceSidebar from '../components/DeviceSidebar.vue'
import PageList from '../components/PageList.vue'
import useConnectedView from '../hooks/pages/useConnectedView'

const emit = defineEmits(['pair', 'empty', 'settings'])
const {
  devices, selected, androidVersion, pageGroups, pageCount, pagesError, isRefreshing,
  select, refresh, disconnect, inspect, isMirroring, hint, toggleMirror,
} = useConnectedView(() => emit('empty'))
</script>

<template>
  <div class="connected">
    <DeviceSidebar
      :devices="devices"
      :selected-serial="selected?.serial ?? ''"
      @select="select"
      @pair="emit('pair')"
      @settings="emit('settings')"
    />
    <main v-if="selected" class="main">
      <DeviceHeader
        :device="selected"
        :android-version="androidVersion"
        :mirroring="isMirroring"
        @mirror="toggleMirror"
        @disconnect="disconnect"
      />
      <PageList
        :device="selected"
        :groups="pageGroups"
        :count="pageCount"
        :error="pagesError"
        :refreshing="isRefreshing"
        @refresh="refresh"
        @inspect="inspect"
      />
      <p class="hint">{{ hint }}</p>
    </main>
  </div>
</template>

<style scoped>
.connected {
  display: grid;
  grid-template-columns: 232px 1fr;
  height: 100%;
}

.main {
  display: flex;
  flex-direction: column;
  gap: 26px;
  min-width: 0;
  padding: 22px 28px 24px;
  overflow-y: auto;
  background: var(--surface);
}

.hint {
  font-size: 12px;
  color: var(--muted);
}
</style>
