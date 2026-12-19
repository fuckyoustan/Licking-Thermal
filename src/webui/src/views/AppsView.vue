<template>
  <section class="page flex h-full flex-col overflow-hidden bg-surface">
    <TopAppBar :title="$t('navApps')" large />

    <div class="mx-auto w-full max-w-3xl px-4 pb-2">
      <div class="flex h-12 items-center gap-2 rounded-[20px] bg-surface-container px-4">
        <SearchIcon :size="20" class="shrink-0 text-on-surface-variant-actions" />
        <input
          v-model="store.searchQuery"
          type="search"
          :aria-label="$t('searchPlaceholder')"
          :placeholder="$t('searchPlaceholder')"
          class="min-w-0 flex-1 bg-transparent text-body text-on-surface outline-none placeholder:text-on-surface-variant-actions"
        />
        <button
          v-if="store.searchQuery"
          type="button"
          :aria-label="$t('clearSearch')"
          class="pressable flex h-8 w-8 shrink-0 items-center justify-center rounded-full text-on-surface-secondary hover:bg-on-surface/5"
          @click="store.searchQuery = ''"
        >
          <CloseIcon :size="18" />
        </button>
      </div>
    </div>

    <div
      ref="scrollContainer"
      class="scrollbar-hidden flex-1 min-h-0 overflow-y-scroll px-4 pb-safe-nav"
      @pointerdown.capture="captureScrollPosition"
      @focusin="restoreScrollPosition"
    >
      <div class="mx-auto max-w-3xl pb-4">
        <div
          v-if="store.loading"
          class="flex flex-col items-center gap-3 py-12 text-on-surface-secondary"
          role="status"
        >
          <LoadingSpinner :size="28" class="text-primary" />
          <p class="text-body2">{{ $t('loadingApps') }}</p>
        </div>

        <p v-else-if="store.error" class="py-8 text-center text-body2 text-error" role="alert">
          {{ store.error }}
        </p>

        <div
          v-else-if="!store.filteredApps.length"
          class="py-12 text-center text-body2 text-on-surface-secondary"
        >
          {{ $t('noApps') }}
        </div>

        <div
          v-else
          class="divide-y divide-divider overflow-hidden rounded-[20px] bg-surface-container"
        >
          <RouterLink
            v-for="app in store.filteredApps"
            :key="app.packageName"
            :to="{ name: 'AppSettings', params: { packageName: app.packageName } }"
            :data-enabled="isEnabled(app.packageName)"
            class="flex items-center gap-3 px-4 py-3 transition-colors hover:bg-on-surface/5 active:bg-on-surface/10"
          >
            <img
              :src="appIcon(app)"
              alt=""
              class="h-11 w-11 shrink-0 rounded-[14px] bg-surface-container-high object-cover"
              @error="onIconError(app, $event)"
            />
            <span class="min-w-0 flex-1">
              <span class="block truncate text-body font-medium text-on-surface">
                {{ app.appLabel || app.packageName }}
              </span>
              <span
                v-if="app.appLabel"
                class="block truncate text-footnote text-on-surface-secondary"
              >
                {{ app.packageName }}
              </span>
            </span>
            <span
              v-if="isEnabled(app.packageName)"
              class="shrink-0 rounded-full bg-primary/10 px-2.5 py-1 text-caption font-medium text-primary"
            >
              {{ $t('appEnabled') }}
            </span>
            <ChevronRightIcon
              :size="20"
              class="shrink-0 text-on-surface-variant-actions rtl:rotate-180"
            />
          </RouterLink>
        </div>
      </div>
    </div>
  </section>
</template>

<script setup>
import { onMounted } from 'vue'
import { RouterLink } from 'vue-router'
import LoadingSpinner from '../components/LoadingSpinner.vue'
import TopAppBar from '../components/TopAppBar.vue'
import ChevronRightIcon from '../components/icons/ChevronRight.vue'
import CloseIcon from '../components/icons/Close.vue'
import SearchIcon from '../components/icons/Search.vue'
import { useScrollRetention } from '../composables/useScrollRetention.js'
import { FALLBACK_APP_ICON, resolvePackageIcon } from '../services/appRepository.js'
import { useAppsStore } from '../stores/apps.js'

const store = useAppsStore()
const { scrollContainer, captureScrollPosition, restoreScrollPosition } = useScrollRetention()

function isEnabled(packageName) {
  return store.activePackages.includes(packageName)
}

function appIcon(app) {
  return app.iconUrl || app.icon || app.fallbackIcon || FALLBACK_APP_ICON
}

async function onIconError(app, event) {
  const image = event.currentTarget
  if (image.dataset.fallbackApplied) return
  image.dataset.fallbackApplied = 'true'
  image.src = app.fallbackIcon || (await resolvePackageIcon(app.packageName))
}

onMounted(() => {
  if (!store.apps.length && !store.loading) void store.loadApps()
})
</script>
