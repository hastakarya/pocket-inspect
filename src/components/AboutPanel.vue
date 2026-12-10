<script setup lang="ts">
import appIcon from '../../src-tauri/icons/128x128@2x.png'
import useAboutPanel from '../hooks/components/useAboutPanel'
import LicensesPanel from './LicensesPanel.vue'

const { version, showLicenses } = useAboutPanel()
</script>

<template>
  <LicensesPanel v-if="showLicenses" @back="showLicenses = false" />
  <section v-else class="about">
    <div class="lockup">
      <img :src="appIcon" alt="" width="48" height="48" />
      <h2 class="name">Pocket <span class="accent">Inspect</span></h2>
    </div>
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

/* Lockup D from the design's Logo page: icon beside the name on two lines */
.lockup {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 4px;
}

.name {
  display: flex;
  flex-direction: column;
  font-size: 19px;
  font-weight: 600;
  line-height: 22px;
  text-align: left;
}

.accent {
  color: var(--accent);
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
