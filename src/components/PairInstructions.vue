<script setup lang="ts">
interface IPairInstructionsProps {
  title: string
  switchLabel: string
}

defineProps<IPairInstructionsProps>()
const emit = defineEmits(['switch'])
</script>

<template>
  <section class="instructions">
    <header class="heading">
      <h1>{{ title }}</h1>
      <p><slot name="subtitle" /></p>
    </header>
    <ol class="steps">
      <slot />
    </ol>
    <div class="alternatives">
      <button type="button" class="btn" @click="emit('switch')">{{ switchLabel }}</button>
      <p class="note">Using an iPhone? On a Mac, Safari’s Develop menu already does this.</p>
    </div>
  </section>
</template>

<style scoped>
.instructions {
  display: flex;
  flex-direction: column;
  gap: 24px;
  width: 400px;
}

.heading {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

h1 {
  font-size: 28px;
  font-weight: 600;
  letter-spacing: -0.015em;
}

.heading p {
  font-size: 14px;
  line-height: 1.45;
  color: var(--muted);
}

.steps {
  display: flex;
  flex-direction: column;
  gap: 20px;
  padding: 0;
  list-style: none;
  counter-reset: step;
}

.alternatives {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 12px;
  padding-top: 24px;
  border-top: 1px solid var(--border);
}

.note {
  font-size: 12px;
  color: var(--muted);
}
</style>
