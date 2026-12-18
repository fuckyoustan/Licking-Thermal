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
          <h1 class="text-xl font-semibold text-on-surface">{{ $t('setSectionDev') }}</h1>
        </div>
      </header>

      <div class="scrollbar-hidden pb-safe-nav flex-1 min-h-0 overflow-y-scroll px-5">
        <div class="max-w-3xl mx-auto pb-4 space-y-6">
          <div class="flex items-center gap-4 pt-2">
            <img
              :src="developerAvatar"
              alt=""
              class="w-20 h-20 rounded-full object-cover shrink-0 bg-surface-container"
            />
            <div class="min-w-0">
              <h2 class="text-lg font-semibold text-on-surface">@fuckyoustan</h2>
              <p class="text-sm text-on-surface-variant">{{ $t('devDescFull') }}</p>
            </div>
          </div>

          <div class="space-y-2">
            <h2 class="text-on-surface-variant text-sm font-medium px-4">{{ $t('settingsLinks') }}</h2>
            <div class="md3-list">
              <Ripple
                v-for="link in links"
                :key="link.url"
                as="button"
                type="button"
                class="md3-list-item w-full text-left flex items-center justify-between px-5 py-4 text-on-surface"
                :data-external-url="link.url"
                @click="openLink(link.url)"
              >
                <span class="flex items-center gap-4 min-w-0">
                  <span
                    class="w-10 h-10 rounded-full bg-primary-container flex items-center justify-center shrink-0"
                  >
                    <OpenInNewIcon class="w-5 h-5 text-on-primary-container" />
                  </span>
                  <span class="min-w-0">
                    <span class="block text-sm font-medium text-on-surface">{{ link.label }}</span>
                    <span class="block text-xs text-on-surface-variant truncate mt-0.5">
                      {{ link.caption }}
                    </span>
                  </span>
                </span>
                <span
                  class="w-7 h-7 rounded-full bg-surface-dim flex items-center justify-center shrink-0 ms-3"
                >
                  <ChevronRightIcon class="text-on-surface-variant rtl:rotate-180" :size="22" />
                </span>
              </Ripple>
            </div>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>

<script setup>
import { RouterLink } from 'vue-router'
import { useI18n } from 'vue-i18n'
import Ripple from '../components/Ripple.vue'
import ArrowLeftIcon from '../components/icons/ArrowLeft.vue'
import ChevronRightIcon from '../components/icons/ChevronRight.vue'
import OpenInNewIcon from '../components/icons/OpenInNew.vue'
import { GITHUB_URL, TELEGRAM_URL, openUrl } from '../services/androidIntents.js'
import { toast } from '../services/ksuBridge.js'

const { t } = useI18n()
const developerAvatar = `${import.meta.env.BASE_URL}assets/shit.jpg`
const links = [
  { label: 'GitHub', caption: 'github.com/fuckyoustan', url: GITHUB_URL },
  { label: 'Telegram', caption: '@EverythingAboutArchive', url: TELEGRAM_URL },
]

async function openLink(url) {
  try {
    await openUrl(url)
  } catch (error) {
    toast(`${t('toastFailed')}: ${error?.message || error}`)
  }
}
</script>
