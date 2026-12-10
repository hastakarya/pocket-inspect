<script setup lang="ts">
interface IPairInstructionsProps {
  title: string
}

defineProps<IPairInstructionsProps>()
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
      <slot name="actions" />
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
  flex-wrap: wrap;
  align-items: center;
  gap: 12px 8px;
  padding-top: 24px;
  border-top: 1px solid var(--border);
}
</style>
