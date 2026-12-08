<script setup lang="ts">
interface IPairStepProps {
  title: string
}

defineProps<IPairStepProps>()
</script>

<template>
  <li class="step">
    <div class="text">
      <strong>{{ title }}</strong>
      <p><slot /></p>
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

.text {
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding-top: 2px;
}

strong {
  font-size: 14px;
  font-weight: 500;
}

p {
  font-size: 13px;
  line-height: 1.45;
  color: var(--muted);
}
</style>
