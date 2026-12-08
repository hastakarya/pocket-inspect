<script setup lang="ts">
import useManualPairForm from '../hooks/components/useManualPairForm'
import BaseCard from './BaseCard.vue'

const {
  connectAddress, pairAddress, code, status, statusText, canSubmit, submit,
} = useManualPairForm()
</script>

<template>
  <BaseCard>
    <form class="form" @submit.prevent="submit">
      <label class="field">
        Connect address
        <input v-model="connectAddress" placeholder="192.168.1.20:42509" spellcheck="false">
      </label>
      <label class="field">
        Pairing address
        <input v-model="pairAddress" placeholder="192.168.1.20:37123" spellcheck="false">
      </label>
      <label class="field">
        Pairing code
        <input v-model="code" inputmode="numeric" maxlength="6" placeholder="123456">
      </label>
      <button type="submit" :disabled="!canSubmit">Pair</button>
      <p v-if="statusText" class="status" :data-state="status.state" role="status">
        {{ statusText }}
      </p>
    </form>
  </BaseCard>
</template>

<style scoped>
.form {
  display: flex;
  flex-direction: column;
  gap: 14px;
  width: 232px;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 13px;
  font-weight: 500;
}

input {
  padding: 8px 10px;
  font: 13px Menlo, monospace;
  color: var(--text);
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 8px;
}

input:focus-visible,
button:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 1px;
}

button {
  padding: 9px 14px;
  font: inherit;
  font-size: 13px;
  font-weight: 600;
  color: var(--on-accent);
  background: var(--accent);
  border: 0;
  border-radius: 8px;
  cursor: pointer;
}

button:disabled {
  opacity: 0.5;
  cursor: default;
}

.status {
  font-size: 13px;
  line-height: 1.45;
  color: var(--muted);
}

.status[data-state='connected'] {
  color: var(--success);
}

.status[data-state='failed'] {
  color: var(--danger);
}
</style>
