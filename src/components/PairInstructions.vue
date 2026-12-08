<script setup lang="ts">
import PairStep from './PairStep.vue'
</script>

<template>
  <section class="instructions">
    <header class="heading">
      <h1>Pair an Android phone</h1>
      <p>
        Android 11 or later. Your phone and this computer need to be on the same Wi-Fi network.
      </p>
    </header>
    <ol class="steps">
      <PairStep title="Turn on Wireless debugging">
        Settings → Developer options → Wireless debugging. No Developer options?
        In About phone, tap Build number 7 times.
      </PairStep>
      <PairStep title="Tap Pair device with QR code">
        It’s on the Wireless debugging screen.
      </PairStep>
      <PairStep title="Scan the code on the left">
        The phone connects by itself. You pair once per computer.
      </PairStep>
    </ol>
    <div class="alternatives">
      <!-- TODO: enable when the Pair with code screen (05) is built -->
      <button type="button" disabled title="Coming soon">Pair with a 6-digit code instead</button>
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

button {
  padding: 8px 14px;
  font: inherit;
  font-size: 13px;
  font-weight: 500;
  color: var(--text);
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 8px;
}

button:disabled {
  opacity: 0.6;
}

.note {
  font-size: 12px;
  color: var(--muted);
}
</style>
