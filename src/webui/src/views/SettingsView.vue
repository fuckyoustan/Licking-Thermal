<template>
  <section class="page-screen">
    <PageHeader :title="t('navSettings')" />
    <div class="page-scroll">
      <div class="page-content settings-content">
        <section class="content-section">
          <h2 class="section-label">{{ t('thermalConfig') }}</h2>
          <div class="surface-card preference-list">
            <PreferenceRow :label="t('aggMode')" :info="'aggressive'" setting="aggressive" @info="showInfo">
              <SwitchControl :model-value="thermal.hal" :label="t('aggMode')" @update:model-value="(value) => updateConfig('HAL', value, 'hal')" />
            </PreferenceRow>
            <PreferenceRow v-if="thermal.hal" :label="t('disableHal')" :info="'disableHal'" setting="disable-hal" @info="showInfo">
              <SwitchControl :model-value="thermal.aggHal" :label="t('disableHal')" @update:model-value="(value) => updateConfig('AggHal', value, 'aggHal')" />
            </PreferenceRow>
            <PreferenceRow :label="t('disablePanic')" :info="'kernelPanic'" setting="disable-panic" @info="showInfo">
              <SwitchControl :model-value="thermal.disablePanic" :label="t('disablePanic')" @update:model-value="updatePanic" />
            </PreferenceRow>
            <PreferenceRow v-if="thermal.fastChargeSupported && thermal.mode === 'automatic'" :label="t('fastCharge')" :info="'fastCharge'" setting="fast-charge" @info="showInfo">
              <SwitchControl :model-value="thermal.charge" :label="t('fastCharge')" @update:model-value="(value) => updateConfig('Charge', value, 'charge')" />
            </PreferenceRow>
            <PreferenceRow :label="t('opMode')" :info="'modeOptions'" setting="operation-mode" @info="showInfo">
              <SelectControl :model-value="thermal.mode" :label="t('opMode')" :options="modeOptions" @update:model-value="updateMode" />
            </PreferenceRow>
            <PreferenceRow :label="t('thermZone')" :info="'thermalZone'" setting="thermal-zone" @info="showInfo">
              <SelectControl :model-value="thermal.zone" :label="t('thermZone')" :options="zoneOptions" @update:model-value="updateZone" />
            </PreferenceRow>
            <PreferenceRow v-if="thermal.zone !== '1'" :label="t('thermPolicy')" :info="'zonePolicy'" setting="thermal-policy" @info="showInfo">
              <SelectControl :model-value="thermal.currentPolicy" :label="t('thermPolicy')" :options="policyOptions" @update:model-value="updatePolicy" />
            </PreferenceRow>
          </div>
        </section>

        <section class="content-section">
          <h2 class="section-label">{{ t('setSectionAppearance') }}</h2>
          <div class="surface-card preference-list">
            <div class="banner-preview-row">
              <img :src="preferences.bannerSrc" alt="" @error="recoverBanner" />
              <div class="banner-preview-copy"><strong>{{ t('setBannerChange') }}</strong><span>{{ t('setBannerFormats') }}</span></div>
              <input ref="bannerInput" class="visually-hidden" type="file" accept="image/*,.ico" @change="chooseBanner" />
              <button class="secondary-button" type="button" @click="bannerInput?.click()">{{ t('setBannerChange') }}</button>
            </div>
            <button v-if="preferences.bannerIsCustom" class="danger-row" type="button" @click="preferences.resetBanner()">{{ t('setBannerReset') }}</button>
            <PreferenceRow :label="t('setMonet')" :summary="t('setMonetDesc')" setting="monet">
              <SwitchControl :model-value="preferences.monetEnabled" :label="t('setMonet')" @update:model-value="setMonet" />
            </PreferenceRow>
            <PreferenceRow :label="t('setBlur')" :summary="t('setBlurDesc')" setting="blur">
              <SwitchControl :model-value="preferences.blurMode !== 'off'" :label="t('setBlur')" @update:model-value="setBlurEnabled" />
            </PreferenceRow>
            <PreferenceRow v-if="preferences.blurMode !== 'off'" :label="t('setBlurMode')" setting="blur-mode">
              <SelectControl :model-value="preferences.blurMode" :label="t('setBlurMode')" :options="blurOptions" @update:model-value="preferences.setBlurMode" />
            </PreferenceRow>
          </div>
        </section>

        <section class="content-section">
          <h2 class="section-label">{{ t('setSectionGeneral') }}</h2>
          <div class="surface-card preference-list">
            <PreferenceRow :label="t('setLang')" setting="language">
              <SelectControl :model-value="preferences.language" :label="t('setLang')" :options="languageOptions" @update:model-value="preferences.setLanguage" />
            </PreferenceRow>
            <PreferenceRow :label="t('setFullscreen')" :summary="t('setFullscreenDesc')" setting="fullscreen">
              <SwitchControl :model-value="preferences.fullscreen" :label="t('setFullscreen')" @update:model-value="preferences.setFullscreen" />
            </PreferenceRow>
          </div>
        </section>

        <section class="content-section">
          <h2 class="section-label">{{ t('setSectionDev') }}</h2>
          <div class="surface-card developer-card">
            <img :src="developerAvatar" alt="" />
            <div class="developer-copy"><strong>@fuckyoustan</strong><span>{{ t('devDescFull') }}</span></div>
            <button class="secondary-button" type="button" @click="openExternal('https://github.com/fuckyoustan')">GitHub</button>
            <button class="primary-button" type="button" @click="openExternal('tg://resolve?domain=EverythingAboutArchive')">Telegram</button>
          </div>
        </section>
      </div>
    </div>
    <InfoDialog :item="infoItem" :close-label="t('btnGotIt')" @close="infoItem = null" />
  </section>
</template>

<script setup>
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { exec, toast } from '../services/ksuBridge.js'
import InfoDialog from '../components/InfoDialog.vue'
import PageHeader from '../components/PageHeader.vue'
import PreferenceRow from '../components/PreferenceRow.vue'
import SelectControl from '../components/SelectControl.vue'
import SwitchControl from '../components/SwitchControl.vue'
import { usePreferencesStore } from '../stores/preferences.js'
import { useThermalStore } from '../stores/thermal.js'

const { t } = useI18n()
const developerAvatar = `${import.meta.env.BASE_URL}assets/shit.jpg`
const thermal = useThermalStore()
const preferences = usePreferencesStore()
const bannerInput = ref(null)
const infoItem = ref(null)
const modeOptions = computed(() => [
  { value: 'automatic', label: t('modeAutomatic') === 'modeAutomatic' ? 'Auto (By App)' : t('modeAutomatic') },
  { value: 'static', label: t('modeStatic') === 'modeStatic' ? 'Static (Always On)' : t('modeStatic') },
])
const zoneOptions = computed(() => [
  { value: '1', label: t('zoneKill') === 'zoneKill' ? 'Kill Thermal Zone' : t('zoneKill') },
  { value: '0', label: t('zoneSpoof') === 'zoneSpoof' ? 'Spoof to 30°C' : t('zoneSpoof') },
])
const policyOptions = computed(() => thermal.policyOptions.map((value) => ({ value, label: value })))
const blurOptions = computed(() => [
  { value: 'gaussian', label: t('blurGaussian') },
  { value: 'progressive', label: t('blurProgressive') },
])
const languageOptions = [
  { value: 'en', label: 'English' },
  { value: 'id', label: 'Bahasa Indonesia' },
  { value: 'ja', label: '日本語' },
  { value: 'jv', label: 'Basa Jawa' },
]

function showInfo(key) {
  const title = t(`infoModals.${key}.title`)
  const text = t(`infoModals.${key}.text`)
  infoItem.value = { title, text }
}

async function updateConfig(key, enabled, stateKey) {
  try {
    await thermal.setConfig(key, enabled ? '1' : '0', stateKey)
    toast(t('toastSaved'))
  } catch (error) {
    toast(`${t('toastFailed')}: ${error?.message || ''}`)
  }
}

async function updatePanic(disabled) {
  try {
    await thermal.setPanicDisabled(disabled)
    toast(t('toastSaved'))
  } catch (error) {
    toast(`${t('toastFailed')}: ${error?.message || ''}`)
  }
}

async function updateMode(mode) {
  try {
    await thermal.setMode(mode)
    toast(t('toastSaved'))
  } catch (error) {
    toast(`${t('toastFailed')}: ${error?.message || ''}`)
  }
}

async function updateZone(zone) {
  try {
    await thermal.setConfig('ZONE', zone, 'zone')
    toast(t('toastSaved'))
  } catch (error) {
    toast(`${t('toastFailed')}: ${error?.message || ''}`)
  }
}

async function updatePolicy(policy) {
  try {
    await thermal.setZonePolicy(thermal.zone, policy)
    toast(t('toastPolicyUpdated'))
  } catch (error) {
    toast(`${t('toastFailed')}: ${error?.message || ''}`)
  }
}

function setMonet(enabled) {
  preferences.setMonetEnabled(enabled)
  toast(t(enabled ? 'toastMonetOn' : 'toastMonetOff'))
}

function setBlurEnabled(enabled) {
  preferences.setBlurMode(enabled ? 'gaussian' : 'off')
}

async function chooseBanner(event) {
  const [file] = event.target.files || []
  if (!file) return
  await preferences.saveBanner(file)
  event.target.value = ''
}

function recoverBanner() {
  if (!preferences.bannerIsCustom) return
  try {
    const cached = globalThis.localStorage?.getItem('licking_banner_data')
    preferences.setBanner(cached || './assets/banner.jpg', Boolean(cached))
  } catch {
    preferences.setBanner('./assets/banner.jpg', false)
  }
}

async function openExternal(url) {
  try {
    await exec(`am start -a android.intent.action.VIEW -d '${url.replaceAll("'", "'\\''")}'`)
  } catch (error) {
    toast(`${t('toastFailed')}: ${error?.message || ''}`)
  }
}
</script>
