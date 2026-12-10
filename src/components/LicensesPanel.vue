<script setup lang="ts">
import licenses from '../assets/licenses.json'

const emit = defineEmits(['back'])
</script>

<template>
  <section class="licenses">
    <header class="head">
      <button type="button" class="btn back" @click="emit('back')">
        <svg width="6" height="10" viewBox="0 0 6 10" aria-hidden="true">
          <path d="M5 1 1 5l4 4" />
        </svg>
        About
      </button>
      <h2 class="title">Open-source licenses</h2>
    </header>
    <ul class="list">
      <li v-for="item in licenses" :key="`${item.name}@${item.version}`" class="row">
        <span>{{ item.name }} <span class="muted">{{ item.version }}</span></span>
        <span class="muted">{{ item.license }}</span>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.licenses {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-height: 0;
  padding: 12px 24px 0;
}

.head {
  display: flex;
  align-items: center;
  gap: 12px;
  padding-bottom: 10px;
}

.back {
  padding: 5px 12px 5px 10px;
  font-size: 12px;
}

path {
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.title {
  font-size: 13px;
  font-weight: 600;
}

/* Right padding keeps macOS's overlay scrollbar off the license column */
.list {
  flex: 1;
  padding: 0 14px 0 0;
  overflow-y: auto;
  list-style: none;
}

.row {
  display: flex;
  justify-content: space-between;
  gap: 16px;
  padding: 5px 0;
  border-top: 1px solid var(--border);
  font-size: 12px;
}

.muted {
  color: var(--muted);
}
</style>
