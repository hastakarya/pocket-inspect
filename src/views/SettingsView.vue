<script setup lang="ts">
import AboutPanel from '../components/AboutPanel.vue'
import BackButton from '../components/BackButton.vue'
import ThemePicker from '../components/ThemePicker.vue'
import useSettingsView from '../hooks/pages/useSettingsView'

const emit = defineEmits(['back'])
const { tabs, tab } = useSettingsView()
</script>

<template>
  <div class="settings">
    <BackButton @back="emit('back')" />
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
    <div class="body">
      <ThemePicker v-if="tab === 'general'" />
      <AboutPanel v-else />
    </div>
  </div>
</template>

<style scoped>
.settings {
  position: relative;
  display: flex;
  flex-direction: column;
  height: 100%;
  background: var(--surface);
}

/* Settings was laid out for 720px; keep that width centred in the bigger window */
.body {
  display: flex;
  flex: 1;
  flex-direction: column;
  width: min(720px, 100%);
  min-height: 0;
  margin: 0 auto;
}

.tabs {
  display: flex;
  justify-content: center;
  gap: 4px;
  padding: 18px 0 12px;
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
