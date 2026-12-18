<template>
  <section class="page-screen app-settings-screen">
    <PageHeader :title="$t('gameSettings')" back />
    <div class="page-scroll">
      <div class="page-content app-settings-content" :data-zone="config.zone">
        <div class="app-hero surface-card">
          <img :src="app?.iconUrl || app?.icon || app?.fallbackIcon || fallbackIcon" alt="" @error="onIconError" />
          <div class="app-hero-copy"><h2>{{ app?.appLabel || packageName }}</h2><p>{{ packageName }}</p></div>
        </div>

        <p v-if="store.loading" class="apps-message" role="status">{{ $t('loadingApps') }}</p>
        <p v-else-if="store.error" class="apps-message" role="alert">{{ store.error }}</p>

        <section class="content-section">
          <h2 class="section-label">{{ $t('asSectionApp') }}</h2>
          <div class="surface-card preference-list">
            <PreferenceRow setting="enabled" :label="$t('asEnableTweaks')">
              <SwitchControl :model-value="enabled" :label="$t('asEnableTweaks')" @update:model-value="update('enabled', $event)" />
            </PreferenceRow>
          </div>
        </section>

        <section class="content-section">
          <h2 class="section-label">{{ $t('asSectionPref') }}</h2>
          <div class="surface-card preference-list" :data-custom-disabled="!config.isCustomized">
            <PreferenceRow setting="custom-config" :label="$t('asCustomConfig')" :summary="$t('asCustomConfigDesc')">
              <SwitchControl :model-value="config.isCustomized" :label="$t('asCustomConfig')" @update:model-value="update('isCustomized', $event)" />
            </PreferenceRow>
            <PreferenceRow setting="agg" :label="$t('aggMode')" :summary="$t('asAggModeDesc')" info="aggressive" @info="showInfo">
              <SwitchControl :model-value="config.agg" :label="$t('aggMode')" :disabled="!config.isCustomized" @update:model-value="update('agg', $event)" />
            </PreferenceRow>
            <PreferenceRow v-if="config.agg" setting="agg-hal" :label="$t('disableHal')" :summary="$t('asDisableHalDesc')" info="disableHal" @info="showInfo">
              <SwitchControl :model-value="config.aggHal" :label="$t('disableHal')" :disabled="!config.isCustomized" @update:model-value="update('aggHal', $event)" />
            </PreferenceRow>
            <PreferenceRow setting="thermal-zone" :label="$t('thermZone')" :summary="$t('asZoneDesc')">
              <SelectControl :model-value="config.zone" :label="$t('thermZone')" :disabled="!config.isCustomized" :options="zoneOptions" @update:model-value="update('zone', $event)" />
            </PreferenceRow>
            <PreferenceRow v-if="config.zone !== '1'" setting="thermal-policy" :label="$t('thermPolicy')" :summary="$t('asPolicyDesc')" info="zonePolicy" @info="showInfo">
              <SelectControl :model-value="config.policy" :label="$t('thermPolicy')" :disabled="!config.isCustomized" :options="policyOptions" @update:model-value="update('policy', $event)" />
            </PreferenceRow>
          </div>
        </section>
      </div>
    </div>
    <InfoDialog :item="infoItem" @close="infoItem = null" />
  </section>
</template>

<script setup>
import { computed, onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import { useI18n } from 'vue-i18n'
import InfoDialog from '../components/InfoDialog.vue'
import PageHeader from '../components/PageHeader.vue'
import PreferenceRow from '../components/PreferenceRow.vue'
import SelectControl from '../components/SelectControl.vue'
import SwitchControl from '../components/SwitchControl.vue'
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
const fallbackIcon = FALLBACK_APP_ICON
const infoItem = ref(null)
const zoneOptions = computed(() => [
  { value: '1', label: t('zoneKill') },
  { value: '0', label: t('zoneSpoof') },
])
const policyOptions = computed(() => (thermal.policyOptions.length ? thermal.policyOptions : ['stepwise']).map((policy) => ({ value: policy, label: policy })))

onMounted(() => {
  if (!store.apps.some((entry) => entry.packageName === packageName.value)) void store.loadApps()
})

async function update(key, value) {
  try {
    await store.updateSetting(packageName.value, key, value)
    toast(t(key === 'enabled' ? (value ? 'toastAppEnabled' : 'toastAppDisabled') : 'toastSaved'))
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
