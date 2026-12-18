<template>
  <section class="page-screen">
    <PageHeader :title="t('navHome')" />
    <div class="page-scroll">
      <div class="page-content home-content">
        <article class="status-card" :data-home-status="thermal.status">
          <div class="status-mark" aria-hidden="true">LT</div>
          <div class="status-copy">
            <strong>{{ statusLabel }}</strong>
            <span>{{ thermal.pid ? `PID: ${thermal.pid}` : 'PID: NULL' }}</span>
          </div>
          <span class="status-dot" :class="statusClass" aria-hidden="true" />
        </article>

        <article class="home-banner-card">
          <img
            :src="preferences.bannerSrc"
            alt="Licking Thermal banner"
            @error="recoverBanner"
          />
          <div class="banner-caption">
            <span>Licking Thermal</span>
            <strong>v{{ thermal.deviceInfo.version }}</strong>
          </div>
        </article>

        <section class="content-section" aria-labelledby="device-info-title">
          <h2 id="device-info-title" class="section-label">{{ t('infoDeviceTitle') }}</h2>
          <div class="surface-card device-grid">
            <div class="device-item">
              <span>{{ t('infoDeviceTitle') }}</span><strong>{{ thermal.deviceInfo.model }}</strong>
            </div>
            <div class="device-item">
              <span>{{ t('infoAndroidTitle') }}</span><strong>{{ thermal.deviceInfo.android }}</strong>
            </div>
            <div class="device-item">
              <span>{{ t('infoChipsetTitle') }}</span><strong>{{ thermal.deviceInfo.chipset }}</strong>
            </div>
            <div class="device-item">
              <span>{{ t('infoKernelTitle') }}</span><strong>{{ thermal.deviceInfo.kernel }}</strong>
            </div>
          </div>
        </section>

        <div class="surface-card action-card">
          <button class="action-row" type="button" @click="saveLog">
            <span class="action-copy"><strong>{{ t('saveLogTitle') }}</strong><small>{{ t('saveLogDesc') }}</small></span>
            <span aria-hidden="true">›</span>
          </button>
          <button class="action-row" type="button" data-external-url="https://t.me/EverythingAboutArchive/221" @click="openExternal('https://t.me/EverythingAboutArchive/221')">
            <span class="action-copy"><strong>{{ t('supportTitle') }}</strong><small>{{ t('supportDesc') }}</small></span>
            <span aria-hidden="true">›</span>
          </button>
        </div>
      </div>
    </div>
  </section>
</template>

<script setup>
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { exec, toast } from '../services/ksuBridge.js'
import PageHeader from '../components/PageHeader.vue'
import { usePreferencesStore } from '../stores/preferences.js'
import { useThermalStore } from '../stores/thermal.js'

const { t } = useI18n()
const thermal = useThermalStore()
const preferences = usePreferencesStore()
const statusLabel = computed(() => {
  if (thermal.loading) return t('loading')
  if (thermal.status === 'Horny') return t('statusActive')
  if (thermal.status === 'NotHorny') return t('statusBalanced')
  return t('statusDisabled')
})
const statusClass = computed(() => thermal.status === 'Horny' ? 'is-active' : thermal.status === 'NotHorny' ? 'is-balanced' : 'is-unknown')

async function saveLog() {
  try {
    await thermal.saveLog()
    toast(t('toastLogSaved'))
  } catch (error) {
    toast(error?.message === 'Log file not found' ? t('toastLogNotFound') : `${t('toastLogSaveFailed')}: ${error?.message || ''}`)
  }
}

async function openExternal(url) {
  try {
    await exec(`am start -a android.intent.action.VIEW -d '${url.replaceAll("'", "'\\''")}'`)
  } catch (error) {
    toast(`${t('toastFailed')}: ${error?.message || ''}`)
  }
}

function recoverBanner() {
  if (!preferences.bannerIsCustom) return
  try {
    const cached = globalThis.localStorage?.getItem('licking_banner_data')
    if (cached && preferences.bannerSrc !== cached) preferences.setBanner(cached, true)
    else preferences.setBanner('./assets/banner.jpg', false)
  } catch {
    preferences.setBanner('./assets/banner.jpg', false)
  }
}
</script>
