<template>
  <section class="page h-full flex flex-col overflow-hidden bg-surface">
    <div class="max-w-3xl mx-auto h-full flex flex-col w-full">
      <header class="flex-none p-5 pb-3">
        <div class="flex items-center gap-4">
          <RouterLink
            to="/settings"
            :aria-label="$t('back')"
            class="inline-flex p-2 -ml-2 rounded-full text-on-surface hover:bg-on-surface/10 transition-colors"
          >
            <ArrowLeftIcon class="w-6 h-6 rtl:rotate-180" />
          </RouterLink>
          <h1 class="text-xl font-semibold text-on-surface">{{ $t('settingsModeZoneTitle') }}</h1>
        </div>
      </header>

      <div class="scrollbar-hidden pb-safe-nav flex-1 min-h-0 overflow-y-scroll px-5">
        <div class="pb-4 space-y-6">
          <section class="space-y-2" data-setting="operation-mode">
            <div class="flex items-center gap-2 px-4">
              <h2 class="text-on-surface-variant text-sm font-medium">{{ $t('opMode') }}</h2>
              <button
                type="button"
                class="text-on-surface-variant hover:text-on-surface transition-colors"
                :aria-label="$t('infoModals.modeOptions.title')"
                @click="showInfo('modeOptions')"
              >
                <InformationOutlineIcon :size="18" />
              </button>
            </div>
            <div role="radiogroup" :aria-label="$t('opMode')">
              <div class="px-4 py-3.5 cursor-pointer transition-colors bg-transparent">
                <RadioButton
                  name="operation-mode"
                  value="automatic"
                  :model-value="thermal.mode"
                  :label="$t('modeAutomatic')"
                  @update:model-value="updateMode"
                />
              </div>
              <div class="px-4 py-3.5 cursor-pointer transition-colors bg-transparent">
                <RadioButton
                  name="operation-mode"
                  value="static"
                  :model-value="thermal.mode"
                  :label="$t('modeStatic')"
                  @update:model-value="updateMode"
                />
              </div>
            </div>
          </section>

          <section class="space-y-2" data-setting="thermal-zone">
            <div class="flex items-center gap-2 px-4">
              <h2 class="text-on-surface-variant text-sm font-medium">{{ $t('thermZone') }}</h2>
              <button
                type="button"
                class="text-on-surface-variant hover:text-on-surface transition-colors"
                :aria-label="$t('infoModals.thermalZone.title')"
                @click="showInfo('thermalZone')"
              >
                <InformationOutlineIcon :size="18" />
              </button>
            </div>
            <div role="radiogroup" :aria-label="$t('thermZone')">
              <div class="px-4 py-3.5 cursor-pointer transition-colors bg-transparent">
                <RadioButton
                  name="thermal-zone"
                  value="1"
                  :model-value="thermal.zone"
                  :label="$t('zoneKill')"
                  @update:model-value="updateZone"
                />
              </div>
              <div class="px-4 py-3.5 cursor-pointer transition-colors bg-transparent">
                <RadioButton
                  name="thermal-zone"
                  value="0"
                  :model-value="thermal.zone"
                  :label="$t('zoneSpoof')"
                  @update:model-value="updateZone"
                />
              </div>
            </div>
          </section>

          <section v-if="thermal.zone !== '1'" class="space-y-2" data-setting="thermal-policy">
            <div class="flex items-center gap-2 px-4">
              <h2 class="text-on-surface-variant text-sm font-medium">{{ $t('thermPolicy') }}</h2>
              <button
                type="button"
                class="text-on-surface-variant hover:text-on-surface transition-colors"
                :aria-label="$t('infoModals.zonePolicy.title')"
                @click="showInfo('zonePolicy')"
              >
                <InformationOutlineIcon :size="18" />
              </button>
            </div>
            <div role="radiogroup" :aria-label="$t('thermPolicy')">
              <div
                v-for="policy in policyOptions"
                :key="policy"
                class="px-4 py-3.5 cursor-pointer transition-colors bg-transparent"
              >
                <RadioButton
                  name="thermal-policy"
                  :value="policy"
                  :model-value="thermal.currentPolicy"
                  :label="policy"
                  @update:model-value="updatePolicy"
                />
              </div>
            </div>
          </section>
        </div>
      </div>
    </div>

    <InfoDialog :item="infoItem" :close-label="t('btnGotIt')" @close="infoItem = null" />
  </section>
</template>

<script setup>
import { computed, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { useI18n } from 'vue-i18n'
import InfoDialog from '../components/InfoDialog.vue'
import RadioButton from '../components/RadioButton.vue'
import ArrowLeftIcon from '../components/icons/ArrowLeft.vue'
import InformationOutlineIcon from '../components/icons/InformationOutline.vue'
import { toast } from '../services/ksuBridge.js'
import { useThermalStore } from '../stores/thermal.js'

const { t } = useI18n()
const thermal = useThermalStore()
const infoItem = ref(null)
const policyOptions = computed(() =>
  thermal.policyOptions.length ? thermal.policyOptions : ['stepwise'],
)

async function updateMode(mode) {
  try {
    await thermal.setMode(mode)
    toast(t('toastSaved'))
  } catch (error) {
    toast(`${t('toastFailed')}: ${error?.message || error}`)
  }
}

async function updateZone(zone) {
  try {
    await thermal.setConfig('ZONE', zone, 'zone')
    toast(t('toastSaved'))
  } catch (error) {
    toast(`${t('toastFailed')}: ${error?.message || error}`)
  }
}

async function updatePolicy(policy) {
  try {
    await thermal.setZonePolicy(thermal.zone, policy)
    toast(t('toastPolicyUpdated'))
  } catch (error) {
    toast(`${t('toastFailed')}: ${error?.message || error}`)
  }
}

function showInfo(key) {
  infoItem.value = {
    title: t(`infoModals.${key}.title`),
    text: t(`infoModals.${key}.text`),
  }
}
</script>
