<template>
  <nav
    ref="navEl"
    class="footer fixed bottom-0 left-0 right-0 w-full flex items-end bg-surface-container shadow-lg z-50 md:left-0 md:top-0 md:bottom-0 md:w-23 md:h-full md:flex-col"
    :aria-label="$t('navigationLabel')"
    :style="{
      paddingBottom: 'var(--window-inset-bottom, 0px)',
      paddingRight: 'var(--window-inset-right, 0px)',
      paddingLeft: 'var(--window-inset-left, 0px)',
    }"
  >
    <div
      class="w-full h-20 flex items-center justify-center md:h-full md:flex-col md:justify-center"
    >
      <RouterLink
        v-for="item in items"
        :key="item.to"
        :to="item.to"
        class="footer-btn gap-1 w-full max-w-50 text-on-secondary-container border-none bg-transparent text-sm flex justify-center items-center flex-col user-select-none p-0 no-underline transition-colors duration-200 md:max-h-min md:py-3"
        :class="{
          'text-on-background': isActive(item),
          'text-on-surface-variant': !isActive(item),
        }"
        :aria-current="isActive(item) ? 'page' : undefined"
      >
        <div
          class="footer-btn-icon h-8 flex justify-center items-center rounded-full transition-[background-color,padding] duration-200 ease-in-out"
          :class="{
            'bg-secondary-container px-5': isActive(item),
            'px-0': !isActive(item),
          }"
        >
          <component :is="item.icon" :active="isActive(item)" />
        </div>
        <div class="footer-btn-text text-xs">
          <span class="font-medium">{{ $t(item.label) }}</span>
        </div>
      </RouterLink>
    </div>
  </nav>
</template>

<script setup>
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import GamesIcon from './icons/Games.vue'
import HomeIcon from './icons/Home.vue'
import SettingsIcon from './icons/Settings.vue'

const route = useRoute()
const items = [
  { to: '/', label: 'navHome', icon: HomeIcon },
  { to: '/apps', label: 'navApps', icon: GamesIcon },
  { to: '/settings', label: 'navSettings', icon: SettingsIcon },
]

const isActive = (item) => {
  if (item.to === '/') return route.path === '/'
  return route.path.startsWith(item.to)
}

const navEl = ref(null)
let observer = null

onMounted(() => {
  if (!navEl.value || typeof ResizeObserver === 'undefined') return
  observer = new ResizeObserver(([entry]) => {
    const height = entry.borderBoxSize?.[0]?.blockSize ?? entry.target.offsetHeight
    document.documentElement.style.setProperty('--nav-height', `${height}px`)
  })
  observer.observe(navEl.value)
})

onBeforeUnmount(() => {
  observer?.disconnect()
  observer = null
})
</script>

<style scoped>
.footer-btn {
  flex: 1;
}

.footer-btn-icon {
  transition:
    background-color 0.2s ease,
    padding 0.25s cubic-bezier(0.4, 0, 0.2, 1);
}
</style>
