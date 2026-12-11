<script setup lang="ts">
import useAppView from './hooks/pages/useAppView'
import ConnectedView from './views/ConnectedView.vue'
import IphoneReady from './views/IphoneReady.vue'
import IphoneSetup from './views/IphoneSetup.vue'
import PairDevice from './views/PairDevice.vue'
import PairWithCode from './views/PairWithCode.vue'
import SettingsView from './views/SettingsView.vue'
import UsbSetup from './views/UsbSetup.vue'

const { view, connectHost, canGoBack, showCodeView, pairAnother, pairFirst } = useAppView()
</script>

<template>
  <PairDevice
    v-if="view === 'qr'"
    :can-go-back="canGoBack"
    @switch="showCodeView()"
    @usb="view = 'usb'"
    @iphone="view = 'iphone'"
    @paired="showCodeView"
    @connected="view = 'connected'"
    @back="view = 'connected'"
  />
  <PairWithCode
    v-else-if="view === 'code'"
    :connect-host="connectHost"
    :can-go-back="canGoBack"
    @switch="view = 'qr'"
    @usb="view = 'usb'"
    @iphone="view = 'iphone'"
    @connected="view = 'connected'"
    @back="view = 'connected'"
  />
  <ConnectedView
    v-else-if="view === 'connected'"
    @pair="pairAnother"
    @empty="pairFirst"
    @settings="view = 'settings'"
  />
  <IphoneSetup
    v-else-if="view === 'iphone'"
    @back="view = 'qr'"
    @continue="view = 'iphone-ready'"
  />
  <IphoneReady
    v-else-if="view === 'iphone-ready'"
    :can-go-back="canGoBack"
    @back="view = canGoBack ? 'connected' : 'qr'"
  />
  <UsbSetup v-else-if="view === 'usb'" @back="view = 'qr'" @connected="view = 'connected'" />
  <SettingsView v-else-if="view === 'settings'" @back="view = 'connected'" />
</template>
