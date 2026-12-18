<template>
  <div class="app-shell">
    <main class="main-content">
      <RouterView v-slot="{ Component, route }">
        <Transition name="page-fade" mode="out-in">
          <KeepAlive>
            <component :is="Component" :key="route.path" />
          </KeepAlive>
        </Transition>
      </RouterView>
    </main>
    <AppNavigation />
    <div v-if="!ready" class="startup-scrim" role="status" aria-live="polite">
      <div class="startup-indicator" />
      <span>{{ $t('loading') }}</span>
    </div>
  </div>
</template>

<script setup>
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { useThermalStore } from '../stores/thermal.js'
import { usePreferencesStore } from '../stores/preferences.js'
import AppNavigation from './AppNavigation.vue'

const thermal = useThermalStore()
const preferences = usePreferencesStore()
const ready = ref(false)
let failsafe

onMounted(async () => {
  thermal.startStatusRefresh()
  failsafe = window.setTimeout(() => { ready.value = true }, 5000)
  await Promise.allSettled([thermal.load(), preferences.load()])
  ready.value = true
  window.clearTimeout(failsafe)
})

onBeforeUnmount(() => {
  window.clearTimeout(failsafe)
  thermal.stopStatusRefresh()
})
</script>
