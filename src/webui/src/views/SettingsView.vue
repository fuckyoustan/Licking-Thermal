<template>
  <section class="page flex h-full flex-col overflow-hidden bg-surface">
    <TopAppBar :title="$t('navSettings')" large />

    <div
      ref="scrollContainer"
      class="scrollbar-hidden flex-1 min-h-0 overflow-y-scroll px-4 pb-safe-nav"
      @pointerdown.capture="captureScrollPosition"
      @focusin="restoreScrollPosition"
    >
      <div class="mx-auto max-w-3xl space-y-5 pb-6">
        <!-- Thermal tweaks -->
        <section>
          <h2 class="px-3 pb-2 text-footnote font-medium text-on-surface-secondary">
            {{ $t('thermalConfig') }}
          </h2>
          <div class="divide-y divide-divider overflow-hidden rounded-[20px] bg-surface-container">
            <div
              class="flex items-center justify-between gap-4 px-4 py-3.5"
              data-setting="aggressive"
            >
              <div class="flex min-w-0 items-center gap-2">
                <span class="text-body text-on-surface">{{ $t('aggMode') }}</span>
                <button
                  type="button"
                  class="text-on-surface-variant-actions"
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
              class="flex items-center justify-between gap-4 px-4 py-3.5"
              data-setting="disable-hal"
            >
              <div class="flex min-w-0 items-center gap-2">
                <span class="text-body text-on-surface">{{ $t('disableHal') }}</span>
                <button
                  type="button"
                  class="text-on-surface-variant-actions"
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
              class="flex items-center justify-between gap-4 px-4 py-3.5"
              data-setting="disable-panic"
            >
              <div class="flex min-w-0 items-center gap-2">
                <span class="text-body text-on-surface">{{ $t('disablePanic') }}</span>
                <button
                  type="button"
                  class="text-on-surface-variant-actions"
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
              class="flex items-center justify-between gap-4 px-4 py-3.5"
              data-setting="fast-charge"
            >
              <div class="flex min-w-0 items-center gap-2">
                <span class="text-body text-on-surface">{{ $t('fastCharge') }}</span>
                <button
                  type="button"
                  class="text-on-surface-variant-actions"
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
          <p class="mt-2 px-3 text-footnote leading-relaxed text-on-surface-secondary">
            {{ $t('settingsThermalNote') }}
          </p>
        </section>

        <!-- Mode & Zone -->
        <section>
          <h2 class="px-3 pb-2 text-footnote font-medium text-on-surface-secondary">
            {{ $t('settingsModeZoneTitle') }}
          </h2>
          <div class="divide-y divide-divider overflow-hidden rounded-[20px] bg-surface-container">
            <div class="space-y-3 px-4 py-3.5" data-setting="operation-mode">
              <div class="flex items-center gap-2">
                <h3 class="text-body text-on-surface">{{ $t('opMode') }}</h3>
                <button
                  type="button"
                  class="text-on-surface-variant-actions"
                  :aria-label="$t('infoModals.modeOptions.title')"
                  @click="showInfo('modeOptions')"
                >
                  <InformationOutlineIcon :size="18" />
                </button>
              </div>
              <div class="space-y-3" role="radiogroup" :aria-label="$t('opMode')">
                <RadioButton
                  name="operation-mode"
                  value="automatic"
                  :model-value="thermal.mode"
                  :label="$t('modeAutomatic')"
                  @update:model-value="updateMode"
                />
                <RadioButton
                  name="operation-mode"
                  value="static"
                  :model-value="thermal.mode"
                  :label="$t('modeStatic')"
                  @update:model-value="updateMode"
                />
              </div>
            </div>

            <div class="space-y-3 px-4 py-3.5" data-setting="thermal-zone">
              <div class="flex items-center gap-2">
                <h3 class="text-body text-on-surface">{{ $t('thermZone') }}</h3>
                <button
                  type="button"
                  class="text-on-surface-variant-actions"
                  :aria-label="$t('infoModals.thermalZone.title')"
                  @click="showInfo('thermalZone')"
                >
                  <InformationOutlineIcon :size="18" />
                </button>
              </div>
              <div class="space-y-3" role="radiogroup" :aria-label="$t('thermZone')">
                <RadioButton
                  name="thermal-zone"
                  value="1"
                  :model-value="thermal.zone"
                  :label="$t('zoneKill')"
                  @update:model-value="updateZone"
                />
                <RadioButton
                  name="thermal-zone"
                  value="0"
                  :model-value="thermal.zone"
                  :label="$t('zoneSpoof')"
                  @update:model-value="updateZone"
                />
              </div>
            </div>

            <div
              v-if="thermal.zone !== '1'"
              class="space-y-3 px-4 py-3.5"
              data-setting="thermal-policy"
            >
              <div class="flex items-center gap-2">
                <h3 class="text-body text-on-surface">{{ $t('thermPolicy') }}</h3>
                <button
                  type="button"
                  class="text-on-surface-variant-actions"
                  :aria-label="$t('infoModals.zonePolicy.title')"
                  @click="showInfo('zonePolicy')"
                >
                  <InformationOutlineIcon :size="18" />
                </button>
              </div>
              <div class="space-y-3" role="radiogroup" :aria-label="$t('thermPolicy')">
                <RadioButton
                  v-for="policy in policyOptions"
                  :key="policy"
                  name="thermal-policy"
                  :value="policy"
                  :model-value="thermal.currentPolicy"
                  :label="policy"
                  @update:model-value="updatePolicy"
                />
              </div>
            </div>
          </div>
        </section>

        <!-- Appearance -->
        <section data-setting="appearance">
          <h2 class="px-3 pb-2 text-footnote font-medium text-on-surface-secondary">
            {{ $t('setSectionAppearance') }}
          </h2>
          <div class="divide-y divide-divider overflow-hidden rounded-[20px] bg-surface-container">
            <div class="flex items-center justify-between gap-4 px-4 py-3.5" data-setting="monet">
              <div class="min-w-0">
                <p class="text-body text-on-surface">{{ $t('setMonet') }}</p>
                <p class="text-footnote text-on-surface-secondary">{{ $t('setMonetDesc') }}</p>
              </div>
              <ToggleSwitch
                :model-value="preferences.monetEnabled"
                :label="$t('setMonet')"
                @update:model-value="setMonet"
              />
            </div>

            <div class="flex items-center justify-between gap-4 px-4 py-3.5" data-setting="blur">
              <div class="min-w-0">
                <p class="text-body text-on-surface">{{ $t('setBlur') }}</p>
                <p class="text-footnote text-on-surface-secondary">{{ $t('setBlurDesc') }}</p>
              </div>
              <ToggleSwitch
                :model-value="preferences.blurMode !== 'off'"
                :label="$t('setBlur')"
                @update:model-value="setBlurEnabled"
              />
            </div>

            <div
              v-if="preferences.blurMode !== 'off'"
              class="space-y-3 px-4 py-3.5"
              data-setting="blur-mode"
            >
              <h3 class="text-body text-on-surface">{{ $t('setBlurMode') }}</h3>
              <div class="space-y-3" role="radiogroup" :aria-label="$t('setBlurMode')">
                <RadioButton
                  name="blur-mode"
                  value="gaussian"
                  :model-value="preferences.blurMode"
                  :label="$t('blurGaussian')"
                  @update:model-value="preferences.setBlurMode"
                />
                <RadioButton
                  name="blur-mode"
                  value="progressive"
                  :model-value="preferences.blurMode"
                  :label="$t('blurProgressive')"
                  @update:model-value="preferences.setBlurMode"
                />
              </div>
            </div>

            <div
              class="flex items-center justify-between gap-4 px-4 py-3.5"
              data-setting="fullscreen"
            >
              <div class="min-w-0">
                <p class="text-body text-on-surface">{{ $t('setFullscreen') }}</p>
                <p class="text-footnote text-on-surface-secondary">{{ $t('setFullscreenDesc') }}</p>
              </div>
              <ToggleSwitch
                :model-value="preferences.fullscreen"
                :label="$t('setFullscreen')"
                @update:model-value="preferences.setFullscreen"
              />
            </div>
          </div>
        </section>

        <!-- Language -->
        <section>
          <h2 class="px-3 pb-2 text-footnote font-medium text-on-surface-secondary">
            {{ $t('setLang') }}
          </h2>
          <div
            class="divide-y divide-divider overflow-hidden rounded-[20px] bg-surface-container"
            data-setting="language"
          >
            <div v-for="option in languageOptions" :key="option.value" class="px-4 py-3.5">
              <RadioButton
                name="language"
                :value="option.value"
                :model-value="preferences.language"
                :label="option.label"
                @update:model-value="preferences.setLanguage"
              />
            </div>
          </div>
        </section>

        <!-- Others -->
        <section data-setting="developer">
          <h2 class="px-3 pb-2 text-footnote font-medium text-on-surface-secondary">
            {{ $t('settingsSectionOthers') }}
          </h2>
          <div class="divide-y divide-divider overflow-hidden rounded-[20px] bg-surface-container">
            <Ripple
              as="button"
              type="button"
              :data-external-url="SUPPORT_URL"
              class="flex w-full items-center gap-3 px-4 py-3.5 text-left"
              @click="openLink(SUPPORT_URL)"
            >
              <span
                class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-primary/10 text-primary"
              >
                <StarIcon :size="18" />
              </span>
              <span class="min-w-0 flex-1">
                <span class="block text-body font-medium text-on-surface">{{ $t('supportTitle') }}</span>
                <span class="block text-footnote text-on-surface-secondary">{{ $t('supportDesc') }}</span>
              </span>
              <ChevronRightIcon
                :size="20"
                class="shrink-0 text-on-surface-variant-actions rtl:rotate-180"
              />
            </Ripple>

            <Ripple
              as="button"
              type="button"
              data-action="save-log"
              class="flex w-full items-center gap-3 px-4 py-3.5 text-left"
              @click="saveLogOpen = true"
            >
              <span
                class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-primary/10 text-primary"
              >
                <ContentSaveIcon :size="18" />
              </span>
              <span class="min-w-0 flex-1">
                <span class="block text-body font-medium text-on-surface">{{ $t('saveLogTitle') }}</span>
                <span class="block text-footnote text-on-surface-secondary">{{ $t('saveLogDesc') }}</span>
              </span>
              <ChevronRightIcon
                :size="20"
                class="shrink-0 text-on-surface-variant-actions rtl:rotate-180"
              />
            </Ripple>

            <a
              :href="GITHUB_URL"
              :data-external-url="GITHUB_URL"
              class="pressable flex w-full items-center gap-3 px-4 py-3.5"
              @click.prevent="openLink(GITHUB_URL)"
            >
              <span
                class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-primary/10 text-primary"
              >
                <StarIcon :size="18" />
              </span>
              <span class="min-w-0 flex-1">
                <span class="block text-body font-medium text-on-surface">GitHub</span>
                <span class="block truncate text-footnote text-on-surface-secondary">
                  github.com/fuckyoustan
                </span>
              </span>
              <ChevronRightIcon
                :size="20"
                class="shrink-0 text-on-surface-variant-actions rtl:rotate-180"
              />
            </a>

            <a
              :href="TELEGRAM_URL"
              :data-external-url="TELEGRAM_URL"
              class="pressable flex w-full items-center gap-3 px-4 py-3.5"
              @click.prevent="openLink(TELEGRAM_URL)"
            >
              <span
                class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-primary/10 text-primary"
              >
                <OpenInNewIcon :size="18" />
              </span>
              <span class="min-w-0 flex-1">
                <span class="block text-body font-medium text-on-surface">Telegram</span>
                <span class="block truncate text-footnote text-on-surface-secondary">
                  @EverythingAboutArchive
                </span>
              </span>
              <ChevronRightIcon
                :size="20"
                class="shrink-0 text-on-surface-variant-actions rtl:rotate-180"
              />
            </a>
          </div>

          <div class="mt-2 flex items-center gap-4 rounded-[20px] bg-surface-container p-4">
            <img :src="avatarSrc" alt="" class="h-14 w-14 shrink-0 rounded-full object-cover" />
            <div class="min-w-0">
              <p class="text-title4 text-on-surface">@fuckyoustan</p>
              <p class="text-body2 text-on-surface-secondary">{{ $t('devDescFull') }}</p>
            </div>
          </div>
        </section>
      </div>
    </div>

    <SaveLogModal :open="saveLogOpen" @close="saveLogOpen = false" />
    <InfoDialog :item="infoItem" :close-label="$t('btnGotIt')" @close="infoItem = null" />
  </section>
</template>

<script setup>
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import InfoDialog from '../components/InfoDialog.vue'
import RadioButton from '../components/RadioButton.vue'
import Ripple from '../components/Ripple.vue'
import SaveLogModal from '../components/SaveLogModal.vue'
import ToggleSwitch from '../components/ToggleSwitch.vue'
import TopAppBar from '../components/TopAppBar.vue'
import ChevronRightIcon from '../components/icons/ChevronRight.vue'
import ContentSaveIcon from '../components/icons/ContentSave.vue'
import InformationOutlineIcon from '../components/icons/InformationOutline.vue'
import OpenInNewIcon from '../components/icons/OpenInNew.vue'
import StarIcon from '../components/icons/Star.vue'
import { useScrollRetention } from '../composables/useScrollRetention.js'
import { GITHUB_URL, SUPPORT_URL, TELEGRAM_URL, openUrl } from '../services/androidIntents.js'
import { toast } from '../services/ksuBridge.js'
import { usePreferencesStore } from '../stores/preferences.js'
import { useThermalStore } from '../stores/thermal.js'

const { t } = useI18n()
const thermal = useThermalStore()
const preferences = usePreferencesStore()
const { scrollContainer, captureScrollPosition, restoreScrollPosition } = useScrollRetention()

const saveLogOpen = ref(false)
const infoItem = ref(null)
  const avatarSrc = `${import.meta.env.BASE_URL}assets/shit.jpg`

const languageOptions = [
  { value: 'en', label: 'English' },
  { value: 'id', label: 'Bahasa Indonesia' },
  { value: 'ja', label: '日本語' },
  { value: 'jv', label: 'Basa Jawa' },
]

const policyOptions = computed(() =>
  thermal.policyOptions.length ? thermal.policyOptions : ['stepwise'],
)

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

function setMonet(enabled) {
  preferences.setMonetEnabled(enabled)
  toast(t(enabled ? 'toastMonetOn' : 'toastMonetOff'))
}

function setBlurEnabled(enabled) {
  preferences.setBlurMode(enabled ? 'gaussian' : 'off')
}

async function openLink(url) {
  try {
    await openUrl(url)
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
