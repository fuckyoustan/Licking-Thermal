<template>
  <nav class="miuix-nav" :aria-label="$t('navigationLabel')">
    <div
      ref="barElement"
      class="nav-bar fixed inset-x-3 bottom-3 z-50 rounded-full border border-divider bg-surface-container shadow-xl md:hidden"
      :style="barStyle"
    >
      <div class="flex h-16 items-center justify-around">
        <RouterLink
          v-for="item in items"
          :key="item.to"
          v-slot="{ href, navigate }"
          :to="item.to"
          custom
        >
          <a
            :href="href"
            :aria-current="isActive(item) ? 'page' : undefined"
            class="pressable flex min-w-16 flex-col items-center justify-center gap-1 px-3 py-1.5"
            :class="isActive(item) ? 'text-primary' : 'text-on-surface-secondary'"
            @click="navigate"
          >
            <span
              class="flex h-8 items-center justify-center rounded-full px-4 transition-colors"
              :class="isActive(item) ? 'bg-primary text-on-primary' : 'bg-transparent'"
            >
              <component :is="item.icon" :size="22" :active="isActive(item)" />
            </span>
            <span v-if="isActive(item)" class="text-caption font-medium">{{ $t(item.label) }}</span>
            <span v-else class="sr-only">{{ $t(item.label) }}</span>
          </a>
        </RouterLink>
      </div>
    </div>

    <div
      class="nav-rail fixed bottom-0 left-0 top-0 z-50 hidden w-20 flex-col items-center border-r border-divider bg-surface md:flex"
      :style="railStyle"
    >
      <div class="flex w-full flex-1 flex-col items-center gap-2 py-4">
        <RouterLink
          v-for="item in items"
          :key="item.to"
          v-slot="{ href, navigate }"
          :to="item.to"
          custom
        >
          <a
            :href="href"
            :aria-current="isActive(item) ? 'page' : undefined"
            class="pressable flex w-full flex-col items-center justify-center gap-1 px-1 py-1.5"
            :class="isActive(item) ? 'text-primary' : 'text-on-surface-secondary'"
            @click="navigate"
          >
            <span
              class="flex h-8 items-center justify-center rounded-full px-4 transition-colors"
              :class="isActive(item) ? 'bg-primary text-on-primary' : 'bg-transparent'"
            >
              <component :is="item.icon" :size="22" :active="isActive(item)" />
            </span>
            <span v-if="isActive(item)" class="text-caption font-medium">{{ $t(item.label) }}</span>
            <span v-else class="sr-only">{{ $t(item.label) }}</span>
          </a>
        </RouterLink>
      </div>
    </div>
  </nav>
</template>

<script setup>
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import GamesIcon from './icons/Games.vue'
import HomeIcon from './icons/Home.vue'
import SettingsIcon from './icons/Settings.vue'

const items = [
  { to: '/', label: 'navHome', icon: HomeIcon },
  { to: '/apps', label: 'navApps', icon: GamesIcon },
  { to: '/settings', label: 'navSettings', icon: SettingsIcon },
]

const route = useRoute()

function isActive(item) {
  if (item.to === '/') return route.path === '/'
  return route.path === item.to || route.path.startsWith(`${item.to}/`)
}

const barStyle = {
  paddingLeft: 'var(--window-inset-left, 0px)',
  paddingRight: 'var(--window-inset-right, 0px)',
  paddingBottom: 'var(--window-inset-bottom, 0px)',
}
const railStyle = {
  paddingTop: 'var(--window-inset-top, 0px)',
  paddingBottom: 'var(--window-inset-bottom, 0px)',
}

const barElement = ref(null)
let observer = null

function updateNavHeight() {
  if (!barElement.value || typeof document === 'undefined') return
  const height = barElement.value.getBoundingClientRect().height
  if (height > 0) {
    document.documentElement.style.setProperty('--nav-height', `${Math.ceil(height)}px`)
  }
}

onMounted(() => {
  updateNavHeight()
  if (typeof ResizeObserver !== 'undefined' && barElement.value) {
    observer = new ResizeObserver(updateNavHeight)
    observer.observe(barElement.value)
  }
  window.addEventListener('resize', updateNavHeight)
})

onBeforeUnmount(() => {
  observer?.disconnect()
  if (typeof window !== 'undefined') window.removeEventListener('resize', updateNavHeight)
})
</script>
