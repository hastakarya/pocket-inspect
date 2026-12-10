<script setup lang="ts">
import AboutPanel from '../components/AboutPanel.vue'
import ThemePicker from '../components/ThemePicker.vue'
import useSettingsView from '../hooks/pages/useSettingsView'

const { tabs, tab } = useSettingsView()
</script>

<template>
  <div class="settings">
    <nav class="tabs" role="tablist" aria-label="Settings">
      <button
        v-for="item in tabs"
        :key="item.id"
        type="button"
        role="tab"
        class="tab"
        :aria-selected="tab === item.id"
        @click="tab = item.id"
      >
        {{ item.label }}
      </button>
    </nav>
    <ThemePicker v-if="tab === 'general'" />
    <AboutPanel v-else />
  </div>
</template>

<style scoped>
.settings {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--surface);
}

.tabs {
  display: flex;
  justify-content: center;
  gap: 4px;
  padding: 10px 0;
  border-bottom: 1px solid var(--border);
}

.tab {
  padding: 5px 14px;
  border: 0;
  border-radius: 7px;
  color: var(--muted);
  background: none;
  font: inherit;
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
}

.tab[aria-selected='true'] {
  color: var(--text);
  background: var(--border);
}
</style>
