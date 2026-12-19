<template>
  <header class="sticky top-0 z-40 bg-surface">
    <div class="mx-auto flex max-w-3xl items-center gap-3 px-4 pb-2 pt-3">
      <RouterLink
        v-if="backTo"
        :to="backTo"
        :aria-label="$t('back')"
        class="pressable inline-flex h-10 w-10 shrink-0 items-center justify-center rounded-full text-on-surface hover:bg-on-surface/5"
      >
        <ArrowLeftIcon class="h-6 w-6 rtl:rotate-180" />
      </RouterLink>
      <h1 v-if="!large" class="min-w-0 flex-1 truncate text-title3 text-on-background">
        {{ title }}
      </h1>
      <div v-else class="min-w-0 flex-1"></div>
      <slot name="actions" />
    </div>
    <div v-if="large" class="mx-auto max-w-3xl px-4 pb-3">
      <h1 class="text-title1 text-on-background">{{ title }}</h1>
    </div>
  </header>
</template>

<script setup>
import { RouterLink } from 'vue-router'
import ArrowLeftIcon from './icons/ArrowLeft.vue'

defineProps({
  title: {
    type: String,
    default: '',
  },
  backTo: {
    type: String,
    default: '',
  },
  large: {
    type: Boolean,
    default: false,
  },
})
</script>
