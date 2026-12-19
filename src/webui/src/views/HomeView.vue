<template>
  <section class="page flex h-full flex-col overflow-hidden bg-surface">
    <TopAppBar :title="$t('navHome')" large />

    <div class="scrollbar-hidden pb-safe-nav flex-1 min-h-0 overflow-y-scroll px-4">
      <div class="mx-auto max-w-3xl space-y-5 pb-4">
        <div
          class="relative isolate overflow-hidden rounded-[28px] p-5"
          :class="statusTone === 'active' ? 'bg-success text-on-success' : 'bg-surface-container text-on-surface'"
          :data-home-status="thermal.status"
          :data-status-hero="statusTone"
        >
          <div class="relative z-10 max-w-[78%]">
            <p class="text-caption uppercase tracking-[0.16em] opacity-70">Licking Thermal</p>
            <p class="mt-2 text-title2">{{ statusLabel }}</p>
            <div class="mt-5 space-y-1 text-body2 opacity-80">
              <p>{{ $t('opMode') }} · {{ modeLabel }}</p>
              <p>{{ pidLabel }}</p>
            </div>
          </div>
          <component
            :is="statusIcon"
            :size="180"
            class="pointer-events-none absolute -right-5 -top-3 opacity-15"
          />
        </div>

        <section data-info-group="device">
          <h2 class="px-3 pb-2 text-footnote font-medium text-on-surface-secondary">
            {{ $t('homeDeviceGroup') }}
          </h2>
          <div class="divide-y divide-divider overflow-hidden rounded-[24px] bg-surface-container">
            <div
              v-for="row in deviceRows"
              :key="row.key"
              class="flex items-center gap-3 px-4 py-3.5"
              :data-info="row.key"
            >
              <span class="flex h-10 w-10 shrink-0 items-center justify-center rounded-full bg-primary/10 text-primary">
                <component :is="row.icon" :size="20" />
              </span>
              <span class="min-w-0">
                <span class="block text-body font-semibold text-on-surface">{{ $t(row.label) }}</span>
                <span class="block truncate text-footnote text-on-surface-secondary">{{ row.value }}</span>
              </span>
            </div>
          </div>
        </section>

        <section data-info-group="system">
          <h2 class="px-3 pb-2 text-footnote font-medium text-on-surface-secondary">
            {{ $t('homeSystemGroup') }}
          </h2>
          <div class="divide-y divide-divider overflow-hidden rounded-[24px] bg-surface-container">
            <div
              v-for="row in systemRows"
              :key="row.key"
              class="flex items-center gap-3 px-4 py-3.5"
              :data-info="row.key"
            >
              <span class="flex h-10 w-10 shrink-0 items-center justify-center rounded-full bg-primary/10 text-primary">
                <component :is="row.icon" :size="20" />
              </span>
              <span class="min-w-0">
                <span class="block text-body font-semibold text-on-surface">{{ $t(row.label) }}</span>
                <span class="block truncate text-footnote text-on-surface-secondary">{{ row.value }}</span>
              </span>
            </div>
          </div>
        </section>

        <div class="divide-y divide-divider overflow-hidden rounded-[24px] bg-surface-container">
          <Ripple
            as="button"
            type="button"
            :data-external-url="SUPPORT_URL"
            class="flex w-full items-center gap-3 px-4 py-3.5 text-left"
            @click="openSupport"
          >
            <span class="flex h-10 w-10 shrink-0 items-center justify-center rounded-full bg-primary/10 text-primary">
              <StarIcon :size="20" />
            </span>
            <span class="min-w-0 flex-1">
              <span class="block text-body font-semibold text-on-surface">{{ $t('supportTitle') }}</span>
              <span class="block text-footnote text-on-surface-secondary">{{ $t('supportDesc') }}</span>
            </span>
            <ChevronRightIcon :size="20" class="shrink-0 text-on-surface-variant-actions rtl:rotate-180" />
          </Ripple>

          <Ripple
            as="button"
            type="button"
            data-action="save-log"
            class="flex w-full items-center gap-3 px-4 py-3.5 text-left"
            @click="saveLogOpen = true"
          >
            <span class="flex h-10 w-10 shrink-0 items-center justify-center rounded-full bg-primary/10 text-primary">
              <ContentSaveIcon :size="20" />
            </span>
            <span class="min-w-0 flex-1">
              <span class="block text-body font-semibold text-on-surface">{{ $t('saveLogTitle') }}</span>
              <span class="block text-footnote text-on-surface-secondary">{{ $t('saveLogDesc') }}</span>
            </span>
            <ChevronRightIcon :size="20" class="shrink-0 text-on-surface-variant-actions rtl:rotate-180" />
          </Ripple>
        </div>
      </div>
    </div>

    <SaveLogModal :open="saveLogOpen" @close="saveLogOpen = false" />
  </section>
</template>

<script setup>
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import Ripple from '../components/Ripple.vue'
import SaveLogModal from '../components/SaveLogModal.vue'
import TopAppBar from '../components/TopAppBar.vue'
import AndroidIcon from '../components/icons/Android.vue'
import CheckCircleIcon from '../components/icons/CheckCircle.vue'
import ChevronRightIcon from '../components/icons/ChevronRight.vue'
import ChipsetIcon from '../components/icons/Chipset.vue'
import ConsoleIcon from '../components/icons/Console.vue'
import ContentSaveIcon from '../components/icons/ContentSave.vue'
import NoEntryIcon from '../components/icons/NoEntry.vue'
import StarIcon from '../components/icons/Star.vue'
import StarlyGearIcon from '../components/icons/StarlyGear.vue'
import { SUPPORT_URL, openUrl } from '../services/androidIntents.js'
import { toast } from '../services/ksuBridge.js'
import { useThermalStore } from '../stores/thermal.js'

const { t } = useI18n()
const thermal = useThermalStore()
const saveLogOpen = ref(false)

const statusLabel = computed(() => {
  if (thermal.loading) return t('loading')
  if (thermal.status === 'Horny') return t('statusActive')
  if (thermal.status === 'NotHorny') return t('statusBalanced')
  return t('statusDisabled')
})

const statusTone = computed(() => {
  if (thermal.status === 'Horny' && !thermal.loading) return 'active'
  if (thermal.status === 'NotHorny' || thermal.loading) return 'balanced'
  return 'disabled'
})

const statusIcon = computed(() => (statusTone.value === 'active' ? CheckCircleIcon : NoEntryIcon))
const modeLabel = computed(() => t(thermal.mode === 'static' ? 'modeStatic' : 'modeAutomatic'))
const pidLabel = computed(() => (thermal.pid ? `PID: ${thermal.pid}` : 'PID: NULL'))

const infoRows = computed(() => [
  { key: 'model', label: 'infoDeviceTitle', value: thermal.deviceInfo?.model || 'Unknown', icon: StarlyGearIcon, group: 'device' },
  { key: 'android', label: 'infoAndroidTitle', value: thermal.deviceInfo?.android || 'Unknown', icon: AndroidIcon, group: 'device' },
  { key: 'chipset', label: 'infoChipsetTitle', value: thermal.deviceInfo?.chipset || 'Unknown', icon: ChipsetIcon, group: 'device' },
  { key: 'version', label: 'infoVersionTitle', value: thermal.deviceInfo?.version || 'Unknown', icon: StarIcon, group: 'system' },
  { key: 'kernel', label: 'infoKernelTitle', value: thermal.deviceInfo?.kernel || 'Unknown', icon: ConsoleIcon, group: 'system' },
])

const deviceRows = computed(() => infoRows.value.filter((row) => row.group === 'device'))
const systemRows = computed(() => infoRows.value.filter((row) => row.group === 'system'))

async function openSupport() {
  try {
    await openUrl(SUPPORT_URL)
  } catch (error) {
    toast(`${t('toastFailed')}: ${error?.message || error}`)
  }
}
</script>
