<template>
  <div
    class="app-shell copy-protected min-h-screen flex flex-col bg-background text-on-background overflow-hidden"
  >
    <main class="main-content flex-1 md:ml-20 overflow-hidden relative">
      <RouterView v-slot="{ Component, route }">
        <Transition :name="transitionName">
          <KeepAlive>
            <component :is="Component" :key="route.path" />
          </KeepAlive>
        </Transition>
      </RouterView>
    </main>
    <AppNavigation />
    <div
      v-if="!ready"
      class="startup-scrim fixed inset-0 z-60 flex flex-col items-center justify-center gap-4 bg-background text-on-surface"
      role="status"
      aria-live="polite"
    >
      <LoadingSpinner :size="40" class="text-primary" />
      <span class="text-sm text-on-surface-variant">{{ $t('loading') }}</span>
    </div>
  </div>
</template>

<script setup>
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { usePreferencesStore } from '../stores/preferences.js'
import { useThermalStore } from '../stores/thermal.js'
import { getPageTransition } from '../router/transitions.js'
import AppNavigation from './AppNavigation.vue'
import LoadingSpinner from './LoadingSpinner.vue'

const route = useRoute()
const thermal = useThermalStore()
const preferences = usePreferencesStore()
const ready = ref(false)
const transitionName = ref('')
let failsafe

watch(
  () => route.path,
  (to, from) => {
    transitionName.value = getPageTransition(from, to)
  },
)

onMounted(async () => {
  thermal.startStatusRefresh()
  failsafe = window.setTimeout(() => {
    ready.value = true
  }, 5000)
  await Promise.allSettled([thermal.load(), preferences.load()])
  ready.value = true
  window.clearTimeout(failsafe)
})

onBeforeUnmount(() => {
  window.clearTimeout(failsafe)
  thermal.stopStatusRefresh()
})
</script>
