<template>
  <div class="page apps-page h-full flex flex-col overflow-hidden bg-surface">
    <div class="max-w-3xl mx-auto h-full flex flex-col w-full">
      <div class="flex-none p-5 pb-0">
        <div class="flex justify-between items-center mb-6 text-on-surface">
          <h1 class="text-xl font-semibold">{{ $t('navApps') }}</h1>
        </div>

        <div class="bg-surface-container mb-4 p-3 rounded-full">
          <label class="flex items-center gap-3">
            <SearchIcon class="ml-2 text-on-surface-variant shrink-0" />
            <input
              v-model="store.searchQuery"
              type="search"
              :aria-label="$t('searchPlaceholder')"
              :placeholder="$t('searchPlaceholder')"
              class="bg-transparent border-none outline-none text-on-surface placeholder-on-surface-variant w-full"
            />
            <button
              v-if="store.searchQuery"
              type="button"
              :aria-label="$t('clearSearch')"
              class="text-on-surface-variant hover:text-on-surface transition-colors cursor-pointer mr-3"
              @click="store.searchQuery = ''"
            >
              <CloseIcon class="w-5 h-5" />
            </button>
          </label>
        </div>
      </div>

      <div
        ref="scrollContainer"
        class="scrollbar-hidden pb-safe-nav flex-1 min-h-0 overflow-y-scroll px-5"
        @pointerdown.capture="captureScrollPosition"
        @focusin="restoreScrollPosition"
      >
        <div
          v-if="store.loading"
          class="flex flex-col items-center gap-3 pt-8 text-on-surface-variant"
          role="status"
        >
          <LoadingSpinner class="text-primary" />
          <span>{{ $t('loadingApps') }}</span>
        </div>

        <p v-else-if="store.error" class="text-center py-8 text-error" role="alert">
          {{ store.error }}
        </p>

        <div v-else class="pb-4">
          <div
            v-for="app in store.filteredApps"
            :key="app.packageName"
            :class="['md3-list', { 'single-card-item': store.filteredApps.length === 1 }]"
          >
            <RouterLink
              class="md3-list-item block"
              :to="{ name: 'AppSettings', params: { packageName: app.packageName } }"
              :data-enabled="isEnabled(app.packageName)"
            >
              <div class="flex items-center justify-between px-5 py-4">
                <div class="flex items-center gap-4 min-w-0 flex-1">
                  <img
                    :src="app.iconUrl || app.icon || app.fallbackIcon || FALLBACK_APP_ICON"
                    loading="lazy"
                    class="w-12 h-12 rounded-full object-cover shrink-0"
                    :alt="app.appLabel || app.packageName"
                    @error="onIconError($event, app)"
                  />
                  <div class="flex-1 min-w-0">
                    <h3 class="text-sm font-medium text-on-surface truncate">
                      {{ app.appLabel || app.packageName }}
                    </h3>
                    <p
                      v-if="app.appLabel && app.appLabel !== app.packageName"
                      class="text-xs text-on-surface-variant truncate mt-1"
                    >
                      {{ app.packageName }}
                    </p>
                    <div v-if="isEnabled(app.packageName)" class="flex items-center gap-1 mt-1">
                      <span class="inline-flex items-center bg-primary rounded-sm px-1.5 py-0.5">
                        <span class="text-[10px] text-on-primary font-semibold uppercase">{{
                          $t('appEnabled')
                        }}</span>
                      </span>
                    </div>
                  </div>
                </div>

                <div
                  class="w-7 h-7 rounded-full bg-surface-dim flex items-center justify-center shrink-0 ms-3"
                >
                  <ChevronRightIcon
                    class="text-on-surface-variant shrink-0 rtl:rotate-180"
                    :size="22"
                  />
                </div>
              </div>
            </RouterLink>
          </div>

          <div
            v-if="store.filteredApps.length === 0"
            class="text-center py-8 text-on-surface-variant"
          >
            <p>{{ $t('noApps') }}</p>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { onMounted } from 'vue'
import { RouterLink } from 'vue-router'
import LoadingSpinner from '../components/LoadingSpinner.vue'
import ChevronRightIcon from '../components/icons/ChevronRight.vue'
import CloseIcon from '../components/icons/Close.vue'
import SearchIcon from '../components/icons/Search.vue'
import { useScrollRetention } from '../composables/useScrollRetention.js'
import { FALLBACK_APP_ICON, resolvePackageIcon } from '../services/appRepository.js'
import { useAppsStore } from '../stores/apps.js'

const store = useAppsStore()
const {
  scrollContainer,
  captureScrollPosition,
  restoreScrollPosition,
} = useScrollRetention()

function isEnabled(packageName) {
  return store.activePackages.includes(packageName)
}

onMounted(() => {
  if (!store.apps.length && !store.loading) void store.loadApps()
})

async function onIconError(event, app) {
  const image = event.currentTarget
  if (image.dataset.fallbackApplied) return
  image.dataset.fallbackApplied = 'true'
  image.src = app.fallbackIcon || (await resolvePackageIcon(app.packageName))
}
</script>
