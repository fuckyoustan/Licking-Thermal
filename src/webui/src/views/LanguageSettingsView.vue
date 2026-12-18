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
          <h1 class="text-xl font-semibold text-on-surface">{{ $t('setLang') }}</h1>
        </div>
      </header>

      <div class="scrollbar-hidden pb-safe-nav flex-1 min-h-0 overflow-y-scroll px-5">
        <div class="max-w-3xl mx-auto pb-4">
          <div
            v-for="option in languageOptions"
            :key="option.value"
            class="px-4 py-3.5 cursor-pointer transition-colors bg-transparent"
          >
            <RadioButton
              name="language"
              :value="option.value"
              :model-value="preferences.language"
              :label="option.label"
              @update:model-value="preferences.setLanguage"
            />
          </div>
        </div>
      </div>
    </div>
  </section>
</template>

<script setup>
import { RouterLink } from 'vue-router'
import RadioButton from '../components/RadioButton.vue'
import ArrowLeftIcon from '../components/icons/ArrowLeft.vue'
import { usePreferencesStore } from '../stores/preferences.js'

const preferences = usePreferencesStore()
const languageOptions = [
  { value: 'en', label: 'English' },
  { value: 'id', label: 'Bahasa Indonesia' },
  { value: 'ja', label: '日本語' },
  { value: 'jv', label: 'Basa Jawa' },
]
</script>
