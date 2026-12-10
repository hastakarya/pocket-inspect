<script setup lang="ts">
import type { TTheme } from '../utils/theme'

interface IThemeSwatchProps {
  theme: TTheme
}

defineProps<IThemeSwatchProps>()
</script>

<!-- Each swatch sets data-theme, so its bars draw in that theme's own colors -->
<template>
  <span v-if="theme === 'System'" class="swatch split">
    <span data-theme="Light" class="half"><span class="bar accent" /></span>
    <span data-theme="Dark" class="half"><span class="bar accent" /></span>
  </span>
  <span v-else class="swatch" :data-theme="theme">
    <span class="bar text" />
    <span class="bar muted" />
    <span class="bar accent" />
  </span>
</template>

<style scoped>
.swatch {
  display: flex;
  flex-direction: column;
  justify-content: center;
  gap: 5px;
  width: 76px;
  height: 52px;
  padding: 0 12px;
  border: 1px solid var(--border);
  border-radius: 8px;
  background: var(--surface);
}

.split {
  flex-direction: row;
  gap: 0;
  padding: 0;
  overflow: hidden;
}

.half {
  display: flex;
  flex: 1;
  align-items: flex-end;
  justify-content: center;
  padding-bottom: 10px;
  background: var(--surface);
}

.bar {
  height: 4px;
  border-radius: 2px;
}

.text { width: 34px; background: var(--text); }
.muted { width: 24px; background: var(--muted); }
.accent { width: 20px; height: 6px; border-radius: 3px; background: var(--accent); }
</style>
