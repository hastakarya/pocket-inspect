<script setup lang="ts">
import useAppView from './hooks/pages/useAppView'
import ConnectedView from './views/ConnectedView.vue'
import PairDevice from './views/PairDevice.vue'
import PairWithCode from './views/PairWithCode.vue'

const { view, connectHost, showCodeView } = useAppView()
</script>

<template>
  <PairDevice
    v-if="view === 'qr'"
    @switch="showCodeView()"
    @paired="showCodeView"
    @connected="view = 'connected'"
  />
  <PairWithCode
    v-else-if="view === 'code'"
    :connect-host="connectHost"
    @switch="view = 'qr'"
    @connected="view = 'connected'"
  />
  <ConnectedView v-else-if="view === 'connected'" @pair="view = 'qr'" />
</template>
