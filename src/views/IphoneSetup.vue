<script setup lang="ts">
import BackButton from '../components/BackButton.vue'
import IphoneCard from '../components/IphoneCard.vue'
import PairInstructions from '../components/PairInstructions.vue'
import PairStep from '../components/PairStep.vue'
import useIphoneSetup from '../hooks/pages/useIphoneSetup'

const emit = defineEmits(['back', 'continue'])
const { status, statusText, openApp } = useIphoneSetup()
</script>

<template>
  <main class="pair-view">
    <BackButton label="Back" @back="emit('back')" />
    <IphoneCard :state="status" :text="statusText" />
    <PairInstructions title="Set up an iPhone">
      <template #subtitle>
        Do this once per iPhone. After that, Safari’s Web Inspector debugs its pages over Wi-Fi.
      </template>
      <PairStep title="Connect it with a cable and tap Trust" :done="status === 'trusted'">
        <template v-if="status === 'trusted'">Done. The Mac trusts this iPhone now.</template>
        <template v-else>Unlock the iPhone. It asks once whether to trust this Mac.</template>
      </PairStep>
      <PairStep title="Turn on Web Inspector">
        On the iPhone: Settings → Apps → Safari → Advanced → Web Inspector.
      </PairStep>
      <PairStep title="Allow debugging over Wi-Fi">
        In Finder, select the iPhone and tick Show this iPhone when on Wi-Fi.
        <template #action>
          <button type="button" class="btn" @click="openApp('Finder')">Open Finder</button>
        </template>
      </PairStep>
      <PairStep title="Turn on Safari’s developer features">
        In Safari: Settings → Advanced → Show features for web developers.
        <template #action>
          <button type="button" class="btn" @click="openApp('Safari')">Open Safari</button>
        </template>
      </PairStep>
      <template #actions>
        <button
          type="button"
          class="btn btn-primary"
          :disabled="status !== 'trusted'"
          @click="emit('continue')"
        >
          Continue
        </button>
      </template>
    </PairInstructions>
  </main>
</template>
