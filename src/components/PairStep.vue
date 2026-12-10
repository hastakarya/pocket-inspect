<script setup lang="ts">
interface IPairStepProps {
  title: string
  done?: boolean
}

defineProps<IPairStepProps>()
</script>

<template>
  <li class="step" :class="{ done }">
    <div class="text">
      <strong>{{ title }}</strong>
      <p><slot /></p>
      <slot name="action" />
    </div>
  </li>
</template>

<style scoped>
.step {
  display: flex;
  gap: 12px;
  counter-increment: step;
}

.step::before {
  content: counter(step);
  display: grid;
  flex: none;
  place-items: center;
  width: 26px;
  height: 26px;
  font-size: 12px;
  font-weight: 700;
  color: var(--accent);
  background: var(--selected);
  border-radius: 50%;
}

.step.done::before {
  content: '✓';
  color: var(--surface);
  background: var(--success);
}

.text {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 3px;
  padding-top: 2px;
}

strong {
  font-size: 14px;
  font-weight: 500;
}

:slotted(.btn) {
  margin-top: 4px;
  padding: 5px 10px;
  font-size: 12px;
}

p {
  font-size: 13px;
  line-height: 1.45;
  color: var(--muted);
}
</style>
