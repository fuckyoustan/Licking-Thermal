<template>
  <nav class="app-navigation" :aria-label="$t('navigationLabel')">
    <RouterLink
      v-for="item in items"
      :key="item.to"
      :to="item.to"
      class="navigation-link"
      :class="{ active: item.to === '/' ? route.path === '/' : route.path.startsWith(item.to) }"
    >
      <span class="navigation-icon" aria-hidden="true">{{ item.icon }}</span>
      <span>{{ $t(item.label) }}</span>
    </RouterLink>
  </nav>
</template>

<script setup>
import { useRoute } from 'vue-router'

const route = useRoute()
const items = [
  { to: '/', label: 'navHome', icon: '⌂' },
  { to: '/apps', label: 'navApps', icon: '▦' },
  { to: '/settings', label: 'navSettings', icon: '⚙' },
]
</script>
