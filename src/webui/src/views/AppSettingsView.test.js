import { createSSRApp } from 'vue'
import { renderToString } from '@vue/server-renderer'
import { createI18n } from 'vue-i18n'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it } from 'vitest'
import en from '../../public/assets/lang/en.json'
import { useAppsStore } from '../stores/apps.js'
import AppSettingsView from './AppSettingsView.vue'

let pinia
beforeEach(() => {
  pinia = createPinia()
  setActivePinia(pinia)
})

async function renderAppSettings() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/apps/:packageName', component: AppSettingsView }],
  })
  await router.push('/apps/org.example.game')
  await router.isReady()
  const app = createSSRApp(AppSettingsView)
  app.use(pinia)
  app.use(router)
  app.use(createI18n({ legacy: false, locale: 'en', messages: { en }, missingWarn: false, fallbackWarn: false }))
  return renderToString(app)
}

describe('App settings view', () => {
  it('shows the app identity, enabled/custom controls and conditional aggressive settings', async () => {
    const store = useAppsStore()
    store.apps = [{ packageName: 'org.example.game', appLabel: 'Example Game', icon: 'ksu://icon/org.example.game' }]
    store.activePackages = ['org.example.game']
    store.appConfigs = {
      'org.example.game': { agg: true, policy: 'stepwise', zone: '0', aggHal: false, isCustomized: true },
    }

    const html = await renderAppSettings()

    expect(html).toContain('Example Game')
    expect(html).toContain('org.example.game')
    expect(html).toContain('ksu://icon/org.example.game')
    expect(html).toContain('data-setting="enabled"')
    expect(html).toContain('data-setting="custom-config"')
    expect(html).toContain('data-setting="agg"')
    expect(html).toContain('data-setting="agg-hal"')
    expect(html).toContain('data-setting="thermal-zone"')
    expect(html).toContain('data-setting="thermal-policy"')
    expect(html).toContain('data-zone="0"')
  })

  it('hides aggressive HAL unless aggressive is enabled and hides policy for the kill zone', async () => {
    const store = useAppsStore()
    store.apps = [{ packageName: 'org.example.game', appLabel: 'Example Game' }]
    store.appConfigs = {
      'org.example.game': { agg: false, policy: 'stepwise', zone: '1', aggHal: true, isCustomized: false },
    }

    const html = await renderAppSettings()

    expect(html).not.toContain('data-setting="agg-hal"')
    expect(html).not.toContain('data-setting="thermal-policy"')
    expect(html).toContain('data-custom-disabled="true"')
    expect(html).toContain('aria-label="Back"')
  })
})
