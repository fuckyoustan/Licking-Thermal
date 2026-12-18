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
        <div class="max-w-3xl mx-auto pb-4">
          <h1 class="text-4xl text-on-surface mt-12 mb-6">{{ $t('setSectionAppearance') }}</h1>

          <div class="mb-4">
            <img
              :src="preferences.bannerSrc"
              alt=""
              class="w-full aspect-video object-cover rounded-3xl -mx-1.5 bg-surface-container"
              @error="recoverBanner"
            />
          </div>

          <div class="flex flex-wrap gap-3 mb-2">
            <input
              ref="bannerInput"
              type="file"
              accept="image/*,.ico"
              class="hidden"
              @change="chooseBanner"
            />
            <Ripple
              as="button"
              type="button"
              class="bg-primary text-on-primary px-6 py-3 rounded-full text-sm font-medium"
              @click="openBannerPicker"
            >
              {{ $t('setBannerChange') }}
            </Ripple>
            <Ripple
              v-if="preferences.bannerIsCustom"
              as="button"
              type="button"
              class="border border-outline text-on-surface px-6 py-3 rounded-full text-sm font-medium"
              @click="resetBanner"
            >
              {{ $t('setBannerReset') }}
            </Ripple>
          </div>
          <p class="text-xs text-on-surface-variant mb-8">{{ $t('setBannerFormats') }}</p>

          <div class="space-y-6">
            <div class="bg-primary-container rounded-3xl p-5 -mx-1.5" data-setting="monet">
              <div class="flex items-center justify-between gap-4">
                <div class="min-w-0">
                  <h2 class="text-base font-medium text-on-primary-container">{{ $t('setMonet') }}</h2>
                  <p class="text-sm text-on-primary-container/80 mt-1">{{ $t('setMonetDesc') }}</p>
                </div>
                <ToggleSwitch
                  :model-value="preferences.monetEnabled"
                  :label="$t('setMonet')"
                  @update:model-value="setMonet"
                />
              </div>
            </div>

            <div class="bg-primary-container rounded-3xl p-5 -mx-1.5" data-setting="blur">
              <div class="flex items-center justify-between gap-4">
                <div class="min-w-0">
                  <h2 class="text-base font-medium text-on-primary-container">{{ $t('setBlur') }}</h2>
                  <p class="text-sm text-on-primary-container/80 mt-1">{{ $t('setBlurDesc') }}</p>
                </div>
                <ToggleSwitch
                  :model-value="preferences.blurMode !== 'off'"
                  :label="$t('setBlur')"
                  @update:model-value="setBlurEnabled"
                />
              </div>
            </div>

            <div
              v-if="preferences.blurMode !== 'off'"
              class="bg-surface-container rounded-3xl p-3 -mx-1.5"
              data-setting="blur-mode"
            >
              <h3 class="px-4 pt-2 text-sm font-medium text-on-surface-variant">
                {{ $t('setBlurMode') }}
              </h3>
              <div class="mt-1" role="radiogroup" :aria-label="$t('setBlurMode')">
                <div
                  v-for="option in blurOptions"
                  :key="option.value"
                  class="px-4 py-3.5 cursor-pointer transition-colors bg-transparent"
                >
                  <RadioButton
                    name="blur-mode"
                    :value="option.value"
                    :model-value="preferences.blurMode"
                    :label="$t(option.label)"
                    @update:model-value="preferences.setBlurMode"
                  />
                </div>
              </div>
            </div>

            <div class="bg-primary-container rounded-3xl p-5 -mx-1.5" data-setting="fullscreen">
              <div class="flex items-center justify-between gap-4">
                <div class="min-w-0">
                  <h2 class="text-base font-medium text-on-primary-container">{{ $t('setFullscreen') }}</h2>
                  <p class="text-sm text-on-primary-container/80 mt-1">{{ $t('setFullscreenDesc') }}</p>
                </div>
                <ToggleSwitch
                  :model-value="preferences.fullscreen"
                  :label="$t('setFullscreen')"
                  @update:model-value="preferences.setFullscreen"
                />
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>

<script setup>
import { ref } from 'vue'
import { RouterLink } from 'vue-router'
import { useI18n } from 'vue-i18n'
import RadioButton from '../components/RadioButton.vue'
import Ripple from '../components/Ripple.vue'
import ToggleSwitch from '../components/ToggleSwitch.vue'
import ArrowLeftIcon from '../components/icons/ArrowLeft.vue'
import { toast } from '../services/ksuBridge.js'
import { usePreferencesStore } from '../stores/preferences.js'

const { t } = useI18n()
const preferences = usePreferencesStore()
const bannerInput = ref(null)
const blurOptions = [
  { value: 'gaussian', label: 'blurGaussian' },
  { value: 'progressive', label: 'blurProgressive' },
]

function setMonet(enabled) {
  preferences.setMonetEnabled(enabled)
  toast(t(enabled ? 'toastMonetOn' : 'toastMonetOff'))
}

function setBlurEnabled(enabled) {
  preferences.setBlurMode(enabled ? 'gaussian' : 'off')
}

function openBannerPicker() {
  bannerInput.value?.click()
}

async function chooseBanner(event) {
  const input = event.target
  const [file] = input.files || []
  if (!file) return
  await preferences.saveBanner(file)
  input.value = ''
}

async function resetBanner() {
  await preferences.resetBanner()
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
</script>
