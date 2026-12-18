<template>
  <section class="page h-full flex flex-col overflow-hidden bg-surface">
    <div class="sticky top-0 z-10 bg-background">
      <div class="max-w-3xl mx-auto p-5 pb-3">
        <div class="flex justify-between items-center text-on-surface">
          <h1 class="text-xl font-semibold">{{ $t('navSettings') }}</h1>
        </div>
      </div>
    </div>

    <div
      ref="scrollContainer"
      class="scrollbar-hidden pb-safe-nav flex-1 min-h-0 overflow-y-scroll"
      @pointerdown.capture="captureScrollPosition"
      @focusin="restoreScrollPosition"
    >
      <div class="max-w-3xl mx-auto p-5 py-1">
        <h2 class="px-4 py-2 mb-1 text-sm font-medium text-on-surface-variant">
          {{ $t('asSectionPref') }}
        </h2>
        <div class="space-y-1.5 mb-4">
          <div v-for="item in preferenceItems" :key="item.to" class="md3-list">
            <RouterLink :to="item.to" class="md3-list-item block">
              <div class="flex items-center justify-between px-5 py-4">
                <div class="flex items-center gap-4 min-w-0">
                  <div
                    class="w-10 h-10 rounded-full bg-primary-container flex items-center justify-center shrink-0"
                  >
                    <component :is="item.icon" class="w-5 h-5 text-on-primary-container" />
                  </div>
                  <div class="min-w-0">
                    <h3 class="text-sm font-medium text-on-surface">{{ $t(item.title) }}</h3>
                    <p class="text-xs text-on-surface-variant mt-1 line-clamp-2">
                      {{ $t(item.description) }}
                    </p>
                  </div>
                </div>
                <div
                  class="w-7 h-7 rounded-full bg-surface-dim flex items-center justify-center shrink-0 ms-3"
                >
                  <ChevronRightIcon class="text-on-surface-variant" :size="22" />
                </div>
              </div>
            </RouterLink>
          </div>
        </div>

        <h2 class="px-4 py-2 mb-1 text-sm font-medium text-on-surface-variant">
          {{ $t('settingsSectionOthers') }}
        </h2>
        <div class="space-y-1.5 mb-4">
          <div class="md3-list">
            <Ripple
              as="button"
              type="button"
              data-action="save-log"
              class="md3-list-item block w-full text-left"
              @click="saveLogOpen = true"
            >
              <div class="flex items-center justify-between px-5 py-4">
                <div class="flex items-center gap-4 min-w-0">
                  <div
                    class="w-10 h-10 rounded-full bg-primary-container flex items-center justify-center shrink-0"
                  >
                    <ContentSaveIcon class="w-5 h-5 text-on-primary-container" />
                  </div>
                  <div class="min-w-0">
                    <h3 class="text-sm font-medium text-on-surface">{{ $t('saveLogTitle') }}</h3>
                    <p class="text-xs text-on-surface-variant mt-1 line-clamp-2">
                      {{ $t('saveLogDesc') }}
                    </p>
                  </div>
                </div>
                <div
                  class="w-7 h-7 rounded-full bg-surface-dim flex items-center justify-center shrink-0 ms-3"
                >
                  <ChevronRightIcon class="text-on-surface-variant" :size="22" />
                </div>
              </div>
            </Ripple>
          </div>

          <div class="md3-list">
            <RouterLink to="/settings/developer" class="md3-list-item block">
              <div class="flex items-center justify-between px-5 py-4">
                <div class="flex items-center gap-4 min-w-0">
                  <div
                    class="w-10 h-10 rounded-full bg-primary-container flex items-center justify-center shrink-0"
                  >
                    <ConsoleIcon class="w-5 h-5 text-on-primary-container" />
                  </div>
                  <div class="min-w-0">
                    <h3 class="text-sm font-medium text-on-surface">{{ $t('setSectionDev') }}</h3>
                    <p class="text-xs text-on-surface-variant mt-1 line-clamp-2">
                      {{ $t('settingsDeveloperDesc') }}
                    </p>
                  </div>
                </div>
                <div
                  class="w-7 h-7 rounded-full bg-surface-dim flex items-center justify-center shrink-0 ms-3"
                >
                  <ChevronRightIcon class="text-on-surface-variant" :size="22" />
                </div>
              </div>
            </RouterLink>
          </div>
        </div>
      </div>
    </div>

    <SaveLogModal :open="saveLogOpen" @close="saveLogOpen = false" />
  </section>
</template>

<script setup>
import { ref } from 'vue'
import Ripple from '../components/Ripple.vue'
import SaveLogModal from '../components/SaveLogModal.vue'
import { useScrollRetention } from '../composables/useScrollRetention.js'
import ChevronRightIcon from '../components/icons/ChevronRight.vue'
import ConsoleIcon from '../components/icons/Console.vue'
import ContentSaveIcon from '../components/icons/ContentSave.vue'
import FeatherIcon from '../components/icons/Feather.vue'
import LanguageIcon from '../components/icons/Language.vue'
import StarIcon from '../components/icons/Star.vue'
import TuneIcon from '../components/icons/Tune.vue'

const preferenceItems = [
  {
    to: '/settings/thermal',
    icon: FeatherIcon,
    title: 'settingsThermalTitle',
    description: 'settingsThermalDesc',
  },
  {
    to: '/settings/mode-zone',
    icon: TuneIcon,
    title: 'settingsModeZoneTitle',
    description: 'settingsModeZoneDesc',
  },
  {
    to: '/settings/appearance',
    icon: StarIcon,
    title: 'setSectionAppearance',
    description: 'settingsAppearanceDesc',
  },
  {
    to: '/settings/language',
    icon: LanguageIcon,
    title: 'setLang',
    description: 'settingsLanguageDesc',
  },
]

const saveLogOpen = ref(false)
const { scrollContainer, captureScrollPosition, restoreScrollPosition } = useScrollRetention()
</script>
