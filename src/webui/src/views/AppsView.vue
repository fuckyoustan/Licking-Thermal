<template>
  <section class="page-screen apps-screen">
    <PageHeader :title="$t('navApps')" />
    <div class="page-scroll">
      <div class="page-content apps-content">
        <label class="apps-search">
          <span class="search-symbol" aria-hidden="true">⌕</span>
          <input v-model="store.searchQuery" type="search" :placeholder="$t('searchPlaceholder')" />
          <button v-if="store.searchQuery" class="clear-search" type="button" :aria-label="$t('clearSearch')" @click="store.searchQuery = ''">×</button>
        </label>

        <p v-if="store.loading" class="apps-message" role="status">{{ $t('loadingApps') }}</p>
        <p v-else-if="store.error" class="apps-message" role="alert">{{ store.error }}</p>
        <p v-else-if="!store.filteredApps.length" class="apps-message">{{ $t('noApps') }}</p>

        <nav v-else class="apps-list" :aria-label="$t('navApps')">
          <RouterLink
            v-for="app in store.filteredApps"
            :key="app.packageName"
            class="app-list-row"
            :to="{ name: 'AppSettings', params: { packageName: app.packageName } }"
            :data-enabled="store.activePackages.includes(app.packageName)"
          >
            <img class="app-list-icon" :src="app.iconUrl || app.icon || app.fallbackIcon || FALLBACK_APP_ICON" alt="" @error="onIconError($event, app)" />
            <span class="app-list-copy">
              <strong>{{ app.appLabel || app.packageName }}</strong>
              <small>{{ app.packageName }}</small>
            </span>
            <span class="app-enabled-badge" :data-enabled="store.activePackages.includes(app.packageName)">
              {{ store.activePackages.includes(app.packageName) ? $t('appEnabled') : $t('appDisabled') }}
            </span>
            <span class="app-list-arrow" aria-hidden="true">›</span>
          </RouterLink>
        </nav>
      </div>
    </div>
  </section>
</template>

<script setup>
import { onMounted } from 'vue'
import { RouterLink } from 'vue-router'
import PageHeader from '../components/PageHeader.vue'
import { FALLBACK_APP_ICON, resolvePackageIcon } from '../services/appRepository.js'
import { useAppsStore } from '../stores/apps.js'

const store = useAppsStore()

onMounted(() => {
  if (!store.apps.length && !store.loading) void store.loadApps()
})

async function onIconError(event, app) {
  const image = event.currentTarget
  if (image.dataset.fallbackApplied) return
  image.dataset.fallbackApplied = 'true'
  image.src = app.fallbackIcon || await resolvePackageIcon(app.packageName)
}
</script>
