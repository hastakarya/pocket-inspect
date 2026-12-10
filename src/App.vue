<script setup lang="ts">
import useAppView from './hooks/pages/useAppView'
import ConnectedView from './views/ConnectedView.vue'
import PairDevice from './views/PairDevice.vue'
import PairWithCode from './views/PairWithCode.vue'
import SettingsView from './views/SettingsView.vue'

const { view, connectHost, canGoBack, showCodeView, pairAnother, pairFirst } = useAppView()
</script>

<template>
  <PairDevice
    v-if="view === 'qr'"
    :can-go-back="canGoBack"
    @switch="showCodeView()"
    @paired="showCodeView"
    @connected="view = 'connected'"
    @back="view = 'connected'"
  />
  <PairWithCode
    v-else-if="view === 'code'"
    :connect-host="connectHost"
    :can-go-back="canGoBack"
    @switch="view = 'qr'"
    @connected="view = 'connected'"
    @back="view = 'connected'"
  />
  <ConnectedView
    v-else-if="view === 'connected'"
    @pair="pairAnother"
    @empty="pairFirst"
    @settings="view = 'settings'"
  />
  <SettingsView v-else-if="view === 'settings'" @back="view = 'connected'" />
</template>
