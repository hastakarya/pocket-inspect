<script setup lang="ts">
import useAppView from './hooks/pages/useAppView'
import PairDevice from './views/PairDevice.vue'
import PairWithCode from './views/PairWithCode.vue'

const { view } = useAppView()
</script>

<template>
  <PairDevice v-if="view === 'qr'" @switch="view = 'code'" />
  <PairWithCode v-else @switch="view = 'qr'" />
</template>
