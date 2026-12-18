<template>
  <section class="page h-full flex flex-col overflow-hidden bg-surface">
    <div class="max-w-3xl mx-auto h-full flex flex-col w-full">
      <header class="flex-none p-5 pb-3">
        <RouterLink
          to="/settings"
          :aria-label="$t('back')"
          class="inline-flex p-2 -ml-2 rounded-full text-on-surface hover:bg-on-surface/10 transition-colors"
        >
          <ArrowLeftIcon class="w-6 h-6 rtl:rotate-180" />
        </RouterLink>
      </header>

      <div class="scrollbar-hidden pb-safe-nav flex-1 min-h-0 overflow-y-scroll px-5">
        <div class="pb-4 space-y-6">
          <h1 class="text-4xl text-on-surface mt-12 mb-6">{{ $t('settingsThermalTitle') }}</h1>

          <div class="space-y-4">
            <div
              class="bg-primary-container rounded-3xl p-5 -mx-1.5 flex items-center justify-between gap-4"
              data-setting="aggressive"
            >
              <div class="flex items-center gap-2 min-w-0">
                <h2 class="text-base font-medium text-on-primary-container">{{ $t('aggMode') }}</h2>
                <button
                  type="button"
                  class="text-on-primary-container/80 hover:text-on-primary-container transition-colors shrink-0"
                  :aria-label="$t('infoModals.aggressive.title')"
                  @click="showInfo('aggressive')"
                >
                  <InformationOutlineIcon :size="18" />
                </button>
              </div>
              <ToggleSwitch
                :model-value="thermal.hal"
                :label="$t('aggMode')"
                @update:model-value="updateConfig('HAL', $event, 'hal')"
              />
            </div>

            <div
              v-if="thermal.hal"
              class="bg-primary-container rounded-3xl p-5 -mx-1.5 flex items-center justify-between gap-4"
              data-setting="disable-hal"
            >
              <div class="flex items-center gap-2 min-w-0">
                <h2 class="text-base font-medium text-on-primary-container">{{ $t('disableHal') }}</h2>
                <button
                  type="button"
                  class="text-on-primary-container/80 hover:text-on-primary-container transition-colors shrink-0"
                  :aria-label="$t('infoModals.disableHal.title')"
                  @click="showInfo('disableHal')"
                >
                  <InformationOutlineIcon :size="18" />
                </button>
              </div>
              <ToggleSwitch
                :model-value="thermal.aggHal"
                :label="$t('disableHal')"
                @update:model-value="updateConfig('AggHal', $event, 'aggHal')"
              />
            </div>

            <div
              class="bg-primary-container rounded-3xl p-5 -mx-1.5 flex items-center justify-between gap-4"
              data-setting="disable-panic"
            >
              <div class="flex items-center gap-2 min-w-0">
                <h2 class="text-base font-medium text-on-primary-container">{{ $t('disablePanic') }}</h2>
                <button
                  type="button"
                  class="text-on-primary-container/80 hover:text-on-primary-container transition-colors shrink-0"
                  :aria-label="$t('infoModals.kernelPanic.title')"
                  @click="showInfo('kernelPanic')"
                >
                  <InformationOutlineIcon :size="18" />
                </button>
              </div>
              <ToggleSwitch
                :model-value="thermal.disablePanic"
                :label="$t('disablePanic')"
                @update:model-value="updatePanic"
              />
            </div>

            <div
              v-if="thermal.fastChargeSupported && thermal.mode === 'automatic'"
              class="bg-primary-container rounded-3xl p-5 -mx-1.5 flex items-center justify-between gap-4"
              data-setting="fast-charge"
            >
              <div class="flex items-center gap-2 min-w-0">
                <h2 class="text-base font-medium text-on-primary-container">{{ $t('fastCharge') }}</h2>
                <button
                  type="button"
                  class="text-on-primary-container/80 hover:text-on-primary-container transition-colors shrink-0"
                  :aria-label="$t('infoModals.fastCharge.title')"
                  @click="showInfo('fastCharge')"
                >
                  <InformationOutlineIcon :size="18" />
                </button>
              </div>
              <ToggleSwitch
                :model-value="thermal.charge"
                :label="$t('fastCharge')"
                @update:model-value="updateConfig('Charge', $event, 'charge')"
              />
            </div>
          </div>

          <div>
            <InformationOutlineIcon :size="22" class="text-on-surface-variant my-6" />
            <p class="text-sm text-on-surface-variant leading-relaxed">
              {{ $t('settingsThermalNote') }}
            </p>
          </div>
        </div>
      </div>
    </div>

    <InfoDialog :item="infoItem" @close="infoItem = null" />
  </section>
</template>

<script setup>
import { ref } from 'vue'
import { RouterLink } from 'vue-router'
import { useI18n } from 'vue-i18n'
import InfoDialog from '../components/InfoDialog.vue'
import ToggleSwitch from '../components/ToggleSwitch.vue'
import ArrowLeftIcon from '../components/icons/ArrowLeft.vue'
import InformationOutlineIcon from '../components/icons/InformationOutline.vue'
import { toast } from '../services/ksuBridge.js'
import { useThermalStore } from '../stores/thermal.js'

const { t } = useI18n()
const thermal = useThermalStore()
const infoItem = ref(null)

async function updateConfig(key, enabled, stateKey) {
  try {
    await thermal.setConfig(key, enabled ? '1' : '0', stateKey)
    toast(t('toastSaved'))
  } catch (error) {
    toast(`${t('toastFailed')}: ${error?.message || error}`)
  }
}

async function updatePanic(enabled) {
  try {
    await thermal.setPanicDisabled(enabled)
    toast(t('toastSaved'))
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
