<script setup lang="ts">
import { isMac } from '../utils/platform'

const emit = defineEmits(['iphone'])
</script>

<template>
  <button v-if="isMac" type="button" class="btn" @click="emit('iphone')">Set up an iPhone</button>
  <p v-else class="note">Debugging an iPhone needs a Mac with Safari.</p>
</template>
