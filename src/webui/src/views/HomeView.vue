<template>
  <div class="page home-page h-full flex flex-col">
    <div class="sticky top-0 z-10 bg-background">
      <div class="max-w-3xl mx-auto p-5 pb-3">
        <div class="flex justify-between items-center text-on-surface">
          <h1 class="text-xl font-semibold">{{ t('navHome') }}</h1>
        </div>
      </div>
    </div>

    <div class="scrollbar-hidden pb-safe-nav flex-1 min-h-0 overflow-y-scroll">
      <div class="max-w-3xl mx-auto p-5 py-1">
        <div
          class="bg-secondary-container mb-4 p-4 rounded-xl flex items-center justify-between text-on-secondary-container"
          :data-home-status="thermal.status"
        >
          <img :src="avatarSrc" class="mx-2 w-22 h-22 rounded-full object-cover" alt="Licking Thermal" />
          <div class="flex-1 flex flex-col px-3">
            <span class="text-lg font-semibold">{{ statusLabel }}</span>
            <span class="text-xs pt-1 block">{{ pidLabel }}</span>
          </div>
        </div>

        <div class="mb-4 rounded-xl overflow-hidden bg-surface-container">
          <img :src="preferences.bannerSrc" class="w-full h-auto block" alt="" @error="recoverBanner" />
        </div>

        <div class="bg-surface-container mb-4 p-4 rounded-xl text-on-surface">
          <div v-for="row in infoRows" :key="row.key" class="py-2 px-2 flex items-start gap-4">
            <component :is="row.icon" class="text-primary mt-2 shrink-0" />
            <div>
              <h3 class="text-sm font-medium text-on-surface">{{ t(row.label) }}</h3>
              <span class="allow-copy text-xs text-on-surface-variant block mt-1">{{
                thermal.deviceInfo[row.key]
              }}</span>
            </div>
          </div>
        </div>

        <Ripple
          as="button"
          type="button"
          :data-external-url="SUPPORT_URL"
          class="cursor-pointer text-on-surface bg-surface-container mb-4 p-4 py-5 rounded-xl w-full text-left"
          @click="openSupport"
        >
          <h2 class="text-sm font-medium px-2 mb-1 relative z-10">{{ t('supportTitle') }}</h2>
          <p class="text-sm text-on-surface-variant px-2 mb-1 relative z-10">{{ t('supportDesc') }}</p>
        </Ripple>

        <Ripple
          as="button"
          type="button"
          data-action="save-log"
          class="cursor-pointer text-on-surface bg-surface-container mb-4 p-4 py-5 rounded-xl w-full text-left"
          @click="saveLogOpen = true"
        >
          <h2 class="text-sm font-medium px-2 mb-1 relative z-10">{{ t('saveLogTitle') }}</h2>
          <p class="text-sm text-on-surface-variant px-2 mb-1 relative z-10">{{ t('saveLogDesc') }}</p>
        </Ripple>
      </div>
    </div>

    <SaveLogModal :open="saveLogOpen" @close="saveLogOpen = false" />
  </div>
</template>

<script setup>
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { toast } from '../services/ksuBridge.js'
import { SUPPORT_URL, openUrl } from '../services/androidIntents.js'
import { usePreferencesStore } from '../stores/preferences.js'
import { useThermalStore } from '../stores/thermal.js'
import Ripple from '../components/Ripple.vue'
import SaveLogModal from '../components/SaveLogModal.vue'
import StarIcon from '../components/icons/Star.vue'
import StarlyGear from '../components/icons/StarlyGear.vue'
import AndroidIcon from '../components/icons/Android.vue'
import ChipsetIcon from '../components/icons/Chipset.vue'
import ConsoleIcon from '../components/icons/Console.vue'

const { t } = useI18n()
const thermal = useThermalStore()
const preferences = usePreferencesStore()
const saveLogOpen = ref(false)

const avatarSrc = `${import.meta.env.BASE_URL}assets/shit.jpg`

const infoRows = [
  { key: 'version', label: 'infoVersionTitle', icon: StarIcon },
  { key: 'model', label: 'infoDeviceTitle', icon: StarlyGear },
  { key: 'android', label: 'infoAndroidTitle', icon: AndroidIcon },
  { key: 'chipset', label: 'infoChipsetTitle', icon: ChipsetIcon },
  { key: 'kernel', label: 'infoKernelTitle', icon: ConsoleIcon },
]

const statusLabel = computed(() => {
  if (thermal.loading) return t('loading')
  if (thermal.status === 'Horny') return t('statusActive')
  if (thermal.status === 'NotHorny') return t('statusBalanced')
  return t('statusDisabled')
})

const pidLabel = computed(() => (thermal.pid ? `PID: ${thermal.pid}` : 'PID: NULL'))

async function openSupport() {
  try {
    await openUrl(SUPPORT_URL)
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
