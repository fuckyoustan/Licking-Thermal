<template>
  <section class="page flex h-full flex-col overflow-hidden bg-surface">
    <TopAppBar :title="$t('gameSettings')" back-to="/apps">
      <template #actions>
        <DropdownMenu>
          <template #trigger>
            <button
              type="button"
              class="pressable inline-flex h-10 w-10 items-center justify-center rounded-full text-on-surface hover:bg-on-surface/5"
              :aria-label="$t('asMoreActions')"
            >
              <DotsVerticalIcon :size="22" />
            </button>
          </template>
          <template #content="{ close }">
            <MenuItem @click="runIntent(close, launchApp)">
              <template #icon><OpenInNewIcon :size="20" /></template>
              {{ $t('asLaunchApp') }}
            </MenuItem>
            <MenuItem @click="runIntent(close, openAppInfo)">
              <template #icon><InformationOutlineIcon :size="20" /></template>
              {{ $t('asAppInfo') }}
            </MenuItem>
          </template>
        </DropdownMenu>
      </template>
    </TopAppBar>

    <div class="scrollbar-hidden flex-1 min-h-0 overflow-y-scroll px-4 pb-safe-nav">
      <div class="mx-auto max-w-3xl space-y-4 pb-6" :data-zone="config.zone">
        <p v-if="store.loading" class="px-2 text-body2 text-on-surface-secondary" role="status">
          {{ $t('loadingApps') }}
        </p>
        <p v-else-if="store.error" class="px-2 text-body2 text-error" role="alert">
          {{ store.error }}
        </p>

        <div
          class="flex items-center gap-4 rounded-[20px] bg-surface-container p-4"
          data-setting="application"
        >
          <img
            :src="appIcon"
            alt=""
            class="h-12 w-12 shrink-0 rounded-[14px] bg-surface-container-high object-cover"
            @error="onIconError"
          />
          <div class="min-w-0">
            <h2 class="truncate text-title4 text-on-surface">{{ app?.appLabel || packageName }}</h2>
            <p class="allow-copy truncate text-footnote text-on-surface-secondary">{{ packageName }}</p>
          </div>
        </div>

        <div
          class="flex items-center justify-between gap-4 rounded-[20px] bg-surface-container px-4 py-3.5"
          data-setting="enabled"
        >
          <h3 class="text-body font-medium text-on-surface">{{ $t('asEnableTweaks') }}</h3>
          <ToggleSwitch
            :model-value="enabled"
            :label="$t('asEnableTweaks')"
            @update:model-value="update('enabled', $event)"
          />
        </div>

        <div>
          <h2 class="px-3 pb-2 text-footnote font-medium text-on-surface-secondary">
            {{ $t('asSectionPref') }}
          </h2>

          <div
            class="divide-y divide-divider overflow-hidden rounded-[20px] bg-surface-container"
            :data-custom-disabled="!config.isCustomized"
          >
            <div
              class="flex items-center justify-between gap-4 px-4 py-3.5"
              data-setting="custom-config"
            >
              <div class="min-w-0">
                <h3 class="text-body text-on-surface">{{ $t('asCustomConfig') }}</h3>
                <p class="text-footnote text-on-surface-secondary">{{ $t('asCustomConfigDesc') }}</p>
              </div>
              <ToggleSwitch
                :model-value="config.isCustomized"
                :label="$t('asCustomConfig')"
                @update:model-value="update('isCustomized', $event)"
              />
            </div>

            <div
              class="flex items-center justify-between gap-4 px-4 py-3.5"
              :class="{ 'opacity-50': !config.isCustomized }"
              data-setting="agg"
            >
              <div class="min-w-0">
                <div class="flex items-center gap-2">
                  <h3 class="text-body text-on-surface">{{ $t('aggMode') }}</h3>
                  <button
                    type="button"
                    class="text-on-surface-variant-actions"
                    :aria-label="$t('infoModals.aggressive.title')"
                    @click="showInfo('aggressive')"
                  >
                    <InformationOutlineIcon :size="18" />
                  </button>
                </div>
                <p class="text-footnote text-on-surface-secondary">{{ $t('asAggModeDesc') }}</p>
              </div>
              <ToggleSwitch
                :model-value="config.agg"
                :label="$t('aggMode')"
                :disabled="!config.isCustomized"
                @update:model-value="update('agg', $event)"
              />
            </div>

            <div
              v-if="config.agg"
              class="flex items-center justify-between gap-4 px-4 py-3.5"
              :class="{ 'opacity-50': !config.isCustomized }"
              data-setting="agg-hal"
            >
              <div class="min-w-0">
                <div class="flex items-center gap-2">
                  <h3 class="text-body text-on-surface">{{ $t('disableHal') }}</h3>
                  <button
                    type="button"
                    class="text-on-surface-variant-actions"
                    :aria-label="$t('infoModals.disableHal.title')"
                    @click="showInfo('disableHal')"
                  >
                    <InformationOutlineIcon :size="18" />
                  </button>
                </div>
                <p class="text-footnote text-on-surface-secondary">{{ $t('asDisableHalDesc') }}</p>
              </div>
              <ToggleSwitch
                :model-value="config.aggHal"
                :label="$t('disableHal')"
                :disabled="!config.isCustomized"
                @update:model-value="update('aggHal', $event)"
              />
            </div>

            <div
              class="space-y-3 px-4 py-3.5"
              :class="{ 'opacity-50': !config.isCustomized }"
              data-setting="thermal-zone"
            >
              <div class="min-w-0">
                <h3 class="text-body text-on-surface">{{ $t('thermZone') }}</h3>
                <p class="text-footnote text-on-surface-secondary">{{ $t('asZoneDesc') }}</p>
              </div>
              <div class="space-y-3" role="radiogroup" :aria-label="$t('thermZone')">
                <RadioButton
                  v-for="option in zoneOptions"
                  :key="option.value"
                  :name="`${packageName}-zone`"
                  :value="option.value"
                  :model-value="config.zone"
                  :label="option.label"
                  :disabled="!config.isCustomized"
                  @update:model-value="update('zone', $event)"
                />
              </div>
            </div>

            <div
              v-if="config.zone !== '1'"
              class="space-y-3 px-4 py-3.5"
              :class="{ 'opacity-50': !config.isCustomized }"
              data-setting="thermal-policy"
            >
              <div class="min-w-0">
                <div class="flex items-center gap-2">
                  <h3 class="text-body text-on-surface">{{ $t('thermPolicy') }}</h3>
                  <button
                    type="button"
                    class="text-on-surface-variant-actions"
                    :aria-label="$t('infoModals.zonePolicy.title')"
                    @click="showInfo('zonePolicy')"
                  >
                    <InformationOutlineIcon :size="18" />
                  </button>
                </div>
                <p class="text-footnote text-on-surface-secondary">{{ $t('asPolicyDesc') }}</p>
              </div>
              <div class="space-y-3" role="radiogroup" :aria-label="$t('thermPolicy')">
                <RadioButton
                  v-for="policy in policyOptions"
                  :key="policy"
                  :name="`${packageName}-policy`"
                  :value="policy"
                  :model-value="config.policy"
                  :label="policy"
                  :disabled="!config.isCustomized"
                  @update:model-value="update('policy', $event)"
                />
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <InfoDialog :item="infoItem" :close-label="$t('btnGotIt')" @close="infoItem = null" />
  </section>
</template>

<script setup>
import { computed, onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import { useI18n } from 'vue-i18n'
import DropdownMenu from '../components/DropdownMenu.vue'
import InfoDialog from '../components/InfoDialog.vue'
import MenuItem from '../components/MenuItem.vue'
import RadioButton from '../components/RadioButton.vue'
import ToggleSwitch from '../components/ToggleSwitch.vue'
import TopAppBar from '../components/TopAppBar.vue'
import DotsVerticalIcon from '../components/icons/DotsVertical.vue'
import InformationOutlineIcon from '../components/icons/InformationOutline.vue'
import OpenInNewIcon from '../components/icons/OpenInNew.vue'
import { launchApp, openAppInfo } from '../services/androidIntents.js'
import { FALLBACK_APP_ICON, resolvePackageIcon } from '../services/appRepository.js'
import { toast } from '../services/ksuBridge.js'
import { useAppsStore } from '../stores/apps.js'
import { useThermalStore } from '../stores/thermal.js'

const route = useRoute()
const { t } = useI18n()
const store = useAppsStore()
const thermal = useThermalStore()
const packageName = computed(() => String(route.params.packageName || ''))
const app = computed(() => store.apps.find((entry) => entry.packageName === packageName.value))
const config = computed(() => ({
  agg: false,
  policy: thermal.policyOptions[0] || 'stepwise',
  zone: '1',
  aggHal: false,
  isCustomized: false,
  ...store.appConfigs[packageName.value],
}))
const enabled = computed(() => store.activePackages.includes(packageName.value))
const appIcon = computed(
  () => app.value?.iconUrl || app.value?.icon || app.value?.fallbackIcon || FALLBACK_APP_ICON,
)
const infoItem = ref(null)
const zoneOptions = computed(() => [
  { value: '1', label: t('zoneKill') },
  { value: '0', label: t('zoneSpoof') },
])
const policyOptions = computed(() =>
  thermal.policyOptions.length ? thermal.policyOptions : ['stepwise'],
)

onMounted(() => {
  if (!store.apps.some((entry) => entry.packageName === packageName.value)) {
    void store.loadApps()
  }
})

async function update(key, value) {
  try {
    await store.updateSetting(packageName.value, key, value)
    toast(t(key === 'enabled' ? (value ? 'toastAppEnabled' : 'toastAppDisabled') : 'toastSaved'))
  } catch (error) {
    toast(`${t('toastFailed')}: ${error?.message || error}`)
  }
}

async function runIntent(close, action) {
  close()
  try {
    await action(packageName.value)
  } catch (error) {
    toast(`${t('toastFailed')}: ${error?.message || error}`)
  }
}

function showInfo(key) {
  infoItem.value = {
    title: t(`infoModals.${key}.title`),
    text: t(`infoModals.${key}.text`),
  }
}

async function onIconError(event) {
  const image = event.currentTarget
  if (image.dataset.fallbackApplied) return
  image.dataset.fallbackApplied = 'true'
  image.src = await resolvePackageIcon(packageName.value)
}
</script>
