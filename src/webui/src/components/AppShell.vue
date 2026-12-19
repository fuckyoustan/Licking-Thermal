<template>
  <div class="app-shell copy-protected flex h-dvh flex-col overflow-hidden bg-surface text-on-background">
    <main class="main-content relative flex-1 overflow-hidden md:ml-20">
      <RouterView v-slot="{ Component }">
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
      class="fixed inset-0 z-60 flex flex-col items-center justify-center gap-3 bg-background text-on-surface-secondary"
    >
      <LoadingSpinner :size="40" class="text-primary" />
      <p class="text-body2">{{ $t('loading') }}</p>
    </div>
  </div>
</template>

<script setup>
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { RouterView, useRoute } from 'vue-router'
import AppNavigation from './AppNavigation.vue'
import LoadingSpinner from './LoadingSpinner.vue'
import { usePreferencesStore } from '../stores/preferences.js'
import { useThermalStore } from '../stores/thermal.js'
import { getPageTransition } from '../router/transitions.js'

const route = useRoute()
const thermal = useThermalStore()
const preferences = usePreferencesStore()

const ready = ref(false)
const transitionName = ref('')
let failsafeTimer = null

onMounted(async () => {
  thermal.startStatusRefresh()
  failsafeTimer = setTimeout(() => {
    ready.value = true
  }, 5000)

  await Promise.allSettled([thermal.load(), preferences.load()])

  if (failsafeTimer) clearTimeout(failsafeTimer)
  ready.value = true
})

onBeforeUnmount(() => {
  if (failsafeTimer) clearTimeout(failsafeTimer)
  thermal.stopStatusRefresh()
})

watch(
  () => route.path,
  (to, from) => {
    transitionName.value = getPageTransition(from, to)
  },
)
</script>
