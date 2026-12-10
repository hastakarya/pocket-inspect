<script setup lang="ts">
import useThemePicker from '../hooks/components/useThemePicker'
import ThemeSwatch from './ThemeSwatch.vue'

const { themes, theme, systemName, choose } = useThemePicker()
</script>

<template>
  <section class="general">
    <h2 id="theme-label" class="heading">Theme</h2>
    <div class="themes" role="group" aria-labelledby="theme-label">
      <button
        v-for="name in themes"
        :key="name"
        type="button"
        class="theme"
        :aria-pressed="theme === name"
        @click="choose(name)"
      >
        <ThemeSwatch :theme="name" />
        {{ name }}
      </button>
    </div>
    <p class="hint">System switches between Light and Dark with {{ systemName }}.</p>
  </section>
</template>

<style scoped>
.general {
  padding: 24px 40px;
}

.heading {
  font-size: 13px;
  font-weight: 500;
}

.themes {
  display: flex;
  gap: 10px;
  margin: 8px 0 10px;
}

/* Resolved here, outside the swatch, so the ring takes the app's accent, not the swatch's */
.theme {
  --ring: var(--accent);

  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 0;
  border: 0;
  color: var(--text);
  background: none;
  font: inherit;
  font-size: 12px;
  cursor: pointer;
}

.theme[aria-pressed='true'] {
  font-weight: 600;
}

.theme[aria-pressed='true'] :deep(.swatch) {
  box-shadow: 0 0 0 2px var(--ring);
}

.hint {
  color: var(--muted);
  font-size: 12px;
}
</style>
