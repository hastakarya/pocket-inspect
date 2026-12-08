<script setup lang="ts">
import useAppView from './hooks/pages/useAppView'
import ConnectedView from './views/ConnectedView.vue'
import PairDevice from './views/PairDevice.vue'
import PairWithCode from './views/PairWithCode.vue'

const { view } = useAppView()
</script>

<template>
  <PairDevice v-if="view === 'qr'" @switch="view = 'code'" @connected="view = 'connected'" />
  <PairWithCode
    v-else-if="view === 'code'"
    @switch="view = 'qr'"
    @connected="view = 'connected'"
  />
  <ConnectedView v-else-if="view === 'connected'" @pair="view = 'qr'" />
</template>
