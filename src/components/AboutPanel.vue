<script setup lang="ts">
import appIcon from '../../src-tauri/icons/128x128@2x.png'
import useAboutPanel from '../hooks/components/useAboutPanel'
import LicensesPanel from './LicensesPanel.vue'

const { version, showLicenses } = useAboutPanel()
</script>

<template>
  <LicensesPanel v-if="showLicenses" @back="showLicenses = false" />
  <section v-else class="about">
    <img :src="appIcon" alt="" width="64" height="64" />
    <h2 class="name">Pocket Inspect</h2>
    <p v-if="version" class="small">Version {{ version }}</p>
    <p>Debug web pages on your Android phone over Wi-Fi.</p>
    <p class="small notice">Includes Android Debug Bridge (adb), Apache License 2.0.</p>
    <button type="button" class="btn licenses" @click="showLicenses = true">
      Open-source licenses
    </button>
  </section>
</template>

<style scoped>
.about {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 24px 40px;
  font-size: 13px;
  text-align: center;
}

.name {
  margin-top: 4px;
  font-size: 17px;
  font-weight: 600;
}

.small {
  color: var(--muted);
  font-size: 12px;
}

.notice {
  margin-top: 8px;
}

.licenses {
  padding: 6px 12px;
  font-size: 12px;
}
</style>
