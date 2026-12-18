<template>
  <section class="page h-full flex flex-col overflow-hidden bg-surface">
    <header class="flex-none p-5 mb-2 relative z-50">
      <div class="flex items-center justify-between gap-4">
        <div class="flex items-center gap-4 min-w-0">
          <RouterLink
            to="/apps"
            :aria-label="$t('back')"
            class="p-2 -ml-2 rounded-full text-on-surface hover:bg-on-surface/10 transition-colors"
          >
            <ArrowLeftIcon class="w-6 h-6 rtl:rotate-180" />
          </RouterLink>
          <h1 class="text-xl font-semibold text-on-surface truncate">{{ $t('gameSettings') }}</h1>
        </div>

        <DropdownMenu>
          <template #trigger>
            <button
              type="button"
              class="p-2 -mr-2 rounded-full text-on-surface hover:bg-on-surface/10 transition-colors"
              :aria-label="$t('asMoreActions')"
            >
              <DotsVerticalIcon />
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
      </div>
    </header>

    <div class="scrollbar-hidden pb-safe-nav flex-1 min-h-0 overflow-y-scroll px-5">
      <div class="max-w-3xl mx-auto pb-4 space-y-6" :data-zone="config.zone">
        <p v-if="store.loading" class="text-sm text-on-surface-variant" role="status">
          {{ $t('loadingApps') }}
        </p>
        <p v-else-if="store.error" class="text-sm text-error" role="alert">{{ store.error }}</p>

        <div class="space-y-2" data-setting="application">
          <h2 class="text-on-surface-variant text-sm font-medium">{{ $t('asSectionApp') }}</h2>
          <div class="flex items-center gap-4">
            <img
              :src="appIcon"
              alt=""
              class="w-10.5 h-10.5 rounded-full object-cover shrink-0"
              @error="onIconError"
            />
            <div class="min-w-0">
              <h3 class="text-base font-medium text-on-surface truncate">{{ app?.appLabel || packageName }}</h3>
              <p class="text-sm text-on-surface-variant allow-copy truncate">{{ packageName }}</p>
            </div>
          </div>
        </div>

        <div class="flex items-center justify-between gap-4" data-setting="enabled">
          <div class="flex items-center gap-8">
            <CandyIcon :size="25" class="text-primary shrink-0" />
            <div class="pr-4">
              <h3 class="text-base font-medium text-on-surface">{{ $t('asEnableTweaks') }}</h3>
            </div>
          </div>
          <ToggleSwitch
            :model-value="enabled"
            :label="$t('asEnableTweaks')"
            class="opacity-100!"
            @update:model-value="update('enabled', $event)"
          />
        </div>

        <hr class="border-outline-variant opacity-65 -mx-5" />

        <div class="space-y-6">
          <h2
            class="text-on-surface-variant text-sm font-medium"
            :class="{ 'opacity-50': !config.isCustomized }"
          >
            {{ $t('asSectionPref') }}
          </h2>

          <div class="space-y-6" :data-custom-disabled="!config.isCustomized">
            <div class="flex items-center justify-between gap-4" data-setting="custom-config">
              <div class="flex items-center gap-8">
                <FeatherIcon :size="25" class="text-primary shrink-0" />
                <div class="pr-4">
                  <h3 class="text-base font-medium text-on-surface">{{ $t('asCustomConfig') }}</h3>
                  <p class="text-sm text-on-surface-variant">{{ $t('asCustomConfigDesc') }}</p>
                </div>
              </div>
              <ToggleSwitch
                :model-value="config.isCustomized"
                :label="$t('asCustomConfig')"
                class="opacity-100!"
                @update:model-value="update('isCustomized', $event)"
              />
            </div>

            <div
              class="flex items-center justify-between gap-4"
              :class="{ 'opacity-50': !config.isCustomized }"
              data-setting="agg"
            >
              <div class="flex items-center gap-8">
                <FeatherIcon :size="25" class="text-primary shrink-0" />
                <div class="pr-4">
                  <div class="flex items-center gap-2">
                    <h3 class="text-base font-medium text-on-surface">{{ $t('aggMode') }}</h3>
                    <button
                      type="button"
                      class="text-on-surface-variant hover:text-on-surface transition-colors"
                      :aria-label="$t('infoModals.aggressive.title')"
                      @click="showInfo('aggressive')"
                    >
                      <InformationOutlineIcon :size="18" />
                    </button>
                  </div>
                  <p class="text-sm text-on-surface-variant">{{ $t('asAggModeDesc') }}</p>
                </div>
              </div>
              <ToggleSwitch
                :model-value="config.agg"
                :label="$t('aggMode')"
                :disabled="!config.isCustomized"
                class="opacity-100!"
                @update:model-value="update('agg', $event)"
              />
            </div>

            <div
              v-if="config.agg"
              class="flex items-center justify-between gap-4"
              :class="{ 'opacity-50': !config.isCustomized }"
              data-setting="agg-hal"
            >
              <div class="flex items-center gap-8">
                <NoEntryIcon :size="25" class="text-primary shrink-0" />
                <div class="pr-4">
                  <div class="flex items-center gap-2">
                    <h3 class="text-base font-medium text-on-surface">{{ $t('disableHal') }}</h3>
                    <button
                      type="button"
                      class="text-on-surface-variant hover:text-on-surface transition-colors"
                      :aria-label="$t('infoModals.disableHal.title')"
                      @click="showInfo('disableHal')"
                    >
                      <InformationOutlineIcon :size="18" />
                    </button>
                  </div>
                  <p class="text-sm text-on-surface-variant">{{ $t('asDisableHalDesc') }}</p>
                </div>
              </div>
              <ToggleSwitch
                :model-value="config.aggHal"
                :label="$t('disableHal')"
                :disabled="!config.isCustomized"
                class="opacity-100!"
                @update:model-value="update('aggHal', $event)"
              />
            </div>

            <div
              class="space-y-3"
              :class="{ 'opacity-50': !config.isCustomized }"
              data-setting="thermal-zone"
            >
              <div class="flex items-start gap-8">
                <TuneIcon :size="25" class="text-primary shrink-0" />
                <div class="pr-4">
                  <h3 class="text-base font-medium text-on-surface">{{ $t('thermZone') }}</h3>
                  <p class="text-sm text-on-surface-variant">{{ $t('asZoneDesc') }}</p>
                </div>
              </div>
              <div
                class="flex flex-wrap gap-x-6 gap-y-3 pl-[57px]"
                role="radiogroup"
                :aria-label="$t('thermZone')"
              >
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
              class="space-y-3"
              :class="{ 'opacity-50': !config.isCustomized }"
              data-setting="thermal-policy"
            >
              <div class="flex items-start gap-8">
                <StarlyGearIcon :size="25" class="text-primary shrink-0" />
                <div class="pr-4">
                  <div class="flex items-center gap-2">
                    <h3 class="text-base font-medium text-on-surface">{{ $t('thermPolicy') }}</h3>
                    <button
                      type="button"
                      class="text-on-surface-variant hover:text-on-surface transition-colors"
                      :aria-label="$t('infoModals.zonePolicy.title')"
                      @click="showInfo('zonePolicy')"
                    >
                      <InformationOutlineIcon :size="18" />
                    </button>
                  </div>
                  <p class="text-sm text-on-surface-variant">{{ $t('asPolicyDesc') }}</p>
                </div>
              </div>
              <div
                class="flex flex-wrap gap-x-6 gap-y-3 pl-[57px]"
                role="radiogroup"
                :aria-label="$t('thermPolicy')"
              >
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

    <InfoDialog :item="infoItem" @close="infoItem = null" />
  </section>
</template>

<script setup>
import { computed, onMounted, ref } from 'vue'
import { useRoute, RouterLink } from 'vue-router'
import { useI18n } from 'vue-i18n'
import DropdownMenu from '../components/DropdownMenu.vue'
import InfoDialog from '../components/InfoDialog.vue'
import MenuItem from '../components/MenuItem.vue'
import RadioButton from '../components/RadioButton.vue'
import ToggleSwitch from '../components/ToggleSwitch.vue'
import ArrowLeftIcon from '../components/icons/ArrowLeft.vue'
import CandyIcon from '../components/icons/Candy.vue'
import DotsVerticalIcon from '../components/icons/DotsVertical.vue'
import FeatherIcon from '../components/icons/Feather.vue'
import InformationOutlineIcon from '../components/icons/InformationOutline.vue'
import NoEntryIcon from '../components/icons/NoEntry.vue'
import OpenInNewIcon from '../components/icons/OpenInNew.vue'
import StarlyGearIcon from '../components/icons/StarlyGear.vue'
import TuneIcon from '../components/icons/Tune.vue'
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
const fallbackIcon = FALLBACK_APP_ICON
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
