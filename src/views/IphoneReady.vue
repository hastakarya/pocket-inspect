<script setup lang="ts">
import BackButton from '../components/BackButton.vue'
import IphoneCard from '../components/IphoneCard.vue'
import PairInstructions from '../components/PairInstructions.vue'
import PairStep from '../components/PairStep.vue'
import useIphoneReady from '../hooks/pages/useIphoneReady'

interface IIphoneReadyProps {
  canGoBack: boolean
}

defineProps<IIphoneReadyProps>()
const emit = defineEmits(['back'])
const { error, openSafari } = useIphoneReady()
</script>

<template>
  <main class="pair-view">
    <BackButton :label="canGoBack ? 'Back to devices' : 'Back'" @back="emit('back')" />
    <IphoneCard state="ready" :text="error || 'iPhone set up'" />
    <PairInstructions title="iPhone ready">
      <template #subtitle>
        Inspect its pages with Safari’s Web Inspector. After step 3 it also works over Wi-Fi,
        so you can unplug the cable.
      </template>
      <PairStep title="Open a page on the iPhone">
        In Safari, or in an app that allows inspection.
      </PairStep>
      <PairStep title="Open Safari’s Develop menu on this Mac">
        Choose your iPhone, then the page. Web Inspector opens in its own window.
      </PairStep>
      <template #actions>
        <button type="button" class="btn btn-primary" @click="openSafari">Open Safari</button>
        <p class="note">Pages inside apps show up only if the app allows inspection.</p>
      </template>
    </PairInstructions>
  </main>
</template>
